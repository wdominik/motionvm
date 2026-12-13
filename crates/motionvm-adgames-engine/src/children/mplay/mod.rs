//! The MPLAY runtime SUB4, SUB5, SUB6 and SUB8 share.

mod assets;
mod editor;
mod render;
mod vm;

pub(crate) use assets::Variant;
mod data;
use vm::{Effect, Machine};

use super::{Child, Input, KeyState};
use crate::video::Framebuffer;
use crate::{Error, Result};
use assets::Assets;
use editor::Editor;
use std::path::Path;
use vm::Snapshot;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Observable phases of the child polling and return loops.
pub(crate) enum MplayPhase {
    /// Start of the Mplay main loop.
    Head,
    /// Wait for the simulation deadline before continuing.
    SimulationDelay {
        /// Signed child-tick deadline for the simulation wait.
        deadline: i32,
    },
    /// Wait for VGA publication of the prepared main frame.
    PublishMain,
    /// Continue input handling after main-frame publication.
    MainTail,
    /// Wait for the held-key release condition.
    KeyRelease,
    /// Continue the mouse branch after its preceding wait.
    MouseTail,
    /// Publish the prepared stop-state frame.
    PublishStop,
    /// Wait for the mouse-button release condition.
    MouseRelease,
    /// Continue the failure branch after its preceding wait.
    FailureTail,
    /// Wait for release before completing the failure branch.
    FailureRelease,
    /// The child returns the contained exit code.
    Finished(u8),
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// The state a child program's `Debug` output shows.
pub(crate) struct MplayState {
    pub(crate) machine: Machine,
    /// Machine success latch, copied for replay observation.
    pub success: i32,
    /// Machine failure latch, copied for replay observation.
    pub failure: i32,
    /// Whether the Mplay machine is executing.
    pub running: bool,
    /// Current polling, animation, or return phase.
    pub phase: MplayPhase,
    /// Component index held by the editor cursor.
    pub held_component: i32,
    pub(crate) active_wire: i32,
    pub(crate) active_belt: i32,
    pub(crate) previous_buttons: u16,
    pub(crate) tray_offset: i32,
    pub(crate) cached_mouse: [i32; 2],
    pub(crate) cached_buttons: u16,
    pub(crate) published_frames: u64,
}

/// Mplay runtime with its original input, frame, and return boundaries.
pub(crate) struct Mplay {
    assets: Assets,
    machine: Machine,
    editor: Editor,
    phase: MplayPhase,
    running: bool,
    latched: KeyState,
    mouse: [i32; 2],
    buttons: u16,
    pending: Box<Framebuffer>,
    published: Box<Framebuffer>,
    simulation_background: Option<Box<Framebuffer>>,
    snapshot: Option<Snapshot>,
    speaker_events: Vec<u16>,
    published_frames: u64,
}

impl Mplay {
    /// Load the selected shipping child executable and its resource tables.
    pub(crate) fn load(root: &Path, variant: Variant) -> Result<Self> {
        let assets = Assets::load(root, variant)?;
        let machine = Machine::new(&assets.program, assets.layout.clone())?;
        let editor = Editor::new(&assets);
        let mut pending = Box::new(Framebuffer::new());
        background(&mut pending, &assets)?;
        Ok(Self {
            assets,
            machine,
            editor,
            phase: MplayPhase::Head,
            running: false,
            latched: KeyState::default(),
            mouse: [0; 2],
            buttons: 0,
            pending,
            published: Box::new(Framebuffer::new()),
            simulation_background: None,
            snapshot: None,
            speaker_events: Vec::new(),
            published_frames: 0,
        })
    }

    /// A copy of the state its `Debug` output shows.
    pub(crate) fn state(&self) -> MplayState {
        MplayState {
            machine: self.machine.clone(),
            success: self.machine.success,
            failure: self.machine.failure,
            running: self.running,
            phase: self.phase,
            held_component: self.editor.held,
            active_wire: self.editor.wire_active,
            active_belt: self.editor.belt_active,
            previous_buttons: self.editor.previous_buttons,
            tray_offset: self.editor.tray_offset,
            cached_mouse: self.mouse,
            cached_buttons: self.buttons,
            published_frames: self.published_frames,
        }
    }
    #[cfg(test)]
    fn take_speaker_events(&mut self) -> Vec<u16> {
        std::mem::take(&mut self.speaker_events)
    }

    /// Advance CPU/IRQ/input waits without creating a VGA publication. Mouse
    /// polling occurs only at 0x14F17 or inside the 0x14A1A release loop.
    /// A make event handed over here stays latched until the 127-byte copy
    /// of the held keys; it is handed over once, never again on a later poll.
    pub(crate) fn poll(&mut self, timer_ticks: u32, input: Input) -> Result<Option<u8>> {
        self.latched.include(input.pressed);
        self.latched.include(input.held);
        self.run(timer_ticks, input)?;
        Ok(if let MplayPhase::Finished(result) = self.phase {
            Some(result)
        } else {
            None
        })
    }

    /// One actual VGA retrace. Resume a pending publication, then run
    /// the original continuation immediately until its next hardware wait.
    pub(crate) fn frame(&mut self, timer_ticks: u32, input: Input) -> Result<Option<u8>> {
        if let Some(result) = self.poll(timer_ticks, input)? {
            return Ok(Some(result));
        }
        let next = match self.phase {
            MplayPhase::PublishMain => Some(MplayPhase::MainTail),
            MplayPhase::PublishStop => Some(MplayPhase::MouseRelease),
            _ => None,
        };
        if let Some(next) = next {
            self.published.clone_from(&self.pending);
            self.published_frames = self.published_frames.wrapping_add(1);
            self.phase = next;
            self.run(timer_ticks, input)?;
        }
        Ok(if let MplayPhase::Finished(result) = self.phase {
            Some(result)
        } else {
            None
        })
    }

    fn sample_mouse(&mut self, input: Input) {
        self.mouse = [input.mouse_x, input.mouse_y];
        self.buttons = input.buttons;
    }

    fn restore(&mut self) -> Result<()> {
        let snapshot = self
            .snapshot
            .as_ref()
            .ok_or_else(|| Error::format("mplay reset without a construction snapshot"))?;
        self.machine.restore(&self.assets.program, snapshot);
        self.running = false;
        self.editor.buttons = self.assets.toolbar;
        Ok(())
    }

    /// Keeps the blocking main-loop branches in order (`0x14A30`).
    /// Mirrors the MPLAY main loop at `0x14A30`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors MPLAY main loop at 0x14A30, branch for branch"
    )]
    fn run(&mut self, now: u32, input: Input) -> Result<()> {
        loop {
            match self.phase {
                MplayPhase::Head => {
                    if self.latched.cancel()
                        || self.machine.success != 0
                        || self.machine.failure != 0
                    {
                        let result = if self.machine.success != 0 {
                            11
                        } else if self.machine.failure != 0 {
                            12
                        } else {
                            13
                        };
                        self.phase = MplayPhase::Finished(result);
                        return Ok(());
                    }
                    self.latched = input.held;
                    self.sample_mouse(input);
                    if self.running {
                        self.pending.clone_from(
                            self.simulation_background.as_ref().ok_or_else(|| {
                                Error::format("MPLAY simulation background missing")
                            })?,
                        );
                        let effects = self.machine.frame(&self.assets.program)?;
                        render::effects(&mut self.pending, &self.assets, &effects)?;
                        for effect in effects {
                            if let Effect::Speaker(frequency) = effect {
                                self.speaker_events.push(frequency);
                            }
                        }
                        render::connections(
                            &mut self.pending,
                            &self.assets,
                            &self.machine,
                            self.mouse,
                            &self.editor.pegs,
                        )?;
                        self.phase = MplayPhase::SimulationDelay {
                            deadline: crate::num::signed_dword(now.wrapping_add(7)),
                        };
                    } else {
                        background(&mut self.pending, &self.assets)?;
                        let start = self.editor.frame(
                            &mut self.pending,
                            &self.assets,
                            &mut self.machine,
                            &mut self.mouse,
                            self.buttons,
                            self.latched.control,
                        )?;
                        if let Some(start) = start {
                            self.snapshot = Some(start.snapshot);
                            self.simulation_background = Some(start.background);
                            self.running = true;
                        }
                        self.editor
                            .cursor(&mut self.pending, &self.assets, self.mouse)?;
                        self.phase = MplayPhase::PublishMain;
                    }
                }
                MplayPhase::SimulationDelay { deadline } => {
                    if deadline > crate::num::signed_dword(now)
                        && !(self.buttons & 1 != 0 && self.editor.previous_buttons == 0)
                    {
                        return Ok(());
                    }
                    self.phase = MplayPhase::PublishMain;
                }
                MplayPhase::PublishMain | MplayPhase::PublishStop | MplayPhase::Finished(_) => {
                    return Ok(());
                }
                MplayPhase::MainTail => {
                    self.phase = if !self.running {
                        MplayPhase::Head
                    } else if self.latched.cancel() {
                        MplayPhase::KeyRelease
                    } else {
                        MplayPhase::MouseTail
                    };
                }
                MplayPhase::KeyRelease => {
                    if release_blocked(input.held) {
                        return Ok(());
                    }
                    self.latched = input.held;
                    self.restore()?;
                    self.phase = MplayPhase::MouseTail;
                }
                MplayPhase::MouseTail => {
                    if self.editor.previous_buttons == 0 && self.buttons & 1 != 0 {
                        self.editor.stop_button(
                            &mut self.pending,
                            &self.assets,
                            &mut self.mouse,
                        )?;
                        self.phase = MplayPhase::PublishStop;
                    } else {
                        self.editor.previous_buttons = self.buttons;
                        self.phase = MplayPhase::FailureTail;
                    }
                }
                MplayPhase::MouseRelease => {
                    self.sample_mouse(input);
                    if self.buttons != 0 {
                        return Ok(());
                    }
                    self.restore()?;
                    self.editor.previous_buttons = self.buttons;
                    self.phase = MplayPhase::FailureTail;
                }
                MplayPhase::FailureTail => {
                    self.phase = if self.machine.failure != 0 {
                        MplayPhase::FailureRelease
                    } else {
                        MplayPhase::Head
                    };
                }
                MplayPhase::FailureRelease => {
                    if release_blocked(input.held) {
                        return Ok(());
                    }
                    self.latched = input.held;
                    self.machine.failure = 0;
                    self.restore()?;
                    self.phase = MplayPhase::Head;
                }
            }
        }
    }
}

fn background(frame: &mut Framebuffer, assets: &Assets) -> Result<()> {
    let index = assets
        .general_count
        .wrapping_add(assets.program.configuration.background_bitmap);
    let sprite = assets
        .sprites
        .get(
            usize::try_from(index)
                .map_err(|_| Error::format("MPLAY background bitmap outside table"))?,
        )
        .ok_or_else(|| Error::format("MPLAY background bitmap outside table"))?;
    if sprite.header.width != 320 || sprite.header.height != 200 {
        return Err(Error::format("MPLAY background must be 320 by 200"));
    }
    frame.pixels.copy_from_slice(&sprite.pixels);
    Ok(())
}

#[cfg(test)]
#[path = "mplay_tests.rs"]
mod tests;

impl Child for Mplay {
    fn retrace(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        self.frame(ticks, input)
    }

    fn framebuffer(&self) -> &Framebuffer {
        &self.published
    }

    fn palette(&self) -> &[u8; 768] {
        &self.assets.palette
    }

    fn poll(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        Self::poll(self, ticks, input)
    }
}

impl std::fmt::Debug for Mplay {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Mplay")
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

/// Whether a held key keeps the release loop at `0x14A1A` waiting: Escape,
/// Alt or X.
const fn release_blocked(keys: KeyState) -> bool {
    keys.escape || keys.alt || keys.x
}

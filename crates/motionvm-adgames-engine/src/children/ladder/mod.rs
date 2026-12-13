//! `SUB1/VLADDER.EXE`. Addresses are preferred LE addresses in its own image,
//! not `CRAZY.EXE`'s.
//!
//! Call `frame` once per VGA retrace, with the independent IRQ0 counter from
//! PIT divisor 0x4000. The original has no sound driver. Its displayed buffer
//! freezes during palette fades and result delays; input IRQs remain active.

mod assets;
mod board;
mod frame;
mod render;

use super::{Child, Input, KeyState};
use crate::Result;
use crate::video::Framebuffer;
use assets::{Assets, CELLS};
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Observable phases of the child polling and return loops.
pub(crate) enum LadderPhase {
    /// The interactive loop owns execution.
    Running,
    /// The entry palette fade owns execution.
    FadeIn,
    /// The exit palette fade owns execution.
    FadeOut,
    /// The successful-path delay owns execution before the return fade.
    WinDelay,
    /// The exhausted-move delay owns execution before the return fade.
    ExhaustedDelay,
    /// The child returns the contained exit code.
    Finished(u8),
    /// Indexing reaches outside the modeled memory; execution stops for diagnosis.
    InvalidMemoryAccess,
}

#[derive(Clone, Copy)]
enum Phase {
    Running,
    FadeIn { level: u8, waits: u8 },
    FadeOut { level: u8, waits: u8, result: u8 },
    WinDelay { started: u32 },
    ExhaustedDelay { started: u32 },
    Finished(u8),
    InvalidMemoryAccess,
}

/// Source state useful for deterministic tests and replay diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LadderState {
    /// Zero-based level selected by the runtime.
    pub level: usize,
    pub(crate) board: [u8; CELLS],
    /// Placement cursor index.
    pub cursor: u8,
    pub(crate) remaining_steps: i32,
    /// Move count used by the level rules.
    pub steps_made: i32,
    pub(crate) scroll_direction: u8,
    pub(crate) horizontal_offset: i32,
    pub(crate) vertical_offset: i32,
    pub(crate) begin: bool,
    pub(crate) path_found: bool,
    pub(crate) exit_pending: bool,
    pub(crate) animation: usize,
    pub(crate) animation_frame: usize,
    /// Current polling, animation, or return phase.
    pub phase: LadderPhase,
}

/// Ladder runtime with its original input, frame, and return boundaries.
pub(crate) struct Ladder {
    assets: Assets,
    framebuffer: Framebuffer,
    palette: [u8; 768],
    phase: Phase,
    permanent_keys: KeyState,
    level: usize,
    board: [u8; CELLS],
    cursor: u8,
    steps: i32,
    steps_made: i32,
    can_rotate: bool,
    scroll: u8,
    horizontal_offset: i32,
    vertical_offset: i32,
    selected_x: i32,
    selected_y: i32,
    mouse_x: i32,
    mouse_y: i32,
    previous_buttons: u16,
    begin: bool,
    mouth: bool,
    eyes: bool,
    fade_first: bool,
    path_found: bool,
    exit_pending: bool,
    left_animation: bool,
    animation: usize,
    animation_frame: usize,
    frames: u32,
    old_time: u32,
    old_level_time: u32,
    old_animation_time: u32,
    elapsed: i32,
    level_elapsed: i32,
    random_seed: u32,
    work: [i32; CELLS],
    backtrack: [i32; CELLS],
    total_backtrack: i32,
}

impl Ladder {
    /// `root` is CRAZY-CD, containing the original SUB1 directory.
    /// File errors remain load errors, not fabricated DOS exit statuses.
    pub(crate) fn load(root: &Path) -> Result<Self> {
        let assets = Assets::load(root)?;
        let random_seed = assets.random_seed;
        let mut game = Self {
            assets,
            framebuffer: Framebuffer::new(),
            palette: [0; 768],
            phase: Phase::Running,
            permanent_keys: KeyState::default(),
            level: 0,
            board: [0; CELLS],
            cursor: 0,
            steps: 0,
            steps_made: 0,
            can_rotate: true,
            scroll: 0,
            horizontal_offset: 0,
            vertical_offset: 0,
            selected_x: 0,
            selected_y: 0,
            mouse_x: 0,
            mouse_y: 0,
            previous_buttons: 0,
            begin: true,
            mouth: false,
            eyes: false,
            fade_first: true,
            path_found: false,
            exit_pending: false,
            left_animation: false,
            animation: 0,
            animation_frame: 0,
            frames: 0,
            old_time: 0,
            old_level_time: 0,
            old_animation_time: 0,
            elapsed: 0,
            level_elapsed: 0,
            random_seed,
            work: [0; CELLS],
            backtrack: [0; CELLS],
            total_backtrack: 0,
        };
        // 0x119A9 precedes timer installation: original BSS lTicks is zero.
        game.initialize_board(0);
        Ok(game)
    }

    /// A copy of the state its `Debug` output shows.
    pub(crate) fn state(&self) -> LadderState {
        LadderState {
            level: self.level,
            board: self.board,
            cursor: self.cursor,
            remaining_steps: self.steps,
            steps_made: self.steps_made,
            scroll_direction: self.scroll,
            horizontal_offset: self.horizontal_offset,
            vertical_offset: self.vertical_offset,
            begin: self.begin,
            path_found: self.path_found,
            exit_pending: self.exit_pending,
            animation: self.animation,
            animation_frame: self.animation_frame,
            phase: match self.phase {
                Phase::Running => LadderPhase::Running,
                Phase::FadeIn { .. } => LadderPhase::FadeIn,
                Phase::FadeOut { .. } => LadderPhase::FadeOut,
                Phase::WinDelay { .. } => LadderPhase::WinDelay,
                Phase::ExhaustedDelay { .. } => LadderPhase::ExhaustedDelay,
                Phase::Finished(result) => LadderPhase::Finished(result),
                Phase::InvalidMemoryAccess => LadderPhase::InvalidMemoryAccess,
            },
        }
    }

    fn publish_palette(&mut self, level: u8) {
        for (output, &original) in self.palette.iter_mut().zip(&self.assets.palette) {
            *output = crate::timing::faded(original, level);
        }
    }

    fn finish_iteration(&mut self, ticks: u32) {
        if self.permanent_keys.restart && self.level_elapsed > 360 {
            self.initialize_board(ticks);
            self.steps = self.assets.steps[self.level];
        }
        if self.fade_first {
            self.phase = Phase::FadeIn { level: 0, waits: 4 };
        }
    }
}

fn elapsed(now: u32, previous: u32) -> i32 {
    crate::num::signed_dword(now.wrapping_sub(previous))
}

#[cfg(test)]
#[path = "ladder_tests.rs"]
mod tests;

impl Child for Ladder {
    fn retrace(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        Ok(self.frame(ticks, input))
    }

    fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    fn palette(&self) -> &[u8; 768] {
        &self.palette
    }

    /// A write past the board, which the original makes on a fast click
    /// (`0x11C03`, `0x114A0`, `0x11548`), stops the program here instead
    /// of running on.
    fn fault(&self) -> Option<&'static str> {
        matches!(self.phase, Phase::InvalidMemoryAccess)
            .then_some("VLADDER scroll would access memory outside the original board")
    }
}

impl std::fmt::Debug for Ladder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Ladder")
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

//! CRAZY.EXE 0x1AF4C: external-game call and return to the caller.
//! The time DOS spends loading the child and returning from it is not
//! modeled, and no delay is guessed in its place.

use super::state::Pending as _;
use super::{CallerStage, Continuation, Game};
use crate::children::session::{ChildLaunch, ChildReturn, Session};
use crate::children::{ChildKey, Input, KeyState};
use crate::flags;
use crate::timing::{AIL_PIT_DIVISOR, VgaClock, launcher_pit_divisor};
use crate::{Error, Result, locations};

/// Parent-owned external-game session for launcher `0x1AF4C`, including
/// IRQ chaining and the result consumed after the blocking room reload.
#[derive(Default)]
pub(super) struct ChildState {
    pub(super) call: Option<ChildCall>,
    pub(super) last_child_result: Option<i32>,
}

#[cfg(test)]
#[path = "child_win_tests.rs"]
mod win_tests;

#[cfg(test)]
#[path = "puzzle_storage_tests.rs"]
mod puzzle_storage_tests;

pub(super) struct ChildCall {
    pub(crate) kind: ChildLaunch,
    pub(crate) session: Option<Session>,
    pub(crate) child_ticks: u32,
    pub(crate) chain_counter: u8,
    pub(crate) held: KeyState,
    pub(crate) pressed: KeyState,
    /// Read-only sample supplied to the child at its original BIOS read boundary.
    bios_tick_low: Option<u8>,
    result: i32,
    continuation: ChildReturn,
    return_stage: CallerStage,
    channel_ticks: u32,
}

impl Game {
    /// Raw child result after the launcher's blocking room reload returns.
    pub(crate) fn last_child_result(&self) -> Option<i32> {
        self.child.last_child_result()
    }

    #[cfg(test)]
    pub(crate) fn pending_child(&self) -> Option<ChildLaunch> {
        self.child.pending_child()
    }

    /// Sets the BIOS tick count explicitly, to repeat a run of the original
    /// whose count is known. Without it the count follows the start time; this
    /// claims no equality with any particular BIOS's own clock.
    pub(crate) fn set_bios_ticks(&mut self, ticks: u32) {
        self.clock.set_bios_ticks(ticks);
    }

    pub(crate) fn bios_ticks(&self) -> u32 {
        self.clock.bios_ticks()
    }

    pub(crate) fn active_child(&self) -> Option<ChildLaunch> {
        self.child.active_child()
    }

    pub(crate) fn child_ticks(&self) -> Option<u32> {
        self.child.child_ticks()
    }

    pub(super) fn child_seed(&self) -> Option<u8> {
        self.child
            .call
            .as_ref()
            .filter(|call| call.session.is_some())
            .and_then(|call| call.bios_tick_low)
    }

    /// The child IRQ1 handler records held and permanent make states.
    pub(crate) fn set_child_key(&mut self, key: ChildKey, held: bool) {
        self.child.set_child_key(key, held);
    }

    pub(super) fn child_character(&mut self, character: char) -> bool {
        self.child.child_character(character)
    }

    pub(crate) fn start_child(
        &mut self,
        kind: ChildLaunch,
        continuation: ChildReturn,
    ) -> Result<()> {
        if self.child.call.is_some() {
            return Err(Error::format("external games cannot be nested"));
        }
        // D[69118 + game_id], before preparing the launch request.
        self.flags[flags::CHILD_RESULT_BASE + usize::from(kind)] = 1;
        self.child.last_child_result = None;
        self.child.call = Some(ChildCall {
            kind,
            session: None,
            child_ticks: 0,
            chain_counter: 0,
            held: KeyState::default(),
            pressed: KeyState::default(),
            bios_tick_low: None,
            result: 0,
            continuation,
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
        });
        // 1B0FC..1B136 releases XMI before the 64-edge main-game fade.
        if let Ok(mut mixer) = self.mixer.lock() {
            mixer.stop_xmi();
        }
        self.fade_out_then(Continuation::ChildStart);
        Ok(())
    }

    fn read_puzzle_board(&mut self) -> Option<Vec<u8>> {
        match self.persistence.storage.read("OLD.PUZ") {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                // CRAZY.EXE 0x1AF9D selects SUB2; PUZZLE 0x11332..0x11361
                // opens old.puz with argument1. A fresh store must still see the
                // shipping file. Never seed or write the immutable data root.
                let path = self.data.root.join("SUB2").join("OLD.PUZ");
                match std::fs::read(path) {
                    Ok(bytes) => Some(bytes),
                    Err(error) => {
                        if error.kind() != std::io::ErrorKind::NotFound {
                            self.persistence
                                .errors
                                .push(format!("read original SUB2/OLD.PUZ: {error}"));
                        }
                        None
                    }
                }
            }
            Err(error) => {
                // Preserve the original failed-open path and its existing
                // diagnostic; do not hide a broken writable save store.
                self.persistence
                    .errors
                    .push(format!("read OLD.PUZ: {error}"));
                None
            }
        }
    }

    pub(super) fn begin_child(&mut self) -> Result<()> {
        let kind = self.child.call.as_ref().pending("prepared child")?.kind;
        let old_board = if kind == ChildLaunch::Puzzle {
            self.read_puzzle_board()
        } else {
            None
        };
        // Every shipping child calls INT 33h/00h before its resource loads and
        // timer/video setup. In the inherited mode13 the DOS driver resets to
        // CX=320, DX=100; the child poll divides CX by two. This clears current
        // driver buttons, not the parent's previous-button globals.
        self.input.mouse_x = 160;
        self.input.mouse_y = 100;
        self.input.mouse_buttons = 0;
        self.input.mouse_position_request = Some((160, 100));
        // MEMORY 0x124C2..0x124CA samples physical 0x46C before initialization.
        // Inspection retains this input independently of later chained BIOS IRQs.
        let bios_tick_low =
            crate::num::low_byte(crate::num::signed_dword(self.clock.bios_clock.ticks()));
        let session = Session::load(
            &self.data.root,
            kind,
            bios_tick_low,
            old_board.as_deref(),
            self.actors.player_object_base,
        )?;
        self.presentation.palette.fill(0); // 1B148..1B14F, before the child.
        let call = self.child.call.as_mut().pending("prepared child")?;
        call.bios_tick_low = Some(bios_tick_low);
        call.session = Some(session);
        self.clock.pit_clock.program(0x4000);
        self.clock.vga_clock = VgaClock::default();
        self.presentation.displayed_framebuffer.clear(0);
        self.presentation.display_palette.fill(0);
        Ok(())
    }

    pub(super) fn poll_child(&mut self) -> Result<()> {
        if matches!(
            self.active_child(),
            Some(
                ChildLaunch::Popcorn
                    | ChildLaunch::Strudel
                    | ChildLaunch::Generator
                    | ChildLaunch::Miniature
            )
        ) {
            self.step_child(false)?;
        }
        Ok(())
    }

    pub(super) fn child_retrace(&mut self) -> Result<()> {
        self.step_child(true)
    }

    fn step_child(&mut self, retrace: bool) -> Result<()> {
        let call = self.child.call.as_mut().pending("running child")?;
        let session = call.session.as_mut().pending("running child session")?;
        let input = Input {
            mouse_x: self.input.mouse_x,
            mouse_y: self.input.mouse_y,
            buttons: u16::from(self.input.mouse_buttons),
            held: call.held,
            pressed: std::mem::take(&mut call.pressed),
        };
        let result = if retrace {
            session.frame(call.child_ticks, input)?
        } else {
            session.poll(call.child_ticks, input)?
        };
        self.presentation
            .displayed_framebuffer
            .pixels
            .copy_from_slice(&session.framebuffer().pixels);
        self.presentation
            .display_palette
            .copy_from_slice(session.palette());
        // SUB2 writes before its cancellation fade, not after returning.
        if let Some(board) = session.take_saved_board()
            && let Err(error) = self.persistence.storage.write("OLD.PUZ", &board)
        {
            self.persistence
                .errors
                .push(format!("write OLD.PUZ: {error}"));
        }
        if let Some(result) = result {
            self.return_from_child(i32::from(result))?;
        }
        Ok(())
    }

    fn return_from_child(&mut self, result: i32) -> Result<()> {
        let call = self.child.call.as_mut().pending("child result")?;
        call.result = result;
        call.session = None;
        if result == 0 {
            self.flags[flags::CHILD_RESULT_BASE + usize::from(call.kind)] = 2;
        }
        // Child restoration precedes parent 1B1F0..1B217. The intervening
        // DOS process teardown has no measured portable execution duration.
        self.clock.pit_clock.program(0xffff);
        self.clock.pit_clock.program(launcher_pit_divisor(
            // 9943, a word.
            u32::try_from(AIL_PIT_DIVISOR).unwrap_or(u32::MAX),
        ));
        self.presentation.palette.fill(0);
        self.presentation.display_palette.fill(0);
        self.presentation.displayed_framebuffer.clear(0);
        self.clock.vga_clock = VgaClock::default(); // 1002E resets mode13.
        // STI at1B217 permits pending IRQ delivery before music/room setup.
        self.caller.stage = CallerStage::ChildRestore;
        Ok(())
    }

    pub(super) fn restore_child_room(&mut self) -> Result<()> {
        self.play_location_music(); // 1B219 precedes the room reload.
        self.enter_location_then(self.scene.location, Continuation::ChildReturned)
    }

    pub(super) fn finish_child_return(&mut self) -> Result<()> {
        let call = self.child.call.take().pending("reloaded child caller")?;
        self.child.last_child_result = Some(call.result);
        self.caller.stage = call.return_stage;
        self.subtitles.channel_ticks = call.channel_ticks;
        match call.continuation {
            ChildReturn::EntrancePuzzle => locations::loc04::complete_puzzle(self, call.result),
            ChildReturn::CityPuzzle => locations::loc35::complete_puzzle(self, call.result),
            ChildReturn::OfficeLadder => locations::loc19::complete_ladder(self, call.result),
            ChildReturn::MemoryPractice => Ok(()),
            ChildReturn::ArenaMemory => locations::loc13::complete_memory(self, call.result),
            ChildReturn::Locker(slot) => locations::loc42::complete_locker(self, slot, call.result),
            ChildReturn::Generator => locations::loc11::complete_generator(self, call.result),
            ChildReturn::Popcorn => locations::loc12::complete_popcorn(self, call.result),
            ChildReturn::Strudel => locations::loc20::complete_strudel(self, call.result),
            ChildReturn::Miniature => locations::loc17::complete_miniature(self, call.result),
        }
    }
}

#[cfg(test)]
#[path = "child_call_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "child_seed_tests.rs"]
mod seed_tests;

impl ChildState {
    /// Raw child result after the launcher's blocking room reload returns.
    pub(super) fn last_child_result(&self) -> Option<i32> {
        self.last_child_result
    }

    #[cfg(test)]
    pub(super) fn pending_child(&self) -> Option<ChildLaunch> {
        self.call.as_ref().map(|call| call.kind)
    }

    pub(super) fn active_child(&self) -> Option<ChildLaunch> {
        self.call
            .as_ref()
            .filter(|call| call.session.is_some())
            .map(|call| call.kind)
    }

    pub(super) fn child_ticks(&self) -> Option<u32> {
        self.call
            .as_ref()
            .filter(|call| call.session.is_some())
            .map(|call| call.child_ticks)
    }

    /// The child IRQ1 handler records held and permanent make states.
    pub(super) fn set_child_key(&mut self, key: ChildKey, held: bool) {
        if let Some(call) = self.call.as_mut().filter(|call| call.session.is_some()) {
            call.held.set(key, held);
            if held {
                call.pressed.set(key, true);
            }
        }
    }

    pub(super) fn child_character(&mut self, character: char) -> bool {
        let Some(call) = self.call.as_mut().filter(|call| call.session.is_some()) else {
            return false;
        };
        let key = match character {
            '\u{1b}' => Some(ChildKey::Escape),
            ' ' => Some(ChildKey::Space),
            'r' | 'R' => Some(ChildKey::Restart),
            'x' | 'X' => Some(ChildKey::X),
            _ => None,
        };
        if let Some(key) = key {
            call.pressed.set(key, true);
        }
        true
    }
}

//! Explicit input events for headless regression runs.
//!
//! This is a driver's format, not game scripting. Ticks are zero-based
//! timer ticks and coordinates are logical 320x200 pixels.
//! Events update mouse state or queue keyboard input; the engine samples them
//! when its original control flow polls input, including after blocking fades.

use crate::Game;
pub use crate::children::ChildKey;
#[cfg(test)]
use crate::{Error, Result};
#[cfg(test)]
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// An ordered input change sampled by the polling loops.
pub enum Action {
    /// Update the logical mouse position without synthesizing button edges.
    Move {
        /// Logical horizontal coordinate in the 320-pixel display.
        x: i32,
        /// Logical vertical coordinate in the 200-pixel display.
        y: i32,
    },
    /// Hold the left mouse button until its release event.
    LeftClick,
    /// Release the left mouse button.
    LeftRelease,
    /// Hold the right mouse button until its release event.
    RightClick,
    /// Release the right mouse button.
    RightRelease,
    /// Queue the F4 inventory command.
    Inventory,
    /// Queue the F1 help command.
    Help,
    /// Queue the F5 save-menu command.
    SaveMenu,
    /// Queue the Alt+Q quit command.
    Quit,
    /// Queue a typed character, including Enter, Escape, and Backspace.
    Key(char),
    /// Update a physical key state for the child IRQ1 handler.
    ChildKey {
        /// Physical key consumed by the child IRQ1 routine.
        key: ChildKey,
        /// True for a key press; false for its release.
        held: bool,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// An input change scheduled at a zero-based legacy IRQ boundary.
pub struct Event {
    /// Zero-based legacy IRQ index at which input arrives.
    pub tick: u32,
    /// Input change applied at the scheduled IRQ.
    pub action: Action,
}

/// Input with its arrival time, for tests that hand it over in pieces: each
/// change reaches the game when the hardware reaches its time, so a run
/// neither drops time nor shows later input to an earlier poll.
#[cfg(test)]
#[derive(Default, Debug)]
pub(crate) struct TimedInputQueue {
    pending: VecDeque<(u128, Action)>,
    last_enqueued: u128,
}

#[cfg(test)]
impl TimedInputQueue {
    /// Queue an input change at a nondecreasing rational hardware timestamp.
    pub(crate) fn enqueue(&mut self, at: u128, action: Action) -> Result<()> {
        if at < self.last_enqueued {
            return Err(Error::format("input timestamps are out of order"));
        }
        self.last_enqueued = at;
        self.pending.push_back((at, action));
        Ok(())
    }

    /// Consume at most `budget` rational hardware units. Unreached input and
    /// elapsed time remain pending for the next callback; equal-time actions
    /// retain their arrival order.
    pub(crate) fn advance_to(&mut self, game: &mut Game, target: u128, budget: u64) -> Result<()> {
        let now = game.elapsed_time_units();
        if target < now {
            return Err(Error::format("the input clock moved backward"));
        }
        let through = target.min(now + u128::from(budget));
        // Inside the budget, which is a `u64`.
        let bounded_elapsed = |elapsed| u64::try_from(elapsed).unwrap_or(budget);
        while let Some(&(at, action)) = self.pending.front() {
            if at > through {
                break;
            }
            let elapsed = at
                .checked_sub(game.elapsed_time_units())
                .ok_or_else(|| Error::format("input arrived before the current hardware time"))?;
            if elapsed != 0 {
                game.advance_hardware(bounded_elapsed(elapsed), |_, _| {})?;
            }
            action.apply(game);
            self.pending.pop_front();
        }
        let elapsed = through - game.elapsed_time_units();
        if elapsed != 0 {
            game.advance_hardware(bounded_elapsed(elapsed), |_, _| {})?;
        }
        Ok(())
    }
}

impl Action {
    /// Update physical input or queue a command without advancing hardware time.
    pub fn apply(self, game: &mut Game) {
        match self {
            Self::ChildKey { key, held } => game.set_child_key(key, held),
            Self::Move { x, y } => {
                game.input.set_mouse_position(x, y);
            }
            Self::LeftClick => game.input.set_mouse_button(1, true),
            Self::LeftRelease => game.input.set_mouse_button(1, false),
            Self::RightClick => game.input.set_mouse_button(2, true),
            Self::RightRelease => game.input.set_mouse_button(2, false),
            Self::Inventory => game.queue_inventory(),
            Self::Help => game.queue_help(),
            Self::SaveMenu => game.queue_save_menu(),
            Self::Quit => game.queue_quit(),
            Self::Key(key) => game.queue_key(key),
        }
    }
}

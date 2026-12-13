//! The child programs the game launches from `SUB1` … `SUB8`, one module per
//! program: the ladder, the sliding puzzle, the memory game, the Mastermind,
//! and `mplay`, the one runtime under the four construction games. Each
//! keeps its own clock and its own reading of the input.
//!
//! What the five share is here: the input they sample and what the session
//! asks of each of them, the [`Child`] trait. Every child reads the mouse
//! through `INT 33h` and the keyboard through its own IRQ1 handler, which
//! keeps a table of held keys and latches the make events between two
//! samples; each program reads only the keys it knows, and the rest of a
//! [`KeyState`] is there for the others. Beside the programs are `sprites`,
//! the sprite sheet and palette they load the same way, and `session`, the
//! launcher table that starts one and runs it.

pub(crate) mod ladder;
pub(crate) mod mastermind;
pub(crate) mod memory;
pub(crate) mod mplay;
pub(crate) mod puzzle;

pub(crate) mod session;
mod sprites;

use crate::Result;
use crate::video::Framebuffer;

/// Physical set-1 keys used by the child IRQ1 routines.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChildKey {
    /// Physical Escape key.
    Escape,
    /// Physical Space key.
    Space,
    /// Physical R key used for restart.
    Restart,
    /// Physical Alt modifier.
    Alt,
    /// Physical X key used with Alt to request exit.
    X,
    /// Physical Control modifier.
    Control,
}

/// The keys a child's IRQ1 handler tracks, one flag each.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct KeyState {
    /// Escape, which every child takes as a request to leave.
    pub(crate) escape: bool,
    /// Space, which turns the ladder's piece.
    pub(crate) space: bool,
    /// R, which restarts a ladder level.
    pub(crate) restart: bool,
    /// Alt, which with X asks every child to leave.
    pub(crate) alt: bool,
    /// X, which with Alt asks every child to leave.
    pub(crate) x: bool,
    /// Control, which `mplay` reads during a simulation.
    pub(crate) control: bool,
}

impl KeyState {
    pub(crate) fn set(&mut self, key: ChildKey, held: bool) {
        *match key {
            ChildKey::Escape => &mut self.escape,
            ChildKey::Space => &mut self.space,
            ChildKey::Restart => &mut self.restart,
            ChildKey::Alt => &mut self.alt,
            ChildKey::X => &mut self.x,
            ChildKey::Control => &mut self.control,
        } = held;
    }

    /// Adds the keys of `other` to these, as the handler's latch does with
    /// the make events since the last sample.
    pub(crate) fn include(&mut self, other: Self) {
        self.escape |= other.escape;
        self.space |= other.space;
        self.restart |= other.restart;
        self.alt |= other.alt;
        self.x |= other.x;
        self.control |= other.control;
    }

    /// Whether these keys ask the child to leave: Escape, or Alt with X.
    pub(crate) const fn cancel(self) -> bool {
        self.escape || (self.alt && self.x)
    }
}

/// The mouse and keyboard as a child samples them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Input {
    /// Horizontal position, after `INT 33h` function 3's CX is halved.
    pub(crate) mouse_x: i32,
    /// Vertical position, `INT 33h` function 3's DX.
    pub(crate) mouse_y: i32,
    /// The button mask `INT 33h` function 3 returns in BX.
    pub(crate) buttons: u16,
    /// The keys held at this sample.
    pub(crate) held: KeyState,
    /// The make events since the sample before, keys released since
    /// included. Each is handed over once.
    pub(crate) pressed: KeyState,
}

/// What the session asks of every child program.
pub(crate) trait Child {
    /// Runs the program up to its next retrace and returns its exit code
    /// once it has ended.
    fn retrace(&mut self, ticks: u32, input: Input) -> Result<Option<u8>>;

    /// Runs the program between two retraces. Only `mplay` waits on the
    /// timer or the mouse there; the others do all their work at the
    /// retrace.
    fn poll(&mut self, _ticks: u32, _input: Input) -> Result<Option<u8>> {
        Ok(None)
    }

    /// The picture the program has published.
    fn framebuffer(&self) -> &Framebuffer;

    /// The program's palette, as six-bit RGB DAC triples.
    fn palette(&self) -> &[u8; 768];

    /// Why the program has stopped, if it reached memory outside its tables.
    fn fault(&self) -> Option<&'static str> {
        None
    }

    /// The board the sliding puzzle asks the game to save, once.
    fn take_saved_board(&mut self) -> Option<[u8; 16]> {
        None
    }
}

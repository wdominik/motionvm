//! Typed dispatch for the original launcher table at CRAZY.EXE 0x1AF28.
//! Child code owns its state; the parent owns IRQ chaining and continuation.

use super::{Child, Input};
use super::{ladder, mastermind, memory, mplay, puzzle};
use crate::video::Framebuffer;
use crate::{Error, Result};
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum ChildLaunch {
    Ladder = 0,
    Puzzle = 1,
    Memory = 2,
    MemoryHard = 3,
    Popcorn = 4,
    Strudel = 5,
    Generator = 6,
    Mastermind = 7,
    Miniature = 8,
}

/// The launcher table's index, `0` to `8`.
impl From<ChildLaunch> for u8 {
    fn from(kind: ChildLaunch) -> Self {
        match kind {
            ChildLaunch::Ladder => 0,
            ChildLaunch::Puzzle => 1,
            ChildLaunch::Memory => 2,
            ChildLaunch::MemoryHard => 3,
            ChildLaunch::Popcorn => 4,
            ChildLaunch::Strudel => 5,
            ChildLaunch::Generator => 6,
            ChildLaunch::Mastermind => 7,
            ChildLaunch::Miniature => 8,
        }
    }
}

impl From<ChildLaunch> for usize {
    fn from(kind: ChildLaunch) -> Self {
        Self::from(u8::from(kind))
    }
}

/// Return sites, not bytecode or an invented adventure script.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ChildReturn {
    EntrancePuzzle,
    CityPuzzle,
    OfficeLadder,
    MemoryPractice,
    ArenaMemory,
    Locker(i32),
    Popcorn,
    Strudel,
    Generator,
    Miniature,
}

pub(crate) enum Session {
    Ladder(Box<ladder::Ladder>),
    Puzzle(Box<puzzle::Puzzle>),
    Memory(Box<memory::Memory>),
    Mastermind(Box<mastermind::Mastermind>),
    Mplay(Box<mplay::Mplay>),
}

impl Session {
    pub(crate) fn load(
        root: &Path,
        kind: ChildLaunch,
        bios_tick_low: u8,
        old_board: Option<&[u8]>,
        actor_base: i32,
    ) -> Result<Self> {
        Ok(match kind {
            ChildLaunch::Ladder => Self::Ladder(Box::new(ladder::Ladder::load(root)?)),
            ChildLaunch::Puzzle => Self::Puzzle(Box::new(puzzle::Puzzle::load(
                root,
                true,
                bios_tick_low,
                old_board,
            )?)),
            ChildLaunch::Memory | ChildLaunch::MemoryHard => {
                Self::Memory(Box::new(memory::Memory::load(
                    root,
                    u8::from(kind == ChildLaunch::MemoryHard),
                    bios_tick_low,
                )?))
            }
            ChildLaunch::Mastermind => {
                Self::Mastermind(Box::new(mastermind::Mastermind::load(root, bios_tick_low)?))
            }
            kind => Self::Mplay(Box::new(mplay::Mplay::load(
                root,
                match kind {
                    ChildLaunch::Popcorn => mplay::Variant::Popcorn,
                    ChildLaunch::Strudel => mplay::Variant::Strudel,
                    ChildLaunch::Generator => mplay::Variant::Generator,
                    ChildLaunch::Miniature if actor_base == 0 => mplay::Variant::MiniFrank,
                    ChildLaunch::Miniature => mplay::Variant::MiniJenny,
                    _ => unreachable!("the other programs are handled above"),
                },
            )?)),
        })
    }

    fn child(&self) -> &dyn Child {
        match self {
            Self::Ladder(game) => game.as_ref(),
            Self::Puzzle(game) => game.as_ref(),
            Self::Memory(game) => game.as_ref(),
            Self::Mastermind(game) => game.as_ref(),
            Self::Mplay(game) => game.as_ref(),
        }
    }

    fn child_mut(&mut self) -> &mut dyn Child {
        match self {
            Self::Ladder(game) => game.as_mut(),
            Self::Puzzle(game) => game.as_mut(),
            Self::Memory(game) => game.as_mut(),
            Self::Mastermind(game) => game.as_mut(),
            Self::Mplay(game) => game.as_mut(),
        }
    }

    pub(crate) fn frame(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        let result = self.child_mut().retrace(ticks, input)?;
        // Where the original writes past a table and runs on, the child has
        // stopped; the game stops with it rather than waiting on a frame
        // that never comes.
        if let Some(fault) = self.child().fault() {
            return Err(Error::format(fault));
        }
        Ok(result)
    }

    pub(crate) fn poll(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        self.child_mut().poll(ticks, input)
    }

    pub(crate) fn framebuffer(&self) -> &Framebuffer {
        self.child().framebuffer()
    }

    pub(crate) fn palette(&self) -> &[u8; 768] {
        self.child().palette()
    }

    pub(crate) fn take_saved_board(&mut self) -> Option<[u8; 16]> {
        self.child_mut().take_saved_board()
    }
}

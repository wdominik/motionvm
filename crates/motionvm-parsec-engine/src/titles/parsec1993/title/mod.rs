//! `XP00`, the title program of a parsec1993 game: what it is built from.
//!
//! The batch file runs `XP00.EXE`, and `XP01.EXE` only where it left
//! errorlevel 0. Between the two there is nothing but that code and the
//! saved game: for a new game the title program writes a short one with
//! the player's name and figure in its place. The program is linked
//! against the library `XP01` is linked against, so it runs on the same
//! runtime ([`Adventure`]), with a state of its own that is dropped when it
//! ends. What it draws with is here ([`Lib`]); what it does with it is the
//! title's (`titles/<title>/xp00.rs`), and how it hands over is [`host`].
//!
//! Each routine is a loop of its own in the original, which waits for the
//! screen's retrace or for the clock. Here they are turned inside out: a
//! step of the host is one interrupt of the timer, a routine runs in it as
//! far as its next wait, and where it stands is kept.

pub(crate) mod host;

use std::path::Path;

use super::runtime::{Adventure, Build};
use super::{Api, Far};
use crate::error::Result;
use crate::exe::Image;

/// How far a routine got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step<T> {
    /// It waits: the host's step is over.
    Yield,
    /// It goes on at once, from where it stands now.
    Next,
    /// It is over, with its answer.
    Done(T),
}

/// What the player chose in the title program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Choice {
    /// A new game, with the short saved game it begins from.
    New(Vec<u8>),
    /// The saved game.
    Continue,
    /// Neither: the batch file ends.
    Quit,
}

/// The library as the title program uses it, and the program's own data.
pub(crate) struct Lib {
    /// The library's state.
    pub(crate) inner: Adventure,
    /// The program's image, for its data.
    image: Image,
    /// Where a copy of the program's `DGROUP` lies.
    data: Far,
    /// How many retraces of this step nothing has waited for yet.
    retraces: u8,
}

impl Lib {
    /// The library of `build`, and the title program's image of `length`
    /// bytes.
    pub(crate) fn open(dir: &Path, build: &'static Build, program: (&str, usize)) -> Result<Self> {
        Ok(Lib {
            inner: Adventure::open(dir, build)?,
            image: Image::open(dir, program.0, program.1)?,
            data: Far::NULL,
            retraces: 0,
        })
    }

    /// The library's start, which is the game program's, and the program's
    /// data put where the library's routines can read it.
    pub(crate) fn begin(&mut self) {
        self.inner.engine_start();
        let bytes = self.image.bytes()[self.image.at(0)..].to_vec();
        let long = u16::try_from(bytes.len()).unwrap_or(u16::MAX);
        self.data = self.inner.heap_allocate(long);
        for (at, &b) in (0u16..).zip(&bytes) {
            let to = self.own(at);
            self.inner.set_far_byte(to, b);
        }
    }

    /// The program's own `DS:off`.
    pub(crate) fn own(&self, off: u16) -> Far {
        self.data.at(off)
    }

    /// The word there.
    pub(crate) fn own_word(&mut self, off: u16) -> u16 {
        let at = self.own(off);
        self.inner.far_word(at)
    }

    /// The far pointer there, which points into the same data; null where
    /// it is.
    pub(crate) fn own_pointer(&mut self, off: u16) -> Far {
        let at = self.own(off);
        match self.inner.pointer_at(at) {
            Far::NULL => Far::NULL,
            to => self.own(to.off),
        }
    }

    /// The far pointers from there on, up to the null one.
    pub(crate) fn own_list(&mut self, off: u16) -> Vec<Far> {
        (0..)
            .map_while(|i| {
                let to = self.own_pointer(off + 4 * i);
                (to != Far::NULL).then_some(to)
            })
            .collect()
    }

    /// The far pointers of a list in the program's data.
    pub(crate) fn lines_at(&mut self, list: Far) -> Vec<Far> {
        self.own_list(list.off.wrapping_sub(self.data.off))
    }

    /// The surface as one of the screen's size, whose pixels lie behind its
    /// descriptor (`XP00.EXE` `0x03527`, `0x03F88`): the pixels.
    pub(crate) fn surface_whole(&mut self) -> Far {
        let surface = self.inner.surface();
        let pixels = surface.at(8);
        for (at, word) in [(0, 320), (2, 200), (4, pixels.off), (6, pixels.seg)] {
            self.inner.set_far_word(surface.at(at), word);
        }
        pixels
    }

    /// A string of the player's in a block, with its zero byte.
    pub(crate) fn name_written(&mut self, name: &[u8]) -> Far {
        let long = u16::try_from(name.len()).unwrap_or(0);
        let block = self.inner.heap_allocate(long + 1);
        for (at, &b) in (0..).zip(name.iter().chain(&[0])) {
            self.inner.set_far_byte(block.at(at), b);
        }
        block
    }

    /// The file named at the program's own `DS:name`, in a block of its
    /// own.
    pub(crate) fn load(&mut self, name: u16) -> Far {
        let name = self.own(name);
        self.inner.load_from(name, Far::NULL, 0)
    }

    /// The same for a file that is a table of far pointers, and how many
    /// there are.
    pub(crate) fn load_table(&mut self, name: u16) -> (Far, u16) {
        let table = self.load(name);
        let count = self.inner.relocate_table(table);
        (table, count)
    }

    /// Entry `n` of a file's table.
    pub(crate) fn entry(&mut self, table: Far, n: u16) -> Far {
        self.inner.pointer_at(table.at(n << 2))
    }

    /// The host's step: the timer's interrupt, and the retraces that come
    /// with it.
    fn step(&mut self) {
        self.inner.interrupt();
        self.retraces = self.inner.retraces_come();
    }

    /// The wait for the screen's next retrace, `1383h:00F2h`: whether it
    /// has come.
    pub(crate) fn retrace(&mut self) -> bool {
        let Some(left) = self.retraces.checked_sub(1) else {
            return false;
        };
        self.retraces = left;
        true
    }

    /// The wait for the clock, a loop on `[2E4Eh]`: whether `hundredths`
    /// have gone by since they were cleared.
    pub(crate) fn passed(&self, hundredths: u16) -> bool {
        self.inner.hundredths() >= hundredths
    }
}

/// `0795h:0943h()` between two of its waits: the picture fades to black,
/// each step's colors taken from the step before.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Black {
    /// The level the next step takes.
    level: u16,
    /// The quarter of the table the next retrace is waited for with.
    quarter: u16,
}

impl Black {
    /// From its first instruction.
    pub(crate) fn new() -> Self {
        Self {
            level: 0x100,
            quarter: 0,
        }
    }

    /// As far as the next wait.
    pub(crate) fn turn(&mut self, lib: &mut Lib) -> Step<()> {
        if self.level <= 0x80 {
            lib.inner.dark();
            return Step::Done(());
        }
        if !lib.retrace() {
            return Step::Yield;
        }
        if self.quarter == 0 {
            lib.inner.poll();
            lib.inner.darken(self.level);
        }
        lib.inner.darkened(self.quarter);
        self.quarter += 1;
        if self.quarter == 4 {
            self.quarter = 0;
            self.level -= 4;
        }
        Step::Next
    }
}

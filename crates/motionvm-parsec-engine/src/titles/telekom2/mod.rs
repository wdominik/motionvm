//! *Das Telekommando kehrt zurück* (PARSEC, 1993): the game's own logic,
//! read from its `XP01.EXE`.
//!
//! The program is linked against the parsec1993 library, and its rooms are
//! compiled C: a handler each, called by the main loop through the table
//! at `DS:250Ch`. A room has a module here named for its number in that
//! table, written against the generation's [`Api`] alone and held to
//! traces of the original routines (`trace`). The routines the rooms
//! share, the program's segment `05C7h`, are written and held the same way
//! (`shared`), and so is the program around the rooms: the three further
//! routines of the table, which are no rooms (`room31` to `room33`), the
//! saved game (`save`) and the main routine with its loop (`program`).
//!
//! The library behind all of that is the generation's runtime, and the
//! title program `XP00.EXE` is here too (`xp00`): the menu, the story and
//! the choice of a figure and a name.
//!
//! [`Api`]: crate::titles::parsec1993::Api

mod logic;
mod program;
mod room00;
mod room01;
mod room02;
mod room03;
mod room04;
mod room05;
mod room06;
mod room07;
mod room08;
mod room09;
mod room10;
mod room11;
mod room12;
mod room13;
mod room14;
mod room15;
mod room16;
mod room19;
mod room20;
mod room21;
mod room22;
mod room23;
mod room24;
mod room25;
mod room26;
mod room28;
mod room29;
mod room30;
mod room31;
mod room32;
mod room33;
mod save;
mod shared;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trace;
mod xp00;

use std::path::Path;

use motionvm_parsec_formats::Title;

use crate::error::Result;
use crate::titles::parsec1993::install::Install;
use crate::titles::parsec1993::program::Program;
use crate::titles::parsec1993::runtime::Build;

/// The shipped build: `XP01.EXE` as it unpacks, its stack segment as the
/// header has it, and the base of the main routine's frame (`BP` at the
/// loop's call, `0x067A`).
pub(crate) static BUILD: Build = Build {
    program: ("XP01.EXE", 0x1_F6F0),
    stack: 0x1F4E,
    base: 0x1FE8,
    heap_fill: 0x187D4,
    free_memory: 0x4_06A6,
    mode_before: 3,
    // The dissolve's loop, `0x08C2A` to `0x08C76`, draws for a second, so
    // how often is the machine's to say. This is reckoned, not measured: 88
    // instructions a draw with what it calls, on a machine that runs 25,000
    // a millisecond.
    dissolve_draws: 284_000,
    prefix: 0x0FF0,
    routine,
    logic: logic::logic,
    place: logic::place,
    room: logic::ROOM,
    send: logic::send,
    owner: logic::owner,
    saved: "TK2.SAV",
    keep: save::keep,
    // `XP00.EXE` `0x05B8`–`0x060A`: a zero word, the player's name in 18
    // bytes and the figure's number. Name and figure are what its image
    // has before the player gives them, an empty name and 0.
    fresh: &[0; 0x16],
    begin: program::begin,
    next: program::next,
    ending: program::ending,
    end: program::end,
};

/// A routine of the program's own that the library calls or the logic
/// calls through the boundary, by its address: one of the rooms' shared
/// segment `05C7h`, of the saved game's `0A89h`, or one of the two in the
/// segments of rooms 26 and 28.
fn routine(
    api: &mut dyn crate::titles::parsec1993::Api,
    seg: u16,
    off: u16,
    words: &[u16],
) -> bool {
    match seg {
        0x0A89 if words.is_empty() => save::run(api, off),
        _ => shared::run(api, seg, off, words),
    }
}

/// What a copy must hold in `RESOURCE/`, and what for: the files without
/// which the title program does not reach its menu or `XP01` its first
/// room. The other rooms have files of their own, and a missing one ends
/// the game when its room is entered.
pub(crate) const REQUIRED: [(&str, &str); 9] = [
    (
        "ROOM00.DAT",
        "the first location, and the others beside it in files of their own",
    ),
    ("PANELS.DAT", "the verb strip under the playfield"),
    ("CMBMOU.DAT", "the font and the pointers"),
    ("FIGUR%.DAT", "the figures' cels"),
    ("DIALOG.DAT", "the dialogues"),
    ("TMENUE.DAT", "the title program's menu"),
    ("PMUSIC.DAT", "the songs"),
    ("PSAMPL.DAT", "the sound effects"),
    ("PSMDRV.DAT", "the sound drivers"),
];

/// The digits of the files of figures, `FIGUR0.DAT` to `FIGUR3.DAT`.
pub(crate) const FIGURES: [u16; 4] = [0, 1, 2, 3];

/// The game as the engine plays it.
pub(crate) type Telekommando2 = Install<xp00::Xp00>;

impl Telekommando2 {
    /// The install at `dir`, its title program first.
    pub(crate) fn open(dir: &Path) -> Result<Self> {
        Ok(Install::new(
            Title::Telekommando2,
            open(dir)?,
            xp00::Xp00::open,
        ))
    }
}

/// The game program of the install at `dir`.
fn open(dir: &Path) -> Result<Program> {
    Program::open(dir, &BUILD)
}

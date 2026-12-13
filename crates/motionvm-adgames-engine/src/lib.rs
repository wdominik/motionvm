//! The Crazy Circus runtime: the 1995 CD played from its shipped files.
//!
//! There is no adventure bytecode. `CRAZY.EXE` is compiled Watcom C, its
//! rooms are functions, and so are they here: the surrounding engine
//! (archives, the 320×200 blit, `PlayLine`, walk timers, the 48-way dispatch)
//! and, one module each, the room handlers and presentation loops of the
//! original, branch for branch.
//!
//! Original VAs are cited on the types that replace them.

pub mod audio;
mod board;
mod chapter;
mod chapter_card;
mod children;
pub mod data;
mod dialogue;
pub mod dos_clock;
mod ending;
mod error;
mod final_board;
mod flags;
mod game;
pub mod input;
pub mod inspection;
mod intro;
mod inventory;
mod items;
mod locations;
mod modal_page;
mod num;
mod overlay;
mod persistence;
mod quit;
mod save_menu;
pub mod save_storage;
mod subtitles;
mod timing;
mod video;

pub use error::{Error, Result};
pub use game::{Game, TickRun, TickYield};
pub(crate) use motionvm_adgames_formats::save;
pub use timing::{BiosClock, SubTickAudioBudget, TIME_UNITS_PER_SECOND};
pub use video::{DisplayedFrame, HEIGHT, WIDTH};

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
mod scenario_tests;

#[cfg(test)]
mod content_tests;

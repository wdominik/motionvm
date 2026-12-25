//! The game program run whole: its main routine and the loop over the
//! table of rooms, a picture a step.
//!
//! The original's main routine calls a room's handler and the handler
//! runs its own loop until the room word names another room. Here the
//! loop is turned inside out ([`super::Logic`]): [`Program::tick`] runs
//! the running handler's loop once, and the main routine's own loop
//! between two handlers, so that each step ends on a picture.

use std::path::Path;

use motionvm_parsec_formats::p2l;
use motionvm_render::{Framebuffer, Palette};

use super::notice::Notices;
use super::runtime::{Adventure, Build, Opened};
use super::{Api, Far};
use crate::error::{Error, Result};
use crate::titles::Start;

/// The escape key as the BIOS has it.
const ESCAPE: u16 = 0x011B;
/// How many steps the options or a ride are given to be over in, ten
/// seconds.
const HELD_AT_MOST: u32 = 1200;

/// The program as a host plays it.
pub(crate) struct Program {
    /// The title's build.
    build: &'static Build,
    /// The library's state.
    pub(crate) inner: Adventure,
    /// Whether the main routine has run up to its loop.
    pub(crate) started: bool,
    /// Whether the main loop is over and the game's end has been called.
    closing: bool,
    /// Whether the main routine has ended.
    pub(crate) over: bool,
    /// What the main routine's start tells its end.
    statistics: bool,
    /// What a message to the player is set in.
    notices: Notices,
}

impl Program {
    /// Opens the program of the install at `dir`. Nothing is played yet.
    pub(crate) fn open(dir: &Path, build: &'static Build) -> Result<Self> {
        Ok(Program {
            build,
            inner: Adventure::open(dir, build)?,
            started: false,
            closing: false,
            over: false,
            statistics: false,
            notices: Notices::read(dir),
        })
    }

    /// The main routine up to its loop, as the batch file's line runs the
    /// program: with no argument.
    pub(crate) fn boot(&mut self) {
        if self.started {
            return;
        }
        self.started = true;
        self.statistics = (self.build.begin)(&mut self.inner, 1, Far::NULL);
        self.end_if_stopped();
    }

    /// Names the directory of the saved game, refused inside the install,
    /// which is treated as read-only. Both are resolved, and the check
    /// comes before the directory is made.
    pub(crate) fn set_saves(&mut self, dir: &Path) -> Result<()> {
        let game = motionvm_playable::resolve_dir(self.inner.root())?;
        let want = motionvm_playable::resolve_dir(dir)?;
        if want.starts_with(&game) {
            return Err(Error::SavesInsideGame);
        }
        std::fs::create_dir_all(&want)?;
        self.inner.set_saves(&want);
        Ok(())
    }

    /// What the title program leaves for `how`, where it is not run: for a
    /// new game, and where no game is saved, the file it writes in place
    /// of a saved one. The file there stays as it is.
    pub(crate) fn choose(&mut self, how: Start) {
        if how == Start::New || !self.inner.has_file(self.build.saved) {
            self.inner.hand_over(self.build.fresh.to_vec());
        }
    }

    /// Whether a game is saved, as the title program asks.
    pub(crate) fn has_saved(&self) -> bool {
        self.inner.has_file(self.build.saved)
    }

    /// The short saved game the title program writes for a new game, put in
    /// place of the one there. Where it cannot be written, the game begins
    /// from it all the same, and the player is told why.
    pub(crate) fn begin_from(&mut self, block: Vec<u8>) {
        if let Err(text) = self.inner.put_file(self.build.saved, &block) {
            self.inner.tell(text);
            self.inner.hand_over(block);
        }
    }

    /// The BIOS's count of its clock, which seeds the saved game and is
    /// the time of day the program is told.
    pub(crate) fn seed(&mut self, seed: u64) {
        self.inner.seed(seed);
    }

    /// The original leaves through DOS where it stops with a text: the
    /// run is over there.
    fn end_if_stopped(&mut self) -> bool {
        self.over |= self.inner.stopped().is_some();
        self.over
    }

    /// One picture: the running handler's loop once. A handler that
    /// leaves is followed at once by the one the main loop calls next, as
    /// in the original, where no picture lies between them. `false` once
    /// the program has ended.
    pub(crate) fn tick(&mut self) -> bool {
        let running = self.started;
        self.boot();
        // The timer's interrupt, then the turn: none before the main
        // routine has started the timer.
        if running && !self.over {
            self.inner.interrupt();
        }
        // An effect blocks the program: the timer goes on, the handler's
        // loop waits.
        if self.inner.effects_busy() {
            self.inner.effects_tick();
            return true;
        }
        // The options too: a pass of their loop is a picture. Once they
        // have closed, what follows their call runs in the same step: the
        // main loop, or the rest of the handler's turn.
        let mut turn_on = false;
        if self.inner.options_up() {
            match self.inner.options_tick() {
                None => return !self.end_if_stopped(),
                Some(opened) => turn_on = opened == Opened::Turn,
            }
        }
        while !self.over {
            if self.inner.idle() {
                if !self.call_next() {
                    break;
                }
                // The entry's effect plays before the handler's first turn.
                if self.inner.effects_busy() {
                    return true;
                }
            }
            // A turn of the loop may wait for the screen itself: the timer
            // goes on, and the turn is over with its answer.
            let stays = if self.inner.sequence_goes_on() {
                match self.inner.sequence_tick() {
                    Some(stays) => stays,
                    None => return true,
                }
            } else if std::mem::take(&mut turn_on) {
                self.inner.frame_on()
            } else {
                self.inner.frame()
            };
            if self.end_if_stopped() {
                break;
            }
            if stays {
                return true;
            }
            self.inner.leave();
            // The leaving's effect plays before the main loop goes on to
            // the next handler.
            if self.inner.effects_busy() {
                return true;
            }
        }
        false
    }

    /// The main routine up to its loop, the options it opens closed by the
    /// escape key as soon as they have dissolved in. The pointer stays in
    /// the middle, on a row, as the key asks of it.
    #[cfg(test)]
    pub(crate) fn past_options(&mut self) {
        self.boot();
        let mut typed = false;
        for _ in 0..200 {
            if !self.inner.options_up() {
                return;
            }
            self.inner.interrupt();
            if self.inner.options_dissolved() && !std::mem::replace(&mut typed, true) {
                self.inner.typed(0x011B);
            }
            self.inner.options_tick();
        }
        panic!("the options stay up");
    }

    /// The main loop's next call: the handler's entry. Once the loop is
    /// over the game's end plays first, if there is one to play; `false`
    /// when the main routine has run to its end.
    fn call_next(&mut self) -> bool {
        let logic = (self.build.next)(&mut self.inner).and_then(|room| self.inner.logic(room));
        match logic {
            Some(logic) => {
                self.inner.enter(logic);
                !self.end_if_stopped()
            }
            None => {
                if !std::mem::replace(&mut self.closing, true) {
                    (self.build.ending)(&mut self.inner);
                    if self.inner.effects_busy() {
                        return true;
                    }
                }
                (self.build.end)(&mut self.inner, self.statistics);
                self.over = true;
                false
            }
        }
    }

    /// Whether a host may ask for this slot of the table of rooms.
    pub(crate) fn enterable(&self, room: u16) -> bool {
        (self.build.place)(room)
    }

    /// Has the main loop go to `room` by `entry` next, as a room that names
    /// another does; the room the player is in leaves with its next turn.
    ///
    /// What holds the main loop is over first: the options, closed with the
    /// escape key as soon as they take one, and a ride in the elevator. Once
    /// the game's end plays there is no main loop left to go on.
    pub(crate) fn go(&mut self, room: u16, entry: Option<u16>) {
        self.boot();
        if self.closing || self.over {
            return;
        }
        self.name(room, entry);
        for _ in 0..HELD_AT_MOST {
            let options = self.inner.options_up();
            if !options && !self.inner.sequence_goes_on() || self.over {
                break;
            }
            if options && self.inner.options_dissolved() {
                self.inner.typed(ESCAPE);
            }
            self.tick();
        }
        self.name(room, entry);
    }

    /// Stores the words of the room to come and of the way into it.
    fn name(&mut self, room: u16, entry: Option<u16>) {
        (self.build.send)(&mut self.inner, room, entry);
    }

    /// The room the main loop calls next or has called, while there is one.
    pub(crate) fn location(&self) -> Option<i32> {
        let room = self.inner.word(self.build.room);
        (self.started && self.enterable(room)).then(|| i32::from(room))
    }

    /// The music driver the program installs, for the host to play through.
    pub(crate) fn music_driver(&self) -> Result<Vec<u8>> {
        self.inner.driver(p2l::AD_LIB)
    }

    /// The digital driver the program installs.
    pub(crate) fn dac_driver(&self) -> Result<Vec<u8>> {
        self.inner.driver(p2l::DMABLAST)
    }

    /// The screen as it stands, and over the line of text under the picture
    /// what the player is to be told.
    pub(crate) fn render(&self) -> Framebuffer {
        let mut screen = self.inner.screen().clone();
        if let Some(notice) = self.inner.notice() {
            self.notices.show(&mut screen, notice);
        }
        screen
    }

    /// The DAC as it stands.
    pub(crate) fn palette(&self) -> &Palette {
        self.inner.palette()
    }
}

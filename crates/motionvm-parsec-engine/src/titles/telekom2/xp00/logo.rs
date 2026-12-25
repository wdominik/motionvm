//! `031Eh:0AE5h` (`0x03CC5`–`0x03E52`): the makers' picture, which comes to
//! life once with a sound of its own, and fades.

use crate::titles::parsec1993::title::{Lib, Step};
use crate::titles::parsec1993::{Api, Far};

/// `DS:06FDh`: `RESOURCE\TKANIM.DAT`. Its table has the pictures, then the
/// colors, the song and the sound (`0x03D5C`, `0x03D28`, `0x03DD7`).
const FILE: u16 = 0x6FD;
const COLORS: u16 = 0x3F;
const SONG: u16 = 0x40;
const SOUND: u16 = 0x41;
/// `DS:00A4h`: the descriptor of the screen.
const SCREEN: u16 = 0xA4;
/// The colors the picture uses.
const COUNT: u16 = 0x20;
/// The picture the sound comes with (`0x03DCB`).
const SOUNDS_AT: u16 = 0x1C;

/// Where the routine stands.
enum At {
    /// Its first instruction.
    Start,
    /// `0x03D82`: the first picture for a second.
    Still,
    /// `0x03DB5`: picture `n` waits for the retrace.
    Draw(u16),
    /// `0x03DC4`: picture `n` for three hundredths.
    Stand(u16),
    /// `0x03E03`: the fade, at a level.
    Fade(u16),
}

/// The routine.
pub(super) struct Logo {
    at: At,
    table: Far,
}

impl Logo {
    /// The routine from its first instruction.
    pub(super) fn new() -> Self {
        Logo {
            at: At::Start,
            table: Far::NULL,
        }
    }

    /// As far as the next wait.
    pub(super) fn turn(&mut self, lib: &mut Lib) -> Step<()> {
        match self.at {
            At::Start => self.start(lib),
            At::Still => {
                if !lib.passed(0x64) {
                    return Step::Yield;
                }
                lib.inner.effects_volume(0x50); // 0x03D92
                self.picture(lib, 0);
            }
            At::Draw(n) => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                let changes = lib.entry(self.table, n);
                let screen = lib.own(SCREEN);
                // The descriptor's far pointer is the screen's own.
                lib.inner.changes(changes, screen);
                self.at = At::Stand(n);
            }
            At::Stand(n) => {
                if !lib.passed(3) {
                    return Step::Yield;
                }
                if n == SOUNDS_AT {
                    let sound = lib.entry(self.table, SOUND);
                    lib.inner.effect_play(sound, 0, 0); // 0x03DE1
                }
                if n + 1 < COLORS {
                    self.picture(lib, n + 1);
                } else {
                    lib.inner.effects_volume(0x28); // 0x03DF8
                    self.at = At::Fade(0x100);
                }
            }
            At::Fade(0) => {
                lib.inner.effects_stop(); // 0x03E36
                lib.inner.song_stop();
                lib.inner.heap_release(self.table);
                return Step::Done(());
            }
            At::Fade(level) => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                let colors = lib.entry(self.table, COLORS);
                lib.inner.colors_at(colors, (0, COUNT), level);
                self.at = At::Fade(level - 1);
            }
        }
        Step::Next
    }

    /// `0x03CC5`–`0x03D7B`: the file, its song, unpacked into the surface
    /// nothing is built in here, and the first picture. That one is not
    /// drawn ahead of its colors: the screen stays black for the second.
    fn start(&mut self, lib: &mut Lib) {
        (self.table, _) = lib.load_table(FILE);
        let surface = lib.inner.surface();
        lib.inner.unpacked(self.table, SONG, surface); // 0x03D30
        lib.inner.hundredths_from_now();
        lib.inner.song_start(surface, 0);
        lib.inner.screen_afresh();
        let colors = lib.entry(self.table, COLORS);
        lib.inner.pal_set(colors, 0, COUNT); // 0x03D6E
        self.at = At::Still;
    }

    /// `0x03D9A`: the time taken anew, and picture `n`.
    fn picture(&mut self, lib: &mut Lib, n: u16) {
        lib.inner.hundredths_from_now();
        self.at = At::Draw(n);
    }
}

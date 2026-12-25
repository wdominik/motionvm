//! One loaded install of a title on this generation, as the frontend sees
//! it: the batch file's two programs, the title program `XP00` while it
//! runs and then the game program `XP01` ([`Program`]). A title names its
//! build and its title program; the rest is the same for every title.

use std::path::Path;

use motionvm_parsec_formats::Title;
use motionvm_playable::{Button, Diagnostic, ExactDuration, KeyPress};
use motionvm_render::{Framebuffer, Palette};

use super::program::Program;
use super::runtime::{Adventure, tick_duration};
use super::title::host::{TitleProgram, TitleRun};
use crate::error::{Error, Result};
use crate::music_sink::MusicSink;
use crate::titles::pc::{BIOS_TICKS_PER_DAY, PIT_HZ};
use crate::titles::{Runtime, Start};

/// A title's install: `XP01` and, before it, the title program `X`.
pub(crate) struct Install<X> {
    /// Which title it is.
    title: Title,
    /// `XP01.EXE`, the game program.
    pub(crate) game: Program,
    /// `XP00.EXE` while it runs.
    pub(crate) xp00: TitleRun<X>,
    /// How the title program is read out of the install's directory.
    open_xp00: fn(&Path) -> Result<X>,
    /// Whether either program has been started.
    started: bool,
}

impl<X: TitleProgram> Install<X> {
    /// The install of `title` whose game program is `game`. Nothing is
    /// played yet.
    pub(crate) fn new(title: Title, game: Program, open_xp00: fn(&Path) -> Result<X>) -> Self {
        Install {
            title,
            game,
            xp00: TitleRun::new(),
            open_xp00,
            started: false,
        }
    }

    /// Refuses a second start.
    fn begin_once(&mut self) -> Result<()> {
        if std::mem::replace(&mut self.started, true) {
            return Err(Error::AlreadyStarted);
        }
        Ok(())
    }

    /// The library of the program that runs.
    fn running(&mut self) -> &mut Adventure {
        match &mut self.xp00.program {
            Some(title) => &mut title.lib_mut().inner,
            None => &mut self.game.inner,
        }
    }

    /// A host's jump to room `n`, entered by `entry`. A number that is no
    /// room's is ignored, and so is a jump once the game's end plays.
    fn jump(&mut self, n: i32, entry: Option<u16>) {
        let Some(room) = u16::try_from(n).ok().filter(|&n| self.game.enterable(n)) else {
            return;
        };
        self.started = true;
        self.xp00.leave_for_a_jump(&mut self.game);
        self.game.go(room, entry);
    }
}

/// The BIOS's count at a time of day: one for every 65 536 cycles of the
/// timer's chip that have gone by since midnight.
fn bios_ticks(nanos: u64) -> u64 {
    let cycles = u128::from(nanos) * u128::from(PIT_HZ);
    let ticks = u64::try_from(cycles / (65_536 * 1_000_000_000)).unwrap_or(0);
    // The day's last tick is a little short of midnight.
    ticks.min(u64::from(BIOS_TICKS_PER_DAY) - 1)
}

/// While the title program runs it takes the pointer, the keys and the
/// ticks; then `XP01` does.
impl<X: TitleProgram + Send> Runtime for Install<X> {
    fn title(&self) -> Title {
        self.title
    }

    fn palette(&self) -> &Palette {
        match &self.xp00.program {
            Some(title) => title.palette(),
            None => self.game.palette(),
        }
    }

    fn render(&self) -> Framebuffer {
        match &self.xp00.program {
            Some(title) => title.render(),
            None => self.game.render(),
        }
    }

    fn mouse_move(&mut self, x: i32, y: i32) {
        self.running().pointer_at_hand(x, y);
    }

    /// The program asks the mouse's driver for the buttons that are down
    /// and for how often each went down (`102Ch`), so it is told of both.
    fn mouse_button(&mut self, which: Button, down: bool) -> bool {
        if down {
            self.game.inner.notice_seen();
        }
        self.running().button_of(which, down);
        true
    }

    /// Both programs take the keyboard's interrupt and read the BIOS's
    /// buffer, so a key goes to them as the interrupt has it.
    fn key_stroke(&mut self, press: &KeyPress, down: bool) -> bool {
        if down {
            self.game.inner.notice_seen();
        }
        self.running().key_press(press, down);
        true
    }

    fn take_pointer_jump(&mut self) -> Option<(i32, i32)> {
        let (x, y) = self.running().take_jump()?;
        Some((i32::from(x), i32::from(y)))
    }

    /// A press and the release behind it: [`Self::mouse_button`] is what a
    /// host's button comes through.
    fn click(&mut self, left: bool) {
        let which = if left { Button::Left } else { Button::Right };
        self.mouse_button(which, true);
        self.mouse_button(which, false);
    }

    /// Nothing: [`Self::key_stroke`] takes every key.
    fn key(&mut self, _code: i32) {}

    fn tick(&mut self) -> bool {
        match self.xp00.tick(&mut self.game) {
            Some(going) => going,
            None => self.game.tick(),
        }
    }

    /// The way in is one of the game's own, by the door it has there.
    fn set_location(&mut self, n: i32) {
        self.jump(n, None);
    }

    fn set_location_via(&mut self, n: i32, entry: i16) {
        self.jump(n, Some(entry.cast_unsigned()));
    }

    /// The BIOS's count of its clock, which seeds the saved game's
    /// scrambling and gives the time of day; without it the count starts
    /// at 0.
    fn seed(&mut self, seed: u64) {
        self.game.seed(seed);
    }

    /// The same count, which is the time since midnight, for a host that
    /// knows it.
    fn time_of_day(&mut self, nanos: u64) {
        self.game.seed(bios_ticks(nanos));
    }

    fn set_saves(&mut self, dir: &Path) -> Result<()> {
        self.game.set_saves(dir)
    }

    /// Play begins where the batch file begins it, in the title program.
    /// `how` is not the host's to choose: the title program's menu decides
    /// it.
    fn start(&mut self, _how: Start) -> Result<()> {
        self.begin_once()?;
        self.xp00.begin(&mut self.game, self.open_xp00)
    }

    /// `XP01` started directly, as the title program's choice `how` would
    /// leave it.
    fn start_past_title(&mut self, how: Start) -> Result<()> {
        self.begin_once()?;
        self.game.choose(how);
        self.game.boot();
        Ok(())
    }

    fn location(&self) -> Option<i32> {
        self.game.location()
    }

    /// Both programs step by the timer's interrupt; the retraces they wait
    /// for are counted in it.
    fn frame_duration(&self) -> ExactDuration {
        tick_duration()
    }

    fn set_music(&mut self, sink: Box<dyn MusicSink>) {
        self.running().set_music(sink);
    }

    fn music_driver(&self) -> Result<Vec<u8>> {
        self.game.music_driver()
    }

    fn dac_driver(&self) -> Result<Option<Vec<u8>>> {
        self.game.dac_driver().map(Some)
    }

    fn diagnostics(&self) -> Vec<Diagnostic> {
        self.game.inner.diagnostics()
    }
}

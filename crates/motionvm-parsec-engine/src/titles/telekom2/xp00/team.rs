//! `031Eh:0C73h` (`0x03E53`–`0x04456`): the makers' names, which roll up
//! over two pictures that come and go. The player cannot leave it.

use crate::titles::parsec1993::title::{Lib, Step};
use crate::titles::parsec1993::{Api, Far};

/// `DS:0725h`, `DS:0739h` and `DS:0711h`: `RESOURCE\ADANIM.DAT`,
/// `FDANIM.DAT` and `CREDIT.DAT`: two pictures with their colors, and the
/// song.
const PICTURES: [u16; 2] = [0x725, 0x739];
const SONG: u16 = 0x711;
/// `DS:07EEh`: the lines, each with a first byte that says what it is, and
/// `DS:0872h`: the line that stands in the middle at the end.
const LINES: u16 = 0x7EE;
const LAST: u16 = 0x872;
/// `DS:0FA4h`: pairs of a time and what begins then.
const SCRIPT: u16 = 0xFA4;
/// The rows the names roll through.
const TOP: u16 = 0x14;
const BOTTOM: u16 = 0xB4;
/// `[00A8h]` of the program: the screen.
const SCREEN: Far = Far {
    off: 0,
    seg: 0xA000,
};

/// What the pictures do, `[bp-2]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    /// 0: nothing.
    Rest,
    /// 1 and 3: picture 0 or 1 comes.
    Come(usize),
    /// 2: the picture goes, four at a time.
    Go,
    /// 4: it goes for good, two at a time, and the song with it.
    GoLast,
    /// 5: the end.
    End,
}

/// Where the routine stands.
enum At {
    /// Its first instruction.
    Start,
    /// `0x0408A`: the loop, ahead of what a pass does.
    Pass,
    /// `0x041B1`: the colors at a level wait for a retrace, and then the
    /// rest of the pass.
    Shade,
    /// `0x043B2`: the picture's colors go.
    Fade(i16),
    /// `0x043EC`: and the last line's.
    FadeLast(i16),
}

/// The routine.
pub(super) struct Team {
    at: At,
    /// The two pictures' tables and the song.
    files: [Far; 3],
    /// The lines, each with the time its top is at the first row.
    lines: Vec<(Far, u16)>,
    /// How far the script is, `[bp-1Ch]`, and what goes on.
    script: u16,
    act: Act,
    /// The level of the picture's colors, SI, below zero ahead of an act's
    /// first pass.
    level: i16,
    /// `[bp-6]`: whether the colors change.
    shading: bool,
    /// `[bp-8]`: whether the picture was going when they last did.
    gone: bool,
    /// The picture shown and its colors.
    picture: Far,
    colors: Far,
}

impl Team {
    /// The routine from its first instruction.
    pub(super) fn new() -> Self {
        Team {
            at: At::Start,
            files: [Far::NULL; 3],
            lines: Vec::new(),
            script: SCRIPT,
            act: Act::Rest,
            level: 0,
            shading: false,
            gone: true,
            picture: Far::NULL,
            colors: Far::NULL,
        }
    }

    /// As far as the next wait.
    pub(super) fn turn(&mut self, lib: &mut Lib) -> Step<()> {
        match self.at {
            At::Start => self.start(lib),
            At::Pass => {
                self.follow(lib);
                if self.shading {
                    self.at = At::Shade;
                    return Step::Next;
                }
                return self.pass(lib);
            }
            At::Shade => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                let level = self.level.cast_unsigned();
                lib.inner.colors_at(self.colors, (0, 0x20), level);
                self.at = At::Pass;
                return self.pass(lib);
            }
            At::Fade(..=-1) => self.at = At::FadeLast(0x100),
            At::Fade(level) => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                lib.inner
                    .colors_at(self.colors, (0, 0x20), level.cast_unsigned());
                self.at = At::Fade(level - 4);
            }
            At::FadeLast(..=-1) => {
                lib.inner.surface_select(Far::NULL); // 0x0442B
                lib.inner.clear();
                lib.inner.window_whole();
                lib.inner.song_stop();
                for block in self.files {
                    lib.inner.heap_release(block);
                }
                return Step::Done(());
            }
            At::FadeLast(level) => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                // 0x043F5: the thirty-first color of the pointer's file.
                let colors = lib.inner.own_colors().at(0x5A);
                lib.inner
                    .colors_at(colors, (0xFE, 2), level.cast_unsigned());
                self.at = At::FadeLast(level - 4);
            }
        }
        Step::Next
    }

    /// `0x03E53`–`0x04084`: the files, the surface to build on, and how
    /// far down every line stands.
    fn start(&mut self, lib: &mut Lib) {
        for (file, name) in self.files.iter_mut().zip(PICTURES) {
            (*file, _) = lib.load_table(name);
        }
        self.files[2] = lib.load(SONG);
        lib.inner.song_start(self.files[2], 0xFFFF);
        lib.inner.screen_afresh();
        let pixels = lib.surface_whole();
        let surface = lib.inner.surface();
        lib.inner.surface_select(surface); // 0x03FAB
        lib.inner.window(TOP, BOTTOM);
        lib.inner.window_on(pixels);
        let mut down = 0;
        for line in lib.own_list(LINES) {
            self.lines.push((line, down));
            down += match lib.inner.far_byte(line) {
                b'c' => 0xC8,
                b's' | b'p' => 0x1E,
                _ => 0x14,
            };
        }
        self.picture = lib.entry(self.files[0], 0); // 0x04069
        lib.inner.hundredths_from_now();
        self.at = At::Pass;
    }

    /// The time the lines go by.
    fn time(lib: &Lib) -> u16 {
        lib.inner.hundredths() >> 2
    }

    /// `0x0408F`–`0x04194`: the script, and a step of what it began.
    fn follow(&mut self, lib: &mut Lib) {
        let time = Self::time(lib);
        if lib.own_word(self.script).cast_signed() <= time.cast_signed() {
            self.act = match lib.own_word(self.script + 2) {
                1 => Act::Come(0),
                2 => Act::Go,
                3 => Act::Come(1),
                4 => Act::GoLast,
                5 => Act::End,
                _ => Act::Rest,
            };
            self.script += 4;
            self.level = -1;
        }
        match self.act {
            Act::Rest => {}
            Act::Come(n) if self.level < 0 => {
                self.level = 0;
                self.shading = true;
                self.colors = lib.entry(self.files[n], 1);
                self.picture = lib.entry(self.files[n], 0);
                lib.inner.tiles_mark_twice((0, 0), (0x140, 0xC8));
            }
            Act::Come(_) => {
                self.level += 2;
                if self.level > 0x100 {
                    self.gone = false;
                    self.rest();
                }
            }
            Act::Go | Act::GoLast if self.level < 0 => {
                self.shading = true;
                self.level = 0x100;
            }
            Act::Go => {
                self.level -= 4;
                if self.level < 0 {
                    self.gone = true;
                    self.rest();
                }
            }
            Act::GoLast => {
                self.level -= 2;
                if self.level < 0 {
                    self.gone = true;
                    self.rest();
                    lib.inner.song_leaves(0xBB8); // 0x04182
                }
            }
            Act::End => self.shading = false,
        }
    }

    /// `0x04151`: the colors stay as they are.
    fn rest(&mut self) {
        self.shading = false;
        self.act = Act::Rest;
    }

    /// `0x041C8`–`0x04396`: the picture under what was written before, the
    /// lines where they stand now, and both on the screen. The loop runs
    /// free in the original; here a step of the host has one pass.
    fn pass(&mut self, lib: &mut Lib) -> Step<()> {
        let surface = lib.inner.surface();
        let pixels = lib.inner.pointer_at(surface.at(4));
        lib.inner.tiles_restore(self.picture.at(4), pixels); // 0x041DE
        let ended = self.act == Act::End;
        if ended || self.act == Act::GoLast {
            self.last(lib);
        }
        if !ended {
            self.roll(lib);
        }
        lib.inner.tiles_encode(); // 0x04371
        lib.inner.tiles_copy(pixels, SCREEN);
        if !ended {
            return Step::Yield;
        }
        self.at = At::Fade(if self.gone { 0 } else { 0x100 }); // 0x0439B
        Step::Next
    }

    /// `0x041F2`–`0x04242`: the last line, in the middle.
    fn last(&self, lib: &mut Lib) {
        lib.inner.ink(0xFE);
        let text = lib.own(LAST);
        let width = lib.inner.text_across(text);
        let height = lib.inner.line_height();
        let (x, y) = (0xA0 - width / 2, 0x64 - height / 2);
        lib.inner.text(x, y, text);
        lib.inner.tiles_mark(x, y, width, height);
    }

    /// `0x0424E`–`0x0436E`: the lines that are to be seen.
    fn roll(&self, lib: &mut Lib) {
        let time = Self::time(lib);
        let height = lib.inner.line_height();
        let seen = self
            .lines
            .iter()
            .skip_while(|(_, down)| down.cast_signed() <= time.cast_signed())
            .take_while(|(_, down)| *down < time + BOTTOM);
        for &(line, down) in seen {
            let ink = match lib.inner.far_byte(line) {
                b'n' => 0xF4,
                b's' => 0xFA,
                // 0x042C0: blinks.
                b'p' if (time >> 5) & 1 != 0 => 0xF8,
                b'p' => 0xE8,
                _ => continue,
            };
            lib.inner.ink(ink);
            let text = line.at(1);
            let width = lib.inner.text_across(text);
            let (x, y) = (0xA0 - width / 2, down - time);
            lib.inner.text(x, y, text);
            lib.inner.tiles_mark_twice((x, y), (width, height));
        }
    }
}

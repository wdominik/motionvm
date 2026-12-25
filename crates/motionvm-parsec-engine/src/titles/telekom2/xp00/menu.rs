//! `031Eh:069Eh` (`0x0387E`–`0x03CC4`): the menu of five lines.

use crate::titles::parsec1993::runtime::title::Event;
use crate::titles::parsec1993::title::{Black, Lib, Step};
use crate::titles::parsec1993::{Api, Far};

/// `DS:074Dh`: `RESOURCE\TMENUE.DAT`: the picture, its colors and the song.
const FILE: u16 = 0x74D;
/// `DS:088Ah`: the lines' texts.
const TEXTS: u16 = 0x88A;
/// How many lines there are, and where the one that goes on with a saved
/// game stands.
const LINES: u16 = 5;
const CONTINUE: u16 = 3;
/// The top row of the first line, how far apart they lie, and the column
/// their middle is in.
const TOP: u16 = 0x64;
const APART: u16 = 0x14;
const MIDDLE: u16 = 0xA0;
/// The bytes of a region's record.
const REGION: u16 = 0x12;
/// The colors of a line: as it is, under the pointer, and out of use.
const INK: u8 = 0xFE;
const INK_UNDER: u8 = 0xF8;
const INK_OFF: u8 = 0xF0;
/// The code of the escape key.
const ESCAPE: u16 = 0x100;

/// What the player chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Line {
    /// 1: the makers' names.
    Team,
    /// 2: the story so far.
    Story,
    /// 3: a new game.
    New,
    /// 4: the saved game.
    Continue,
    /// 5: the end.
    Quit,
}

/// Where the routine stands.
enum At {
    /// Its first instruction.
    Start,
    /// `0x03920`: the picture comes, at a level.
    Come(u16),
    /// `0x03971`: the picture alone for thirty seconds, or until the player
    /// does something.
    Still,
    /// `0x03985`: it goes back behind the lines, at a level.
    Dim(u16),
    /// `0x03B22`: the lines.
    Lines,
    /// `0x03B51`: the colors of the frame wait for a retrace, and then the
    /// rest of the loop.
    Pulse,
    /// `0x03CA5`: the end, with the line chosen.
    Leave(Line, Black),
}

/// The routine.
pub(super) struct Menu {
    at: At,
    saved: bool,
    table: Far,
    /// The regions' records, on the stack in the original.
    regions: Far,
    /// The level of the colors that pulse, and its next step.
    level: i16,
    step: i16,
    /// The line under the pointer when it was last looked at, from 0 on.
    under: Option<u16>,
    /// The line drawn as under the pointer.
    lit: [bool; 5],
}

impl Menu {
    /// The routine from its first instruction.
    pub(super) fn new(saved: bool) -> Self {
        Menu {
            at: At::Start,
            saved,
            table: Far::NULL,
            regions: Far::NULL,
            level: 0x100,
            step: -4,
            under: None,
            lit: [false; 5],
        }
    }

    /// As far as the next wait.
    pub(super) fn turn(&mut self, lib: &mut Lib) -> Step<Line> {
        match &mut self.at {
            At::Start => self.start(lib),
            At::Come(level) => {
                let level = *level;
                if !lib.retrace() {
                    return Step::Yield;
                }
                lib.inner.poll();
                let colors = lib.entry(self.table, 1);
                lib.inner.colors_at(colors, (0, 0x20), level);
                if level < 0x100 {
                    self.at = At::Come(level + 2);
                } else {
                    lib.inner.input_afresh(); // 0x0395A
                    lib.inner.hundredths_from_now();
                    self.at = At::Still;
                }
            }
            At::Still => {
                if lib.inner.event() == Event::None && !lib.passed(0xBB8) {
                    lib.inner.poll();
                    if lib.inner.event() == Event::None {
                        return Step::Yield;
                    }
                }
                self.at = At::Dim(0x100);
            }
            At::Dim(0x60) => self.lines(lib),
            At::Dim(level) => {
                let level = *level;
                if !lib.retrace() {
                    return Step::Yield;
                }
                lib.inner.poll();
                let colors = lib.entry(self.table, 1);
                lib.inner.colors_at(colors, (0, 0x18), level);
                self.at = At::Dim(level - 4);
            }
            At::Lines => {
                // 0x03B27
                if lib.inner.hundredths() > 5 {
                    lib.inner.hundredths_from_now();
                    self.at = At::Pulse;
                    return Step::Next;
                }
                return self.chosen(lib);
            }
            At::Pulse => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                self.pulse(lib);
                self.at = At::Lines;
                return self.chosen(lib);
            }
            At::Leave(line, black) => {
                let line = *line;
                return match black.turn(lib) {
                    Step::Done(()) => {
                        lib.inner.song_stop(); // 0x03CAA
                        lib.inner.heap_release(self.table);
                        lib.inner.heap_release(self.regions);
                        Step::Done(line)
                    }
                    Step::Next => Step::Next,
                    Step::Yield => Step::Yield,
                };
            }
        }
        Step::Next
    }

    /// `0x0387E`–`0x0391E`: the picture, still black, and the song without
    /// end.
    fn start(&mut self, lib: &mut Lib) {
        (self.table, _) = lib.load_table(FILE);
        lib.inner.screen_afresh();
        let picture = lib.entry(self.table, 0);
        lib.inner.picture(0, 0, picture);
        let song = lib.entry(self.table, 2);
        lib.inner.song_start(song, 0xFFFF);
        self.at = At::Come(0);
    }

    /// Line `n`'s text.
    fn text(lib: &mut Lib, n: u16) -> Far {
        lib.own_pointer(TEXTS + 4 * n)
    }

    /// Line `n` written, in the ink set.
    fn write(lib: &mut Lib, n: u16) {
        let text = Self::text(lib, n);
        lib.inner.text_centered(MIDDLE, TOP + APART * n, text);
    }

    /// `0x039BE`–`0x03B1F`: the lines and their regions.
    fn lines(&mut self, lib: &mut Lib) {
        self.regions = lib.inner.heap_allocate(REGION * LINES);
        let height = lib.inner.line_height();
        for n in 0..LINES {
            let text = Self::text(lib, n);
            let width = lib.inner.text_across(text) + 2;
            let region = self.regions.at(REGION * n);
            let left = (320 - width) / 2;
            let words = [
                (4, 1),
                (6, 0),
                (8, left),
                (0xA, TOP + APART * n - 1),
                (0xC, width),
                (0xE, height + 2),
                (0x10, n + 1),
            ];
            for (at, word) in words {
                lib.inner.set_far_word(region.at(at), word);
            }
            lib.inner.region_put(region);
        }
        lib.inner.ink(INK); // 0x03A9F
        lib.inner.pointer_hide();
        for n in 0..LINES {
            Self::write(lib, n);
        }
        if !self.saved {
            // 0x03AE0: no saved game, and the line cannot be chosen.
            lib.inner.ink(INK_OFF);
            let region = self.regions.at(REGION * CONTINUE);
            lib.inner.set_far_word(region.at(4), 0);
            Self::write(lib, CONTINUE);
        }
        lib.inner.pointer_show();
        lib.inner.hundredths_from_now(); // 0x03B12
        self.at = At::Lines;
    }

    /// `0x03B34`–`0x03B81`: the eight colors that pulse.
    fn pulse(&mut self, lib: &mut Lib) {
        if self.level > 0x100 {
            (self.level, self.step) = (0x100, -4);
        } else if self.level < 0x40 {
            (self.level, self.step) = (0x40, 4);
        }
        let colors = lib.entry(self.table, 1).at(0x48);
        lib.inner
            .colors_at(colors, (0x18, 8), self.level.cast_unsigned());
        self.level += self.step;
    }

    /// `0x03B84`–`0x03C8F`: the poll, the line under the pointer drawn as
    /// such, and what the player chose.
    fn chosen(&mut self, lib: &mut Lib) -> Step<Line> {
        let event = lib.inner.poll();
        let under = lib.inner.region_under().and_then(|n| n.checked_sub(1));
        if under != self.under {
            for n in (0..LINES).rev() {
                let lit = &mut self.lit[usize::from(n)];
                let now = under == Some(n);
                if *lit != now {
                    *lit = now;
                    self.relight(lib, n, now);
                }
            }
            self.under = under;
        }
        let number = match event {
            Event::Press(Some(number)) => number,
            Event::Key(ESCAPE) => 5, // 0x03C85
            _ => 0,
        };
        let line = match number {
            1 => Line::Team,
            2 => Line::Story,
            3 => Line::New,
            4 => Line::Continue,
            5 => Line::Quit,
            _ => return Step::Yield,
        };
        lib.inner.pointer_hide(); // 0x03C8F
        lib.inner.regions_drop(LINES);
        lib.inner.song_leaves(0x3E8);
        self.at = At::Leave(line, Black::new());
        Step::Next
    }

    /// `0x03BBB`–`0x03C43`: line `n` drawn anew.
    fn relight(&self, lib: &mut Lib, n: u16, under: bool) {
        lib.inner.ink(if under { INK_UNDER } else { INK });
        let region = self.regions.at(REGION * n);
        let [x, y, width, height] = [8, 0xA, 0xC, 0xE].map(|at| lib.inner.far_word(region.at(at)));
        lib.inner.pointer_off((x, y), (width, height));
        Self::write(lib, n);
        lib.inner.pointer_show();
    }
}

//! `031Eh:1291h` (`0x04471`–`0x048A4`): the choice of the figure, and its
//! name.

use crate::titles::parsec1993::runtime::title::Event;
use crate::titles::parsec1993::title::{Black, Lib, Step};
use crate::titles::parsec1993::{Api, Far};

/// `DS:0761h`: `RESOURCE\CHOOSE.DAT`: the picture of both figures and its
/// colors.
const FILE: u16 = 0x761;
/// `DS:0F80h` and `DS:0F92h`: the regions of the left figure and of the
/// right one, and what each one's pixels are raised by, so that its
/// colors can go without the other's.
const REGIONS: [(u16, u8); 2] = [(0xF80, 0x20), (0xF92, 0x40)];
/// The texts: `DS:092Eh` and `DS:095Bh` over and under the choice,
/// `DS:0981h` over the name, and `DS:09A6h` and `DS:09BAh` ahead of it.
const ASK: u16 = 0x92E;
const ASK_UNDER: u16 = 0x95B;
const ASK_NAME: u16 = 0x981;
const NAME_IS: [u16; 2] = [0x9A6, 0x9BA];
/// The rows of the texts, and the column their middle is in.
const OVER: u16 = 3;
const UNDER: u16 = 0xB9;
const MIDDLE: u16 = 0xA0;
/// The inks of the texts and of the name, and the glyph behind the name.
const INK: u8 = 0xFE;
const INK_NAME: u8 = 0xF8;
const DOT: u8 = 0x2E;
/// The most characters a name has (`0x0485E`).
const LONGEST: usize = 0x10;

/// Whom the player plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Player {
    /// `[1075h]`: 0 for the left figure and 1 for the right one.
    figure: u8,
    /// `DS:1064h`: the name, in the program's own characters.
    name: Vec<u8>,
}

impl Player {
    /// `0x005B8`–`0x0060A`: the short saved game a new one begins from: a
    /// word of zero, the name in eighteen bytes and the figure's word.
    pub(super) fn block(&self) -> Vec<u8> {
        let mut block = vec![0; 0x16];
        block[2..2 + self.name.len()].copy_from_slice(&self.name);
        block[0x14] = self.figure;
        block
    }
}

/// Where the routine stands.
enum At {
    /// Its first instruction.
    Start,
    /// `0x0459D`: the picture comes, at a level.
    Come(u16),
    /// `0x0460E`: the choice.
    Choose,
    /// `0x04666`: the other figure goes back, at a level.
    Dim(u16),
    /// `0x046BE`: the picture anew waits for a retrace.
    Anew,
    /// `0x0472E`: a pass of the name's loop.
    Name,
    /// `0x0475B`: the name anew waits for a retrace, and then the rest of
    /// the pass.
    Write,
    /// `0x04881`: the end, with a name or without.
    Leave(bool, Black),
}

/// The routine.
pub(super) struct Figure {
    at: At,
    table: Far,
    /// The picture's colors three times, one set for each figure's pixels
    /// and one for the rest.
    colors: Far,
    player: Player,
    /// Whether the name is to be written again.
    changed: bool,
}

impl Figure {
    /// The routine from its first instruction.
    pub(super) fn new() -> Self {
        Figure {
            at: At::Start,
            table: Far::NULL,
            colors: Far::NULL,
            player: Player {
                figure: 0,
                name: Vec::new(),
            },
            changed: true,
        }
    }

    /// As far as the next wait. The answer is the player, or none where the
    /// name was left.
    pub(super) fn turn(&mut self, lib: &mut Lib) -> Step<Option<Player>> {
        match &mut self.at {
            At::Start => self.start(lib),
            At::Come(level) => {
                let level = *level;
                if !lib.retrace() {
                    return Step::Yield;
                }
                lib.inner.poll();
                lib.inner.colors_at(self.colors, (0, 0x60), level);
                if level < 0x100 {
                    self.at = At::Come(level + 2);
                } else {
                    lib.inner.ink(INK); // 0x045D9
                    Self::centered(lib, OVER, ASK);
                    Self::centered(lib, UNDER, ASK_UNDER);
                    lib.inner.input_afresh();
                    self.at = At::Choose;
                }
            }
            At::Choose => {
                let Event::Press(Some(number)) = lib.inner.poll() else {
                    return Step::Yield;
                };
                let [number, _] = number.wrapping_sub(1).to_le_bytes();
                self.player.figure = number; // 0x0463A
                self.at = At::Dim(0x100);
            }
            At::Dim(0x80) => {
                lib.inner.pointer_hide(); // 0x046A8
                lib.inner.regions_drop(2);
                lib.inner.ink(INK);
                self.at = At::Anew;
            }
            At::Dim(level) => {
                let level = *level;
                if !lib.retrace() {
                    return Step::Yield;
                }
                lib.inner.poll();
                // 0x04642: the colors of the one not chosen.
                let first = if self.player.figure == 0 { 0x40 } else { 0x20 };
                let colors = self.colors.at(first * 3);
                lib.inner.colors_at(colors, (first, 0x20), level);
                self.at = At::Dim(level - 4);
            }
            At::Anew => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                let picture = lib.entry(self.table, 0);
                lib.inner.picture(0, 0, picture);
                Self::centered(lib, OVER, ASK_NAME);
                Self::centered(lib, UNDER, self.name_is());
                lib.inner.keys_steer(false); // 0x04723
                self.at = At::Name;
            }
            At::Name if self.changed => self.at = At::Write,
            At::Name => return self.typed(lib),
            At::Write => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                self.write(lib);
                self.changed = false;
                self.at = At::Name;
            }
            At::Leave(named, black) => {
                let named = *named;
                return match black.turn(lib) {
                    Step::Done(()) => {
                        lib.inner.heap_release(self.table);
                        lib.inner.heap_release(self.colors);
                        Step::Done(named.then(|| self.player.clone()))
                    }
                    Step::Next => Step::Next,
                    Step::Yield => Step::Yield,
                };
            }
        }
        Step::Next
    }

    /// `0x04471`–`0x04599`.
    fn start(&mut self, lib: &mut Lib) {
        (self.table, _) = lib.load_table(FILE);
        for (region, _) in REGIONS {
            let region = lib.own(region);
            lib.inner.region_put(region);
        }
        let picture = lib.entry(self.table, 0);
        for (region, add) in REGIONS {
            let [x, y, width, height] = [8, 0xA, 0xC, 0xE].map(|at| lib.own_word(region + at));
            lib.inner.raise(picture, (x, y), (width, height), add); // 0x044FD
        }
        self.colors = lib.inner.heap_allocate(3 * 0x60);
        let colors = lib.entry(self.table, 1);
        for n in 0..3 {
            lib.inner.movmem(colors, self.colors.at(0x60 * n), 0x60);
        }
        lib.inner.screen_afresh(); // 0x04579
        lib.inner.picture(0, 0, picture);
        self.at = At::Come(0);
    }

    /// A text of the program's in the middle of a row.
    fn centered(lib: &mut Lib, row: u16, text: u16) {
        let text = lib.own(text);
        lib.inner.text_centered(MIDDLE, row, text);
    }

    /// What stands ahead of the name.
    fn name_is(&self) -> u16 {
        NAME_IS[usize::from(self.player.figure != 0)]
    }

    /// `0x04735`–`0x047E1`: the name's row anew.
    fn write(&self, lib: &mut Lib) {
        let name = lib.name_written(&self.player.name);
        let ahead = lib.own(self.name_is());
        let across = lib.inner.text_across(name);
        let before = lib.inner.text_across(ahead);
        let spare = 0x13Au16.wrapping_sub(before.wrapping_add(across));
        let mut x = (spare.cast_signed() >> 1).cast_unsigned();
        lib.inner.ink(INK);
        let height = lib.inner.line_height();
        let picture = lib.entry(self.table, 0);
        lib.inner
            .picture_part((0, UNDER), picture, (0, UNDER), (0x140, height));
        lib.inner.text(x, UNDER, ahead);
        if across != 0 {
            lib.inner.ink(INK_NAME);
            lib.inner.text(x.wrapping_add(before), UNDER, name);
            x = x.wrapping_add(across);
            lib.inner.ink(INK);
        }
        x = x.wrapping_add(before);
        lib.inner.glyph(x.wrapping_add(3), UNDER, DOT);
        lib.inner.heap_release(name);
    }

    /// `0x047E6`–`0x0487A`: the poll, and a key by the table at `0x048A5`:
    /// escape, enter, backspace and backspace with the control key. Others
    /// are characters where they are above the blank, `FFh` at most.
    fn typed(&mut self, lib: &mut Lib) -> Step<Option<Player>> {
        let Event::Key(key) = lib.inner.poll() else {
            return Step::Yield;
        };
        let name = &mut self.player.name;
        match key {
            0x100 | 0x101 => {
                let named = key == 0x101 && !name.is_empty();
                lib.inner.keys_steer(true); // 0x04881
                self.at = At::Leave(named, Black::new());
                return Step::Next;
            }
            0x103 if !name.is_empty() => {
                name.pop();
            }
            0x104 if !name.is_empty() => name.clear(),
            0x21..=0xFF if name.len() < LONGEST => {
                let [character, _] = key.to_le_bytes();
                name.push(character);
            }
            _ => return Step::Yield,
        }
        self.changed = true;
        Step::Next
    }
}

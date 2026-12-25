//! `031Eh:000Dh` (`0x031ED`–`0x0387D`): the story so far, seven pictures
//! with a text under each. Nothing the player does ends it ahead of time.

use crate::titles::parsec1993::title::{Lib, Step};
use crate::titles::parsec1993::{Api, Far};

/// `DS:0711h`: `RESOURCE\CREDIT.DAT`, the song. `DS:0775h`:
/// `RESOURCE\TSTORY.DAT`, a picture and its colors for each page and then
/// the two pictures of the disturbance and its sound.
const SONG: u16 = 0x711;
const FILE: u16 = 0x775;
/// `DS:090Eh`: for each page the far pointer to its lines.
const TEXTS: u16 = 0x90E;
/// The page the disturbance follows (`0x0372D`).
const DISTURBED: u16 = 5;
/// The rows of a line of text, and the bytes of one on the surface.
const LINE: u16 = 0x10;
/// The first of the picture's grays, how many there are, and the colors
/// of the frames around the picture.
const GRAYS: u16 = 0x80;
const COUNT: u16 = 0x10;
const FRAMES: [u16; 3] = [0x88, 0x87, 0x86];
/// The coarsest step of a picture that comes or goes.
const STEPS: u16 = 0x1F;

/// Where the routine stands.
enum At {
    /// Its first instruction.
    Start,
    /// `0x032C9`: page `n`.
    Page,
    /// `0x034BB`: a step of the picture coming waits for a retrace.
    Come(u16),
    /// `0x034EC`: it stands for five hundredths.
    Came(u16),
    /// `0x034FF`: the picture itself.
    Whole,
    /// `0x035C6`: the text comes up, its top at a row.
    Rise(u16),
    /// `0x035FE`: it stands for two hundredths.
    Risen(u16),
    /// `0x03620`: the text is there to be read.
    Read,
    /// `0x03646`: it goes down again, its top at a row.
    Sink(u16),
    /// `0x0367E`.
    Sunk(u16),
    /// `0x036E1`: a step of the picture going waits for a retrace.
    Go(u16),
    /// `0x03712`: it stands for eight hundredths.
    Gone(u16),
    /// `0x0376B`: speck `n` of the disturbance.
    Speck(u16),
    /// `0x0381B`: speck `n`, at a place and of a size, for ten hundredths.
    Shown(u16, (u16, u16), (u16, u16)),
    /// `0x0384E`: the song fades.
    Fade,
}

/// The routine.
pub(super) struct Story {
    at: At,
    song: Far,
    table: Far,
    /// How many pages there are.
    pages: u16,
    page: u16,
    /// The page's picture.
    picture: Far,
    /// The picture's place and size.
    place: (u16, u16),
    size: (u16, u16),
    lines: Vec<Far>,
    /// The colors of the picture's grays, which the routine makes.
    grays: Far,
}

impl Story {
    /// The routine from its first instruction.
    pub(super) fn new() -> Self {
        Story {
            at: At::Start,
            song: Far::NULL,
            table: Far::NULL,
            pages: 0,
            page: 0,
            picture: Far::NULL,
            place: (0, 0),
            size: (0, 0),
            lines: Vec::new(),
            grays: Far::NULL,
        }
    }

    /// As far as the next wait.
    pub(super) fn turn(&mut self, lib: &mut Lib) -> Step<()> {
        match self.at {
            At::Start => self.start(lib),
            At::Page if self.page >= self.pages => {
                lib.inner.song_leaves(0xF448); // 0x03851
                self.at = At::Fade;
            }
            At::Page => self.page(lib),
            At::Come(_) | At::Came(_) | At::Whole | At::Go(_) | At::Gone(_) => {
                return self.picture_turn(lib);
            }
            At::Rise(_) | At::Risen(_) | At::Read | At::Sink(_) | At::Sunk(_) => {
                return self.text_turn(lib);
            }
            At::Speck(n) => self.speck(lib, n),
            At::Shown(n, place, size) => {
                if !lib.passed(0xA) {
                    return Step::Yield;
                }
                lib.inner.rect_fill(place.0, place.1, size.0, size.1, 0); // 0x0382C
                if n + 1 < 0x20 {
                    self.at = At::Speck(n + 1);
                } else {
                    self.next_page();
                }
            }
            At::Fade => {
                if lib.inner.song_sounds() {
                    return Step::Yield;
                }
                lib.inner.effects_stop(); // 0x03857
                for block in [self.table, self.song, self.grays] {
                    lib.inner.heap_release(block);
                }
                return Step::Done(());
            }
        }
        Step::Next
    }

    /// The turns of a picture coming and going.
    fn picture_turn(&mut self, lib: &mut Lib) -> Step<()> {
        match self.at {
            At::Come(n) => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                self.coarse(lib, n);
                self.at = At::Came(n);
            }
            At::Came(n) => {
                if !lib.passed(5) {
                    return Step::Yield;
                }
                if n + 1 < STEPS {
                    self.step(lib, n + 1);
                    self.at = At::Come(n + 1);
                } else {
                    self.at = At::Whole;
                }
            }
            At::Whole => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                lib.inner.pal_set(self.grays, GRAYS, COUNT); // 0x0350F
                lib.inner.picture(self.place.0, self.place.1, self.picture);
                self.write(lib);
                self.at = At::Rise(0xC7);
            }
            At::Go(n) => {
                if !lib.retrace() {
                    return Step::Yield;
                }
                self.coarse(lib, n);
                self.at = At::Gone(n);
            }
            At::Gone(n) => {
                if !lib.passed(8) {
                    return Step::Yield;
                }
                self.go(lib, n - 1);
            }
            _ => {}
        }
        Step::Next
    }

    /// The turns of the text.
    fn text_turn(&mut self, lib: &mut Lib) -> Step<()> {
        // 0x035BC: where the text's top comes to.
        let rest = self.place.1 + self.size.1 + 0x10;
        match self.at {
            At::Rise(top) if top <= rest => {
                lib.inner.hundredths_from_now(); // 0x0361A
                self.at = At::Read;
            }
            At::Rise(top) => {
                self.scroll(lib, top);
                self.at = At::Risen(top);
            }
            At::Risen(top) => {
                if !lib.passed(2) {
                    return Step::Yield;
                }
                self.at = At::Rise(top - 1);
            }
            At::Read => {
                if !lib.passed(self.count() * 0x140) {
                    return Step::Yield;
                }
                self.at = At::Sink(rest);
            }
            At::Sink(0xC8..) => self.go(lib, STEPS - 1),
            At::Sink(top) => {
                self.scroll(lib, top);
                self.at = At::Sunk(top);
            }
            At::Sunk(top) => {
                if !lib.passed(2) {
                    return Step::Yield;
                }
                self.at = At::Sink(top + 1);
            }
            _ => {}
        }
        Step::Next
    }

    /// How many lines the page has.
    fn count(&self) -> u16 {
        u16::try_from(self.lines.len()).unwrap_or(0)
    }

    /// `0x031ED`–`0x032C4`.
    fn start(&mut self, lib: &mut Lib) {
        self.song = lib.load(SONG);
        let count;
        (self.table, count) = lib.load_table(FILE);
        self.pages = (count - 3) / 2; // 0x0328D
        lib.inner.screen_afresh();
        lib.inner.ink(0xF2);
        lib.inner.song_start(self.song, 0xFFFF);
        // 0x03424: the grays, the same for every page.
        self.grays = lib.inner.heap_allocate(3 * COUNT);
        for n in 0..COUNT {
            let color = self.grays.at(3 * n);
            for (at, part) in [(0, 4 * n + 3), (1, 2 * n + 8), (2, n)] {
                let [part, _] = part.to_le_bytes();
                lib.inner.set_far_byte(color.at(at), part);
            }
        }
        self.at = At::Page;
    }

    /// `0x032D4`–`0x0346C`: a page: its picture in grays, and the frames
    /// around where it comes.
    fn page(&mut self, lib: &mut Lib) {
        self.picture = lib.entry(self.table, 2 * self.page);
        let colors = lib.entry(self.table, 2 * self.page + 1);
        let width = lib.inner.far_word(self.picture);
        let height = lib.inner.far_word(self.picture.at(2));
        let lines = lib.own_pointer(TEXTS + 4 * self.page);
        self.lines = lib.lines_at(lines);
        let tall = height + self.count() * LINE + 0x10;
        let half = |spare: u16| (spare.cast_signed() >> 1).cast_unsigned();
        self.place = (
            half(320u16.wrapping_sub(width)),
            half(200u16.wrapping_sub(tall)),
        );
        self.size = (width, height);
        let surface = lib.inner.surface();
        lib.inner.movmem(self.picture, surface, width * height + 4); // 0x03360
        let whole = lib.inner.heap_allocate(0x300);
        lib.inner.setmem(whole, 0, 0x300);
        lib.inner.movmem(colors, whole, 0x60);
        lib.inner.flatten(whole, GRAYS, surface, self.picture); // 0x033A8
        lib.inner.heap_release(whole);
        for (n, color) in (0..).zip(FRAMES) {
            let (x, y) = (self.place.0 - 2 - n, self.place.1 - 2 - n);
            let size = (width + 4 + 2 * n, height + 4 + 2 * n);
            lib.inner.outline((x, y), size, color);
        }
        self.step(lib, 0);
        self.at = At::Come(0);
    }

    /// `0x03471`–`0x03498`: step `n`'s blocks, `20h` less `n` pixels wide.
    fn step(&self, lib: &mut Lib, n: u16) {
        lib.inner.hundredths_from_now();
        let surface = lib.inner.surface();
        lib.inner.mosaic(self.picture, surface, 0x20 - n);
    }

    /// `0x0349B`–`0x034E2`, behind the retrace: the grays at step `n`'s
    /// level, and the picture in blocks.
    fn coarse(&self, lib: &mut Lib, n: u16) {
        lib.inner
            .colors_at(self.grays, (GRAYS, COUNT), n * 6 + 0x46);
        let surface = lib.inner.surface();
        lib.inner.picture(self.place.0, self.place.1, surface);
    }

    /// `0x03527`–`0x035AB`: the page's lines written on the surface.
    fn write(&self, lib: &mut Lib) {
        let pixels = lib.surface_whole();
        lib.inner
            .setmem(pixels, 0, self.count().wrapping_mul(0x1400));
        lib.inner.window_on(pixels);
        lib.inner.text_lines((0, 1), &self.lines, 0x140, LINE); // 0x03593
        lib.inner.window_on(Far {
            off: 0,
            seg: 0xA000,
        });
    }

    /// `0x035C6`–`0x035EF`: the text with its top at a row of the screen,
    /// as much of it as there is room for.
    fn scroll(&self, lib: &mut Lib, top: u16) {
        lib.inner.hundredths_from_now();
        let rows = (0xC8 - top).min(self.count() * LINE);
        let surface = lib.inner.surface();
        lib.inner
            .part_to_screen(surface, (0, 0), (0x140, rows), (0, top));
    }

    /// `0x03697`: the picture goes, by step `n`; at the last one the page
    /// is over, and the disturbance follows its page.
    fn go(&mut self, lib: &mut Lib, n: u16) {
        if n > 0 {
            self.step(lib, n);
            self.at = At::Go(n);
            return;
        }
        lib.inner.clear(); // 0x03727
        if self.page != DISTURBED {
            self.next_page();
            return;
        }
        lib.inner.random_seed(0, 0); // 0x0373A
        let sound = lib.entry(self.table, 2 * self.pages + 2);
        lib.inner.effect_play(sound, 1, 0);
        self.at = At::Speck(0);
    }

    /// `0x03840`.
    fn next_page(&mut self) {
        self.page += 1;
        self.at = At::Page;
    }

    /// `0x0376B`–`0x03811`: a speck of the disturbance, one of its two
    /// pictures by turns, in a color and at a place taken at random.
    fn speck(&mut self, lib: &mut Lib, n: u16) {
        lib.inner.hundredths_from_now();
        let sprite = lib.entry(self.table, 2 * self.pages + (n & 1));
        let width = lib.inner.far_word(sprite);
        let height = lib.inner.far_word(sprite.at(2));
        let color = lib.inner.random(0, 5) * 2 + 0xE3; // 0x037A8
        let [color, _] = color.to_le_bytes();
        lib.inner.recolored(sprite, color);
        let x = lib.inner.random(0xA, 0x136 - width);
        let y = lib.inner.random(0xA, 0xBE - height);
        lib.inner.sprite_draw(x, y, sprite); // 0x037F8
        lib.inner.recolored(sprite, color.wrapping_neg());
        self.at = At::Shown(n, (x, y), (width, height));
    }
}

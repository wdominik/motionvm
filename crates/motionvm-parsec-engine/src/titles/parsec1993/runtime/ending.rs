//! The game's end: `0865h:0AEDh`, a page of the newspaper that shrinks
//! away, and `0865h:0E9Fh`, the makers' names over a picture that comes
//! out speck by speck.
//!
//! The main routine calls the one and then the other once its loop is
//! over. Both are loops of their own that wait for the clock, for the
//! screen's retrace or for the player, and nothing else of the program
//! runs meanwhile. Here each is taken apart at its waits, like the effects
//! between two rooms: [`Ending::turn`] goes on from where the one before
//! left off, as far as the next wait that is not over.

use super::title::Event;
use super::wipe::Waits;
use super::{Adventure, Engine, music, random, scale};
use crate::titles::parsec1993::{Api, Far};

/// `DS:1315h`: `RESOURCE\GMOVER.DAT`, the newspaper's page, its colors and
/// its song. `DS:12C5h`: `RESOURCE\TMENUE.DAT`, the same for the names.
const PAGE_FILE: u16 = 0x1315;
const NAMES_FILE: u16 = 0x12C5;
/// `[21F6h]`: the player's figure, 0 or 1.
const FIGURE: u16 = 0x21F6;
/// `DS:15F2h` and `DS:15FAh`: for each figure the far pointer to the
/// lines of the page, that of the arrest and that of the success.
const ARREST: u16 = 0x15F2;
const SUCCESS: u16 = 0x15FA;
/// `DS:1378h`: the far pointers to the names' lines, up to a null one.
const NAMES: u16 = 0x1378;
/// `[B6h]`: the far pointer to the screen.
const SCREEN: u16 = 0xB6;
/// The names' picture on the screen: its first row and the one behind its
/// last.
const TOP: u16 = 20;
const BOTTOM: u16 = 180;
/// The rows of the names' window: a line further down than that is not
/// looked at.
const ROWS: u16 = 0xB4;

/// One of the two, or where it stands.
#[derive(Debug, Clone)]
pub(super) enum Ending {
    /// `0865h:0AEDh(which)` before its first instruction.
    Page(u16),
    /// The page.
    PageOn(Page),
    /// `0865h:0E9Fh()` before its first instruction.
    Names,
    /// The names.
    NamesOn(Names),
}

impl Ending {
    /// Goes on as far as the next wait that is not over, and says which it
    /// is; `None` once the routine has returned.
    pub(super) fn turn(&mut self, me: &mut Adventure, retraces: &mut u8) -> Option<Waits> {
        loop {
            match self {
                Ending::Page(which) => *self = Ending::PageOn(Page::begin(me, *which)),
                Ending::PageOn(page) => return page.turn(me, retraces),
                Ending::Names => *self = Ending::NamesOn(Names::begin(me)),
                Ending::NamesOn(names) => return names.turn(me, retraces),
            }
        }
    }

    /// Whether the names roll, and how many passes of their loop there
    /// have been.
    #[cfg(test)]
    pub(super) fn rolls(&self) -> Option<u32> {
        match self {
            Ending::NamesOn(Names {
                at: NamesAt::Roll,
                passes,
                ..
            }) => Some(*passes),
            _ => None,
        }
    }
}

/// Takes one retrace, if one has come.
fn retrace(retraces: &mut u8) -> bool {
    let left = retraces.checked_sub(1);
    *retraces = left.unwrap_or(0);
    left.is_some()
}

/// The far pointers from `at` on, up to the null one.
fn lines(me: &mut Adventure, at: Far) -> Vec<Far> {
    (0..)
        .map_while(|i| {
            let line = me.pointer_at(at.at(4 * i));
            (line != Far::NULL).then_some(line)
        })
        .collect()
}

/// A file named in `DGROUP`, in a block of its own: the block, and the
/// picture, the colors and the song its table points to.
fn file(me: &mut Adventure, name: u16) -> (Far, [Far; 3]) {
    let name = me.ds(name);
    let table = me.load_from(name, Far::NULL, 0);
    me.relocate_table(table);
    (table, [0, 4, 8].map(|at| me.pointer_at(table.at(at))))
}

/// `1383h:000Ch(0, 0, 320, 200, image)` (`0x1383C`–`0x1387A`) with the
/// screen selected: the screen as an image, its size and its rows.
fn grab(me: &mut Adventure, image: Far) {
    me.set_far_word(image, 320);
    me.set_far_word(image.at(2), 200);
    let shown = me.screen().pixels.clone();
    if let Some(to) = me.span(image.at(4)) {
        let n = shown.len().min(to.len());
        to[..n].copy_from_slice(&shown[..n]);
    }
}

/// `0x0A204`–`0x0A235`: `step` 256ths of the way from one number to
/// another, a half rounded away from the first.
fn toward(from: u16, to: u16, step: u16) -> u16 {
    if step >= 0x100 {
        return to;
    }
    let way = u32::from(from.abs_diff(to)) * u32::from(step) + 0x80;
    let part = u16::try_from(way >> 8).unwrap_or(u16::MAX);
    if from > to { from - part } else { from + part }
}

/// Where the page's routine stands.
#[derive(Debug, Clone, Copy)]
enum PageAt {
    /// `0x0925E`: the page comes up at a level.
    Come(u16),
    /// `0x092A6`: it is there to be read.
    Read,
    /// `0x09346`: it shrinks away.
    Shrink,
}

/// `0865h:0AEDh(which)` (`0x0913D`–`0x094EE`) between two of its turns.
#[derive(Debug, Clone)]
pub(super) struct Page {
    /// The file's block.
    file: Far,
    /// BP−1Ah: the page's colors.
    colors: Far,
    /// BP−12h: the page.
    image: Far,
    at: PageAt,
    /// The argument's place: whether a song plays, which ends the page
    /// when it does.
    sounds: bool,
    /// DI and BP−2, BP−4 and BP−6: where the page lies on the screen and
    /// how large it is there.
    place: (u16, u16),
    size: (u16, u16),
}

impl Page {
    /// As far as the first wait (`0x0913D`–`0x0925C`).
    fn begin(me: &mut Adventure, which: u16) -> Self {
        Api::pointer_hide(me); // 0x09143
        Api::pointer_unfreeze(me);
        Api::key_flush(me);
        let (file, [image, colors, song]) = file(me, PAGE_FILE); // 0x09182
        music::start(me, song, 0); // 0x091C8
        let texts = if which == 0 { ARREST } else { SUCCESS };
        let text = me.ds(texts.wrapping_add(me.word(FIGURE) << 2));
        let text = me.pointer_at(text);
        let text = lines(me, text);
        me.screen_afresh(); // 0x091FC
        me.picture(0, 0, image); // 0x0920B
        me.colors_at(colors, (0, 0x20), 0); // 0x0922D
        me.ink(0x13); // 0x09239
        me.text_lines((0x25, 0x1B), &text, 0x114, 0xD); // 0x0924F
        Page {
            file,
            colors,
            image,
            at: PageAt::Come(0),
            sounds: false,
            place: (0, 0),
            size: (320, 200),
        }
    }

    fn turn(&mut self, me: &mut Adventure, retraces: &mut u8) -> Option<Waits> {
        loop {
            match self.at {
                PageAt::Come(level) if level > 0x100 => {
                    self.sounds = me.sound_pass() != 0; // 0x09293
                    self.at = PageAt::Read;
                }
                PageAt::Come(level) => {
                    if !retrace(retraces) {
                        return Some(Waits::Retrace); // 0x09276
                    }
                    me.colors_at(self.colors, (0, 0x20), level);
                    self.at = PageAt::Come(level + 1);
                }
                PageAt::Read => {
                    // 0x092AB: the song's end, or whatever the poll tells.
                    if !self.sounds || me.sound_pass() != 0 {
                        Api::input_poll(me); // 0x092BA
                        if me.event() == Event::None {
                            return Some(Waits::Hundredths);
                        }
                    }
                    Api::pointer_hide(me); // 0x092C6
                    if self.sounds {
                        music::fade(me, 10_000); // 0x092D4
                    }
                    grab(me, self.image); // 0x09308
                    me.hundredths_from_now(); // 0x09340
                    self.at = PageAt::Shrink;
                }
                PageAt::Shrink => {
                    let step = me.hundredths() >> 2;
                    if step > 0xFA {
                        self.end(me);
                        return None;
                    }
                    let left = toward(0x100, 0, step);
                    let size = (toward(0, 320, left), toward(0, 200, left));
                    if size == self.size {
                        return Some(Waits::Hundredths); // 0x09376
                    }
                    if !retrace(retraces) {
                        return Some(Waits::Retrace); // 0x093F2
                    }
                    self.shrink(me, step, size);
                }
            }
        }
    }

    /// `0x09378`–`0x094C7`: the page drawn smaller and darker, and what it
    /// leaves free of the screen made black.
    ///
    /// The page is scaled twice, first behind its two words of size
    /// (`0FD5h:0430h`) and then as if they were a sprite's eight bytes of
    /// head (`0FD5h:0470h`), four bytes further on in both blocks. What is
    /// drawn has the first four pixels of the one and the rest of the
    /// other.
    fn shrink(&mut self, me: &mut Adventure, step: u16, size: (u16, u16)) {
        let place = (toward(0, 160, step), toward(0, 100, step)); // 0x0935E
        let surface = me.surface();
        me.set_far_word(surface, size.0);
        me.set_far_word(surface.at(2), size.1);
        for head in [4, 8] {
            let from = me.span(self.image.at(head)).map(|s| s.to_vec());
            if let (Some(from), Some(to)) = (from, me.span(surface.at(head))) {
                scale::resize(&from, to, (320, 200), size); // 0x093B5, 0x093CB
            }
        }
        me.colors_at(self.colors, (0, 0x20), 0xC0 - (step >> 1)); // 0x09400
        let ((x, y), (width, height)) = (self.place, self.size);
        let left = place.0.saturating_sub(x);
        let right = width.saturating_sub(left + size.0);
        let top = place.1.saturating_sub(y);
        let bottom = height.saturating_sub(top + size.1);
        for (at, free) in [
            ((x, y), (left, height)),                    // 0x0941E
            ((x + width - right, y), (right, height)),   // 0x0944A
            ((x, y), (width, top)),                      // 0x09469
            ((x, y + height - bottom), (width, bottom)), // 0x09494
        ] {
            if free.0 != 0 && free.1 != 0 {
                me.rect_fill(at.0, at.1, free.0, free.1, 0);
            }
        }
        (self.place, self.size) = (place, size);
        me.picture(place.0, place.1, surface); // 0x094BF
    }

    /// `0x094CA`–`0x094E8`.
    fn end(&self, me: &mut Adventure) {
        me.clear();
        if self.sounds {
            music::stop(me); // 0x094D8
        }
        me.heap_release(self.file); // 0x094E3
    }
}

/// Where the names' routine stands.
#[derive(Debug, Clone, Copy)]
enum NamesAt {
    /// `0x09724`: the picture's rough copy comes up at a level.
    Come(u16),
    /// `0x0985F`: the names roll.
    Roll,
    /// `0x09AEF`: the picture goes at a level.
    Go(u16),
}

/// `0865h:0E9Fh()` (`0x094EF`–`0x09B55`) between two of its turns.
#[derive(Debug, Clone)]
pub(super) struct Names {
    /// The blocks to let go.
    blocks: [Far; 2],
    /// BP−30h: the picture itself.
    image: Far,
    /// BP−2Ch: its rough copy, which takes on more and more of it.
    rough: Far,
    /// BP−34h: a ramp of 16 shades of violet.
    colors: Far,
    /// The lines and the row each lies at, counted from the first.
    lines: Vec<(Far, u16)>,
    at: NamesAt,
    /// The passes of the loop so far.
    #[cfg(test)]
    passes: u32,
}

impl Names {
    /// As far as the first wait (`0x094EF`–`0x09722`).
    fn begin(me: &mut Adventure) -> Self {
        Api::pointer_hide(me); // 0x094F5
        Api::pointer_unfreeze(me);
        let (file, [image, colors, song]) = file(me, NAMES_FILE); // 0x09545
        let rough = me.heap_allocate(64_004); // 0x0959C
        me.set_far_word(rough, 320);
        me.set_far_word(rough.at(2), 200);
        me.screen_afresh(); // 0x095B8
        me.picture_part((0, TOP), image, (0, 0), (320, BOTTOM - TOP)); // 0x095D1
        grab(me, image); // 0x095E9
        // The shades are taken by how bright the colors are now.
        me.colors_at(colors, (0, 0x18), 0x80); // 0x09602
        me.colors_at(colors.at(0x48), (0x18, 8), 0xC0); // 0x0961F
        let shown = me.ds(0x2B40);
        me.flatten(shown, 0xC0, image, image); // 0x0964C
        me.movmem(image.at(4), rough.at(4), 64_000); // 0x0966B
        me.mosaic(rough, rough, 2); // 0x09683
        for shade in 0..0x10u8 {
            // 0x09690
            let color = colors.at(3 * u16::from(shade));
            for (part, level) in [(0, 4 * shade), (1, 0), (2, 4 * shade)] {
                me.set_far_byte(color.at(part), level);
            }
        }
        me.colors_at(colors, (0, 0x20), 0); // 0x096EE
        me.picture(0, 0, rough); // 0x09700
        music::start(me, song, 0xFFFF); // 0x0971A
        Names {
            blocks: [rough, file],
            image,
            rough,
            colors,
            lines: Vec::new(),
            at: NamesAt::Come(0),
            #[cfg(test)]
            passes: 0,
        }
    }

    fn turn(&mut self, me: &mut Adventure, retraces: &mut u8) -> Option<Waits> {
        loop {
            match self.at {
                NamesAt::Come(level) if level > 0x100 => {
                    self.rolling(me);
                    self.at = NamesAt::Roll;
                    // The first pass has a step of its own, as the rest.
                    return Some(Waits::Hundredths);
                }
                NamesAt::Come(level) => {
                    if !retrace(retraces) {
                        return Some(Waits::Retrace); // 0x0973D
                    }
                    me.colors_at(self.colors, (0xC0, 0x10), level);
                    self.at = NamesAt::Come(level + 1);
                }
                NamesAt::Roll => {
                    if self.pass(me) {
                        return Some(Waits::Hundredths);
                    }
                    let screen = me.ds(SCREEN);
                    let screen = me.pointer_at(screen);
                    me.movmem(self.image.at(4), screen, 64_000); // 0x09ADB
                    music::fade(me, 4_000); // 0x09AE6
                    self.at = NamesAt::Go(0x100);
                }
                NamesAt::Go(level) if level < 0x40 => {
                    self.end(me);
                    return None;
                }
                NamesAt::Go(level) => {
                    if !retrace(retraces) {
                        return Some(Waits::Retrace); // 0x09B08
                    }
                    me.colors_at(self.colors, (0xC0, 0x10), level);
                    self.at = NamesAt::Go(level - 1);
                }
            }
        }
    }

    /// `0x0975C`–`0x0985A`: the surface made ready, and the rows of the
    /// lines counted: each lies as far below the one before as that one's
    /// first byte says.
    fn rolling(&mut self, me: &mut Adventure) {
        let surface = me.surface();
        let pixels = surface.at(8);
        for (at, word) in [(0, 320), (2, 200), (4, pixels.off), (6, pixels.seg)] {
            me.set_far_word(surface.at(at), word);
        }
        me.surface_select(surface); // 0x0977F
        me.picture(0, 0, self.rough); // 0x09791
        me.window(TOP, BOTTOM);
        me.window_on(pixels);
        let names = me.ds(NAMES);
        let mut row = 0u16;
        for line in lines(me, names) {
            self.lines.push((line, row));
            row += match me.far_byte(line) {
                b'c' => 200,
                b'p' => 0x18,
                b'n' | b's' => 0x10,
                _ => 0x3C,
            };
        }
        me.hundredths_from_now(); // 0x09854
        Api::key_flush(me);
    }

    /// `0x0985F`–`0x09AC3`: a pass of the loop, ten specks of the picture
    /// and the lines where the clock has them. Whether it goes on: not
    /// once the player does anything, nor when the last line is out.
    ///
    /// The original waits for nothing here and passes as often as the
    /// machine can. A step of the host is a pass.
    fn pass(&mut self, me: &mut Adventure) -> bool {
        #[cfg(test)]
        {
            self.passes += 1;
        }
        Api::timer_check(me);
        Api::input_poll(me); // 0x09864
        let mut goes_on = me.event() == Event::None;
        let gone = me.hundredths() / 3;
        for _ in 0..10 {
            // 0x09883
            let x = random::random(me, 0, 0x9F) * 2;
            let y = random::random(me, 0xA, 0x59) * 2;
            let at = y * 320 + x + 4;
            for at in [at, at + 320] {
                let two = me.far_word(self.image.at(at));
                me.set_far_word(self.rough.at(at), two);
            }
            me.tiles_mark_twice((x, y), (2, 2));
        }
        let surface = me.surface();
        let pixels = me.pointer_at(surface.at(4));
        me.tiles_restore(self.rough.at(4), pixels); // 0x0991E
        // A line that has come to the top is not looked at again, and once
        // the last one has, the pass after it finds none (`0x09A97`).
        if self.lines.is_empty() {
            goes_on = false;
        }
        let passed = self.lines.iter().take_while(|line| line.1 <= gone).count();
        self.lines.drain(..passed);
        for &(line, row) in &self.lines {
            if row >= gone.saturating_add(ROWS) {
                break;
            }
            name(me, line, row - gone);
        }
        me.tiles_encode(); // 0x09A9C
        let screen = me.ds(SCREEN);
        let screen = me.pointer_at(screen);
        me.tiles_copy(pixels, screen); // 0x09AB5
        goes_on
    }

    /// `0x09B26`–`0x09B4F`.
    fn end(&self, me: &mut Adventure) {
        me.surface_select(Far::NULL);
        me.clear();
        me.window_whole();
        music::stop(me); // 0x09B3F
        for block in self.blocks {
            me.heap_release(block); // 0x09B4A
        }
    }
}

/// `0x0996E`–`0x09A6C`: a line of the names in the middle of the row `y`,
/// its color by its first byte: a task, underlined where the line lies in
/// the window, a name, or the last words. Any other is left out.
fn name(me: &mut Adventure, line: Far, y: u16) {
    let color = match me.far_byte(line) {
        b'p' => 0xEE,
        b's' => 0xF4,
        b'n' => 0xE8,
        _ => return,
    };
    me.ink(color);
    let text = line.at(1);
    let width = me.text_across(text);
    let height = me.line_height();
    let x = 0xA0u16.wrapping_sub(width >> 1);
    me.text(x, y, text); // 0x099FF
    me.tiles_mark_twice((x, y), (width, height));
    if color != 0xEE {
        return;
    }
    let under = y + height + 1;
    if (TOP..BOTTOM).contains(&under) {
        let x = x.wrapping_sub(2);
        me.line_across(x, under, width + 4, 0xEF); // 0x09A45
        me.tiles_mark_twice((x, under - 1), (width + 4, 2)); // 0x09A64
    }
}

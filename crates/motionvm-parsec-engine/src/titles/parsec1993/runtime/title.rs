//! The library's routines the title program calls, and of the game program
//! at most its end ([`super::ending`]).
//!
//! Both programs are linked against one library. Most of what is here
//! lies in `XP01.EXE` as well and is named by its address in it like the
//! rest of the runtime. The two that do not are named by theirs in
//! `XP00.EXE`.
//!
//! The routines that wait for the screen or the clock are taken apart at
//! the wait, and the waiting is the title program's
//! ([`crate::titles::parsec1993::title`]).

use super::{Adventure, Engine, files, input, mouse, music, regions, screen, start};
use crate::titles::parsec1993::{Api, Far};

/// `[2B30h]` and `[2B34h]`: the two blocks of colors of the pointer's file.
const COLORS: [u16; 2] = [0x2B30, 0x2B34];
/// `[2B2Ch]`: the colors of the second of them, behind its two bytes.
const OWN_COLORS: u16 = 0x2B2C;
/// `[2B38h]`: the far pointer to the font's record.
const FONT: u16 = 0x2B38;
/// `DS:2B40h`: the program's own table of the colors set.
const TABLE: u16 = 0x2B40;
/// `[2AF6h]` and `[2AFAh]`: the event the poll left and what it is about.
const EVENT: u16 = 0x2AF6;
const ABOUT: u16 = 0x2AFA;
/// `[2B08h]`: the far pointer to the region under the pointer.
const REGION: u16 = 0x2B08;
/// `[2E4Eh]`: the hundredths gone by, which a routine clears and waits on.
const HUNDREDTHS: u16 = 0x2E4E;

/// What the poll has to tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    /// Nothing the title program looks at.
    None,
    /// A button of the mouse pressed, the left one or the right one (5
    /// and 6), with the number of the region under the pointer, if any.
    Press(Option<u16>),
    /// A key, by the library's code.
    Key(u16),
    /// Any other event.
    Other,
}

impl Adventure {
    /// A far pointer kept in `DGROUP`.
    fn global(&self, addr: u16) -> Far {
        Far {
            off: self.word(addr),
            seg: self.word(addr.wrapping_add(2)),
        }
    }

    /// The surface the pictures are built in: its descriptor.
    pub(crate) fn surface(&self) -> Far {
        self.global(start::SURFACE)
    }

    /// The colors of the pointer's file that begin with `E0h`.
    pub(crate) fn own_colors(&self) -> Far {
        self.global(OWN_COLORS)
    }

    /// `0795h:03A5h()` (`0x07CF5`–`0x07D5E`): the screen made new. The
    /// screen itself is drawn on, cleared, every color black but those of
    /// the pointer's file, and the sprites' window the whole screen. The
    /// original turns the screen off ahead of it, and its callers on once
    /// their first picture is drawn; nothing is waited for between, so no
    /// picture shows the difference.
    pub(crate) fn screen_afresh(&mut self) {
        self.target_select(Far::NULL);
        self.target_clear(0);
        self.framed(|me| {
            let black = me.frame_ptr(0x300);
            me.setmem(black, 0, 0x300);
            me.colors_set(black, 0, 0x100);
        });
        for block in COLORS {
            let block = self.global(block);
            self.colors_block(block);
        }
        self.window_whole();
    }

    /// `0795h:040Fh()` (`0x07D5F`–`0x07D92`): the sprites drawn on the
    /// screen, all of it.
    pub(crate) fn window_whole(&mut self) {
        self.window(0, 200);
        self.window_on(Far {
            off: 0,
            seg: 0xA000,
        });
    }

    /// The sprites' window: the whole width between two rows.
    pub(crate) fn window(&mut self, top: u16, bottom: u16) {
        for (at, word) in [
            (0, 0),
            (2, top),
            (4, 320),
            (6, bottom),
            (8, 320),
            (0xA, 200),
        ] {
            self.set_far_word(start::SPRITE_AT.at(at), word);
        }
    }

    /// Where the sprites are drawn from now on.
    pub(crate) fn window_on(&mut self, pixels: Far) {
        self.set_far_word(start::SPRITE_AT.at(0xC), pixels.off);
        self.set_far_word(start::SPRITE_AT.at(0xE), pixels.seg);
    }

    /// The color texts are drawn in from now on, the byte `+4` of the
    /// font's record.
    pub(crate) fn ink(&mut self, color: u8) {
        let font = self.global(FONT);
        self.set_far_byte(font.at(4), color);
    }

    /// The height of the font.
    pub(crate) fn line_height(&mut self) -> u16 {
        let font = self.global(FONT);
        self.far_word(font.at(2))
    }

    /// `0795h:0443h(x, y, text)` (`0x07D93`–`0x07DBE`): a text in the
    /// middle of a column.
    pub(crate) fn text_centered(&mut self, x: u16, y: u16, text: Far) {
        let half = self.text_width(text).cast_signed() >> 1;
        self.text_draw(x.wrapping_sub(half.cast_unsigned()), y, text);
    }

    /// `16BCh:0F8Fh(x, y, text)`.
    pub(crate) fn text(&mut self, x: u16, y: u16, text: Far) {
        self.text_draw(x, y, text);
    }

    /// `16BCh:100Dh(text)`.
    pub(crate) fn text_across(&mut self, text: Far) -> u16 {
        self.text_width(text)
    }

    /// `16BCh:0F74h(x, y, code)`.
    pub(crate) fn glyph(&mut self, x: u16, y: u16, code: u8) {
        self.glyph_draw(x, y, code);
    }

    /// `0795h:04A8h(lines)` (`0x07DF8`–`0x07E46`): the width of the
    /// widest line, each counted behind its first byte.
    fn widest(&mut self, lines: &[Far]) -> u16 {
        let mut most = 0;
        for &line in lines {
            let across = if self.far_byte(line) == 0 {
                0
            } else {
                self.text_width(line.at(1))
            };
            most = most.max(across.cast_signed());
        }
        most.cast_unsigned()
    }

    /// `0795h:088Ch(x, y, lines, width, step, 0)` (`0x081DC`–`0x08292`):
    /// lines of text one under the other, as wide as the widest and in the
    /// middle of `width`. A line that draws nothing moves the next one down
    /// by half a step. Lines in full measure have what is missing put in
    /// from the right and from the left by turns.
    pub(crate) fn text_lines(&mut self, (x, y): (u16, u16), lines: &[Far], width: u16, step: u16) {
        let across = self.widest(lines);
        let spare = width.cast_signed().wrapping_sub(across.cast_signed());
        let x = if spare > 0 {
            x.wrapping_add((spare >> 1).cast_unsigned())
        } else {
            x
        };
        let mut y = y;
        let mut from_right = true;
        for &line in lines {
            if self.text_line(x, y, line, across, from_right) {
                from_right = !from_right;
                y = y.wrapping_add(step);
            } else {
                y = y.wrapping_add((step.cast_signed() >> 1).cast_unsigned());
            }
        }
    }

    /// `0795h:0539h(x, y, line, width, …)` (`0x07E89`–`0x081CB`): a line
    /// of text by its first byte: `f` in full measure, `c` in the middle;
    /// one that is too wide, or whose first byte is `u`, at the left.
    /// Whether it drew one: a line with any other first byte does not.
    fn text_line(&mut self, x: u16, y: u16, line: Far, width: u16, from_right: bool) -> bool {
        let kind = self.far_byte(line);
        let text = line.at(1);
        let across = if kind == 0 { 0 } else { self.text_width(text) };
        let missing = width.cast_signed().wrapping_sub(across.cast_signed());
        let middle = x.wrapping_add((missing >> 1).cast_unsigned());
        match kind {
            _ if missing <= 0 || kind == b'u' => self.text_draw(x, y, text),
            b'f' | b'F' if self.string_length(text) > 1 => {
                self.text_measured((x, y), text, missing, from_right);
            }
            b'f' | b'F' | b'c' | b'C' => self.text_draw(middle, y, text),
            _ => return false,
        }
        true
    }

    /// `0x07F5D`–`0x0815C`: a line in full measure. `missing` columns go
    /// behind its blanks, two at a time, and what is left behind every
    /// glyph but the last, one each, and so on until none is missing.
    fn text_measured(&mut self, at: (u16, u16), text: Far, mut missing: i16, from_right: bool) {
        let font = self.global(FONT);
        let spacing = i16::from(self.far_byte(font.at(5)).cast_signed()).cast_unsigned();
        let count = self.string_length(text);
        let mut glyphs: Vec<(u8, u16)> = Vec::new();
        for i in 0..count {
            let code = self.far_byte(text.at(i));
            let wide = match self.glyph_width(u16::from(code)) {
                0 => 0,
                wide => wide.wrapping_add(spacing),
            };
            glyphs.push((code, wide));
        }
        let mut order: Vec<usize> = (0..glyphs.len().saturating_sub(1)).collect();
        if from_right {
            order.reverse();
        }
        while missing > 0 {
            for &i in &order {
                if glyphs[i].0 != b' ' {
                    continue;
                }
                let more = missing.min(2);
                if more <= 0 {
                    break;
                }
                glyphs[i].1 = glyphs[i].1.wrapping_add(more.cast_unsigned());
                missing -= more;
            }
            for &i in &order {
                if missing <= 0 {
                    break;
                }
                glyphs[i].1 = glyphs[i].1.wrapping_add(1);
                missing -= 1;
            }
        }
        let (mut x, y) = at;
        for (code, wide) in glyphs {
            self.glyph_draw(x, y, code);
            x = x.wrapping_add(wide);
        }
    }

    /// `0085h:0033h(colors, to, count, level)` and `00B2h:098Bh`: `count`
    /// colors from `first` on at a level of `100h`.
    pub(crate) fn colors_at(&mut self, colors: Far, (first, count): (u16, u16), level: u16) {
        self.framed(|me| {
            let out = me.frame_ptr(0x300);
            me.palette_scale(colors, out, count, level);
            me.colors_set(out, first, count);
        });
    }

    /// `0795h:0943h()` (`0x08293`–`0x08313`), a step of its loop up to the
    /// first wait: every color set so far at a level, kept in the
    /// program's own table.
    pub(crate) fn darken(&mut self, level: u16) {
        let table = self.ds(TABLE);
        self.palette_scale(table, table, 0x100, level);
    }

    /// The same step's calls of the DAC: a quarter of the table each,
    /// behind a retrace.
    pub(crate) fn darkened(&mut self, quarter: u16) {
        let first = quarter * 0x40;
        let colors = self.ds(TABLE + first * 3);
        self.colors_set(colors, first, 0x40);
    }

    /// The end of the same routine (`0x082E6`–`0x0830D`): every color
    /// black.
    pub(crate) fn dark(&mut self) {
        self.darken(0);
        let table = self.ds(TABLE);
        self.colors_set(table, 0, 0x100);
    }

    /// `0A1Fh:013Fh(colors, base, from, to)` ([`screen::flatten`]).
    pub(crate) fn flatten(&mut self, colors: Far, base: u16, from: Far, to: Far) {
        screen::flatten(self, colors, base, from, to);
    }

    /// `0A1Fh:019Eh(from, to, size, size)` ([`screen::mosaic`]).
    pub(crate) fn mosaic(&mut self, from: Far, to: Far, size: u16) {
        screen::mosaic(self, from, to, size, size);
    }

    /// `0A1Fh:0098h(changes, descriptor)` (`0x0A288`–`0x0A2BE`) once its
    /// wait for a retrace is over: a picture of an animation, as the bytes
    /// that differ from the one before. The words `+4` and `+6` say where
    /// on the surface it begins and how many runs there are; each run has
    /// a byte of pixels to pass over behind it, a byte that counts it, and
    /// its bytes.
    pub(crate) fn changes(&mut self, changes: Far, descriptor: Far) {
        let pixels = Far {
            off: self.far_word(descriptor.at(4)),
            seg: self.far_word(descriptor.at(6)),
        };
        let mut to = pixels.at(self.far_word(changes.at(4)));
        let runs = self.far_word(changes.at(6));
        let mut from = changes.at(8);
        for _ in 0..runs {
            let (over, count) = (self.far_byte(from), self.far_byte(from.at(1)));
            from = from.at(2);
            for _ in 0..count {
                let color = self.far_byte(from);
                self.set_far_byte(to, color);
                (from, to) = (from.at(1), to.at(1));
            }
            to = to.at(u16::from(over));
        }
    }

    /// `0A1Fh:023Fh(image, x, y, width, height, add)` (`0x0A42F`–`0x0A45F`):
    /// adds a number to every pixel of a part of an image.
    pub(crate) fn raise(&mut self, image: Far, at: (u16, u16), size: (u16, u16), add: u8) {
        let pitch = self.far_word(image);
        let mut row = image.at(4).at(pitch.wrapping_mul(at.1).wrapping_add(at.0));
        for _ in 0..size.1 {
            for i in 0..size.0 {
                let color = self.far_byte(row.at(i));
                self.set_far_byte(row.at(i), color.wrapping_add(add));
            }
            row = row.at(pitch);
        }
    }

    /// `XP00.EXE` `0936h:0C08h(from_x, from_y, width, height, descriptor,
    /// x, y)` (`0x09F68`–`0x09FB7`): a part of a surface to the screen, as
    /// [`screen::copy`] has it of the one selected.
    pub(crate) fn part_to_screen(
        &mut self,
        descriptor: Far,
        from: (u16, u16),
        size: (u16, u16),
        to: (u16, u16),
    ) {
        let pitch = self.far_word(descriptor);
        let pixels = Far {
            off: self.far_word(descriptor.at(4)),
            seg: self.far_word(descriptor.at(6)),
        };
        screen::copy(self, (pixels, pitch), from, size, to);
    }

    /// `00B2h:18B5h(table, index, into, size)` (`0x023D5`): an entry of a
    /// file's table brought to a block, unpacked where it is packed
    /// (`00B2h:0A49h`, `0x01569`). How long each entry is stands behind the
    /// null pointer that ends the table.
    pub(crate) fn unpacked(&mut self, table: Far, index: u16, into: Far) {
        let mut count = 0;
        while self.pointer_at(table.at(count << 2)) != Far::NULL {
            count += 1;
        }
        let entry = self.pointer_at(table.at(index << 2));
        let long = usize::from(self.far_word(table.at((count + 1 + index) << 2)));
        let Some(bytes) = self
            .span(entry)
            .and_then(|s| s.get(..long).map(<[u8]>::to_vec))
        else {
            return;
        };
        let plain = files::plain(&bytes);
        if let Some(to) = self.span(into)
            && let Some(to) = to.get_mut(..plain.len())
        {
            to.copy_from_slice(&plain);
        }
    }

    /// The far pointer stored at `at`.
    pub(crate) fn pointer_at(&mut self, at: Far) -> Far {
        Far {
            off: self.far_word(at),
            seg: self.far_word(at.at(2)),
        }
    }

    /// `1383h:0010h(x, y, image)`.
    pub(crate) fn picture(&mut self, x: u16, y: u16, image: Far) {
        self.target_image(x, y, image);
    }

    /// `1383h:0044h(x, y, image, from_x, from_y, width, height)`.
    pub(crate) fn picture_part(
        &mut self,
        at: (u16, u16),
        image: Far,
        from: (u16, u16),
        size: (u16, u16),
    ) {
        self.target_part(at, image, from, size);
    }

    /// `1383h:0174h(color)`.
    pub(crate) fn clear(&mut self) {
        self.target_clear(0);
    }

    /// `1383h:01E0h(x, y, width, height, color)`.
    pub(crate) fn outline(&mut self, at: (u16, u16), size: (u16, u16), color: u16) {
        self.rect_outline(at.0, at.1, size.0, size.1, color);
    }

    /// `16BCh:1175h(sprite, add)`.
    pub(crate) fn recolored(&mut self, sprite: Far, add: u8) {
        self.sprite_recolor(sprite, u16::from(add));
    }

    /// `1458h:2094h(x, y, width, height)` (`0x16614`–`0x16640`): marks the
    /// tiles a rectangle touches for this picture and for the next one.
    pub(crate) fn tiles_mark_twice(&mut self, at: (u16, u16), size: (u16, u16)) {
        self.tiles.mark_twice(at.0, at.1, size.0, size.1);
    }

    /// `1458h:22B6h(from, to)` (`0x16836`–`0x168A5`): takes one off the
    /// pictures every tile is marked for and copies what is still marked,
    /// from one surface to another.
    pub(crate) fn tiles_restore(&mut self, from: Far, to: Far) {
        let Some(source) = self.span(from).map(|s| s.to_vec()) else {
            return;
        };
        let mut tiles = std::mem::replace(&mut self.tiles, super::tiles::Map::new());
        if let Some(target) = self.span(to) {
            tiles.restore(&source, target);
        }
        self.tiles = tiles;
    }

    /// `102Ch:0210h(region)`.
    pub(crate) fn region_put(&mut self, region: Far) {
        regions::add(self, region);
    }

    /// `102Ch:0233h(count)`.
    pub(crate) fn regions_drop(&mut self, count: u16) {
        regions::remove_first(self, count);
    }

    /// `0795h:09C4h()` (`0x08314`–`0x08323`): the keys not yet read
    /// dropped, the mouse's motion and buttons too, and the pointer shown.
    pub(crate) fn input_afresh(&mut self) {
        input::flush(self); // 0x08314
        mouse::renewed(self);
        mouse::appear(self);
    }

    /// `102Ch:0590h(on)` (`0x10850`–`0x10881`) for 0 and 1: whether the
    /// keys that stand in for the mouse do so. Turned off, none is down.
    pub(crate) fn keys_steer(&mut self, on: bool) {
        input::steer(self, on);
    }

    /// `102Ch:0B2Ah(x, y, width, height)` (`0x10DEA`–`0x10E49`).
    pub(crate) fn pointer_off(&mut self, at: (u16, u16), size: (u16, u16)) {
        mouse::hide_over(self, at, size);
    }

    /// The poll `102Ch:01B0h`, and what it has to tell.
    pub(crate) fn poll(&mut self) -> Event {
        self.framed(|me| input::poll(me));
        self.event()
    }

    /// What the last poll left.
    pub(crate) fn event(&mut self) -> Event {
        match self.word(EVENT) {
            0 => Event::None,
            5 | 6 => Event::Press(self.region_under()),
            0xFFFF => Event::Key(self.word(ABOUT)),
            _ => Event::Other,
        }
    }

    /// The number of the region under the pointer.
    pub(crate) fn region_under(&mut self) -> Option<u16> {
        let region = self.global(REGION);
        (region != Far::NULL).then(|| self.far_word(region.at(0x10)))
    }

    /// The hundredths gone by since they were cleared.
    pub(crate) fn hundredths(&self) -> u16 {
        self.word(HUNDREDTHS)
    }

    /// Clears them.
    pub(crate) fn hundredths_from_now(&mut self) {
        self.set_word(HUNDREDTHS, 0);
    }

    /// How many of the screen's retraces came with the host's step.
    pub(crate) fn retraces_come(&mut self) -> u8 {
        self.retraces()
    }

    /// `00B2h:082Dh(ms)` with a negated length up to its wait: whether
    /// there is one ([`music::fade`]).
    pub(crate) fn song_leaves(&mut self, ms: u16) -> bool {
        music::fade(self, ms)
    }

    /// Its wait: whether the song still sounds. Once it does not, the rest
    /// of the routine has run.
    pub(crate) fn song_sounds(&mut self) -> bool {
        if music::fades(self) {
            return true;
        }
        music::faded(self);
        false
    }

    /// `1188h:044Ah(volume)`: how loud a sample plays.
    pub(crate) fn effects_volume(&mut self, volume: u16) {
        self.sound.volume(volume);
    }

    /// The clock, the directory of the saved game and the way the sound
    /// goes, as another program on the machine left them.
    pub(crate) fn follow_on(&mut self, before: &mut Self) {
        let count = before.clock();
        self.set_clock(count);
        self.saves.clone_from(&before.saves);
        self.sound.follow_on(&mut before.sound);
    }

    /// Tells the player why the saved game could not be written.
    pub(crate) fn tell(&mut self, notice: String) {
        self.notice = Some(notice);
    }

    /// What `00B2h:0908h` stops of the sound as the program ends
    /// (`0x1440`–`0x144C`): the song and the samples. The drivers go with
    /// the program.
    pub(crate) fn silence(&mut self) {
        self.sound_halt();
        music::effects_stop(self);
        self.sound.reinstall();
    }
}

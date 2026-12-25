//! Text drawn with the font: routines of segment `16BCh`.
//!
//! The far pointer at `16BCh:0F70h` leads to the font: byte `+2` is the
//! code of its first glyph and byte `+4` how many it has; from `+0Ah` on
//! there is a record of 8 bytes a glyph: byte `+0` zero for a glyph the
//! font does not have, byte `+1` the color it is in, word `+2` its width
//! and word `+6` where its sprite begins, counted from `+0Ah`.

use super::Engine;
use super::room::pointer;
use crate::titles::parsec1993::Far;

/// The segment the routines and their state lie in.
const SEGMENT: u16 = 0x16BC;
/// `16BCh:0F6Eh`: the color text is drawn in.
const COLOR: u16 = 0xF6E;
/// `16BCh:0F6Fh`: how many pixels stay free between two glyphs, signed.
const SPACING: u16 = 0xF6F;
/// `16BCh:0F70h`: the far pointer to the font.
const FONT: u16 = 0xF70;

/// A cell of the segment's state.
fn cell(api: &dyn Engine, off: u16) -> Far {
    Far {
        off,
        seg: api.segment(SEGMENT),
    }
}

/// The signed byte at `16BCh:0F6Fh` as a word (`cbw`).
fn spacing(api: &mut dyn Engine) -> u16 {
    let at = cell(api, SPACING);
    i16::from(api.far_byte(at).cast_signed()).cast_unsigned()
}

/// The glyphs of a string one after another: the records of its bytes that
/// lie in the font and that the font has (`0x17B69`–`0x17B83`,
/// `0x17BEF`–`0x17C07`).
struct Glyphs {
    text: Far,
    first: u8,
    count: u8,
    records: Far,
}

impl Glyphs {
    fn new(api: &mut dyn Engine, text: Far) -> Self {
        let at = cell(api, FONT);
        let font = pointer(api, at);
        Self {
            text,
            first: api.far_byte(font.at(2)),
            count: api.far_byte(font.at(4)),
            records: font.at(0xA),
        }
    }

    /// The record of the glyph for `byte`, where the font has one.
    fn record(&self, api: &mut dyn Engine, byte: u8) -> Option<Far> {
        let number = byte.checked_sub(self.first)?;
        if number >= self.count {
            return None;
        }
        let record = self.records.at(u16::from(number) << 3);
        (api.far_byte(record) != 0).then_some(record)
    }

    fn next(&mut self, api: &mut dyn Engine) -> Option<Far> {
        loop {
            let byte = api.far_byte(self.text);
            self.text = self.text.at(1);
            if byte == 0 {
                return None;
            }
            if let Some(record) = self.record(api, byte) {
                return Some(record);
            }
        }
    }

    /// Draws the glyph of `record` at `x`, `y` and returns where the next
    /// one begins (`0x17B84`–`0x17BC8`).
    ///
    /// A glyph in another color than the one wanted is colored first
    /// (`16BCh:1175h`, with the difference in the low byte and the color
    /// in the high one) and its record told so. The glyph's sprite is
    /// drawn (`16BCh:0E5Fh`), and the next begins the sprite's width and
    /// the spacing further right.
    fn glyph(&self, api: &mut dyn Engine, record: Far, x: u16, y: u16) -> u16 {
        let had = api.far_byte(record.at(1));
        let at = cell(api, COLOR);
        let color = api.far_byte(at);
        api.set_far_byte(record.at(1), color);
        let sprite = self.records.at(api.far_word(record.at(6)));
        let delta = color.wrapping_sub(had);
        if delta != 0 {
            api.sprite_recolor(sprite, u16::from_le_bytes([delta, color])); // 0x17BA3
        }
        let next = x
            .wrapping_add(spacing(api))
            .wrapping_add(api.far_word(sprite));
        api.sprite_draw(x, y, sprite); // 0x17BBE
        next
    }
}

/// `16BCh:0F8Fh(x, y, text)` (`0x17B4F`–`0x17BCC`): draws a string, its
/// left upper corner at `x`, `y`, glyph after glyph.
pub(crate) fn draw(api: &mut dyn Engine, x: u16, y: u16, text: Far) {
    let mut glyphs = Glyphs::new(api, text);
    let mut x = x;
    while let Some(record) = glyphs.next(api) {
        x = glyphs.glyph(api, record, x, y);
    }
}

/// `16BCh:0F74h(x, y, code)` (`0x17B34`–`0x17B4E`): draws the glyph of
/// one byte. The original makes a string of that byte in its own
/// argument, with a zero byte behind it, and has [`draw`] draw it.
pub(crate) fn draw_code(api: &mut dyn Engine, x: u16, y: u16, code: u8) {
    let glyphs = Glyphs::new(api, Far::NULL);
    if code != 0
        && let Some(record) = glyphs.record(api, code)
    {
        glyphs.glyph(api, record, x, y);
    }
}

/// `16BCh:100Dh(text)` (`0x17BCD`–`0x17C21`): how wide a string is drawn:
/// the widths of its glyphs and the spacing between them.
pub(crate) fn width(api: &mut dyn Engine, text: Far) -> u16 {
    let mut glyphs = Glyphs::new(api, text);
    let (mut sum, mut count) = (0u16, 0u16);
    while let Some(record) = glyphs.next(api) {
        sum = sum.wrapping_add(api.far_word(record.at(2)));
        count = count.wrapping_add(1);
    }
    let gaps = count.wrapping_sub(1);
    if gaps.cast_signed() <= 0 {
        return sum; // 0x17C12
    }
    spacing(api).wrapping_mul(gaps).wrapping_add(sum)
}

/// `16BCh:1062h(code)` (`0x17C22`–`0x17C4B`): the width in the record of
/// the glyph for the low byte of `code`, and zero for a byte outside the
/// font. The font's first code and its count are read as words here, and
/// a record that begins with zero answers its width all the same.
pub(crate) fn glyph_width(api: &mut dyn Engine, code: u16) -> u16 {
    let at = cell(api, FONT);
    let font = pointer(api, at);
    let [byte, _] = code.to_le_bytes();
    let (number, below) = u16::from(byte).overflowing_sub(api.far_word(font.at(2)));
    if below || number >= api.far_word(font.at(4)) {
        return 0;
    }
    api.far_word(font.at(0xC).at(number << 3))
}

//! Boxes of text and menus: routines of segment `09B6h`.
//!
//! A box is a record: word `+0` the kind of box, `+2` and `+4` its left
//! upper corner, `+6` and `+8` its width and height, `+0Ah` the far
//! pointer to its colors and `+0Eh` the far pointer to its text. The
//! text's lines end with `0Ah`.
//!
//! A menu is a record: word `+0` how many lines it has room for, `+2` the
//! number of the entry that is picked out, `+4` and `+6` its left upper
//! corner, `+8` how wide a line may be, `+0Ah` how far apart the lines
//! lie, `+0Ch` the far pointer to a word a line, the number of the entry
//! the line belongs to and zero for a line not in use, `+10h` the far
//! pointer to its colors and `+14h` the far pointer to a far pointer a
//! line, to the line's text.
//!
//! The font's record is at the far pointer `[2B38h]`: word `+2` is how
//! far apart lines lie, byte `+4` the color text is drawn in and byte
//! `+5` what stays free between two glyphs.

use super::Engine;
use super::room::{global, pointer};
use super::words;
use crate::titles::parsec1993::Far;

/// `[2B38h]`: the far pointer to the font's record.
const FONT: u16 = 0x2B38;

/// The byte `+5` of the font's record as a word (`cbw`).
fn spacing(api: &mut dyn Engine) -> u16 {
    let font = global(api, FONT);
    i16::from(api.far_byte(font.at(5)).cast_signed()).cast_unsigned()
}

/// Sets the color text is drawn in.
fn ink(api: &mut dyn Engine, color: u8) {
    let font = global(api, FONT);
    api.set_far_byte(font.at(4), color);
}

/// Whether `a` is less than `b`, both signed.
fn less(a: u16, b: u16) -> bool {
    a.cast_signed() < b.cast_signed()
}

/// Half of a signed word (`sar`).
fn half(a: u16) -> u16 {
    (a.cast_signed() >> 1).cast_unsigned()
}

/// `09B6h:0006h(left, top, right, bottom, box)` (`0x09B66`–`0x09BDF`):
/// moves a box into a rectangle: to its left or upper edge where the box
/// begins before it, and else back from its right or lower edge where
/// the box reaches past that.
pub(crate) fn confine(api: &mut dyn Engine, edges: [u16; 4], record: Far) {
    let [left, top, right, bottom] = edges;
    let [x, y, width, height] = [2, 4, 6, 8].map(|at| api.far_word(record.at(at)));
    if less(x, left) {
        api.set_far_word(record.at(2), left);
    } else if less(right, x.wrapping_add(width)) {
        api.set_far_word(record.at(2), right.wrapping_sub(width)); // 0x09BAC
    }
    if less(y, top) {
        api.set_far_word(record.at(4), top);
    } else if less(bottom, y.wrapping_add(height)) {
        api.set_far_word(record.at(4), bottom.wrapping_sub(height)); // 0x09BD0
    }
}

/// `09B6h:0080h(text, x, y, colors, kind, box)` (`0x09BE0`–`0x09CFA`):
/// makes the box of a text. Its width is that of the text's widest line
/// and its height the lines' heights; a box of kind 1 or 2 is eight
/// wider and higher. It lies with its middle at `x`; above `y` for kind
/// 0, with its middle at `y` for kind 1, and for kind 2 ten above `y`
/// where it has the room and ten below `y` else. Returns how many bytes
/// the text has before the one that ends it.
pub(crate) fn lay(
    api: &mut dyn Engine,
    text: Far,
    (x, y): (u16, u16),
    colors: Far,
    kind: u16,
    record: Far,
) -> u16 {
    api.set_far_word(record.at(6), 0);
    api.set_far_word(record.at(8), 0);
    api.set_far_word(record.at(0x10), text.seg);
    api.set_far_word(record.at(0xE), text.off);
    api.set_far_word(record.at(0xC), colors.seg);
    api.set_far_word(record.at(0xA), colors.off);
    let mut at = text;
    let mut bytes = 0u16;
    loop {
        // 0x09C16
        let gap = spacing(api);
        let (count, width) = words::measure(api, at, 0xFFFF, gap);
        at = at.at(count);
        bytes = bytes.wrapping_add(count);
        let font = global(api, FONT);
        let line = api.far_word(font.at(2));
        let height = api.far_word(record.at(8)).wrapping_add(line);
        api.set_far_word(record.at(8), height);
        if less(api.far_word(record.at(6)), width) {
            api.set_far_word(record.at(6), width);
        }
        bytes = bytes.wrapping_add(1);
        let end = api.far_byte(at);
        at = at.at(1);
        if end != 0xA {
            break;
        }
    }
    api.set_far_word(record, kind); // 0x09C6F
    if kind == 1 || kind == 2 {
        for side in [6, 8] {
            let wider = api.far_word(record.at(side)).wrapping_add(8);
            api.set_far_word(record.at(side), wider);
        }
    }
    let height = api.far_word(record.at(8));
    match kind {
        0 => api.set_far_word(record.at(4), y.wrapping_sub(height)), // 0x09C88
        1 => api.set_far_word(record.at(4), y.wrapping_sub(half(height))), // 0x09CC7
        2 => {
            // 0x09C9A
            let top = if less(height.wrapping_add(10), y) {
                y.wrapping_sub(height).wrapping_sub(10)
            } else {
                y.wrapping_add(10)
            };
            api.set_far_word(record.at(4), top);
        }
        _ => {}
    }
    let width = api.far_word(record.at(6)); // 0x09CE2
    api.set_far_word(record.at(2), x.wrapping_sub(half(width)));
    bytes.wrapping_sub(1)
}

/// `09B6h:019Bh(box)` (`0x09CFB`–`0x09EC9`): draws a box and its text.
///
/// A box of kind 1 is filled with the color its colors have at `+3` and
/// framed twice by the eight colors from `+4` on (`1383h:010Eh`); one of
/// kind 2 is filled with `FFh` and outlined in `FEh` (`1383h:031Eh`).
/// The text of either begins four further in and is centered in a width
/// eight less. Each line is centered by its width; it is drawn in the
/// first of the colors, and a byte of 1 in it takes the color the byte
/// behind it numbers. Returns what [`lay`] returns for the text.
pub(crate) fn draw(api: &mut dyn Engine, record: Far) -> u16 {
    let mut text = pointer(api, record.at(0xE));
    let [mut x, mut y, mut width, height] = [2, 4, 6, 8].map(|at| api.far_word(record.at(at)));
    let colors = pointer(api, record.at(0xA));
    let gap = spacing(api);
    let inset = match api.far_word(record) {
        1 => {
            // 0x09D45
            let inside = u16::from(api.far_byte(colors.at(3)));
            let (w, h) = (width.wrapping_sub(4), height.wrapping_sub(4));
            api.rect_fill(x.wrapping_add(2), y.wrapping_add(2), w, h, inside);
            api.rect_frame(x, y, width, height, colors.at(4), 2);
            true
        }
        2 => {
            // 0x09DA5
            let (w, h) = (width.wrapping_sub(2), height.wrapping_sub(2));
            api.rect_fill(x.wrapping_add(1), y.wrapping_add(1), w, h, 0xFF);
            api.rect_outline(x, y, width, height, 0xFE);
            true
        }
        _ => false,
    };
    if inset {
        // 0x09D99
        x = x.wrapping_add(4);
        y = y.wrapping_add(4);
        width = width.wrapping_sub(8);
    }
    let first = api.far_byte(colors); // 0x09DE3
    ink(api, first);
    let mut bytes = 0u16;
    loop {
        // 0x09DF5
        let (count, wide) = words::measure(api, text, 0xFFFF, gap);
        let mut at = x.wrapping_add(half(width.wrapping_sub(wide)));
        bytes = bytes.wrapping_add(count);
        let mut left = count;
        while left.cast_signed() > 0 {
            left = left.wrapping_sub(1);
            let byte = api.far_byte(text);
            if byte >= 0x20 {
                api.glyph_draw(at, y, byte); // 0x09E39
                let glyph = api.glyph_width(u16::from(byte));
                if glyph != 0 {
                    at = at.wrapping_add(gap).wrapping_add(glyph);
                }
            } else if byte == 1 {
                // 0x09E69
                left = left.wrapping_sub(1);
                text = text.at(1);
                let number = api.far_byte(text);
                let color = api.far_byte(colors.at(u16::from(number)));
                ink(api, color);
            } else {
                // 0x09E8D: what is left of the count is passed.
                text = text.at(left);
                break;
            }
            text = text.at(1);
        }
        let font = global(api, FONT); // 0x09EA2
        y = y.wrapping_add(api.far_word(font.at(2)));
        bytes = bytes.wrapping_add(1);
        let end = api.far_byte(text);
        text = text.at(1);
        if end != 0xA {
            break;
        }
    }
    bytes.wrapping_sub(1)
}

/// `09B6h:036Ah(menu)` (`0x09ECA`–`0x09F0B`): empties a menu: no entry
/// is picked out, and every line's word and far pointer are zero.
pub(crate) fn menu_clear(api: &mut dyn Engine, menu: Far) {
    api.set_far_word(menu.at(2), 0);
    let lines = api.far_word(menu);
    let numbers = pointer(api, menu.at(0xC));
    api.setmem(numbers, 0, lines << 1);
    let lines = api.far_word(menu); // 0x09EEE
    let texts = pointer(api, menu.at(0x14));
    api.setmem(texts, 0, lines << 2);
}

/// `09B6h:03ACh(menu)` (`0x09F0C`–`0x0A051`): draws the lines of a menu
/// that are in use, down from its corner. The lines of an entry are
/// drawn in the first of the menu's colors, and those of the entry
/// picked out in the first of the colors three further on; a byte of 1
/// in a line takes the color the byte behind it numbers among those. A
/// glyph is as wide as the font says and the spacing wider.
pub(crate) fn menu_draw(api: &mut dyn Engine, menu: Far) {
    let picked = api.far_word(menu.at(2));
    let mut y = api.far_word(menu.at(6));
    let step = api.far_word(menu.at(0xA));
    let mut numbers = pointer(api, menu.at(0xC));
    let mut texts = pointer(api, menu.at(0x14));
    let gap = spacing(api);
    let mut entry = 0u16;
    let mut colors = Far::NULL;
    let mut lines = api.far_word(menu);
    while lines.cast_signed() > 0 && api.far_word(numbers) != 0 {
        let mut text = pointer(api, texts); // 0x09F71
        texts = texts.at(4);
        let mut x = api.far_word(menu.at(4));
        let number = api.far_word(numbers);
        if number != entry {
            entry = number;
            colors = pointer(api, menu.at(0x10));
            if number == picked {
                colors = colors.at(3); // 0x09FAF
            }
            let first = api.far_byte(colors);
            ink(api, first);
        }
        loop {
            // 0x0A01D
            let byte = api.far_byte(text);
            text = text.at(1);
            if byte >= 0x20 {
                api.glyph_draw(x, y, byte); // 0x09FE3
                x = x
                    .wrapping_add(api.glyph_width(u16::from(byte)))
                    .wrapping_add(gap);
            } else if byte == 1 {
                // 0x0A002
                let number = api.far_byte(text);
                text = text.at(1);
                let color = api.far_byte(colors.at(u16::from(number)));
                ink(api, color);
            } else {
                break;
            }
        }
        lines = lines.wrapping_sub(1); // 0x0A02F
        y = y.wrapping_add(step);
        numbers = numbers.at(2);
    }
}

/// `09B6h:04F2h(menu, text)` (`0x0A052`–`0x0A11E`): adds a text to a
/// menu as its next entry, on as many lines as it needs at the menu's
/// width. The text is made one line first (`0A51h:01EFh`) and then cut
/// in place: the byte behind each line's last becomes zero. The entry's
/// number is one more than that of the line before, and 1 in an empty
/// menu. Returns 1, and zero where the menu's lines did not hold all of
/// the text.
pub(crate) fn menu_add(api: &mut dyn Engine, menu: Far, text: Far) -> u16 {
    let width = api.far_word(menu.at(8));
    let mut numbers = pointer(api, menu.at(0xC));
    let mut texts = pointer(api, menu.at(0x14));
    let mut entry = 1u16;
    let mut free = api.far_word(menu);
    while free.cast_signed() > 0 && api.far_word(numbers) != 0 {
        free = free.wrapping_sub(1); // 0x0A086
        numbers = numbers.at(2);
        texts = texts.at(4);
    }
    if free == 0 {
        return 0; // 0x0A0A0
    }
    if less(free, api.far_word(menu)) {
        entry = api.far_word(numbers.at(0xFFFE)).wrapping_add(1); // 0x0A0AC
    }
    words::squeeze(api, text);
    let mut text = text;
    loop {
        let count = wrap(api, text, width); // 0x0A0C2
        api.set_far_word(texts.at(2), text.seg);
        api.set_far_word(texts, text.off);
        texts = texts.at(4);
        api.set_far_word(numbers, entry);
        numbers = numbers.at(2);
        text = text.at(count);
        if api.far_byte(text) != 0 {
            api.set_far_byte(text, 0); // 0x0A103
            text = text.at(1);
        }
        if api.far_byte(text) == 0 {
            return 1; // 0x0A118
        }
        free = free.wrapping_sub(1);
        if free.cast_signed() <= 0 {
            return 0;
        }
    }
}

/// How far under the frame's base `09B6h:05BFh` keeps a word of the
/// text, and how many bytes of one it takes.
const WORD: u16 = 0xDC;
const WORD_LIMIT: u16 = 200;

/// `09B6h:05BFh(text, width)` (`0x0A11F`–`0x0A1EE`): how many bytes of a
/// text fit a line of `width`: whole words with one blank between them.
/// A word is measured as [`words::measure`] measures it, and a blank as
/// the font's blank and the spacing. The blank behind the last word that
/// fits is not counted.
fn wrap(api: &mut dyn Engine, text: Far, width: u16) -> u16 {
    let mut at = text;
    let mut count = 0u16;
    let mut blank = false;
    let gap = spacing(api);
    let space = api.glyph_width(0x20).wrapping_add(gap); // 0x0A13B
    let buffer = api.frame_ptr(WORD);
    let mut room = width;
    loop {
        // 0x0A153
        let (taken, stored) = words::word(api, at, buffer, WORD_LIMIT);
        api.set_far_byte(buffer.at(stored), 0);
        let behind = at.at(taken);
        let (_, wide) = words::measure(api, buffer, 0xFFFF, gap);
        room = room.wrapping_sub(wide);
        if room.cast_signed() <= 0 {
            break;
        }
        at = behind;
        count = count.wrapping_add(stored);
        if api.far_byte(behind) != 0x20 {
            blank = false; // 0x0A1D4
            break;
        }
        at = at.at(1); // 0x0A1C8
        count = count.wrapping_add(1);
        blank = true;
        room = room.wrapping_sub(space);
        if room.cast_signed() <= 0 {
            break;
        }
    }
    if blank {
        count = count.wrapping_sub(1); // 0x0A1E8
    }
    count
}

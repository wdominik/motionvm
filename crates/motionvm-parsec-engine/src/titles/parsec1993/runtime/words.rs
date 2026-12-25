//! Texts taken apart and measured: routines of segment `0A51h`.
//!
//! A text is a string of bytes to its zero byte. A byte above `1Fh` is a
//! glyph. A byte of 1 names a color with the byte behind it and a byte of
//! 2 another text with the byte behind it; the byte behind either is not
//! looked at as a byte of its own. `0Ah` and `0Dh` end a line.

use super::Engine;
use super::room::pointer;
use crate::titles::parsec1993::Far;

/// `0x0A512`–`0x0A534`: how many bytes a text has before its zero byte,
/// a byte of 1 or 2 counted with the byte behind it, which may be zero.
fn length(api: &mut dyn Engine, text: Far) -> u16 {
    let mut count = 0u16;
    loop {
        match api.far_byte(text.at(count)) {
            0 => return count,
            1 | 2 => count = count.wrapping_add(2),
            _ => count = count.wrapping_add(1),
        }
    }
}

/// `0A51h:0025h(table, source, destination, limit)`
/// (`0x0A535`–`0x0A5BC`): copies a text up to its zero byte, which is not
/// copied, and stores `limit` bytes at most. A byte of 1 is copied with
/// the byte behind it, and ends the copy where fewer than two bytes of
/// the limit are left. A byte of 2 and the byte behind it are replaced
/// by the text whose far pointer that second byte numbers in `table`,
/// and end the copy where the limit has no room for that text. Returns
/// how many bytes of the source were taken and how many were stored.
pub(crate) fn expand(
    api: &mut dyn Engine,
    table: Far,
    source: Far,
    destination: Far,
    limit: u16,
) -> (u16, u16) {
    let (mut from, mut to) = (source, destination);
    let (mut taken, mut left) = (0u16, limit);
    while left != 0 {
        let byte = api.far_byte(from);
        from = from.at(1);
        match byte {
            0 => break,
            1 => {
                // 0x0A565
                if left < 2 {
                    break;
                }
                let behind = api.far_byte(from);
                from = from.at(1);
                api.set_far_byte(to, byte);
                api.set_far_byte(to.at(1), behind);
                to = to.at(2);
                taken = taken.wrapping_add(2);
                left -= 2;
            }
            2 => {
                // 0x0A574
                let number = api.far_byte(from);
                from = from.at(1);
                let text = pointer(api, table.at(u16::from(number) << 2));
                let length = length(api, text);
                if left < length {
                    break; // 0x0A5AC
                }
                for i in 0..length {
                    let b = api.far_byte(text.at(i));
                    api.set_far_byte(to.at(i), b);
                }
                to = to.at(length);
                left -= length;
                taken = taken.wrapping_add(2);
            }
            _ => {
                // 0x0A54F
                api.set_far_byte(to, byte);
                to = to.at(1);
                taken = taken.wrapping_add(1);
                left -= 1;
            }
        }
    }
    (taken, limit - left)
}

/// `0A51h:0147h(source, destination, limit)` (`0x0A657`–`0x0A6A7`):
/// copies a word of a text: the bytes up to a blank, a zero byte, `0Ah`
/// or `0Dh`, and `limit` bytes at most. A byte of 1 or 2 is copied with
/// the byte behind it, and ends the copy where fewer than two bytes of
/// the limit are left. Returns how many bytes were taken and how many
/// were stored, which is the same number.
pub(crate) fn word(api: &mut dyn Engine, source: Far, destination: Far, limit: u16) -> (u16, u16) {
    let mut count = 0u16;
    while count != limit {
        let byte = api.far_byte(source.at(count));
        match byte {
            0 | 0xA | 0xD | 0x20 => break,
            1 | 2 => {
                // 0x0A68D
                if limit - count < 2 {
                    break;
                }
                let behind = api.far_byte(source.at(count.wrapping_add(1)));
                api.set_far_byte(destination.at(count), byte);
                api.set_far_byte(destination.at(count.wrapping_add(1)), behind);
                count += 2;
            }
            _ => {
                // 0x0A671
                api.set_far_byte(destination.at(count), byte);
                count += 1;
            }
        }
    }
    (count, count)
}

/// `0A51h:0198h(text, limit, spacing)` (`0x0A6A8`–`0x0A6FE`): how many
/// bytes of a text make up its first line and how wide they are drawn.
///
/// A byte above `1Fh` counts one, and where the font has a width for it
/// (`16BCh:1062h`), that width and `spacing` are added to the sum. A
/// byte of 1 counts two with the byte behind it; any other byte ends the
/// count. `limit` bytes are counted at most: it goes down by one before
/// every byte, the first excepted, and ends the count where that leaves
/// zero. A byte of 1 takes two more off it, and is not counted where the
/// limit does not have them; the byte after it is read without the limit
/// being looked at, so that a limit those two bring to zero goes on to
/// `FFFFh`. Returns the count, and the sum less one `spacing` where a
/// width was added.
pub(crate) fn measure(api: &mut dyn Engine, text: Far, limit: u16, spacing: u16) -> (u16, u16) {
    let (mut count, mut sum, mut last) = (0u16, 0u16, 0u16);
    let mut left = limit.wrapping_add(1);
    let mut at = text;
    'limit: loop {
        left = left.wrapping_sub(1); // 0x0A6BD
        if left == 0 {
            break;
        }
        loop {
            let byte = api.far_byte(at);
            at = at.at(1);
            if byte > 0x1F {
                count = count.wrapping_add(1);
                let width = api.glyph_width(u16::from(byte)); // 0x0A6CF
                if width != 0 {
                    sum = sum.wrapping_add(width).wrapping_add(spacing);
                    last = spacing;
                }
                continue 'limit;
            }
            if byte != 1 {
                break 'limit;
            }
            at = at.at(1); // 0x0A6EB
            let (rest, short) = left.overflowing_sub(2);
            left = rest;
            if short {
                break 'limit;
            }
            count = count.wrapping_add(2);
        }
    }
    (count, sum.wrapping_sub(last))
}

/// `0A51h:01EFh(text)` (`0x0A6FF`–`0x0A774`): makes one line of a text,
/// in place. Every `0Ah` and `0Dh` becomes a blank; then the blanks at
/// the text's beginning are dropped, several blanks in a row become one,
/// and a blank at the text's end is dropped. A byte of 1 or 2 keeps the
/// byte behind it whatever that is, a zero byte too.
pub(crate) fn squeeze(api: &mut dyn Engine, text: Far) {
    if api.far_byte(text) == 0 {
        return; // 0x0A71C
    }
    let mut at = text;
    loop {
        match api.far_byte(at) {
            0 => break,
            1 | 2 => at = at.at(2), // 0x0A71E
            0xA | 0xD => {
                api.set_far_byte(at, 0x20); // 0x0A736
                at = at.at(1);
            }
            _ => at = at.at(1),
        }
    }
    let (mut from, mut to) = (text, text);
    let mut next = |api: &mut dyn Engine| {
        let byte = api.far_byte(from);
        from = from.at(1);
        byte
    };
    let mut store = |api: &mut dyn Engine, byte: u8| {
        api.set_far_byte(to, byte);
        to = to.at(1);
    };
    let mut blank = false;
    let mut byte = next(api);
    while byte == 0x20 {
        byte = next(api); // 0x0A740
    }
    loop {
        match byte {
            0 => break,
            0x20 => {
                // 0x0A75F
                store(api, byte);
                byte = next(api);
                while byte == 0x20 {
                    byte = next(api); // 0x0A769
                }
                if byte == 0 {
                    blank = true; // 0x0A76E
                    break;
                }
            }
            1 | 2 => {
                // 0x0A74B
                store(api, byte);
                let behind = next(api);
                store(api, behind);
                byte = next(api);
            }
            _ => {
                store(api, byte); // 0x0A74D
                byte = next(api);
            }
        }
    }
    // 0x0A76F: the zero byte, which takes the place of a blank at the end.
    let end = if blank { to.at(0xFFFF) } else { to };
    api.set_far_byte(end, 0);
}

/// `DS:2A40h`: the text a null pointer is printed as (`0x19573`).
const NULL_TEXT: u16 = 0x2A40;

/// `1977h:003Ch(out, format, …)` (`0x197AC`–`0x197D3`), the compiler's
/// `sprintf`, as far as the program uses it: the ten formats of the line
/// of text (`DS:02F4h`) hold characters and `%s` alone, each of which
/// takes the next far pointer. Whether the format held nothing else; at
/// anything else, and at a `%s` with no pointer left, the text ends.
pub(crate) fn format(
    api: &mut dyn Engine,
    mut out: Far,
    mut format: Far,
    first: Far,
    second: Option<Far>,
) -> bool {
    let mut texts = [Some(first), second].into_iter().flatten();
    let mut whole = true;
    loop {
        let b = api.far_byte(format);
        format = format.at(1);
        if b == 0 {
            break;
        }
        if b != b'%' {
            api.set_far_byte(out, b);
            out = out.at(1);
            continue;
        }
        let text = Some(api.far_byte(format))
            .filter(|&b| b == b's')
            .and_then(|_| texts.next());
        let Some(mut text) = text else {
            whole = false;
            break;
        };
        format = format.at(1);
        if text == Far::NULL {
            text = api.ds(NULL_TEXT); // 0x19571
        }
        loop {
            let b = api.far_byte(text);
            if b == 0 {
                break;
            }
            api.set_far_byte(out, b);
            text = text.at(1);
            out = out.at(1);
        }
    }
    api.set_far_byte(out, 0);
    whole
}

//! Effects on a surface: routines of segment `0A1Fh`.

use super::Engine;
use super::room::pointer;
use crate::titles::parsec1993::Far;

/// `0A1Fh:00F3h(x, y, width, height, descriptor)` (`0x0A2E3`–`0x0A32E`):
/// darkens a rectangle of a surface by blacking out every second pixel,
/// the even columns of its first row, the odd ones of the next and so on.
///
/// The descriptor's word `+0` is the surface's pitch and `+4` the far
/// pointer to its pixels. Nothing is cut off, and a zero height stands for
/// 65,536 rows. A width below two blacks out the first column of a row of
/// the first kind all the same, and a zero width takes each row one byte
/// further.
pub(crate) fn dim(api: &mut dyn Engine, x: u16, y: u16, width: u16, height: u16, descriptor: Far) {
    let pitch = api.far_word(descriptor);
    let pixels = pointer(api, descriptor.at(4));
    let mut at = pixels.at(x).at(pitch.wrapping_mul(y));
    let pairs = width >> 1;
    let tail = pairs == 0 || width & 1 != 0;
    let mut rows = height;
    let mut odd = false;
    loop {
        for _ in 0..pairs {
            api.set_far_byte(at.at(u16::from(odd)), 0); // 0x0A30C, 0x0A320
            at = at.at(2);
        }
        if tail {
            if !odd {
                api.set_far_byte(at, 0); // 0x0A313
            }
            at = at.at(1);
        }
        at = at.at(pitch.wrapping_sub(width));
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            break;
        }
        odd = !odd;
    }
}

/// `0A1Fh:0270h(src, dst, width)` (`0x0A460`–`0x0A4C0`) once its wait is
/// over: copies `width` bytes of each of `40h` rows, both far pointers
/// going `280h` bytes on from row to row: every second row of a surface
/// `140h` wide.
///
/// The routine waits for the screen's next retrace first (`0x0A47C`:
/// `0x0A1F0`–`0x0A203`, the same loop as `1383h:019Ah`). That wait is the
/// caller's here, which is taken apart at it. A row is then copied
/// forward in one of three ways, by the two offsets:
///
/// - one of them odd and one even (`0x0A4B1`): byte by byte;
/// - both odd (`0x0A489`): a byte, then words, then a byte where the rest
///   is odd. The width is counted down by one for that first byte before
///   the rows begin, so a zero width copies `10000h` bytes a row;
/// - both even (`0x0A49E`): words, then a byte for an odd width.
pub(crate) fn strip(api: &mut dyn Engine, src: Far, dst: Far, width: u16) {
    let gap = 0x280u16.wrapping_sub(width);
    let (mut from, mut to) = (src, dst);
    let apart = (src.off ^ dst.off) & 1 != 0;
    let odd = src.off & 1 != 0;
    for _ in 0..0x40 {
        if apart {
            for _ in 0..width {
                byte(api, &mut from, &mut to);
            }
        } else if odd {
            byte(api, &mut from, &mut to); // 0x0A48A
            words(api, &mut from, &mut to, width.wrapping_sub(1));
        } else {
            words(api, &mut from, &mut to, width);
        }
        from = from.at(gap);
        to = to.at(gap);
    }
}

/// `1383h:0224h(src_x, src_y, width, height, dst_x, dst_y)`
/// (`0x13A54`–`0x13AA6`): copies a rectangle of the selected surface, its
/// `pixels` at a pitch of `pitch`, to the screen at `A000h:0000h`.
///
/// Nothing is cut off. Of the row on the screen only the low byte counts
/// (`0x13A6F`), and a zero height stands for 65,536 rows.
pub(crate) fn copy(
    api: &mut dyn Engine,
    (pixels, pitch): (Far, u16),
    from: (u16, u16),
    (width, height): (u16, u16),
    to: (u16, u16),
) {
    let mut src = pixels.at(from.1.wrapping_mul(pitch).wrapping_add(from.0));
    let mut dst = Far {
        off: (to.1 & 0xFF).wrapping_mul(320).wrapping_add(to.0),
        seg: 0xA000,
    };
    let mut rows = height;
    loop {
        words(api, &mut src, &mut dst, width);
        dst = dst.at(320u16.wrapping_sub(width));
        src = src.at(pitch.wrapping_sub(width));
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            return;
        }
    }
}

/// One byte from `from` to `to`, both then one on (`movsb`).
fn byte(api: &mut dyn Engine, from: &mut Far, to: &mut Far) {
    let b = api.far_byte(*from);
    api.set_far_byte(*to, b);
    *from = from.at(1);
    *to = to.at(1);
}

/// `count` bytes from `from` to `to`, two at a time and then one for an odd
/// count (`shr cx, 1 ; rep movsw ; adc cx, cx ; rep movsb`): both bytes of a
/// pair are read before either is stored.
fn words(api: &mut dyn Engine, from: &mut Far, to: &mut Far, count: u16) {
    for _ in 0..count >> 1 {
        let pair = [api.far_byte(*from), api.far_byte(from.at(1))];
        api.set_far_byte(*to, pair[0]);
        api.set_far_byte(to.at(1), pair[1]);
        *from = from.at(2);
        *to = to.at(2);
    }
    if count & 1 != 0 {
        byte(api, from, to);
    }
}

/// `0A1Fh:02D1h(dst, width)` (`0x0A4C1`–`0x0A510`) once its wait is over:
/// clears `width` bytes of each of `40h` rows, the far pointer going
/// `280h` bytes on from row to row.
///
/// The routine waits for the screen's next retrace first (`0x0A4D7`), as
/// the routine of [`strip`] does; that wait is the caller's here. From an
/// odd offset a row is a byte and then the rest (`0x0A4E0`), the width
/// counted down by one for that byte before the rows begin, so a zero
/// width clears `10000h` bytes a row there.
pub(crate) fn clear_strip(api: &mut dyn Engine, dst: Far, width: u16) {
    let gap = 0x280u16.wrapping_sub(width);
    let bytes = if dst.off & 1 != 0 {
        u32::from(width.wrapping_sub(1)) + 1
    } else {
        u32::from(width)
    };
    let mut to = dst;
    for _ in 0..0x40 {
        for _ in 0..bytes {
            api.set_far_byte(to, 0);
            to = to.at(1);
        }
        to = to.at(gap);
    }
}

/// `0A1Fh:013Fh(colors, base, src, dst)` (`0x0A32F`–`0x0A38D`): an image
/// with every pixel replaced by how bright its color is, from `base` on.
///
/// `colors` are 256 colors of three bytes. A color's brightness is five
/// times its first byte, nine times its second and twice its third, each
/// taken with its sign, shifted right by 6 (`0x0A347`–`0x0A364`), and the
/// low byte of `base` is added to it. The image's two words, its width
/// and its height, are copied; then as many pixels as the low word of
/// their product says are replaced, 65,536 where that is zero. `src` and
/// `dst` may be the same image.
pub(crate) fn flatten(api: &mut dyn Engine, colors: Far, base: u16, src: Far, dst: Far) {
    let [base, _] = base.to_le_bytes();
    let mut table = [0u8; 0x100];
    let mut at = colors;
    for slot in &mut table {
        let mut part = || {
            let byte = api.far_byte(at);
            at = at.at(1);
            i16::from(byte.cast_signed()).cast_unsigned()
        };
        let (first, second, third) = (part(), part(), part());
        let sum = first
            .wrapping_add(first << 2)
            .wrapping_add(second)
            .wrapping_add(second << 3)
            .wrapping_add(third << 1);
        let [_, high] = (sum << 2).to_le_bytes();
        *slot = high.wrapping_add(base);
    }
    let (width, height) = (api.far_word(src), api.far_word(src.at(2)));
    api.set_far_word(dst, width);
    api.set_far_word(dst.at(2), height);
    let (mut from, mut to) = (src.at(4), dst.at(4));
    let mut left = width.wrapping_mul(height);
    loop {
        let pixel = api.far_byte(from);
        api.set_far_byte(to, table[usize::from(pixel)]);
        (from, to) = (from.at(1), to.at(1));
        left = left.wrapping_sub(1);
        if left == 0 {
            break;
        }
    }
}

/// `0A1Fh:019Eh(src, dst, across, down)` (`0x0A38E`–`0x0A42E`): an image
/// in blocks of `across` by `down` pixels, each filled with the mean of
/// its pixels, rounded down.
///
/// The image's two words, its width and its height, are copied. A block
/// at the right edge or the bottom is as much smaller as the image is.
/// `src` and `dst` may be the same image. A block size of zero is not
/// what the routine is called with, and is not described here.
pub(crate) fn mosaic(api: &mut dyn Engine, src: Far, dst: Far, across: u16, down: u16) {
    let (pitch, height) = (api.far_word(src), api.far_word(src.at(2)));
    api.set_far_word(dst, pitch);
    api.set_far_word(dst.at(2), height);
    let (mut from, mut to) = (src.at(4), dst.at(4));
    let below = down.wrapping_sub(1).wrapping_mul(pitch); // 0x0A3AB
    let mut rows_left = height;
    loop {
        let mut columns_left = pitch;
        loop {
            let (wide, high) = (across.min(columns_left), down.min(rows_left));
            let gap = pitch.wrapping_sub(wide);
            // 0x0A3D8–0x0A3F1: the block's sum.
            let mut sum = 0u32;
            let mut at = from;
            for _ in 0..high {
                for _ in 0..wide {
                    sum += u32::from(api.far_byte(at));
                    at = at.at(1);
                }
                at = at.at(gap);
            }
            let area = u32::from(high.wrapping_mul(wide));
            let [mean, _, _, _] = sum.checked_div(area).unwrap_or(0).to_le_bytes();
            let mut at = to;
            for _ in 0..high {
                for _ in 0..wide {
                    api.set_far_byte(at, mean);
                    at = at.at(1);
                }
                at = at.at(gap);
            }
            (from, to) = (from.at(wide), to.at(wide));
            // 0x0A40D: `sub ; ja`.
            if columns_left <= wide {
                break;
            }
            columns_left -= wide;
        }
        (from, to) = (from.at(below), to.at(below));
        if rows_left <= down {
            break;
        }
        rows_left -= down;
    }
}

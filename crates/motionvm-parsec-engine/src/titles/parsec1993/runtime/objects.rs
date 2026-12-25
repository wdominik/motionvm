//! The room's objects: routines of segment `02DBh`.

use super::Engine;
use super::room::{global, pointer};
use crate::titles::parsec1993::Far;

/// `DS:3419h`: a far pointer a bank of graphics, each to a table of far
/// pointers to sprites.
const BANKS: u16 = 0x3419;

/// `0x02E3C`–`0x02E56` and `0x02E6B`–`0x02E85`: a side of `size` pixels
/// under the scale `scale`, in 256ths: their product as a signed and an
/// unsigned number, shifted right by 8.
fn scaled(api: &mut dyn Engine, size: u16, scale: u16) -> u16 {
    let sign = if size.cast_signed() < 0 { 0xFFFF } else { 0 };
    let (low, high) = api.long_multiply((scale, 0), (size, sign));
    api.shift_right_signed(low, high, 8)
}

/// `02DBh:000Bh(rec)` (`0x02DBB`–`0x02ECE`): has an object drawn with the
/// next picture.
///
/// Sets bit `80h` of the record's byte `+2`. Unless its byte `+1` is zero
/// and bit 0 of byte `+2` is set, the tiles under the object are marked
/// (`1458h:2036h`): the rectangle of its sprite, the one the word `+0Ah`
/// numbers in the bank of byte `+8`, at the place `+4` and `+6`, each side
/// scaled where its scale (`+0Eh`, `+10h`) is neither zero nor `100h`,
/// moved by the anchor of byte `+3` (1: by half of each side; 2: by half
/// the width and the whole height; the halves shifted with their sign),
/// and one pixel more on each side.
pub(crate) fn invalidate(api: &mut dyn Engine, rec: Far) {
    let flags = api.far_byte(rec.at(2)) | 0x80;
    api.set_far_byte(rec.at(2), flags);
    if api.far_byte(rec.at(1)) == 0 && flags & 1 != 0 {
        return; // 0x02DD7
    }
    let mut x = api.far_word(rec.at(4));
    let mut y = api.far_word(rec.at(6));
    let bank = u16::from(api.far_byte(rec.at(8)));
    let table = global(api, BANKS.wrapping_add(bank << 2));
    let number = api.far_word(rec.at(0xA));
    let sprite = pointer(api, table.at(number << 2));
    let mut width = api.far_word(sprite);
    let mut height = api.far_word(sprite.at(2));
    let x_scale = api.far_word(rec.at(0xE));
    if x_scale != 0 && x_scale != 0x100 {
        width = scaled(api, width, x_scale);
    }
    let y_scale = api.far_word(rec.at(0x10));
    if y_scale != 0 && y_scale != 0x100 {
        height = scaled(api, height, y_scale);
    }
    // 0x02E88
    let half = (width.cast_signed() >> 1).cast_unsigned();
    match api.far_byte(rec.at(3)) {
        1 => {
            x = x.wrapping_sub(half);
            y = y.wrapping_sub((height.cast_signed() >> 1).cast_unsigned());
        }
        2 => {
            x = x.wrapping_sub(half);
            y = y.wrapping_sub(height);
        }
        _ => {}
    }
    api.tiles_mark(x, y, width.wrapping_add(1), height.wrapping_add(1)); // 0x02EC3
}

/// The object's frame, its byte `+9`, and how many it has, its byte `+15h`.
fn frames(api: &mut dyn Engine, rec: Far) -> (u8, u8) {
    (api.far_byte(rec.at(9)), api.far_byte(rec.at(0x15)))
}

/// `0x02F04`–`0x02F17` and its three copies: the next frame, the first
/// one behind the last. Says whether it went back to the first.
fn forward(api: &mut dyn Engine, rec: Far) -> bool {
    let (frame, count) = frames(api, rec);
    let next = frame.wrapping_add(1);
    api.set_far_byte(rec.at(9), next);
    if next >= count {
        api.set_far_byte(rec.at(9), 0);
    }
    next >= count
}

/// `02DBh:038Bh(rec, frame)` (`0x0313B`–`0x0316A`): gives an object its
/// frame: the low byte of `frame` goes to its byte `+9`, and its cel, the
/// word `+0Ah`, becomes the first one, `+0Ch`, and that byte. An object
/// whose cel changes with it is invalidated where it then stands.
pub(crate) fn frame(api: &mut dyn Engine, rec: Far, frame: u16) {
    let [number, _] = frame.to_le_bytes();
    api.set_far_byte(rec.at(9), number);
    let cel = api.far_word(rec.at(0x0C)).wrapping_add(u16::from(number));
    if api.far_word(rec.at(0x0A)) != cel {
        api.set_far_word(rec.at(0x0A), cel); // 0x0315A
        invalidate(api, rec);
    }
}

/// `02DBh:02B4h(elapsed)` (`0x03064`–`0x0313A`): lets the time go by for
/// the room's moving objects.
///
/// Nothing happens for zero. Else every object of every layer, the
/// layer's records first and then its chain, with bit 0 of byte `+2` set
/// and a movement in byte `+12h` has `elapsed` taken off its word `+16h`,
/// and one that was not above `elapsed`, signed, moves on (`0x02ECF`).
pub(crate) fn advance_all(api: &mut dyn Engine, elapsed: u16) {
    if elapsed == 0 {
        return;
    }
    let record = global(api, 0x33FD);
    let mut layer = pointer(api, record.at(0x18));
    for _ in 0..api.far_word(record.at(0xC)) {
        let mut object = pointer(api, layer.at(0xC));
        for _ in 0..api.far_word(layer.at(2)) {
            elapse(api, object, elapsed);
            object = object.at(0x20);
        }
        let mut object = pointer(api, layer.at(0x10));
        while object != Far::NULL {
            elapse(api, object, elapsed);
            object = pointer(api, object.at(0x20));
        }
        layer = layer.at(0x14);
    }
}

/// `0x030B3`–`0x030D1` and `0x030EF`–`0x0310D`: one object's share of
/// [`advance_all`].
fn elapse(api: &mut dyn Engine, rec: Far, elapsed: u16) {
    if api.far_byte(rec.at(2)) & 1 == 0 || api.far_byte(rec.at(0x12)) == 0 {
        return;
    }
    let left = api.far_word(rec.at(0x16));
    api.set_far_word(rec.at(0x16), left.wrapping_sub(elapsed));
    if left.cast_signed() <= elapsed.cast_signed() {
        advance(api, rec);
    }
}

/// `0x02ECF`–`0x03059`: moves an object on by its kind of movement, byte
/// `+12h`, until its word `+16h` is above zero again; each step adds the
/// delay of byte `+14h` to it.
///
/// 1 goes through the frames in a ring. 2 does too, but shows the frames
/// from the middle on in falling order. 3 goes a frame on or back, by a
/// delay with a random share (`1842h:002Eh`) being odd or even. 4 goes
/// through them once: back at the first it clears bit 0 of byte `+2` and
/// has the object drawn (`02DBh:000Bh`). 5 goes to the last frame and
/// clears the movement there. The cel shown, word `+0Ah`, is the first
/// cel, word `+0Ch`, plus the frame; a cel other than the one at the
/// start has the object drawn.
fn advance(api: &mut dyn Engine, rec: Far) {
    let before = api.far_word(rec.at(0xA));
    loop {
        let mut delay = u16::from(api.far_byte(rec.at(0x14)));
        let kind = api.far_byte(rec.at(0x12));
        let mut mirrored = false;
        match kind {
            1 => {
                forward(api, rec); // 0x02F01
            }
            2 => {
                forward(api, rec); // 0x02F22
                let (frame, count) = frames(api, rec);
                mirrored = frame >= count >> 1;
            }
            3 => {
                let more = api.random(0, (delay >> 1).wrapping_add(1)); // 0x02F74
                delay = delay.wrapping_add(more);
                let (frame, count) = frames(api, rec);
                if delay & 1 != 0 {
                    forward(api, rec);
                } else if frame == 0 {
                    api.set_far_byte(rec.at(9), count.wrapping_sub(1)); // 0x02FAD
                } else {
                    api.set_far_byte(rec.at(9), frame - 1);
                }
            }
            4 => {
                if forward(api, rec) {
                    let flags = api.far_byte(rec.at(2));
                    api.set_far_byte(rec.at(2), flags & 0xFE); // 0x02FDC
                    api.obj_invalidate(rec);
                }
            }
            5 => {
                let (frame, count) = frames(api, rec);
                if i16::from(frame) < i16::from(count) - 1 {
                    api.set_far_byte(rec.at(9), frame.wrapping_add(1)); // 0x03015
                } else {
                    api.set_far_byte(rec.at(0x12), 0);
                    api.set_far_byte(rec.at(9), count.wrapping_sub(1));
                }
            }
            _ => {}
        }
        if (1..=5).contains(&kind) {
            let (frame, count) = frames(api, rec);
            let first = api.far_word(rec.at(0xC));
            let cel = if mirrored {
                first
                    .wrapping_add(u16::from(count))
                    .wrapping_sub(u16::from(frame)) // 0x02F52
            } else {
                first.wrapping_add(u16::from(frame)) // 0x0301C
            };
            api.set_far_word(rec.at(0xA), cel);
        }
        let left = api.far_word(rec.at(0x16)).wrapping_add(delay); // 0x03032
        api.set_far_word(rec.at(0x16), left);
        if left.cast_signed() > 0 {
            break;
        }
    }
    if api.far_word(rec.at(0xA)) != before {
        api.obj_invalidate(rec); // 0x03051
    }
}

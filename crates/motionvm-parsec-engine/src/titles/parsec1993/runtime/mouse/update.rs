//! The pointer brought up to date: its place, the region it is in and the
//! buttons.

use super::super::Engine;
use super::super::room::{global, pointer};
use super::motion::keys;
use super::shape::{animate, select};
use super::{
    AT_X, AT_Y, BEFORE, BUTTONS, CHANGED, DOUBLE_LEFT, DOUBLE_TIME, ELAPSED, KEY_BUTTONS, KEYS,
    OFFSET, ORIGIN, ORIGIN_HIGH, PATIENCE_LEFT, PITCH, RECORD, REGION, REGIONS, SHAPE, SHAPES,
    SHIFT_X, TABLE, WAIT, WANTED, X, Y, halves, store,
};
use crate::titles::parsec1993::Far;

/// `0x1115B`–`0x11435`: brings the pointer's shape, its image and the
/// place it is drawn at up to date. `changed` is `SI`, the bits of
/// `[0188h]` its callers come with; what it returns is stored there.
///
/// - `0x1115B`: the time `[01ACh]` is taken off `[0256h]`. Where that goes
///   below zero it stays zero, and a pointer that does not have the shape
///   `40h` wants it and loses its buttons, `[0266h]`; the shape is taken
///   at once where the flags of its record, `[020Eh]`, have bit 5.
/// - `0x1118E`: a pointer that moved is looked up in the regions
///   ([`regions`]).
/// - `0x11293`: the buttons ([`buttons`]).
/// - `0x11326`: the shape's images ([`animate`]).
/// - `0x113F7`: where anything changed, the place the image is drawn at
///   ([`place`]).
pub(super) fn track(api: &mut dyn Engine, mut changed: u16) -> u16 {
    let elapsed = api.word(ELAPSED);
    let (left, out) = api.word(PATIENCE_LEFT).overflowing_sub(elapsed);
    api.set_word(PATIENCE_LEFT, left);
    if out {
        api.set_word(PATIENCE_LEFT, 0);
        if api.word(SHAPE) != WAIT {
            api.set_word(WANTED, WAIT);
            api.set_word(BUTTONS, 0);
            if api.word(SHAPES + WAIT + 8) & 0x20 != 0 {
                select(api); // 0x11185
                changed |= 4;
            }
        }
    }
    if changed & 3 != 0 {
        api.set_word(CHANGED, changed);
        regions(api);
        changed = api.word(CHANGED); // 0x1128F
    }
    changed = buttons(api, changed);
    changed = animate(api, changed);
    api.set_word(CHANGED, changed);
    if changed != 0 {
        place(api);
    }
    changed
}

/// `0x111BC`–`0x111E8` and `0x11240`–`0x1125A`: whether a region has the
/// place (`x`, `y`), by its word `+4`. All sums and comparisons are
/// unsigned words.
///
/// - Bit 0 clear: never.
/// - Bit 1 clear: where `x` is at or behind the word `+8` and before that
///   plus the word `+0Ch`, and `y` alike with the words `+0Ah` and
///   `+0Eh`.
/// - Bit 1 set (`0x11240`): where the word `+8` is not below `shifted`,
///   the column plus `[0194h]`, the words `+8` and `+0Ch` add up beyond a
///   word, the word `+0Ah` is not below `y`, and the words `+0Ah` and
///   `+0Eh` add up beyond a word. The row plus `[0196h]` is in `DI`
///   (`0x111AB`) and not read.
pub(super) fn covers(api: &mut dyn Engine, region: Far, x: u16, y: u16, shifted: u16) -> bool {
    let kind = api.far_word(region.at(4));
    let (left, top) = (api.far_word(region.at(8)), api.far_word(region.at(0xA)));
    let (width, height) = (api.far_word(region.at(0xC)), api.far_word(region.at(0xE)));
    if kind & 1 == 0 {
        false
    } else if kind & 2 == 0 {
        left <= x && left.wrapping_add(width) > x && top <= y && top.wrapping_add(height) > y
    } else {
        left >= shifted
            && left.overflowing_add(width).1
            && top >= y
            && top.overflowing_add(height).1
    }
}

/// `0x1119B`–`0x1128B`: finds the first region of the list at `[0288h]`
/// that has the pointer's place ([`covers`]) and has the pointer take its
/// shape.
///
/// Nothing happens where that is the region of `[028Ch]` already
/// (`0x1123E`). Else it is stored there, and its word `+6` names the
/// shape: the low byte, or, where the high byte is not zero and a button
/// is down (bits 0 and 1 of `[0267h]`), the high byte. The shape wanted is
/// the record of the table at `[0246h]` that number less one names, and
/// it is taken at once where its flags have bit 5; `[0188h]` gets bit 2
/// then.
///
/// Where no region has the place, `[028Ch]` is cleared. Then, and for a
/// region that names no shape (`0x11217`), a pointer whose shape is one
/// of the table's wants the shape 0, taken at once where the flags of its
/// record, `[01CEh]`, have bit 5 (`0x1126E`).
pub(super) fn regions(api: &mut dyn Engine) {
    let (x, y) = (api.word(X), api.word(Y));
    let shifted = x.wrapping_add(api.word(SHIFT_X));
    let mut region = global(api, REGIONS);
    let mut named = 0u8;
    loop {
        if region == Far::NULL {
            store(api, REGION, Far::NULL); // 0x11268
            break;
        }
        if covers(api, region, x, y, shifted) {
            if region == global(api, REGION) {
                return;
            }
            store(api, REGION, region);
            let [low, high] = api.far_word(region.at(6)).to_le_bytes();
            named = if high != 0 && api.byte(BUTTONS + 1) & 3 != 0 {
                high // 0x11219
            } else {
                low
            };
            break;
        }
        region = pointer(api, region); // 0x1125C
    }
    let at_once = if named != 0 {
        // 0x1121B
        let record = u16::from(named - 1) << 5;
        api.set_word(WANTED, record.wrapping_add(0x80));
        let table = global(api, TABLE);
        api.far_word(table.at(record).at(8)) & 0x20 != 0
    } else if api.word(SHAPE) >= 0x80 {
        api.set_word(WANTED, 0); // 0x11276
        api.word(SHAPES + 8) & 0x20 != 0
    } else {
        false
    };
    if at_once {
        select(api);
        let changed = api.byte(CHANGED);
        api.set_byte(CHANGED, changed | 4);
    }
}

/// `0x11293`–`0x11325`: follows the buttons in `[0266h]`. `changed` is
/// `SI`; `AX` is `[01ACh]` on every way here.
///
/// A button that is down in the high byte and was not in the low byte is
/// pressed (`0x112B3`). Where its bit of the bits 2 and 3 is set, the
/// press is a double one: its bit of the bits 6 and 7 is set and the bits
/// 2 and 3 are cleared. Else its bits of both the bits 2 and 3 and the
/// bits 4 and 5 are set, `[0268h]` starts at `[0264h]`, and the region of
/// `[028Ch]`, if there is one and its byte `+7` is not zero, has the
/// pointer want the shape that byte less one names in the table at
/// `[0246h]`, taken at once where its flags have bit 5.
///
/// With no button pressed and one of the bits 2 and 3 set, the time
/// `[01ACh]` is taken off `[0268h]`; below zero the low four bits are
/// cleared (`0x112A3`).
///
/// At the end the bits 0 and 1 of the low byte are cleared and the whole
/// high byte is set in it, and the high byte becomes byte `[0260h]`.
pub(super) fn buttons(api: &mut dyn Engine, mut changed: u16) -> u16 {
    let [mut state, now] = api.word(BUTTONS).to_le_bytes();
    let turned = (now ^ state) & 3;
    if now & turned == 0 {
        if state & 0xC != 0 {
            let elapsed = api.word(ELAPSED);
            let (left, out) = api.word(DOUBLE_LEFT).overflowing_sub(elapsed);
            api.set_word(DOUBLE_LEFT, left);
            if out {
                state &= 0xF0;
            }
        }
    } else {
        let pressed = (now & turned) << 2;
        if pressed & state != 0 {
            state = (state | (pressed << 4)) & 0xF3; // 0x112BD
        } else {
            state |= pressed | (pressed << 2);
            let time = api.word(DOUBLE_TIME);
            api.set_word(DOUBLE_LEFT, time);
            let region = global(api, REGION);
            let named = if region == Far::NULL {
                0
            } else {
                api.far_byte(region.at(7))
            };
            if named != 0 {
                let record = u16::from(named - 1) << 5; // 0x112EE
                api.set_word(WANTED, record.wrapping_add(0x80));
                let table = global(api, TABLE);
                if api.far_word(table.at(record).at(8)) & 0x20 != 0 {
                    select(api);
                    changed |= 4;
                }
            }
        }
    }
    state = (state & 0xFC) | now; // 0x11319
    let keys = api.byte(KEY_BUTTONS);
    api.set_word(BUTTONS, u16::from_le_bytes([state, keys]));
    changed
}

/// `0x113FF`–`0x11435`: where the image is drawn. `[0280h]` and `[0282h]`
/// are the pointer's place plus the words `+4` and `+6` of the shape's
/// record. `[0284h]`, a double word, is that row, signed, times `[0190h]`,
/// signed, plus the double word `[0198h]`, plus that column, signed.
pub(super) fn place(api: &mut dyn Engine) {
    let record = global(api, RECORD);
    let x = api.far_word(record.at(4)).wrapping_add(api.word(X));
    api.set_word(AT_X, x);
    let y = api.far_word(record.at(6)).wrapping_add(api.word(Y));
    api.set_word(AT_Y, y);
    let rows = i32::from(y.cast_signed()) * i32::from(api.word(PITCH).cast_signed());
    let origin = (u32::from(api.word(ORIGIN_HIGH)) << 16) | u32::from(api.word(ORIGIN));
    let (low, high) = halves(
        rows.cast_unsigned()
            .wrapping_add(origin)
            .wrapping_add(i32::from(x.cast_signed()).cast_unsigned()),
    );
    api.set_word(OFFSET, low);
    api.set_word(OFFSET + 2, high);
}

/// `call [0290h]` and `call [0292h]` (`0x11039`, `0x1103D`, `0x1183E`,
/// `0x11842`): two near calls through words of the data segment. `0D0Eh`
/// there is the `ret` at `0x10FCE` and `05C2h` is [`keys`]. These routines
/// store no other word there, and none is followed.
pub(super) fn before(api: &mut dyn Engine) {
    for cell in BEFORE {
        if api.word(cell) == KEYS {
            keys(api);
        }
    }
}

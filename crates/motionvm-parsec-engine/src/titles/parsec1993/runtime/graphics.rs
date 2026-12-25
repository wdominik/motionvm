//! A bank of graphics brought in: a routine of segment `0771h`.

use super::{Engine, helpers};
use crate::titles::parsec1993::Far;

/// `DS:0CB0h`: the pattern of a bank file's name, `RESOURCE\FIGUR%.DAT`
/// (`0x7742`).
const PATTERN: u16 = 0xCB0;
/// How long the path may be (`0x773A`).
const PATH_LIMIT: u16 = 0x50;
/// How far under the frame's base the descriptor lies (`0x773D`).
const DESCRIPTOR: u16 = 0x62;
/// `[3419h + 4 × bank]`: the far pointer to a loaded bank's table.
const BANKS: u16 = 0x3419;
/// `[2266h]`: the variant bank 1 was last loaded in.
const VARIANT_1: u16 = 0x2266;
/// `[2296h]`: the variant any other bank was last loaded in.
const VARIANT_OTHER: u16 = 0x2296;

/// `0771h:0003h(bank, variant)` (`0x7713`–`0x77DC`): loads a bank's file
/// and stores the far pointer to its table of parts.
///
/// A bank that is loaded is left alone for a negative variant and freed
/// first for any other (`0x7720`–`0x7736`). A negative variant stands for
/// the one the bank was last loaded in, and any other is stored as that
/// (`0x7776`–`0x779E`). The name is the pattern with the variant's low
/// byte plus `30h` where its `%` stands (`0x77A1`–`0x77A9`).
pub(crate) fn load(api: &mut dyn Engine, bank: u16, variant: u16) {
    let slot = BANKS.wrapping_add(bank.wrapping_mul(4));
    if api.word(slot) | api.word(slot.wrapping_add(2)) != 0 {
        if variant.cast_signed() < 0 {
            return;
        }
        api.graphics_free(bank); // 0x7736
    }
    let descriptor = api.frame_ptr(DESCRIPTOR);
    let pattern = api.ds(PATTERN);
    api.make_path(pattern, descriptor, PATH_LIMIT); // 0x7745
    api.set_far_word(descriptor.at(0x5B), 0); // 0x774D: [bp-7]
    api.set_far_word(descriptor.at(0x59), 0);
    api.set_far_word(descriptor.at(0x57), 0);
    api.set_far_word(descriptor.at(0x55), 0);
    let digit = helpers::find(api, descriptor, b'%'); // 0x7768
    let last = if bank == 1 { VARIANT_1 } else { VARIANT_OTHER };
    let variant = if variant.cast_signed() < 0 {
        api.word(last) // 0x7781, 0x7789
    } else {
        api.set_word(last, variant); // 0x7796, 0x779E
        variant
    };
    let [low, _] = variant.to_le_bytes();
    api.set_far_byte(digit, low.wrapping_add(b'0')); // 0x77A9
    api.load_file(descriptor); // 0x77B1
    let table = Far {
        off: api.far_word(descriptor.at(0x59)),
        seg: api.far_word(descriptor.at(0x5B)),
    };
    api.relocate_table(table); // 0x77BF
    api.set_word(slot.wrapping_add(2), table.seg); // 0x77D2
    api.set_word(slot, table.off);
}

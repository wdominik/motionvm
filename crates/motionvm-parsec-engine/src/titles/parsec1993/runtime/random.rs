//! The random numbers of segment `1842h`.
//!
//! The numbers come from a double word the segment keeps at its `000Ch`,
//! zero in the program's image.

use super::Engine;
use crate::titles::parsec1993::Far;

/// `1842h:000Ch`: the double word the numbers come from.
pub(super) fn state(api: &dyn Engine) -> Far {
    Far {
        off: 0xC,
        seg: api.segment(0x1842),
    }
}

/// `1842h:0010h(low, high)` (`0x18430`–`0x1844D`): the double word set.
/// The routine answers the one it replaces, which no caller reads.
pub(crate) fn seed(api: &mut dyn Engine, low: u16, high: u16) {
    let at = state(api);
    api.set_far_word(at, low);
    api.set_far_word(at.at(2), high);
}

/// `1842h:002Eh(lo, hi)` (`0x1844E`–`0x184A5`): a number from `lo` to
/// `hi`.
///
/// A `lo` that is not below `hi`, unsigned, is answered as it is and the
/// double word is left alone (`0x18456`). Otherwise the double word is
/// multiplied by `0019660Dh` and `36191149h` is added, 32 bits kept
/// (`0x1845B`–`0x1848C`); its high word is divided, unsigned, by
/// `hi − lo + 1`, and the remainder plus `lo` is the answer
/// (`0x18491`–`0x184A0`). The whole range, 0 to `FFFFh`, divides by zero
/// in the original and is answered with `lo` here.
pub(crate) fn random(api: &mut dyn Engine, lo: u16, hi: u16) -> u16 {
    if lo >= hi {
        return lo;
    }
    let at = state(api);
    let [a, b] = api.far_word(at).to_le_bytes();
    let [c, d] = api.far_word(at.at(2)).to_le_bytes();
    let next = u32::from_le_bytes([a, b, c, d])
        .wrapping_mul(0x0019_660D)
        .wrapping_add(0x3619_1149);
    let [a, b, c, d] = next.to_le_bytes();
    let high = u16::from_le_bytes([c, d]);
    api.set_far_word(at.at(2), high); // 0x18488
    api.set_far_word(at, u16::from_le_bytes([a, b]));
    let span = hi.wrapping_sub(lo).wrapping_add(1);
    high.checked_rem(span).unwrap_or(0).wrapping_add(lo)
}

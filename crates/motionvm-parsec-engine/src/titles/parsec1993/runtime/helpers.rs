//! The library's smallest routines: bytes filled and copied, a long
//! shifted, colors scaled and strings measured and compared.
//!
//! Each works on bytes through far pointers, as the original does, and is
//! written against the boundary's memory alone.

use crate::titles::parsec1993::{Api, Far};

/// `1872h:0004h(dst, value, n_bytes)` (`0x18724`–`0x18740`): fills
/// `n_bytes` at `dst` with the low byte of `value`.
pub(crate) fn setmem(api: &mut dyn Api, mut dst: Far, value: u16, n_bytes: u16) {
    let [low, _] = value.to_le_bytes();
    for _ in 0..n_bytes {
        api.set_far_byte(dst, low);
        dst = dst.at(1);
    }
}

/// `1872h:0022h(src, dst, n_bytes)` (`0x18742`–`0x18764`): copies forward,
/// `n_bytes / 2` words and then one more byte for an odd size, without
/// regard to overlap.
pub(crate) fn movmem(api: &mut dyn Api, mut src: Far, mut dst: Far, n_bytes: u16) {
    for _ in 0..n_bytes >> 1 {
        let w = api.far_word(src);
        api.set_far_word(dst, w);
        src = src.at(2);
        dst = dst.at(2);
    }
    if n_bytes & 1 != 0 {
        let b = api.far_byte(src);
        api.set_far_byte(dst, b);
    }
}

/// `0000h:02B1h` (`0x002B1`–`0x002CD`), the compiler's helper: the long
/// `high:low` shifted right by the low byte of `count`, the sign kept.
/// The low word and the high word of the answer.
///
/// A count below 16 shifts the two words apart and joins them
/// (`0x002B6`–`0x002C5`); from 16 on the high word becomes the low one,
/// shifted by the count less 16, and its sign the high one
/// (`0x002C6`–`0x002CD`). The processor takes a shift count modulo 32.
pub(crate) fn shift_right_signed(low: u16, high: u16, count: u16) -> (u16, u16) {
    let [count, _] = count.to_le_bytes();
    let signed = high.cast_signed();
    if count < 16 {
        let by = u32::from(count);
        let carried = if by == 0 { 0 } else { high << (16 - by) };
        return ((low >> by) | carried, (signed >> by).cast_unsigned());
    }
    let by = u32::from(count.wrapping_sub(16) & 31).min(15);
    let sign = if signed < 0 { 0xFFFF } else { 0 };
    ((signed >> by).cast_unsigned(), sign)
}

/// `0085h:002Bh(src, dst, count, factor)` (`0x0087B`–`0x008C2`): `count`
/// colors of three 6-bit values each, every value multiplied by `factor`
/// in 256ths, rounded and held at 63. A factor of 0 writes zeros
/// (`0x008BA`).
///
/// The count of bytes is a 16-bit word counted down to 0 after each
/// value (`0x008B5`), so a count of 0 with a factor runs through the
/// whole segment.
pub(crate) fn palette_scale(
    api: &mut dyn Api,
    mut src: Far,
    mut dst: Far,
    count: u16,
    factor: u16,
) {
    let mut left = count.wrapping_mul(3);
    if factor == 0 {
        for _ in 0..left {
            api.set_far_byte(dst, 0);
            dst = dst.at(1);
        }
        return;
    }
    loop {
        let product = u32::from(api.far_byte(src)) * u32::from(factor);
        src = src.at(1);
        // A product past 16 bits is held at `FFFFh` (`0x008A0`–`0x008A4`),
        // which the limit then takes to 63.
        let rounded = match u16::try_from(product) {
            Ok(p) => (p >> 8) + ((p >> 7) & 1),
            Err(_) => 0xFFFF,
        };
        let [value, _] = rounded.min(0x3F).to_le_bytes();
        api.set_far_byte(dst, value);
        dst = dst.at(1);
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `184Ah:026Ah(text)` (`0x1870A`–`0x18722`): how many bytes come before
/// the string's zero. The scan covers `FFFFh` bytes; without a zero among
/// them the answer is `FFFEh`.
pub(crate) fn string_length(api: &mut dyn Api, text: Far) -> u16 {
    scan(api, text).wrapping_sub(1)
}

/// The bytes `repne scasb` passes from `text` with `CX` at `FFFFh`: up to
/// and with the first zero, or `FFFFh` without one.
fn scan(api: &mut dyn Api, mut text: Far) -> u16 {
    for passed in 1..=0xFFFFu16 {
        if api.far_byte(text) == 0 {
            return passed;
        }
        text = text.at(1);
    }
    0xFFFF
}

/// `184Ah:0108h(first, second)` (`0x185A8`–`0x185E4`): compares as many
/// bytes as the shorter string has with its zero. 0 for two equal runs, 1
/// where the first differing byte of `first` is the higher, `FFFFh` where
/// it is the lower.
pub(crate) fn string_compare(api: &mut dyn Api, mut first: Far, mut second: Far) -> u16 {
    let run = scan(api, first).min(scan(api, second));
    for _ in 0..run {
        let (a, b) = (api.far_byte(first), api.far_byte(second));
        if a != b {
            return if a > b { 1 } else { 0xFFFF };
        }
        first = first.at(1);
        second = second.at(1);
    }
    0
}

/// `0000h:01C8h` (`0x01C8`–`0x01DE`), with one factor in `DX:AX` and the
/// other in `CX:BX`: the low double word of their product, each a low
/// word and a high one.
pub(crate) fn long_multiply(a: (u16, u16), b: (u16, u16)) -> (u16, u16) {
    let wide = |(low, high): (u16, u16)| (u32::from(high) << 16) | u32::from(low);
    let [a, b, c, d] = wide(a).wrapping_mul(wide(b)).to_le_bytes();
    (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]))
}

/// `0000h:01E2h(dividend, divisor)` (`0x01E2`–`0x028C`): the quotient of
/// two signed double words, each a low word and a high one, rounded
/// toward zero.
///
/// With the divisor's high word zero and the dividend's high word or
/// the divisor's low word zero, the low words are divided unsigned in
/// one instruction (`0x0280`) and the high word answered is zero. A
/// divisor of zero comes there with any dividend, and the instruction
/// faults: nothing is answered then. Else the sign is taken off each
/// (`0x0221`–`0x023A`), the two are divided bit by bit, and the quotient
/// is negated where one of them alone was negative (`0x026D`).
pub(crate) fn long_divide(a: (u16, u16), b: (u16, u16)) -> Option<(u16, u16)> {
    let wide = |(low, high): (u16, u16)| (u32::from(high) << 16) | u32::from(low);
    let ((ax, dx), (bx, cx)) = (a, b);
    if cx == 0 && (dx == 0 || bx == 0) {
        return Some((ax.checked_div(bx)?, 0));
    }
    let (mut dividend, mut divisor) = (wide(a), wide(b));
    let mut negative = false;
    if dividend.cast_signed() < 0 {
        dividend = dividend.wrapping_neg(); // 0x0225
        negative = true;
    }
    if divisor.cast_signed() < 0 {
        divisor = divisor.wrapping_neg(); // 0x0233
        negative = !negative;
    }
    let quotient = dividend.checked_div(divisor)?;
    let quotient = if negative {
        quotient.wrapping_neg()
    } else {
        quotient
    };
    let [a, b, c, d] = quotient.to_le_bytes();
    Some((u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d])))
}

/// `184Ah:005Ch(text, byte)` (`0x184FC`–`0x18529`): the far pointer to
/// where `byte` first stands in the string, and to the string's zero byte
/// where it does not: the second scan is over the bytes ahead of the end
/// alone (`0x18516`–`0x18518`), and a miss answers the length (`0x1851A`).
pub(crate) fn find(api: &mut dyn Api, text: Far, byte: u8) -> Far {
    let len = string_length(api, text); // 0x18502–0x18510
    let mut at = 0u16;
    while at < len && api.far_byte(text.at(at)) != byte {
        at += 1;
    }
    text.at(at)
}

/// `184Ah:00B4h(source, destination, limit)` (`0x18554`–`0x18581`): copies
/// the string with its zero byte, and no more than `limit` bytes of it
/// (`0x18575`–`0x1857B`), upward.
pub(crate) fn string_copy(api: &mut dyn Api, source: Far, destination: Far, limit: u16) {
    let whole = string_length(api, source).wrapping_add(1); // 0x18565: `not cx`
    for i in 0..whole.min(limit) {
        let b = api.far_byte(source.at(i));
        api.set_far_byte(destination.at(i), b);
    }
}

/// `184Ah:00E2h(source, destination)` (`0x18582`–`0x185A6`): copies the
/// string with its zero byte, upward; of a string without a zero byte
/// among its first `FFFFh`, those.
pub(crate) fn string_whole(api: &mut dyn Api, source: Far, destination: Far) {
    for i in 0..scan(api, source) {
        let b = api.far_byte(source.at(i));
        api.set_far_byte(destination.at(i), b);
    }
}

/// `1872h:0046h(first, second, count)` (`0x18766`–`0x18795`): how many
/// bytes the two runs have in common from their start, `count` where all
/// are the same (`0x18780`–`0x1878E`). A `count` whose negation is not
/// negative as a signed word compares that many bytes downward from the
/// two addresses instead (`0x18777`–`0x1877C`).
pub(crate) fn common(api: &mut dyn Api, first: Far, second: Far, count: u16) -> u16 {
    let negated = count.wrapping_neg();
    let (n, step) = if negated.cast_signed() < 0 {
        (count, 1u16)
    } else {
        (negated, 0xFFFF)
    };
    let mut same = 0u16;
    let mut at = 0u16;
    while same < n {
        if api.far_byte(first.at(at)) != api.far_byte(second.at(at)) {
            break;
        }
        same += 1;
        at = at.wrapping_add(step);
    }
    same
}

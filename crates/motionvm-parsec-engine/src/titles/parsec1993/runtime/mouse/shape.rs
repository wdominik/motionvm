//! The pointer's shape: the one wanted taken, and its images run through.

use super::super::Engine;
use super::super::room::{global, pointer};
use super::{
    ELAPSED, FLAGS, IMAGE, LASTING, RECORD, SEED, SHAPE, SHAPES, SHOWN, STAYS, STEP, TABLE, USUAL,
    WAIT, WANTED, halves, store,
};
use crate::titles::parsec1993::Far;

/// `0x114B8`–`0x11556`: takes the shape wanted for the pointer's.
///
/// - The pointer does not have the shape `40h`: a negative word wanted is
///   replaced by the shape it has, and nothing else happens (`0x114EA`).
///   Any other becomes the shape, and `[01BAh]` too unless it is `40h`.
/// - It has the shape `40h`: with `40h` wanted nothing happens. Any other
///   shape that is not negative is put by in `[01BAh]`, and `40h` is
///   wanted again (`0x114F7`). A negative word brings the shape of
///   `[01BAh]` back as the one wanted and the one it has (`0x114FF`).
///
/// The shape's record becomes the one at `[01C2h]`: for a shape below
/// `80h` the one that many bytes from `DS:01C6h`, else the one that many
/// less `80h` from the far pointer `[0246h]`. Its flags go to `[01B0h]`;
/// with their bit 7 clear the shape is noted in `[01BCh]`. Its first image
/// becomes the pointer's, and `[01B2h]`, `[01B4h]` and `[01B6h]` are
/// cleared.
pub(in super::super) fn select(api: &mut dyn Engine) {
    let (wanted, shape) = (api.word(WANTED), api.word(SHAPE));
    let number = if shape != WAIT {
        if wanted.cast_signed() < 0 {
            api.set_word(WANTED, shape);
            return;
        }
        api.set_word(SHAPE, wanted);
        if wanted != WAIT {
            api.set_word(USUAL, wanted); // 0x114D5
        }
        wanted
    } else if wanted == WAIT {
        return;
    } else if wanted.cast_signed() >= 0 {
        api.set_word(USUAL, wanted);
        api.set_word(WANTED, shape);
        return;
    } else {
        let usual = api.word(USUAL);
        api.set_word(WANTED, usual);
        api.set_word(SHAPE, usual);
        usual
    };
    let record = if number >= 0x80 {
        global(api, TABLE).at(number.wrapping_sub(0x80)) // 0x114DF
    } else {
        api.ds(number.wrapping_add(SHAPES)) // 0x11511
    };
    store(api, RECORD, record);
    let flags = api.far_word(record.at(8));
    api.set_word(FLAGS, flags);
    if flags & 0x80 == 0 {
        let shape = api.word(SHAPE);
        api.set_word(LASTING, shape);
    }
    let first = api.far_word(record.at(0xA));
    let images = pointer(api, record);
    let image = pointer(api, images.at(first << 2));
    store(api, IMAGE, image);
    api.set_word(STAYS, 0);
    api.set_word(SHOWN, 0);
    api.set_word(STEP, 0);
}

/// `0x1145A`–`0x11466` and `0x11490`–`0x1149C`: the next random number.
/// `[2B0Ch]` times `3E5h`, the low word plus `3F1h`, plus the high word
/// and the carry of that sum; it is stored back.
pub(super) fn shuffle(api: &mut dyn Engine) -> u16 {
    let (low, high) = halves(u32::from(api.word(SEED)) * 0x3E5);
    let (sum, carry) = low.overflowing_add(0x3F1);
    let next = sum.wrapping_add(high).wrapping_add(u16::from(carry));
    api.set_word(SEED, next);
    next
}

/// `call cs:[di+1176h]` (`0x11362`, `0x113A7`): how long the image of step
/// `step` stays, by bits 2 and 3 of the shape's flags. The table at
/// `102Ch:1176h` has `117Eh`, `1183h`, `118Ch` and `1198h`:
///
/// - 0, `0x1143E`–`0x11442`: the record's word `+0Ch`.
/// - 1, `0x11443`–`0x1144B`: the word `+10h` for the first step and the
///   word `+0Ch` for every other.
/// - 2, `0x1144C`–`0x11457`: the byte at `+10h` plus the step less one;
///   the word `+0Ch` for the first step and for one above `8000h`.
/// - 3, `0x11458`–`0x11476`: the word `+0Ch` plus what a random number
///   ([`shuffle`]) leaves when divided by the word `+10h`. Zero there is a
///   division by zero the original does not come back from; that is not
///   followed, and nothing is added here.
pub(super) fn duration(api: &mut dyn Engine, flags: u16, record: Far, step: u16) -> u16 {
    let usual = api.far_word(record.at(0xC));
    match (flags & 0xC) >> 2 {
        0 => usual,
        1 if step != 0 => usual,
        1 => api.far_word(record.at(0x10)),
        2 => {
            let before = step.wrapping_sub(1);
            if before.cast_signed() < 0 {
                usual
            } else {
                u16::from(api.far_byte(record.at(before).at(0x10)))
            }
        }
        _ => {
            let number = shuffle(api);
            let span = api.far_word(record.at(0x10));
            usual.wrapping_add(number.checked_rem(span).unwrap_or(0))
        }
    }
}

/// `call dx` (`0x113B5`): which of the shape's images step `step` shows,
/// by bits 0 and 1 of the shape's flags. The table at `102Ch:11B7h` has
/// `11F0h`, `11F1h`, `11BFh` and `11CFh`:
///
/// - 0, `0x114B0`: the step.
/// - 1, `0x114B1`–`0x114B7`: the count of steps, the record's word `+0Eh`,
///   less the step, less one.
/// - 2, `0x1147F`–`0x1148E`: the step up to half the count, and the count
///   less the step above it.
/// - 3, `0x1148F`–`0x114AF`: by a random number ([`shuffle`]). One whose
///   low byte has an even count of bits set leaves the step. Else the
///   step goes back by two, or to the count less one where that is
///   negative, and `[01B6h]` with it.
pub(super) fn order(api: &mut dyn Engine, flags: u16, record: Far, step: u16) -> u16 {
    let count = api.far_word(record.at(0xE));
    match flags & 3 {
        0 => step,
        1 => !step.wrapping_sub(count),
        2 if step <= count >> 1 => step,
        2 => count.wrapping_sub(step),
        _ => {
            let [low, _] = shuffle(api).to_le_bytes();
            if low.count_ones() & 1 == 0 {
                return step; // 0x114A2: `jp`
            }
            let mut back = step.wrapping_sub(2);
            if back.cast_signed() < 0 {
                back = count.wrapping_sub(1);
            }
            api.set_word(STEP, back);
            back
        }
    }
}

/// Where [`frames`] leaves [`animate`].
pub(super) enum Next {
    /// `0x113F7`: nothing more.
    Rest,
    /// `0x113B2`: the image of the step.
    Image,
    /// `0x1133F`: the shape wanted.
    Shape,
}

/// `0x11326`–`0x113F6`: lets the time go by for the shape's images.
/// `changed` is `SI` and gets bit 2 where the image is another.
///
/// A shape whose images are through, bit 8 of `[01B0h]`, stays as it is
/// until another is wanted. Any other has `[01ACh]` taken off `[01B2h]`,
/// and where that goes below zero goes on by steps ([`frames`]). For
/// another shape (`0x1133F`) that one is taken ([`select`]) and its first
/// image stays as long as [`duration`] says for step 0. The image is the
/// one [`order`] names for the step, `[01B6h]`: its number goes to
/// `[01B4h]` and, plus the record's word `+0Ah`, chooses the far pointer
/// in the record's table that becomes `[01BEh]` (`0x113B2`).
pub(super) fn animate(api: &mut dyn Engine, changed: u16) -> u16 {
    let mut flags = api.word(FLAGS);
    let next = if flags & 0x100 != 0 {
        if api.word(SHAPE) == api.word(WANTED) {
            Next::Rest
        } else {
            Next::Shape
        }
    } else {
        let elapsed = api.word(ELAPSED);
        let (left, out) = api.word(STAYS).overflowing_sub(elapsed);
        api.set_word(STAYS, left);
        if out { frames(api, flags) } else { Next::Rest }
    };
    if matches!(next, Next::Rest) {
        return changed;
    }
    if matches!(next, Next::Shape) {
        select(api); // 0x11342
        flags = api.word(FLAGS);
        let record = global(api, RECORD);
        let stays = duration(api, flags, record, 0);
        api.set_word(STAYS, stays);
    }
    let record = global(api, RECORD);
    let step = api.word(STEP);
    let shown = order(api, flags, record, step);
    api.set_word(SHOWN, shown);
    let number = shown.wrapping_add(api.far_word(record.at(0xA)));
    let images = pointer(api, record);
    let image = pointer(api, images.at(number << 2));
    store(api, IMAGE, image);
    changed | 4
}

/// `0x1137E`–`0x113B0` and `0x113E0`–`0x113F5`: goes on by one step after
/// the other, each adding the time its image stays ([`duration`]) to
/// `[01B2h]`, until that sum goes beyond a word. `flags` is `CX`,
/// `[01B0h]`.
///
/// A step that reaches the count of steps, the record's word `+0Eh`, is
/// the first again. Before that, where another shape is wanted, that one
/// is taken (`0x11393`). And where the images come once only, bit 4 of
/// the flags (`0x113E0`): the step is the first, bit 8 is set in
/// `[01B0h]`, and with bit 7 the shape of `[01BCh]` is wanted and taken;
/// else with bit 9 the image of the first step is shown, and else the
/// image stays.
///
/// A shape whose times are all zero never leaves this loop, here as
/// there.
pub(super) fn frames(api: &mut dyn Engine, flags: u16) -> Next {
    let record = global(api, RECORD);
    loop {
        let mut step = api.word(STEP).wrapping_add(1);
        if step >= api.far_word(record.at(0xE)) {
            if api.word(WANTED) != api.word(SHAPE) {
                return Next::Shape;
            }
            step = 0;
            if flags & 0x10 != 0 {
                api.set_word(STEP, 0);
                api.set_word(FLAGS, flags | 0x100);
                if flags & 0x80 != 0 {
                    let lasting = api.word(LASTING); // 0x113D7
                    api.set_word(WANTED, lasting);
                    return Next::Shape;
                }
                if flags & 0x200 != 0 {
                    return Next::Image;
                }
                return Next::Rest;
            }
        }
        api.set_word(STEP, step); // 0x1139D
        let stays = duration(api, flags, record, step);
        let (sum, beyond) = api.word(STAYS).overflowing_add(stays);
        api.set_word(STAYS, sum);
        if beyond {
            return Next::Image;
        }
    }
}

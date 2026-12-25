//! The pointer moved: the driver's counts and the keys that stand in for
//! it, and the time gone by.

use super::super::Engine;
use super::paint::mend;
use super::shape::select;
use super::update::{before, track};
use super::{
    AT_X, AT_Y, BUTTONS, CHANGED, DRIVER, ELAPSED, GAIN, KEY_BUTTONS, KEY_FAST, KEY_GAIN, KEY_SLOW,
    KEY_SPEEDS, LEAST_X, LEAST_Y, MOST_X, MOST_Y, MOVED_X, MOVED_Y, PATIENCE, PATIENCE_LEFT, PER_X,
    PER_Y, SHAPE, SHIFT_X, SHIFT_Y, SHIFTED_X, SHIFTED_Y, SPEED_X, SPEED_Y, WAIT, WAITED, WANTED,
    WORD_0258, X, Y, halves, keep, own, put_back, show,
};

/// What the eight keys move the pointer by, across and down, in the order
/// of their bytes from `102Ch:0456h` and their speeds from `DS:2ADCh`: the
/// `add` and `sub` of `0x1090F`–`0x10949`.
pub(super) const KEY_WAYS: [(i8, i8); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// `0x10882`–`0x1095D`: the keys' share of the pointer's motion, with
/// what the keys' interrupt keeps in this segment: at `0456h` a byte for
/// each of eight keys that is not zero while the key is down, at `045Eh`
/// and `045Fh` the same for the two keys that are buttons, at `0460h` and
/// `0461h` two keys that set the speed, and at `04C2h` whether the keys
/// move the pointer at all.
///
/// With byte `04C2h` zero, `[0260h]` is cleared and nothing else happens.
/// Else nothing happens while no time is gone by, `[01ACh]`. Else each
/// key's speed is set: all to `[025Ah]` with byte `0460h` not zero, else
/// all to `[025Ch]` with byte `0461h` not zero; else to `[025Ah]` for a
/// key that is up, and `[025Eh]` more than it was, but `[025Ch]` at most,
/// for one that is down (`0x108C1`). Then every key that is down moves
/// `[0274h]` and `[0276h]` its way ([`KEY_WAYS`]) by its speed times the
/// time, ten at most, shifted right by 8 (`0x1095E`; `0x10973` for a time
/// of one). Last the byte `[0260h]` becomes byte `045Eh` with twice byte
/// `045Fh` set in it.
pub(super) fn keys(api: &mut dyn Engine) {
    if own(api, 0x4C2) == 0 {
        api.set_word(KEY_BUTTONS, 0);
        return;
    }
    if api.word(ELAPSED) == 0 {
        return;
    }
    let (slow, fast, gain) = (api.word(KEY_SLOW), api.word(KEY_FAST), api.word(KEY_GAIN));
    let all = if own(api, 0x460) != 0 {
        Some(slow)
    } else if own(api, 0x461) != 0 {
        Some(fast)
    } else {
        None
    };
    for key in 0..8u16 {
        let cell = KEY_SPEEDS + 2 * key;
        let speed = if let Some(speed) = all {
            speed // 0x108B2
        } else if own(api, 0x456 + key) == 0 {
            slow
        } else {
            let more = api.word(cell).wrapping_add(gain);
            if more > fast { fast } else { more }
        };
        api.set_word(cell, speed);
    }
    let time = api.word(ELAPSED).min(0xA); // 0x108F0
    for (key, (across, down)) in (0u16..).zip(KEY_WAYS) {
        let by = if time == 1 {
            key_step(api, key)
        } else {
            key_stride(api, key, time)
        };
        for (cell, way) in [(MOVED_X, across), (MOVED_Y, down)] {
            let moved = api.word(cell);
            match way {
                1 => api.set_word(cell, moved.wrapping_add(by)),
                -1 => api.set_word(cell, moved.wrapping_sub(by)),
                _ => {}
            }
        }
    }
    let pressed = own(api, 0x45E) | (own(api, 0x45F) << 1);
    api.set_byte(KEY_BUTTONS, pressed);
}

/// `0x1095E`–`0x10972`: what a key moves the pointer by in `time`: zero
/// for a key that is up, else its speed times `time`, shifted right by 8.
pub(super) fn key_stride(api: &mut dyn Engine, key: u16, time: u16) -> u16 {
    if own(api, 0x456 + key) == 0 {
        return 0;
    }
    let speed = api.word(KEY_SPEEDS + 2 * key);
    let [_, b1, b2, _] = (u32::from(time) * u32::from(speed)).to_le_bytes();
    u16::from_le_bytes([b1, b2])
}

/// `0x10973`–`0x10982`: the same for a time of one: zero for a key that is
/// up, else the high byte of its speed.
pub(super) fn key_step(api: &mut dyn Engine, key: u16) -> u16 {
    if own(api, 0x456 + key) == 0 {
        return 0;
    }
    api.word(KEY_SPEEDS + 2 * key) >> 8
}

/// `0x11064`–`0x11086` and `0x1109B`–`0x110BC`: the speed of a motion.
/// The motion's size times `[026Ah]` plus half the speed before, `1000h`
/// where that is `1000h` or more. The high word of the product is doubled
/// with the carry of the sum in a word of its own (`adc dx, dx`) and
/// counts where that is not zero.
pub(super) fn speed(api: &mut dyn Engine, moved: u16, cell: u16) -> u16 {
    let size = moved.cast_signed().unsigned_abs();
    let (low, high) = halves(u32::from(size) * u32::from(api.word(GAIN)));
    let (sum, carry) = low.overflowing_add(api.word(cell) >> 1);
    let above = high.wrapping_add(high).wrapping_add(u16::from(carry));
    let speed = if above != 0 || sum >= 0x1000 {
        0x1000
    } else {
        sum
    };
    api.set_word(cell, speed);
    speed
}

/// `0x1108B`–`0x11095` and `0x110C1`–`0x110C9`: a motion under a speed in
/// 256ths: their product, both signed, shifted right by 8 and rounded up
/// from a half.
pub(super) fn sped(speed: u16, moved: u16) -> u16 {
    let product = i32::from(speed.cast_signed()) * i32::from(moved.cast_signed());
    let [low, b1, b2, _] = product.to_le_bytes();
    u16::from_le_bytes([b1, b2]).wrapping_add(u16::from(low >> 7))
}

/// `cwd ; idiv` (`0x110D8`, `0x11118`): a motion in steps of `per`, both
/// signed: the steps and what is left. A `per` of zero, and `FFFFh` for a
/// motion of `8000h`, is a division the original does not come back
/// from; that is not followed, and both count as zero here.
pub(super) fn steps(moved: u16, per: u16) -> (u16, u16) {
    let (moved, per) = (moved.cast_signed(), per.cast_signed());
    match (moved.checked_div(per), moved.checked_rem(per)) {
        (Some(steps), Some(left)) => (steps.cast_unsigned(), left.cast_unsigned()),
        _ => (0, 0),
    }
}

/// `0x110F2`–`0x11102` and `0x11131`–`0x11141`: `to`, or the word at
/// `least` where it is below that, or the word at `most` where it is
/// above that and not below the least; all signed.
pub(super) fn held(api: &dyn Engine, to: u16, least: u16, most: u16) -> u16 {
    let (least, most) = (api.word(least), api.word(most));
    if to.cast_signed() < least.cast_signed() {
        least
    } else if to.cast_signed() <= most.cast_signed() {
        to
    } else {
        most
    }
}

/// The cells of one of the two ways the pointer moves.
pub(super) struct Way {
    /// The motion not yet turned into steps.
    moved: u16,
    /// How much motion is one step.
    per: u16,
    /// The pointer's place.
    at: u16,
    /// The least and the greatest place.
    least: u16,
    /// See `least`.
    most: u16,
    /// What the place is moved by for the place at `shifted`.
    shift: u16,
    /// See `shift`.
    shifted: u16,
}

/// Down: the cells of `0x110D1`–`0x11114`.
pub(super) const DOWN: Way = Way {
    moved: MOVED_Y,
    per: PER_Y,
    at: Y,
    least: LEAST_Y,
    most: MOST_Y,
    shift: SHIFT_Y,
    shifted: SHIFTED_Y,
};

/// Across: the cells of `0x11117`–`0x11153`.
pub(super) const ACROSS: Way = Way {
    moved: MOVED_X,
    per: PER_X,
    at: X,
    least: LEAST_X,
    most: MOST_X,
    shift: SHIFT_X,
    shifted: SHIFTED_X,
};

/// `0x110D1`–`0x11114` and `0x11117`–`0x11153`: turns the motion `moved`
/// into steps of the pointer one way ([`steps`]). What is left of it is
/// stored, unless there are steps: then zero is, and the place moves by
/// the steps, held between its least and its greatest ([`held`]). The
/// place plus its shift is stored too. Says whether the place is another.
pub(super) fn walk(api: &mut dyn Engine, moved: u16, way: &Way) -> bool {
    let (by, left) = steps(moved, api.word(way.per));
    api.set_word(way.moved, left);
    let from = api.word(way.at);
    let mut to = from;
    if by != 0 {
        api.set_word(way.moved, 0);
        to = held(api, by.wrapping_add(from), way.least, way.most);
        if to != from {
            api.set_word(way.at, to);
        }
    }
    let shifted = to.wrapping_add(api.word(way.shift));
    api.set_word(way.shifted, shifted);
    to != from
}

/// `0x11039`–`0x1115A`: takes the motion and moves the pointer's place.
/// Returns `SI`: `[0188h]` with bit 0 for another column and bit 1 for
/// another row, which is stored back.
///
/// After the two calls of [`before`], with a driver, `[0186h]`, the
/// motion it has counted (function `0Bh`, across in `CX` and down in `DX`)
/// is added to `[0274h]` and `[0276h]`, and the low byte of what it
/// answers for the buttons (function 5 with `BX` zero) is set in byte
/// `[0267h]`. `BX` is not set for function `0Bh` and is passed as zero.
///
/// First down, then across: the speed is worked out ([`speed`]) and,
/// from `100h` on, the motion is put under it ([`sped`]). Then the
/// pointer moves down and then across ([`walk`]).
pub(super) fn motion(api: &mut dyn Engine) -> u16 {
    before(api);
    if api.word(DRIVER) != 0 {
        let [_, _, across, down] = api.mouse_driver(0xB, 0);
        let moved = api.word(MOVED_X).wrapping_add(across);
        api.set_word(MOVED_X, moved);
        let moved = api.word(MOVED_Y).wrapping_add(down);
        api.set_word(MOVED_Y, moved);
        let [answer, ..] = api.mouse_driver(5, 0);
        let [down, _] = answer.to_le_bytes();
        let now = api.byte(BUTTONS + 1);
        api.set_byte(BUTTONS + 1, now | down);
    }
    let mut across = api.word(MOVED_X);
    let down = api.word(MOVED_Y);
    let fast = speed(api, down, SPEED_Y);
    if fast >= 0x100 {
        let down = api.word(MOVED_Y);
        api.set_word(MOVED_Y, sped(fast, down)); // 0x1108B
    }
    let fast = speed(api, across, SPEED_X);
    if fast >= 0x100 {
        across = sped(fast, across); // 0x110C1
        api.set_word(MOVED_X, across);
    }
    let mut changed = api.word(CHANGED);
    let down = api.word(MOVED_Y);
    if walk(api, down, &DOWN) {
        changed |= 2;
    }
    if walk(api, across, &ACROSS) {
        changed |= 1;
    }
    api.set_word(CHANGED, changed);
    changed
}

/// `0x11807`–`0x11870`: starts the pointer's time and motion anew.
///
/// `[0256h]` starts again at `[0254h]`. Where it had run out, the shape
/// the pointer has is the one wanted, and for the shape `40h` a negative
/// word is wanted and taken ([`select`]): the shape before comes back.
/// `[0188h]` becomes `FFFFh`; the time waited and gone by, `[01AAh]`,
/// `[0258h]` and `[01ACh]`, the motion, `[0274h]` and `[0276h]`, and its
/// speeds, `[0270h]` and `[0272h]`, are cleared, after the two calls of
/// [`before`] between them. With a driver, `[0186h]`, the motion it has
/// counted is asked for and dropped (function `0Bh`, `BX` not set and
/// passed as zero) and the buttons are asked for (function 5 with `BX`
/// zero). Both bytes of `[0266h]` become the low byte of that answer, or
/// zero without a driver, with byte `[0260h]` set in it.
pub(super) fn renew(api: &mut dyn Engine) {
    let left = api.word(PATIENCE_LEFT);
    let patience = api.word(PATIENCE);
    api.set_word(PATIENCE_LEFT, patience);
    if left == 0 {
        let shape = api.word(SHAPE);
        if shape == WAIT {
            api.set_word(WANTED, 0xFFFF); // 0x11820
            api.set_word(CHANGED, 0xFFFF);
            select(api);
        } else {
            api.set_word(WANTED, shape);
        }
    }
    api.set_word(CHANGED, 0xFFFF);
    api.set_word(WAITED, 0);
    api.set_word(WORD_0258, 0);
    api.set_word(ELAPSED, 0);
    before(api);
    for cell in [MOVED_X, MOVED_Y, SPEED_X, SPEED_Y] {
        api.set_word(cell, 0);
    }
    let mut down = 0;
    if api.word(DRIVER) != 0 {
        api.mouse_driver(0xB, 0);
        let [answer, ..] = api.mouse_driver(5, 0);
        [down, _] = answer.to_le_bytes();
    }
    down |= api.byte(KEY_BUTTONS);
    api.set_word(BUTTONS, u16::from_le_bytes([down, down]));
}

/// `0x1033E`–`0x1034F` and `0x1100D`–`0x1101E`: draws the pointer at its
/// new place: keeps what it will cover ([`keep`]), mends the two buffers
/// where the old place, (`x`, `y`), and the new one share pixels
/// ([`mend`]), draws the image ([`show`]) and puts back what it covered at
/// the old place ([`put_back`]).
pub(super) fn redraw(api: &mut dyn Engine, x: u16, y: u16) {
    keep(api);
    mend(api, x, y);
    show(api);
    put_back(api, x, y);
}

/// `0x10FF2`–`0x11038`: moves the pointer for the time waited. `shown` is
/// the zero flag clear, which the callers come with from a test of
/// `[01A8h]`; `AX` is zero at each of them (`0x10D8F`, `0x10E76`,
/// `0x10FE2`).
///
/// `[01AAh]` is cleared and its time is the time gone by, `[01ACh]`. The
/// pointer takes the motion ([`motion`]) and is brought up to date
/// ([`track`]). A pointer that is not shown has `[01ACh]` cleared then,
/// and `[0188h]` keeps what changed (`0x11028`). One that is shown and
/// did not change keeps its time in `[01ACh]` (`0x11035`). One that did is
/// drawn anew ([`redraw`]), from the place it was drawn at before, and
/// `[0188h]` and `[01ACh]` are cleared.
pub(super) fn elapse(api: &mut dyn Engine, shown: bool) {
    let waited = api.word(WAITED);
    api.set_word(WAITED, 0);
    api.set_word(ELAPSED, waited);
    let (x, y) = (api.word(AT_X), api.word(AT_Y));
    let changed = motion(api);
    let changed = track(api, changed);
    if !shown {
        api.set_word(ELAPSED, 0);
    } else if changed != 0 {
        redraw(api, x, y);
        api.set_word(CHANGED, 0);
        api.set_word(ELAPSED, 0);
    }
}

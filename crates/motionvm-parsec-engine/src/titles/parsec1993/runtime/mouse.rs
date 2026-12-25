//! The mouse pointer: routines of segment `102Ch`.
//!
//! The pointer is the program's own: an image drawn on the screen over a
//! buffer of what it covers. The driver is asked for the motion and the
//! buttons only (`mouse_driver`), and the keys can stand in for it
//! ([`keys`](motion::keys)). The pointer's shape is one of the records at
//! `DS:01C6h` or of the table at the far pointer `[0246h]`, and can run
//! through several images; the regions of the list at `[0288h]` and the
//! buttons choose it.
//!
//! The routines the rest of the program calls are here, with the cells
//! of `DGROUP` they all work on. What they are made of is in four parts:
//! the image put on the screen and taken off it ([`paint`]), the shape and
//! its images ([`shape`]), the pointer brought up to date for where it is
//! ([`update`]), and the motion and the time that move it ([`motion`]).
//!
//! The original keeps its timer's interrupt, which calls `102Ch:0D10h`
//! ([`tick`]), out of these stretches; here nothing stands for `cli` and
//! `sti`:
//!
//! - `0x11807`–`0x1186F`, all of [`renew`] with what it calls. It leaves
//!   with the interrupts on, and so does every routine that runs it:
//!   [`move_to`], [`copy_shape`], [`resync`], and [`appear`] and
//!   [`unfreeze`] where they run it.
//! - `0x10D7B`–`0x10D9C` of [`appear`] and `0x10E64`–`0x10E83` of
//!   [`unfreeze`]: the time gone by taken and the pointer moved for it
//!   ([`elapse`]). The `sti` that ends [`renew`] ends the stretch early
//!   where that runs; the `sti` at the end of each is passed on every
//!   path, with the interrupts off before or not.
//! - `102Ch:0D10h` turns them on first of all (`0x10FD6`), and holds the
//!   pointer by `[01A8h]` instead: a routine that works on the pointer
//!   stores `FFFFh` there meanwhile, and [`tick`] leaves a pointer with
//!   bit 15 set alone.

use super::Engine;
use super::room::global;
use crate::titles::parsec1993::Far;

mod motion;
mod paint;
mod shape;
mod update;

use motion::{elapse, held, redraw, renew};
use paint::{buffer, clip, masked, plain, restore};
pub(super) use shape::select;
use update::track;

/// `[01A8h]`: the pointer's state; bit 15 holds it still.
const STATE: u16 = 0x1A8;

/// `102Ch:0B8Ah()` (`0x10E4A`–`0x10E59`): holds the pointer still. Returns
/// `8000h` where it was held already and zero else.
pub(crate) fn freeze(api: &mut dyn Engine) -> u16 {
    let state = api.word(STATE);
    api.set_word(STATE, state | 0x8000);
    state & 0x8000
}

/// `102Ch:03CAh(buffer, surface)` (`0x1068A`–`0x106C8`): saves what the
/// pointer covers on a surface.
///
/// The buffer gets the width and height of the pointer's image, the first
/// two words at the far pointer `[01BEh]`, then two zero words, then the
/// surface's bytes under that rectangle row by row, from offset `[0284h]`
/// of the surface on. A row of the surface is `[0190h]` bytes long.
pub(crate) fn save(api: &mut dyn Engine, buffer: Far, surface: Far) {
    let image = global(api, 0x1BE);
    let width = api.far_word(image);
    api.set_far_word(buffer, width);
    let height = api.far_word(image.at(2));
    api.set_far_word(buffer.at(2), height);
    api.set_far_word(buffer.at(4), 0);
    api.set_far_word(buffer.at(6), 0);
    let rest = api.word(0x190).wrapping_sub(width);
    let mut from = surface.at(api.word(0x284));
    let mut to = buffer.at(8);
    for _ in 0..height {
        for _ in 0..width {
            let b = api.far_byte(from);
            api.set_far_byte(to, b);
            from = from.at(1);
            to = to.at(1);
        }
        from = from.at(rest);
    }
}

/// The video memory's segment, which the routines that draw on the screen
/// load as it is (`mov ax, 0A000h`); it is no part of the program's image.
const SCREEN: u16 = 0xA000;
/// `[018Ch]`, `[018Eh]`: the width and the height the pointer is cut to.
const LIMIT_X: u16 = 0x18C;
/// See [`LIMIT_X`].
const LIMIT_Y: u16 = 0x18E;
/// `[0190h]`: the bytes of a row of the screen.
const PITCH: u16 = 0x190;
/// `[0198h]`: the offset of the screen's first byte.
const ORIGIN: u16 = 0x198;
/// `[024Ah]`: which of the two buffers holds what the pointer covers, 0 or
/// 4: the offset of its far pointer in the pair at `[024Ch]`.
const KEPT: u16 = 0x24A;
/// `[024Ch]`, `[0250h]`: the far pointers to the two buffers.
const BUFFERS: u16 = 0x24C;
/// `[0280h]`, `[0282h]`: where the pointer's image is drawn.
const AT_X: u16 = 0x280;
/// See [`AT_X`].
const AT_Y: u16 = 0x282;

/// `0x10678`–`0x10689`: puts back on the screen at (`[0280h]`, `[0282h]`)
/// what the present buffer holds.
pub(crate) fn uncover(api: &mut dyn Engine) {
    let kept = buffer(api, api.word(KEPT));
    let (x, y) = (api.word(AT_X), api.word(AT_Y));
    restore(api, kept, x, y);
}

/// `102Ch:0409h(image, surface)` (`0x106C9`–`0x10701`): draws an image on a
/// surface at (`[0280h]`, `[0282h]`), cut like the pointer on the screen
/// ([`clip`]), and placed by the screen's `[0198h]` and `[0190h]` from the
/// surface's far pointer on. An image whose word at `+4` is not zero
/// leaves what is there where it has zero bytes (`0x1060D`); any other is
/// copied byte for byte (`0x1064F`).
pub(crate) fn draw(api: &mut dyn Engine, image: Far, surface: Far) {
    let see_through = api.far_word(image.at(4)) != 0;
    let (x, y) = (api.word(AT_X), api.word(AT_Y));
    let Some(cut) = clip(api, image, x, y) else {
        return;
    };
    let to = surface.at(cut.to);
    if see_through {
        masked(api, &cut, to);
    } else {
        plain(api, &cut, to);
    }
}

/// `102Ch:0B02h()` (`0x10DC2`–`0x10DE9`): takes the pointer off the screen.
/// Where bit 0 of `[01A8h]` says it is shown, what it covers is put back
/// ([`uncover`]), with `[01A8h]` at `FFFFh` meanwhile. Then the state gets
/// bit 0 clear and bit 15 set. Returns the bit 0 it had.
pub(crate) fn hide(api: &mut dyn Engine) -> u16 {
    let state = api.word(STATE);
    if state & 1 != 0 {
        api.set_word(STATE, 0xFFFF);
        uncover(api);
    }
    api.set_word(STATE, (state & 0xFFFE) | 0x8000);
    state & 1
}

/// `102Ch:15B1h()` (`0x11871`–`0x11878`): time and motion start anew
/// ([`renew`]), so that a press before now is none.
pub(crate) fn renewed(api: &mut dyn Engine) {
    renew(api);
}

/// `102Ch:0B2Ah(x, y, width, height)` (`0x10DEA`–`0x10E49`): takes the
/// pointer off the screen where its image and a rectangle meet. Where they
/// do, the state gets bit 0 clear; either way it gets bit 15 set, which
/// holds the pointer until it is shown again.
pub(crate) fn hide_over(api: &mut dyn Engine, at: (u16, u16), size: (u16, u16)) {
    let state = api.word(STATE);
    if state & 1 != 0 {
        api.set_word(STATE, 0xFFFF);
        let image = global(api, IMAGE);
        let sides = [(at.0, size.0, AT_X, 0), (at.1, size.1, AT_Y, 2)];
        for (from, long, pointer, side) in sides {
            let place = api.word(pointer);
            let side = api.far_word(image.at(side));
            // 0x10E04: past the image, or ending ahead of it.
            let apart = if from >= place {
                from - place >= side
            } else {
                place - from > long
            };
            if apart {
                api.set_word(STATE, state | 0x8000);
                return;
            }
        }
        uncover(api);
    }
    api.set_word(STATE, (state & 0xFFFE) | 0x8000);
}

/// `[024Ah]` with bit 2 of its low byte turned over: the other buffer
/// (`xor bl, 4`).
fn other(api: &dyn Engine) -> u16 {
    api.word(KEPT) ^ 4
}

/// `0x10530`–`0x10575`: keeps what the pointer's image is about to cover
/// on the screen. Goes over to the other buffer, by the low byte of
/// `[024Ah]`, and fills it like [`save`] does, from offset `[0284h]` of the
/// video memory: nothing is cut to the screen's sides.
fn keep(api: &mut dyn Engine) {
    let index = other(api);
    api.set_byte(KEPT, index.to_le_bytes()[0]);
    let to = buffer(api, index);
    save(
        api,
        to,
        Far {
            off: 0,
            seg: SCREEN,
        },
    );
}

/// `0x105F8`–`0x1060C`: draws the pointer's image, the one at the far
/// pointer `[01BEh]`, on the screen at (`[0280h]`, `[0282h]`), its zero
/// bytes leaving what is there. `[01B4h]` is loaded into `BX` first and
/// not read.
fn show(api: &mut dyn Engine) {
    let image = global(api, IMAGE);
    let (x, y) = (api.word(AT_X), api.word(AT_Y));
    if let Some(cut) = clip(api, image, x, y) {
        let to = Far {
            off: cut.to,
            seg: SCREEN,
        };
        masked(api, &cut, to);
    }
}

/// `0x1063F`–`0x1064E`: puts back on the screen at (`x`, `y`) what the
/// buffer that is not the present one holds.
fn put_back(api: &mut dyn Engine, x: u16, y: u16) {
    let kept = buffer(api, other(api));
    restore(api, kept, x, y);
}

/// `[0186h]`: 1 where the mouse driver answered at the start, zero where
/// there is none.
const DRIVER: u16 = 0x186;
/// `[0188h]`: what of the pointer is other than it was drawn: bit 0 its
/// column, bit 1 its row, bit 2 its image. `FFFFh` is all of it.
pub(super) const CHANGED: u16 = 0x188;
/// `[0194h]`, `[0196h]`: what the pointer's place is moved by for the
/// place at `[027Ch]`, `[027Eh]`.
const SHIFT_X: u16 = 0x194;
/// See [`SHIFT_X`].
const SHIFT_Y: u16 = 0x196;
/// `[019Ah]`: the high word of the screen's first byte's offset, above
/// `[0198h]`.
const ORIGIN_HIGH: u16 = 0x19A;
/// `[019Ch]`, `[019Eh]`: the least column and row the pointer's place
/// takes; `[01A0h]`, `[01A2h]`: the greatest.
const LEAST_X: u16 = 0x19C;
/// See [`LEAST_X`].
const LEAST_Y: u16 = 0x19E;
/// See [`LEAST_X`].
const MOST_X: u16 = 0x1A0;
/// See [`LEAST_X`].
const MOST_Y: u16 = 0x1A2;
/// `[01AAh]`: the time gone by that the pointer has not been moved for.
const WAITED: u16 = 0x1AA;
/// `[01ACh]`: the time the pointer is being moved for.
const ELAPSED: u16 = 0x1AC;
/// `[01AEh]`: the pointer's shape. Below `80h` it is the offset of a
/// record from `DS:01C6h`, from `80h` on that plus the offset of a record
/// of the table at the far pointer `[0246h]`.
pub(super) const SHAPE: u16 = 0x1AE;
/// The shape the pointer takes when the time at `[0256h]` has run out.
pub(super) const WAIT: u16 = 0x40;
/// `[01B0h]`: the shape's flags, the word `+8` of its record: bits 0 and 1
/// the order its images come in ([`order`](shape::order)), bits 2 and 3 how long each
/// stays ([`duration`](shape::duration)), bit 4 that they come once only, bit 5 that the
/// shape is taken at once where it is wanted, bit 7 that the shape before
/// it comes back when its images are through, bit 9 that its first image
/// is shown when they are through. Bit 8 is set here when they are.
const FLAGS: u16 = 0x1B0;
/// `[01B2h]`: the time the shape's present image still stays.
const STAYS: u16 = 0x1B2;
/// `[01B4h]`: the number of the image shown, among the shape's.
const SHOWN: u16 = 0x1B4;
/// `[01B6h]`: how far the shape has come through its images.
const STEP: u16 = 0x1B6;
/// `[01B8h]`: the shape wanted. A negative word wants back the shape that
/// [`WAIT`] took the place of.
pub(super) const WANTED: u16 = 0x1B8;
/// `[01BAh]`: the last shape taken or wanted that is not [`WAIT`].
const USUAL: u16 = 0x1BA;
/// `[01BCh]`: the last shape taken whose flags have bit 7 clear.
const LASTING: u16 = 0x1BC;
/// `[01BEh]`: the far pointer to the pointer's image.
const IMAGE: u16 = 0x1BE;
/// `[01C2h]`: the far pointer to the shape's record of `20h` bytes: the
/// far pointer to a table of far pointers to images, at `+4` and `+6`
/// what the image's place is off the pointer's, at `+8` the flags, at
/// `+0Ah` the number of the first image in the table, at `+0Ch` a time,
/// at `+0Eh` the count of steps, and from `+10h` on what [`duration`](shape::duration)
/// reads by the flags.
const RECORD: u16 = 0x1C2;
/// `DS:01C6h`: the program's own four shape records.
const SHAPES: u16 = 0x1C6;
/// `[0246h]`: the far pointer to the table of shape records.
const TABLE: u16 = 0x246;
/// `[0254h]`: the time `[0256h]` starts with.
pub(super) const PATIENCE: u16 = 0x254;
/// `[0256h]`: the time left until the pointer takes the shape [`WAIT`].
pub(super) const PATIENCE_LEFT: u16 = 0x256;
/// `[0258h]`: a word that counts the time like `[01AAh]`.
const WORD_0258: u16 = 0x258;
/// `[025Ah]`: the speed a key starts with; `[025Ch]`: the greatest;
/// `[025Eh]`: what it grows by while the key is down.
const KEY_SLOW: u16 = 0x25A;
/// See [`KEY_SLOW`].
const KEY_FAST: u16 = 0x25C;
/// See [`KEY_SLOW`].
const KEY_GAIN: u16 = 0x25E;
/// `[0260h]`: the buttons the keys stand for.
const KEY_BUTTONS: u16 = 0x260;
/// `[0264h]`: the time a second press of a button counts as a double one
/// within.
const DOUBLE_TIME: u16 = 0x264;
/// `[0266h]`: the buttons. The high byte is their state as last asked,
/// bits 0 and 1 a button each. The low byte has in bits 0 and 1 the state
/// before that, in bits 2 and 3 a press that a second one can still
/// follow, in bits 4 and 5 a press and in bits 6 and 7 a double one.
pub(super) const BUTTONS: u16 = 0x266;
/// `[0268h]`: the time left for the second press.
const DOUBLE_LEFT: u16 = 0x268;
/// `[026Ah]`: what the motion's size is multiplied by for its speed.
const GAIN: u16 = 0x26A;
/// `[026Ch]`, `[026Eh]`: how much motion, across and down, is one step of
/// the pointer.
const PER_X: u16 = 0x26C;
/// See [`PER_X`].
const PER_Y: u16 = 0x26E;
/// `[0270h]`, `[0272h]`: the speed across and down, `1000h` at most.
const SPEED_X: u16 = 0x270;
/// See [`SPEED_X`].
const SPEED_Y: u16 = 0x272;
/// `[0274h]`, `[0276h]`: the motion across and down not yet turned into
/// steps.
const MOVED_X: u16 = 0x274;
/// See [`MOVED_X`].
const MOVED_Y: u16 = 0x276;
/// `[0278h]`, `[027Ah]`: the pointer's place.
pub(super) const X: u16 = 0x278;
/// See [`X`].
const Y: u16 = 0x27A;
/// `[027Ch]`, `[027Eh]`: the place plus `[0194h]` and `[0196h]`.
const SHIFTED_X: u16 = 0x27C;
/// See [`SHIFTED_X`].
const SHIFTED_Y: u16 = 0x27E;
/// `[0284h]`: the offset of the image's first byte on the screen, a
/// double word.
const OFFSET: u16 = 0x284;
/// `[0288h]`: the far pointer to the first region of the list.
const REGIONS: u16 = 0x288;
/// `[028Ch]`: the far pointer to the region the pointer is in, or null.
pub(super) const REGION: u16 = 0x28C;
/// `[0290h]`, `[0292h]`: two near routines of this segment that are
/// called before the driver is asked.
const BEFORE: [u16; 2] = [0x290, 0x292];
/// `DS:2ADCh`: the speed of each of the eight keys that move the pointer.
const KEY_SPEEDS: u16 = 0x2ADC;
/// `[2B0Ch]`: the word the shapes' random numbers come from.
const SEED: u16 = 0x2B0C;
/// The segment of these routines, for the bytes they keep in it.
pub(super) const CODE: u16 = 0x102C;
/// The offset of the `ret` at `0x10FCE`, which [`setup`] stores in both
/// words of [`BEFORE`].
const NOTHING: u16 = 0x0D0E;
/// The offset of [`keys`](motion::keys), `0x10882`.
const KEYS: u16 = 0x05C2;

/// Stores a far pointer at `DS:addr`, the offset first.
pub(super) fn store(api: &mut dyn Engine, addr: u16, p: Far) {
    api.set_word(addr, p.off);
    api.set_word(addr.wrapping_add(2), p.seg);
}

/// The two words of a double word, the low one first.
fn halves(double: u32) -> (u16, u16) {
    let [b0, b1, b2, b3] = double.to_le_bytes();
    (u16::from_le_bytes([b0, b1]), u16::from_le_bytes([b2, b3]))
}

/// A byte the routines keep in their own segment, at `102Ch:off`.
fn own(api: &mut dyn Engine, off: u16) -> u8 {
    let seg = api.segment(CODE);
    api.far_byte(Far { off, seg })
}

/// The low byte of a word.
fn low(word: u16) -> u8 {
    word.to_le_bytes()[0]
}

/// `0x102CF`–`0x102DD` and `0x102DF`–`0x102ED`: `to`, or the word at
/// `least` where that is not below it, or the word at `most` where that
/// is below it; all signed.
fn within(api: &dyn Engine, to: u16, least: u16, most: u16) -> u16 {
    let (least, most) = (api.word(least), api.word(most));
    if least.cast_signed() >= to.cast_signed() {
        least
    } else if most.cast_signed() >= to.cast_signed() {
        to
    } else {
        most
    }
}

/// `102Ch:0000h(x, y)` (`0x102C0`–`0x1037A`): puts the pointer at a place.
///
/// Time and motion start anew ([`renew`]), and the place is held between
/// (`[019Ch]`, `[019Eh]`) and (`[01A0h]`, `[01A2h]`) ([`within`]). The
/// speeds, `[0270h]` and `[0272h]`, are cleared.
///
/// A pointer that is not shown, bit 0 of `[01A8h]`, gets the place, and
/// is brought up to date as one whose column and row changed ([`track`]);
/// `[027Ch]` and `[027Eh]` stay as they are (`0x1035C`).
///
/// One that is shown has `[01A8h]` at `FFFFh` meanwhile. At the place it
/// has already, nothing more happens (`0x10356`). Else `[027Ch]` and
/// `[027Eh]` follow the place, it is brought up to date the same way and
/// drawn anew ([`redraw`]) from where it was drawn before, and `[0188h]`
/// is cleared.
pub(crate) fn move_to(api: &mut dyn Engine, x: u16, y: u16) {
    renew(api);
    let x = within(api, x, LEAST_X, MOST_X);
    let y = within(api, y, LEAST_Y, MOST_Y);
    let state = api.word(STATE);
    if state & 1 == 0 {
        api.set_word(X, x);
        api.set_word(Y, y);
        api.set_word(SPEED_X, 0);
        api.set_word(SPEED_Y, 0);
        let changed = api.word(CHANGED) | 3;
        track(api, changed);
        return;
    }
    api.set_word(STATE, 0xFFFF);
    api.set_word(SPEED_X, 0);
    api.set_word(SPEED_Y, 0);
    let was = (api.word(X), api.word(Y));
    api.set_word(X, x);
    api.set_word(Y, y);
    if was != (x, y) {
        let drawn = (api.word(AT_X), api.word(AT_Y)); // 0x10318
        let shifted = x.wrapping_add(api.word(SHIFT_X));
        api.set_word(SHIFTED_X, shifted);
        let shifted = y.wrapping_add(api.word(SHIFT_Y));
        api.set_word(SHIFTED_Y, shifted);
        let changed = api.word(CHANGED) | 3;
        track(api, changed);
        redraw(api, drawn.0, drawn.1);
        api.set_word(CHANGED, 0);
    }
    api.set_word(STATE, state);
}

/// `102Ch:0AB0h()` (`0x10D70`–`0x10DC1`): shows the pointer.
///
/// One that was held still, bit 15 of `[01A8h]`, catches up first where
/// time waited, `[01AAh]`: where twice that time is not below `[0256h]`,
/// signed, time and motion start anew ([`renew`]); and the pointer is
/// moved for the time ([`elapse`]) as one that is shown or not by bit 0
/// of `[01A8h]`. One that is not shown then is drawn: with `[01A8h]` at
/// `FFFFh` meanwhile, what it will cover is kept ([`keep`]) and its image
/// drawn ([`show`]). Then the state gets bit 15 clear and bit 0 set.
/// Returns the bit 0 it had.
pub(crate) fn appear(api: &mut dyn Engine) -> u16 {
    let mut state = api.word(STATE);
    if state & 0x8000 != 0 {
        let waited = api.word(WAITED);
        if waited != 0 {
            if (waited << 1).cast_signed() >= api.word(PATIENCE_LEFT).cast_signed() {
                renew(api); // 0x10D8C
            }
            let shown = api.byte(STATE) & 1 != 0;
            elapse(api, shown);
            state = api.word(STATE);
        }
    }
    if state & 1 == 0 {
        api.set_word(STATE, 0xFFFF);
        keep(api);
        show(api);
    }
    api.set_word(STATE, (state & 0x7FFF) | 1);
    state & 1
}

/// `102Ch:0B9Ah()` (`0x10E5A`–`0x10E92`): lets go of a pointer that was
/// held still, bit 15 of `[01A8h]`. Where time waited, `[01AAh]`, it
/// catches up: where that time is not below `[0256h]`, signed, time and
/// motion start anew ([`renew`]); and the pointer is moved for the time
/// ([`elapse`]) as one that is shown or not by bit 0 of `[01A8h]`. Bit 15
/// is cleared. Returns `8000h` where it was held and zero else.
pub(crate) fn unfreeze(api: &mut dyn Engine) -> u16 {
    let mut state = api.word(STATE);
    if state & 0x8000 != 0 {
        let waited = api.word(WAITED);
        if waited != 0 {
            if waited.cast_signed() >= api.word(PATIENCE_LEFT).cast_signed() {
                renew(api); // 0x10E73
            }
            let shown = api.byte(STATE) & 1 != 0;
            elapse(api, shown);
            state = api.word(STATE);
        }
    }
    api.set_word(STATE, state & 0x7FFF);
    state & 0x8000
}

/// `102Ch:0BE0h(from, to)` (`0x10EA0`–`0x10F34`): copies a shape's record,
/// `10h` words, and takes the shape wanted.
///
/// Time and motion start anew ([`renew`]), and `[01A8h]` is `FFFFh`
/// meanwhile. A pointer that is shown, bit 0, is taken off the screen
/// first ([`uncover`]). After the copy, where `to` is the record of the
/// pointer's shape, `[01C2h]`, the speeds, `[0270h]` and `[0272h]`, are
/// cleared and the pointer is brought up to date as one all of whose
/// three bits changed ([`track`]). Then the shape wanted is taken
/// ([`select`]), and a pointer that is shown is drawn again ([`keep`],
/// [`show`]).
pub(crate) fn copy_shape(api: &mut dyn Engine, from: Far, to: Far) {
    renew(api);
    let state = api.word(STATE);
    api.set_word(STATE, 0xFFFF);
    if state & 1 != 0 {
        uncover(api);
    }
    for word in 0..0x10u16 {
        let w = api.far_word(from.at(2 * word));
        api.set_far_word(to.at(2 * word), w);
    }
    if to == global(api, RECORD) {
        api.set_word(SPEED_X, 0);
        api.set_word(SPEED_Y, 0);
        track(api, 7);
    }
    select(api);
    if state & 1 != 0 {
        keep(api);
        show(api);
    }
    api.set_word(STATE, state);
}

/// `0x109D4`–`0x109DF`, as [`setup`] calls it, with `AX` zero and the zero
/// flag set: clears the words `102Ch:0710h` and `102Ch:0712h`.
fn words_setup(api: &mut dyn Engine) {
    let seg = api.segment(CODE);
    api.set_far_word(Far { off: 0x710, seg }, 0);
    api.set_far_word(Far { off: 0x712, seg }, 0);
}

/// `0x1079C`–`0x107C9`, the way `0x10783` goes as [`setup`] calls it, with
/// `AX` zero and the zero flag set: has the keys' interrupt taken.
///
/// Nothing happens while `[2ADAh]` is not zero. Else `FFFFh` is stored
/// there, the vector of interrupt 9 is asked for (`int 21h`, `AX` =
/// `3509h`) and kept at `102Ch:0450h`, the vector becomes `102Ch:050Ah`
/// (`AX` = `2509h`), and `[0290h]` gets `05C2h`, [`keys`](motion::keys).
fn keys_setup(api: &mut dyn Engine) {
    if api.word(0x2ADA) != 0 {
        return;
    }
    api.set_word(0x2ADA, 0xFFFF);
    let seg = api.segment(CODE);
    let before = api.interrupt_vector(9);
    api.set_far_word(Far { off: 0x450, seg }, before.off);
    api.set_far_word(Far { off: 0x452, seg }, before.seg);
    api.set_interrupt_vector(9, Far { off: 0x50A, seg });
    api.set_word(BEFORE[0], 0x5C2);
}

/// `102Ch:0C80h()` (`0x10F40`–`0x10FAD`): makes the pointer ready.
/// Returns `[0186h]`: 1 with a mouse driver and zero without.
///
/// Both words of [`BEFORE`] get `0D0Eh`, a `ret`. With a vector for
/// interrupt `33h`, the far pointer at `0000h:00CCh`, the driver is asked
/// whether it is there (function 0); one that answers anything but zero
/// has its own pointer taken off the screen (function 2) and the motion
/// it has counted asked for and dropped (function `0Bh`). `BX` is not set
/// for any of the three and is passed as zero. `[01A8h]`, `[01B6h]` and
/// `[01B8h]` are cleared, the shape wanted, 0, is taken ([`select`]), and
/// the pointer is brought up to date with `[0188h]` at `FFFFh`
/// ([`track`]).
///
/// Last the two near routines whose offsets are the words at
/// `102Bh:0000h` and `102Bh:0002h` are called, with `AX` zero and the zero
/// flag set (`0x10F9F`). The image has `04C3h` and `0714h` there. Any
/// other word is not followed.
///
/// - `04C3h` is [`keys_setup`].
/// - `0714h` is [`words_setup`].
pub(crate) fn setup(api: &mut dyn Engine) -> u16 {
    for cell in BEFORE {
        api.set_word(cell, NOTHING);
    }
    let vector = Far { off: 0xCC, seg: 0 };
    let mut driver = 0;
    if api.far_word(vector) | api.far_word(vector.at(2)) != 0 {
        let [answer, ..] = api.mouse_driver(0, 0);
        if answer != 0 {
            api.mouse_driver(2, 0);
            api.mouse_driver(0xB, 0);
            driver = 1;
        }
    }
    api.set_word(DRIVER, driver);
    api.set_word(STATE, 0);
    api.set_word(STEP, 0);
    api.set_word(WANTED, 0);
    select(api);
    api.set_word(CHANGED, 0xFFFF);
    track(api, 0xFFFF);
    let seg = api.segment(0x102B);
    for off in [0, 2] {
        match api.far_word(Far { off, seg }) {
            0x04C3 => keys_setup(api),
            0x0714 => words_setup(api),
            _ => {}
        }
    }
    api.word(DRIVER)
}

/// `102Ch:0D10h(elapsed)` (`0x10FD0`–`0x10FF1`): lets the time go by for
/// the pointer. `elapsed` is added to `[01AAh]` and to `[0258h]`. Unless
/// `[01A8h]` is negative, the pointer is moved for the time waited
/// ([`elapse`]), as one that is shown where `[01A8h]` is not zero, with
/// its bit 0 set or not.
pub(crate) fn tick(api: &mut dyn Engine, elapsed: u16) {
    for cell in [WAITED, WORD_0258] {
        let sum = api.word(cell).wrapping_add(elapsed);
        api.set_word(cell, sum);
    }
    let state = api.word(STATE);
    if state.cast_signed() >= 0 {
        elapse(api, state != 0);
    }
}

/// Whether the pointer is held still, bit 15 of `[01A8h]`.
pub(crate) fn is_held(api: &dyn Engine) -> bool {
    api.word(STATE).cast_signed() < 0
}

/// Brings the pointer to where the hand is, as a motion the driver counted
/// brings it there (`0x110E6`–`0x11114`, `0x11128`–`0x11153`): the place is
/// held between its limits, and `[0188h]` says which way it changed. Called
/// ahead of [`tick`], which then looks up the region and draws.
///
/// Says whether the pointer took it: one that is held still, bit 15 of
/// `[01A8h]`, does not move, as the driver is not asked then. [`move_to`]
/// is not this: it starts the buttons anew, and a press not yet reported
/// would be lost.
pub(crate) fn follow(api: &mut dyn Engine, x: u16, y: u16) -> bool {
    if is_held(api) {
        return false;
    }
    let mut changed = api.word(CHANGED);
    for (to, at, least, most, bit) in [(y, Y, LEAST_Y, MOST_Y, 2), (x, X, LEAST_X, MOST_X, 1)] {
        let to = held(api, to, least, most);
        if to != api.word(at) {
            api.set_word(at, to);
            changed |= bit;
        }
    }
    api.set_word(CHANGED, changed);
    true
}

/// `102Ch:1297h()` (`0x11557`–`0x11582`): has the pointer take the shape
/// it has anew. With bit 15 of `[01A8h]` set meanwhile, the shape wanted
/// is the one it has, or, for the shape `40h`, `FFFFh`, the shape before
/// it, with `[0188h]` at `FFFFh` too. That one is taken ([`select`]), and
/// time and motion start anew ([`renew`]).
pub(crate) fn resync(api: &mut dyn Engine) {
    let state = api.word(STATE);
    api.set_word(STATE, state | 0x8000);
    let mut shape = api.word(SHAPE);
    if shape == WAIT {
        shape = 0xFFFF;
        api.set_word(CHANGED, 0xFFFF);
    }
    api.set_word(WANTED, shape);
    select(api);
    renew(api);
    api.set_word(STATE, state);
}

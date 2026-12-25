//! Segment `102Ch`: the poll, `102Ch:01B0h`, and the keys it reads.
//!
//! The poll leaves what the pointer and the keys have to report in the
//! block at `DS:2AF6h`:
//!
//! - `[2AF6h]`, the event: zero for none; 1 to 3 for a double press, 5 to 7
//!   for a press and 9 to 11 for buttons held down, the buttons in bits 0
//!   and 1; `FFFFh` for a key; `000Ch` for a key of the list at the far
//!   pointer `[2AD0h]`.
//! - `[2AF8h]`, a byte: the low five bits of the BIOS's byte of the shift
//!   keys, `0040h:0017h`.
//! - `[2AF9h]`, a byte: the buttons that are down.
//! - `[2AFAh]`: the word `+10h` of the region the pointer is in, or zero;
//!   for a key the key's code ([`key`]), or for one of the list the word
//!   the list at the far pointer `[2AD4h]` has for it.
//! - `[2AFCh]` to `[2B02h]`: the pointer's place, and that place shifted,
//!   the four words from `[0278h]`.
//! - `[2B04h]`, `[2B06h]`: the place within the region, or `FFFFh` twice.
//! - `[2B08h]`: the far pointer to the region, or null.
//!
//! The keys come from a ring of `20h` words at `102Ch:06D0h` that the
//! keys' interrupt fills: `102Ch:0710h` is where the next one is read and
//! `102Ch:0712h` where the next one is written. A key is the word the BIOS
//! has for it, the character low and the scan code high.
//!
//! The original keeps the interrupts off while it takes the report and a
//! key (`0x1039C`–`0x10460`, `0x10AF1`–`0x10B01`); here nothing stands for
//! `cli` and `sti`. It leaves `0x10AD8` with the interrupts on where the
//! ring had a key.

use super::Engine;
use super::mouse::{
    BUTTONS, CHANGED, CODE, PATIENCE, PATIENCE_LEFT, REGION, SHAPE, WAIT, WANTED, X, select, store,
};
use super::room::global;
use crate::titles::parsec1993::Far;

/// `[2AF6h]`: the event.
const EVENT: u16 = 0x2AF6;
/// `[2AFAh]`: what the event is about.
const ABOUT: u16 = 0x2AFA;
/// `[2AECh]`: the near routine that ends the way the keys' interrupt goes:
/// `0543h`, the `ret` at `0x10803`, or `07BFh`, [`ring_clear`].
const KEYS_END: u16 = 0x2AEC;
/// `[2AEEh]`: the last key that has no code.
const KEY_UNKNOWN: u16 = 0x2AEE;
/// `102Ch:0454h`: where the keys' interrupt goes on with a key that does
/// not move the pointer: `053Eh`, on to the interrupt's vector as it was
/// (`0x107FE`), or `0720h`, into the ring (`0x109E0`).
const KEYS_WAY: u16 = 0x454;
/// The offset of `0x109E0`.
const INTO_RING: u16 = 0x720;
/// The offset of [`ring_clear`], `0x10A7F`.
const RING_CLEAR: u16 = 0x7BF;
/// `102Ch:0710h`: where the ring is read; `102Ch:0712h`: where it is
/// written.
const RING_READ: u16 = 0x710;
/// See [`RING_READ`].
const RING_WRITTEN: u16 = 0x712;

/// A word the routines keep in their own segment, at `102Ch:off`.
fn own(api: &dyn Engine, off: u16) -> Far {
    Far {
        off,
        seg: api.segment(CODE),
    }
}

/// `repne scasw`: which of the `count` words from `list` on is the first to
/// be `word`.
fn find_word(api: &mut dyn Engine, list: Far, count: u16, word: u16) -> Option<u16> {
    (0..count).find(|&i| api.far_word(list.at(i.wrapping_mul(2))) == word)
}

/// `repne scasb` in this segment: which of the `count` bytes from
/// `102Ch:off` on is the first to be `byte`.
fn find_byte(api: &mut dyn Engine, off: u16, count: u16, byte: u8) -> Option<u16> {
    let table = own(api, off);
    (0..count).find(|&i| api.far_byte(table.at(i)) == byte)
}

/// `0x10380`–`0x1039A`: ends the wait. A pointer that does not have the
/// shape `40h` wants the shape it has. One that does loses its buttons,
/// `[0266h]`, and with `FFFFh` wanted and in `[0188h]` takes the shape
/// before it ([`select`]).
fn wake(api: &mut dyn Engine) {
    let shape = api.word(SHAPE);
    if shape != WAIT {
        api.set_word(WANTED, shape);
        return;
    }
    api.set_word(BUTTONS, 0);
    api.set_word(WANTED, 0xFFFF);
    api.set_word(CHANGED, 0xFFFF);
    select(api);
}

/// `0x1039B`–`0x10461`: fills the block with the pointer's report.
///
/// `[0256h]` starts again at `[0254h]`, and where it had run out the wait
/// ends ([`wake`]). The four words from `[0278h]` go to `[2AFCh]` and the
/// far pointer `[028Ch]`, the region, to `[2B08h]`. With a region,
/// `[2B04h]` and `[2B06h]` are the place less the region's words `+8` and
/// `+0Ah`, the shifted place where its word `+4` has bit 1, and `[2AFAh]`
/// is its word `+10h`; without one they are `FFFFh` twice and zero.
///
/// The event is read off the low byte of `[0266h]`. A region whose word
/// `+4` has bit 3 waits for the second press: while bit 2 or 3 of the byte
/// is set, only its bits 0 and 1 count, and `[0266h]` stays as it is
/// (`0x10415`). Else both bytes of `[0266h]` keep their bits 0 and 1 alone
/// (`0x10419`). `[2AF9h]` gets bits 0 and 1. The event is, in this order:
/// with bit 3 of the region's word, the bits 6 and 7 where one is set; 4
/// with the bits 4 and 5 where one is set; with bit 2 of the region's
/// word, 8 with the bits 0 and 1 where one is set; else zero.
fn report(api: &mut dyn Engine) {
    let left = api.word(PATIENCE_LEFT);
    let patience = api.word(PATIENCE);
    api.set_word(PATIENCE_LEFT, patience);
    if left == 0 {
        wake(api);
    }
    for word in 0..4 {
        let w = api.word(X + 2 * word);
        api.set_word(0x2AFC + 2 * word, w);
    }
    let region = global(api, REGION);
    store(api, 0x2B08, region);
    let (kind, within, about) = if region == Far::NULL {
        (0, (0xFFFF, 0xFFFF), 0)
    } else {
        let kind = api.far_word(region.at(4));
        let place = if kind & 2 == 0 { X } else { X + 4 };
        let x = api.word(place).wrapping_sub(api.far_word(region.at(8)));
        let y = api
            .word(place + 2)
            .wrapping_sub(api.far_word(region.at(0xA)));
        (kind, (x, y), api.far_word(region.at(0x10)))
    };
    api.set_word(0x2B04, within.0);
    api.set_word(0x2B06, within.1);
    let mut state = api.byte(BUTTONS);
    api.set_word(ABOUT, about);
    if kind & 8 != 0 && state & 0xC != 0 {
        state &= 3;
    } else {
        let down = api.word(BUTTONS) & 0x303;
        api.set_word(BUTTONS, down);
    }
    api.set_byte(0x2AF9, state & 3);
    let event = if kind & 8 != 0 && state & 0xC0 != 0 {
        state >> 6
    } else if state & 0x30 != 0 {
        4 | ((state >> 4) & 3) // 0x1044D
    } else if kind & 4 != 0 && state & 3 != 0 {
        8 | (state & 3) // 0x10443
    } else {
        0
    };
    api.set_word(EVENT, u16::from(event));
}

/// `0x10A7F`–`0x10A89`: empties the ring.
fn ring_clear(api: &mut dyn Engine) {
    let read = own(api, RING_READ);
    api.set_far_word(read, 0);
    let written = own(api, RING_WRITTEN);
    api.set_far_word(written, 0);
}

/// `cmp cs:[0454h], 0720h` with `0x10A61`–`0x10A72` (`0x10A73`,
/// `0x10AD8`): has the keys' interrupt put its keys into the ring. Where
/// it does not yet, the near routine `[2AECh]` is called, `[2AECh]`
/// becomes `07BFh` and `102Ch:0454h` becomes `0720h`. `0543h` in `[2AECh]`
/// is a `ret` and `07BFh` is [`ring_clear`]; the routines of this segment
/// store no other word there, and none is followed.
fn ring_begin(api: &mut dyn Engine) {
    let way = own(api, KEYS_WAY);
    if api.far_word(way) == INTO_RING {
        return;
    }
    if api.word(KEYS_END) == RING_CLEAR {
        ring_clear(api);
    }
    api.set_word(KEYS_END, RING_CLEAR);
    api.set_far_word(way, INTO_RING);
}

/// `0x10AD8`–`0x10B02`: takes the next key out of the ring, or zero where
/// it has none. The place read goes on by two, and of its low byte the
/// bits 1 to 5 alone stay (`and bl, 3Eh`).
fn ring_next(api: &mut dyn Engine) -> u16 {
    ring_begin(api);
    let read = own(api, RING_READ);
    let at = api.far_word(read);
    let written = own(api, RING_WRITTEN);
    if api.far_word(written) == at {
        return 0;
    }
    let ring = own(api, 0x6D0);
    let key = api.far_word(ring.at(at));
    let [low, high] = at.wrapping_add(2).to_le_bytes();
    api.set_far_word(read, u16::from_le_bytes([low & 0x3E, high]));
    key
}

/// `0x10BEC`–`0x10C46`: the code of a key without a character, by its scan
/// code. `key` is the key as the ring has it.
///
/// - `0Fh`, `52h` and `53h` are `0106h` to `0108h`, and `72h` is `090Ch`.
/// - `3Bh` to `44h` are `0301h` to `030Ah` (`0x10C36`).
/// - `54h` to `71h`, counted from `54h`: the tens plus 4 in the high byte
///   and the ones plus 1 in the low byte (`0x10C3B`).
/// - Any other is looked up in the `32h` bytes at `102Ch:0850h`: one of the
///   first `24h` is `0800h` plus its place, a later one `0200h` plus its
///   place less `24h`. One that is not there is kept in `[2AEEh]`, and the
///   code is `0A00h` (`0x10BE3`).
fn key_plain(api: &mut dyn Engine, key: u16, scan: u8) -> u16 {
    match scan {
        0x0F => 0x106,
        0x52 => 0x107,
        0x53 => 0x108,
        0x72 => 0x90C,
        0x3B..=0x44 => 0x300 | u16::from(scan - 0x3A),
        0x54..=0x71 => {
            let n = scan - 0x54;
            u16::from_le_bytes([n % 10 + 1, n / 10 + 4])
        }
        _ => match find_byte(api, 0x850, 0x32, scan) {
            Some(place) if place >= 0x24 => 0x200 | (place - 0x24),
            Some(place) => 0x800 | place,
            None => {
                api.set_word(KEY_UNKNOWN, key);
                0xA00
            }
        },
    }
}

/// `0x10B51`–`0x10BEB`: the code of the next key, or zero without one
/// ([`ring_next`]).
///
/// - A key that is among the `[2AF0h]` words at the far pointer `[2AF2h]`,
///   where that is not null: its place there, with `0Bh` added to the high
///   byte (`0x10B7B`).
/// - A key without a character: [`key_plain`].
/// - A character below `20h` (`0x10B9F`): `0100h` to `0103h` for the keys
///   `011Bh`, `1C0Dh`, `1C0Ah` and `0E08h`, `0105h` for `0F09h`, and for any
///   other `0700h` plus the character less one.
/// - A character above `20h` with a scan code from `37h` on (`0x10BC9`):
///   from `54h` on the key is kept in `[2AEEh]` and the code is `0A00h`.
///   Below that the code is `0900h` plus the character's place among the
///   `0Fh` bytes at `102Ch:0882h`; one that is not there counts as the
///   last.
/// - The key `0E7Fh` is `0104h`. Any other is its character.
fn key(api: &mut dyn Engine) -> u16 {
    let key = ring_next(api);
    if key == 0 {
        return 0;
    }
    let count = api.word(0x2AF0);
    let list = global(api, 0x2AF2);
    if count != 0
        && list != Far::NULL
        && let Some(place) = find_word(api, list, count, key)
    {
        let [low, high] = (place.wrapping_mul(2) >> 1).to_le_bytes();
        return u16::from_le_bytes([low, high.wrapping_add(0xB)]);
    }
    let [character, scan] = key.to_le_bytes();
    if character == 0 {
        return key_plain(api, key, scan);
    }
    if character < 0x20 {
        return match key {
            0x011B => 0x100,
            0x1C0D => 0x101,
            0x1C0A => 0x102,
            0x0E08 => 0x103,
            0x0F09 => 0x105,
            _ => 0x700 | u16::from(character - 1),
        };
    }
    if character == 0x20 || scan < 0x37 {
        return if key == 0x0E7F {
            0x104 // 0x10BC3
        } else {
            u16::from(character)
        };
    }
    if scan >= 0x54 {
        api.set_word(KEY_UNKNOWN, key);
        return 0xA00;
    }
    0x900 | find_byte(api, 0x882, 0xF, character).unwrap_or(0xE)
}

/// `102Ch:01B0h()` (`0x10470`–`0x104CA`): the poll. Returns the far
/// pointer `DS:2AF6h` in `DX:AX`, which its callers here do not read.
///
/// The block gets the pointer's report ([`report`]) and `[2AF8h]` the low
/// five bits of the byte `0040h:0017h`. With no event, or with buttons
/// held down for one (8 to 11), a key is taken ([`key`]): the event
/// becomes `FFFFh` and `[2AFAh]` the key's code. Where that code is among
/// the `[2AD8h]` words at the far pointer `[2AD0h]`, the event is `000Ch`
/// and `[2AFAh]` the word of the same place at the far pointer `[2AD4h]`.
pub(crate) fn poll(api: &mut dyn Engine) {
    report(api);
    let shift = api.far_byte(Far {
        off: 0x17,
        seg: 0x40,
    });
    api.set_byte(0x2AF8, shift & 0x1F);
    let [event, _] = api.word(EVENT).to_le_bytes();
    if api.word(EVENT) != 0 && event & 0xFC != 8 {
        return;
    }
    let mut about = key(api);
    if about == 0 {
        return;
    }
    api.set_word(EVENT, 0xFFFF);
    let count = api.word(0x2AD8);
    if count != 0 {
        let list = global(api, 0x2AD0);
        if let Some(place) = find_word(api, list, count, about) {
            api.set_word(EVENT, 0xC);
            let words = global(api, 0x2AD4);
            about = api.far_word(words.at(place.wrapping_mul(2)));
        }
    }
    api.set_word(ABOUT, about);
}

/// `102Ch:050Ah` (`0x107CA`–`0x107FD`): the interrupt of the keys, with
/// `code` the byte the keyboard's port `60h` has: the scan code, bit 7 set
/// for a key let go.
///
/// Where the byte at `102Ch:04C2h` is not zero, a key below `60h` that has
/// a place in the table at `0462h` ([`keys_list`]) stands in for the mouse:
/// its byte among those from `0456h` on becomes 1 when it goes down and 0
/// when it comes up, and nobody else hears of it. Any other goes on where
/// `102Ch:0454h` says: into the ring ([`into_ring`]) or straight to the
/// handler the interrupt had before, at `102Ch:0450h` (`0x107FE`).
pub(crate) fn interrupt(api: &mut dyn Engine, code: u8) {
    let switch = own(api, 0x4C2);
    let scan = code & 0x7F;
    if api.far_byte(switch) != 0 && scan < 0x60 {
        let place = own(api, 0x462 + u16::from(scan));
        if let Some(key) = api.far_byte(place).checked_sub(1) {
            let down = own(api, 0x456 + u16::from(key));
            api.set_far_byte(down, u8::from(code & 0x80 == 0)); // 0x107EB
            return;
        }
    }
    let way = own(api, KEYS_WAY);
    if api.far_word(way) == INTO_RING {
        into_ring(api, code);
    } else {
        api.keys_before();
    }
}

/// `102Ch:0720h` (`0x109E0`–`0x10A60`): the keys' interrupt where the keys
/// go into the ring.
///
/// The byte `E1h` is dropped, and so are the scan codes `45h` and `46h`
/// with the control key down and `53h` with the control and the alternate
/// key down (`0040h:0017h`): the keys that would stop the machine. For any
/// other the handler before is called, and what it left in the BIOS's
/// buffer, from the word `0040h:001Ah` on up to `0040h:001Ch`, goes over
/// into the ring. Each word is written before the ring is looked at for
/// room: where the next place is the one that is read, `102Ch:0712h`
/// stays, but the words after it are still written on from there.
fn into_ring(api: &mut dyn Engine, code: u8) {
    let bios = |off: u16| Far { off, seg: 0x40 };
    let shift = api.far_byte(bios(0x17));
    let stops = match code {
        0xE1 => true,
        0x45 | 0x46 => shift & 4 != 0,
        0x53 => shift & 0xC == 0xC,
        _ => false,
    };
    if stops {
        return;
    }
    api.keys_before();
    let ring = own(api, 0x6D0);
    let (read, written) = (own(api, RING_READ), own(api, RING_WRITTEN));
    let mut to = api.far_word(written);
    let mut from = api.far_word(bios(0x1A));
    while from != api.far_word(bios(0x1C)) {
        let key = api.far_word(bios(from)); // 0x10A2E
        api.set_far_word(ring.at(to), key);
        to = to.wrapping_add(2) & 0x3E;
        if api.far_word(read) != to {
            api.set_far_word(written, to);
        }
        from = from.wrapping_add(2);
        if from >= api.far_word(bios(0x82)) {
            from = api.far_word(bios(0x80));
        }
        api.set_far_word(bios(0x1A), from);
    }
}

/// `102Ch:099Dh()` (`0x10C5D`–`0x10C60`, `0x10A73`–`0x10A89`): drops the
/// keys not yet read: has the keys go into the ring ([`ring_begin`]) and
/// empties it ([`ring_clear`]).
pub(crate) fn flush(api: &mut dyn Engine) {
    ring_begin(api);
    ring_clear(api);
}

/// `102Ch:0590h(on)` (`0x10850`–`0x10881`) for 0 and 1: whether the keys
/// that stand in for the mouse do so, the byte at `102Ch:04C2h`. Turned
/// off, the twelve bytes from `0456h` on say that none of them is down.
pub(crate) fn steer(api: &mut dyn Engine, on: bool) {
    let switch = own(api, 0x4C2);
    api.set_far_byte(switch, u8::from(on));
    if !on {
        for key in 0..12 {
            let down = own(api, 0x456 + key);
            api.set_far_byte(down, 0); // 0x10878
        }
    }
}

/// `102Ch:055Fh(list)` (`0x1081F`–`0x1084F`): takes the keys that stand
/// in for the mouse. The `60h` bytes from `102Ch:0462h` on, a byte a scan
/// code, are cleared; then each of the list's twelve bytes that is not
/// above `60h` gets its place in the list there, from 1 on.
pub(crate) fn keys_list(api: &mut dyn Engine, list: Far) {
    for scan in 0..0x60 {
        let at = own(api, 0x462 + scan);
        api.set_far_byte(at, 0);
    }
    for place in 1..=12u8 {
        let scan = api.far_byte(list.at(u16::from(place) - 1));
        if scan <= 0x60 {
            let at = own(api, 0x462 + u16::from(scan));
            api.set_far_byte(at, place); // 0x10843
        }
    }
}

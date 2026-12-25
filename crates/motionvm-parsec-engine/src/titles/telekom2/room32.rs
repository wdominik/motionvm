//! Slot 32 of the table at `DS:250Ch`, `0F9Dh:0009h`: a dialogue on a
//! cleared picture, after which the program goes on in room 20.
//!
//! Re-expressed from `0xF9D9`–`0xFBAF` against [`Api`] alone. The routine
//! is no room: it loads no room file and calls none of the routines the
//! rooms share. It stores the room and the entry word it goes on with at
//! its start (`0xFA22`, `0xFA28`) and loops for as long as the dialogue's
//! step answers other than 0. Slot 33 is built of the same stretches,
//! which are the functions here that it shares.

use super::logic::{
    ENTRY, RESULT, ROOM, STATE_33BF, STATE_33C1, VARIANT, WALKER, keep, kept, load_far,
};
use super::room31::BLOCK_21F8;
use crate::titles::parsec1993::logic::{no_callback, no_head};
use crate::titles::parsec1993::{Api, Far, Logic};

/// `[2E7Ch]`:`[2E7Eh]`: the far pointer to a surface's header, which
/// `0xFA2E`, `0xFB0D`, `0xFBF9`, `0xFCB2` and `0x0628` load. The header's
/// first two words are stored as 320 and 200, and its far pointer at `+4`
/// as the address eight bytes on from the header.
const SURFACE: u16 = 0x2E7C;
/// `[2E42h]`: the tick count, zeroed at `0xFABA` and `0xFC79` and taken
/// out at `0xFAC8`–`0xFAD0` and `0xFC87`–`0xFC8F`.
const TICKS: u16 = 0x2E42;
/// `DS:29F6h`: a table of bytes, which `0xFAAB` indexes by `[33BFh]` for
/// the dialogue's number.
const TABLE_29F6: u16 = 0x29F6;
/// Locals 0 and 1, which stand for `[bp-4]`:`[bp-2]`: the far pointer
/// `085Dh:0028h` answers (`0xFA89`–`0xFA8C`, `0xFC54`–`0xFC57`).
const SONG: usize = 0;
/// Local 2, which stands for the routine's SI: 1 from `0xFAC0` and
/// `0xFC7F` on, and then the last answer of `04B4h:090Ah` (`0xFADB`,
/// `0xFC9A`).
const ACTIVE: usize = 2;
/// How far under the frame's base the ten bytes of [`BLOCK_21F8`] are
/// kept (`lea ax, [bp-0Eh]` at `0xF9F2`, `0xFB82`, `0xFBBD`, `0xFD13`).
const SAVED: u16 = 14;

/// The routine's parts as the runner takes a table entry.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: no_head,
    frame,
    leave,
    callback: no_callback,
};

/// `0xF9D9`–`0xFAC0`. Calls `044Eh:0008h`, stores 220 and 120 in the
/// words at `+4` and `+6` of the figure's walker record (`0xF9E3`,
/// `0xF9E9`), does as [`prepare`] with room 20 and entry 3, and starts the
/// dialogue whose number the byte of [`TABLE_29F6`] at `[33BFh]` gives, at
/// 100 and 10 (`0xFAA0`–`0xFAB2`).
fn enter(api: &mut dyn Api) {
    api.panel_register(); // 0xF9DE
    api.set_word(WALKER + 4, 220); // 0xF9E3
    api.set_word(WALKER + 6, 120);
    prepare(api, 1, 20, 3);
    let index = u16::from(api.byte(STATE_33BF)); // 0xFAA4
    api.dialogue_at(u16::from(api.byte(TABLE_29F6 + index)), 100, 10); // 0xFAB2
    begin(api);
}

/// `0xFA2E`–`0xFA51`, and the same at `0xFB0D`–`0xFB30`, `0xFBF9`–`0xFC1C`,
/// `0xFCB2`–`0xFCD5` and `0x0628`–`0x064B`. Stores 320 and 200 in the
/// first two words of the header at [`SURFACE`] and the address eight
/// bytes on from the header in its `+4`:`+6`, and hands the header to
/// `1383h:029Ch`. The pointer's words are loaded again for the address
/// (`0xFA3D`, `0xFA40`), and the call gets the segment loaded then with
/// the offset loaded first, which is still in BX.
pub(super) fn select(api: &mut dyn Api) {
    let header = load_far(api, SURFACE);
    api.set_far_word(header, 320);
    api.set_far_word(header.at(2), 200);
    let pixels = load_far(api, SURFACE).at(8);
    api.set_far_word(header.at(6), pixels.seg);
    api.set_far_word(header.at(4), pixels.off);
    api.surface_select(Far {
        off: header.off,
        seg: pixels.seg,
    });
}

/// [`select`], and the rectangle of 320 by 128 at 0, 0 filled with color 0
/// (`0xFA59`–`0xFA65`, `0xFB38`–`0xFB44`, `0xFC24`–`0xFC30`,
/// `0xFCDD`–`0xFCE9`).
fn clear(api: &mut dyn Api) {
    select(api);
    api.rect_fill(0, 0, 320, 128, 0);
}

/// `0xF9EF`–`0xFA9B`, and the same at `0xFBBA`–`0xFC66` with other
/// constants. Copies the ten bytes of [`BLOCK_21F8`] into the frame and
/// stores 100, 7, 2 and 800 in the block's first four words. Hands
/// `enabled` to `04B4h:0643h`, stores `room` and `entry` as the room and
/// the entry word the program goes on with, clears the picture, refreshes
/// the panel, polls the input once between `102Ch:0B9Ah` and
/// `102Ch:0AB0h`, asks `085Dh:0028h` for song 10 and starts it, and calls
/// `1458h:1FC4h`.
pub(super) fn prepare(api: &mut dyn Api, enabled: u16, room: u16, entry: u16) {
    api.movmem(api.ds(BLOCK_21F8), api.frame_ptr(SAVED), 10); // 0xF9FA, 0xFBC5
    api.set_word(BLOCK_21F8, 100);
    api.set_word(BLOCK_21F8 + 2, 7);
    api.set_word(BLOCK_21F8 + 4, 2);
    api.set_word(BLOCK_21F8 + 6, 800);
    api.dialogue_setup(enabled); // 0xFA1C, 0xFBE7
    api.set_word(ROOM, room);
    api.set_word(ENTRY, entry);
    clear(api);
    api.panel_refresh(); // 0xFA6D, 0xFC38
    api.pointer_unfreeze();
    api.input_poll();
    api.pointer_show();
    let song = api.song_lookup(10); // 0xFA83, 0xFC4E
    keep(api, SONG, song);
    api.song_start(song, 0xFFFF);
    api.tiles_set(); // 0xFA9B, 0xFC66
}

/// `0xFABA`–`0xFAC0` and `0xFC79`–`0xFC7F`: the tick count zeroed and
/// SI at 1.
pub(super) fn begin(api: &mut dyn Api) {
    api.set_word(TICKS, 0);
    api.set_local(ACTIVE, 1);
}

/// `0xFAC3`–`0xFADB` and `0xFC82`–`0xFC9A`. Polls the input. Ticks other
/// than 0 are taken out of [`TICKS`] and handed to `04B4h:090Ah`, whose
/// answer goes to SI: `true`. With no ticks SI keeps its value: `false`.
pub(super) fn tick(api: &mut dyn Api) -> bool {
    api.input_poll(); // 0xFAC3, 0xFC82
    let elapsed = api.word(TICKS);
    if elapsed == 0 {
        return false;
    }
    api.set_word(TICKS, api.word(TICKS).wrapping_sub(elapsed));
    let active = api.dialogue_tick(elapsed); // 0xFAD5, 0xFC94
    api.set_local(ACTIVE, active);
    true
}

/// One turn of the loop, `0xFAC3`–`0xFB64`. After a step of the dialogue,
/// a `[2202h]` other than 0 hands 12 to `044Eh:0479h`, stores 1 in
/// `[33C1h]` and zeroes the word (`0xFADD`–`0xFAF1`).
fn frame(api: &mut dyn Api) -> bool {
    if tick(api) && api.word(RESULT) != 0 {
        api.inv_take(12); // 0xFAE6
        api.set_byte(STATE_33C1, 1);
        api.set_word(RESULT, 0);
    }
    draw(api)
}

/// `0xFAF7`–`0xFB64` and `0xFC9C`–`0xFD09`. Where `1458h:20C1h` answers
/// other than 0 for the rectangle of 320 by 128 at 0, 0, the picture is
/// cleared again. Then the dialogue's text is painted, the panel
/// refreshed, and the tiles presented and cleared. The loop goes on while
/// SI is not 0.
pub(super) fn draw(api: &mut dyn Api) -> bool {
    if api.tiles_test(0, 0, 320, 128) != 0 {
        clear(api); // 0xFB0D, 0xFCB2
    }
    api.dialogue_paint(); // 0xFB4C, 0xFCF1
    api.panel_refresh();
    api.present_tiles();
    api.tiles_clear();
    api.local(ACTIVE) != 0
}

/// `0xFB67`–`0xFBAF`. A variant word of 2 or more, unsigned, frees cel
/// bank 1 and loses 2 (`0xFB67`–`0xFB76`); then as [`finish`].
fn leave(api: &mut dyn Api) {
    if api.word(VARIANT) >= 2 {
        api.graphics_free(1); // 0xFB70
        api.set_word(VARIANT, api.word(VARIANT).wrapping_sub(2));
    }
    finish(api);
}

/// `0xFB7B`–`0xFBAD` and `0xFD0C`–`0xFD3E`. Copies the ten bytes back to
/// [`BLOCK_21F8`], hands `FE0Ch` to `00B2h:082Dh` and the song's pointer,
/// where it is not null, to `187Ah:0840h`.
pub(super) fn finish(api: &mut dyn Api) {
    api.movmem(api.frame_ptr(SAVED), api.ds(BLOCK_21F8), 10); // 0xFB86, 0xFD17
    api.song_fade(0xFE0C);
    let song = kept(api, SONG);
    if song != Far::NULL {
        api.heap_release(song); // 0xFBA5, 0xFD36
    }
}

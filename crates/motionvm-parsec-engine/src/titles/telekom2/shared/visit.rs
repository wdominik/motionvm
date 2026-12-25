//! Four routines of segment `05C7h` that the rooms call 28 times each.
//!
//! Re-expressed from `05C7h:0009h` (image `0x5C79`–`0x5CAE`), `05C7h:003Fh`
//! (`0x5CAF`–`0x5D3A`), `05C7h:00D5h` (`0x5D45`–`0x5D8E`) and
//! `05C7h:0157h` (`0x5DC7`–`0x5ED1`) against [`Api`] alone. All four end in
//! `retf`, and the rooms call them far.

use super::logic::{
    self, FIRST, HERE, MODE, PENDING, ROOM, ROOM_ROWS, SECOND, STATUS, STEP, VERB, WALKER,
    load_far, store_far,
};
use super::{FIRST_NAME, NODE_2000, SECOND_NAME, TICKS, WORD_2EF6, WORD_2EFA};
use crate::titles::parsec1993::{Api, Far};

/// `[21F6h]`: less 2, the second argument of `0771h:0003h`
/// (`0x5C80`–`0x5C89`).
const WORD_21F6: u16 = 0x21F6;
/// `[3409h]`:`[340Bh]`: the far pointer `0x28CB`–`0x28CF` stores and
/// `0x5CF1`–`0x5CFB` hands to `00B2h:071Fh` with −1.
const FAR_3409: u16 = 0x3409;
/// `[006Fh]`: shifted right by 6 and taken off the value in DX
/// (`0x5D14`–`0x5D1A`).
const WORD_006F: u16 = 0x006F;
/// `DS:2EFCh`: a word a room. `0x5D1E`–`0x5D30` stores the value of
/// `0x5D03`–`0x5D1C` in the room's word where the word is below it,
/// unsigned.
const ROOM_MAXIMA: u16 = 0x2EFC;

/// `05C7h:0009h` (`0x5C79`–`0x5CAE`). For a room word below 17, signed,
/// calls `0771h:0003h` with 1 and `[21F6h]` less 2. Then calls
/// `0251h:000Eh` with the room word, and `0251h:04FEh` with the room's row
/// of 32 bytes at `DS:2FA6h`.
pub(super) fn visit_setup(api: &mut dyn Api) {
    if api.word(ROOM).cast_signed() < 17 {
        api.graphics_load(1, api.word(WORD_21F6).wrapping_sub(2)); // 0x5C80
    }
    api.room_load(api.word(ROOM)); // 0x5C91
    api.objs_restore_state(api.ds(ROOM_ROWS.wrapping_add(api.word(ROOM) << 5))); // 0x5C9B
}

/// `05C7h:003Fh` as far as its effect (`0x5CAF`–`0x5CD8`). Calls
/// `03F1h:01E6h`, `044Eh:004Ah` and `102Ch:0B02h`; then `0795h:0B53h` for
/// a room word of 26 to 30 and `0795h:039Fh` for any other.
///
/// The original's routine goes on to `0x5D3A` in one. The effect it calls
/// here waits while it plays, and nothing else of the program runs
/// meanwhile; so the routine is taken apart at that call, and
/// [`visit_entered`] is the rest of it, run once the effect has played.
pub(super) fn visit_finish_entry(api: &mut dyn Api) {
    /// Rooms 26 to 30: the room word less 26 indexes the jump
    /// table at `0x5D3B`, whose five entries are all `0x5CD1`.
    const TABLE_5D3B: &[u16] = &[26, 27, 28, 29, 30];
    api.room_redraw(); // 0x5CAF
    api.panel_refresh();
    api.pointer_hide();
    if TABLE_5D3B.contains(&api.word(ROOM)) {
        api.entry_wipe(); // 0x5CD1
    } else {
        api.entry_transition(); // 0x5CD8
    }
}

/// The rest of `05C7h:003Fh` (`0x5CDD`–`0x5D3A`), after its effect. Calls
/// `102Ch:0B9Ah`, `102Ch:099Dh`, `102Ch:01B0h` and `102Ch:0AB0h`; and
/// `00B2h:071Fh` with the far pointer at `[3409h]` and −1. After the
/// stores of `0x5D03`–`0x5D30` in the room's word at `DS:2EFCh`, the last
/// store zeroes `[2E42h]`.
pub(super) fn visit_entered(api: &mut dyn Api) {
    api.pointer_unfreeze(); // 0x5CDD
    api.key_flush();
    api.input_poll();
    api.pointer_show();
    api.song_start(load_far(api, FAR_3409), 0xFFFF); // 0x5CF1
    // The answer of `187Ah:0870h`, shifted right by 10, and `[006Fh]`,
    // shifted right by 6, come off 639; the value goes to the room's word
    // where the word is below it.
    let (low, high) = api.heap_available(); // 0x5D03
    let free = api.shift_right_signed(low, high, 10);
    let used = 639_u16
        .wrapping_sub(free)
        .wrapping_sub(api.word(WORD_006F) >> 6);
    let slot = ROOM_MAXIMA.wrapping_add(api.word(ROOM) << 1);
    if api.word(slot) < used {
        api.set_word(slot, used); // 0x5D30
    }
    api.set_word(TICKS, 0); // 0x5D34
}

/// `05C7h:00D5h` as far as its effect (`0x5D45`–`0x5D83`). Calls
/// `102Ch:0B02h` and then, for a `[2F9Ch]` of 26 to 30, `00B2h:082Dh` with
/// 2000 and `0795h:0C0Ch` (`0x5D5D`–`0x5D66`); for any other,
/// `00B2h:082Dh` with 2000 and `0795h:0212h` with the answer of
/// `1842h:002Eh` to 1 and 6 (`0x5D6D`–`0x5D83`).
///
/// The original's routine goes on in one: both paths end in
/// `00B2h:087Eh` (`0x5D89`). The effect it calls here waits while it
/// plays, and nothing else of the program runs meanwhile; so the routine
/// is taken apart at that call, and [`visit_left`] is the rest of it, run
/// once the effect has played.
pub(super) fn visit_leave(api: &mut dyn Api) {
    /// Rooms 26 to 30: `[2F9Ch]` less 26 indexes the jump
    /// table at `0x5D8F`, whose five entries are all `0x5D5D`.
    const TABLE_5D8F: &[u16] = &[26, 27, 28, 29, 30];
    api.pointer_hide(); // 0x5D45
    let listed = TABLE_5D8F.contains(&api.word(HERE));
    api.song_fade(2000); // 0x5D5D, 0x5D6D
    if listed {
        api.exit_wipe(); // 0x5D66
    } else {
        let effect = api.random(1, 6); // 0x5D76
        api.exit_transition(effect);
    }
}

/// The rest of `05C7h:00D5h` (`0x5D89`–`0x5D8E`), after its effect:
/// `00B2h:087Eh`.
pub(super) fn visit_left(api: &mut dyn Api) {
    api.song_stop(); // 0x5D89
}

/// `05C7h:0157h(room, entry)` (`0x5DC7`–`0x5ED1`). After the stores of
/// `0x5DCF`–`0x5E20` it calls `044Eh:0008h` (`0x5E26`). For an `entry`
/// above 0 it asks `03F1h:0433h` for the object with that id
/// (`0x5E2F`–`0x5E63`) and, with `[2EF6h]` not 0, `0316h:0A54h` for node
/// `entry` + 2000 (`0x5E6B`–`0x5E9F`); for an `entry` of −1, `0x5EAB`
/// follows. Last, `[2EF6h]` goes to `04B4h:0643h` (`0x5EC5`).
pub(super) fn visit_enter(api: &mut dyn Api, room: u16, entry: u16) {
    // 0 in `[2EFAh]`; 1 in `[2EF6h]` for a `room` below 17, signed, and 0
    // for any other; 0 in the step, the pending node and the mode; −1 in
    // the verb and both operands; null in both name pointers; and bit 0 of
    // `[3392h]` set.
    api.set_word(WORD_2EFA, 0); // 0x5DCF
    api.set_word(WORD_2EF6, u16::from(room.cast_signed() < 17)); // 0x5DE2
    api.set_word(STEP, 0);
    api.set_word(PENDING, 0);
    api.set_word(VERB, 0xFFFF);
    api.set_word(FIRST, 0xFFFF);
    api.set_word(SECOND, 0xFFFF);
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x5E03
    api.set_word(MODE, 0);
    store_far(api, FIRST_NAME, Far::NULL); // 0x5E0E
    store_far(api, SECOND_NAME, Far::NULL); // 0x5E1A
    api.panel_register(); // 0x5E26
    if entry.cast_signed() > 0 {
        let rec = api.obj_find(entry); // 0x5E30
        // One that is found has bit 0 of its `+2` set for an `entry` below
        // 9 and cleared for 9 to 14, and goes to `02DBh:000Bh`.
        if rec != Far::NULL {
            if entry.cast_signed() < 9 {
                logic::set_flag(api, rec); // 0x5E49
            } else if entry.cast_signed() < 15 {
                logic::clear_flag(api, rec); // 0x5E58
            }
            api.obj_invalidate(rec); // 0x5E63
        }
        if api.word(WORD_2EF6) != 0 {
            // An answer other than 0 is followed by `0316h:051Ch` for node
            // `entry`, and 0 by `0316h:0A54h` for node `entry`.
            let walker = api.ds(WALKER);
            if api.walker_snap(walker, entry.wrapping_add(NODE_2000), 0xFFFF) != 0 {
                api.walker_walk_to(walker, entry, 0xFFFF); // 0x5E91
            } else {
                api.walker_snap(walker, entry, 0xFFFF); // 0x5E9F
            }
        }
    } else if entry == 0xFFFF && api.word(WORD_2EF6) != 0 {
        // `0316h:0D28h`, with `[2EF6h]` not 0.
        api.walker_restore(api.ds(WALKER)); // 0x5EBB
    }
    api.dialogue_setup(api.word(WORD_2EF6)); // 0x5EC5
}

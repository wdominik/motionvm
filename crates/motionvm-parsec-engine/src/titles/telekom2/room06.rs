//! Room 6.
//!
//! Re-expressed from the handler at `0BFAh:00ACh` (image `0xC04C`–`0xC503`),
//! the routine it calls near, `0xC504`–`0xC56E`, and the routine it hands
//! the engine for object 99, `0BFAh:000Dh` (`0xBFAD`–`0xC041`, with its
//! table at `0xC042`), against [`Api`] alone.
//!
//! State: `[33B6h]` is tested on verb 7 with the operands 0 and 34: at 0 it
//! becomes 1 (`0xC155`) and dialogue 11 is begun, at 1 dialogue 12 is
//! begun, at 2 it becomes 3 (`0xC1F7`). While it is 3, mode 0 and mode 5
//! make it `FFh` (`0xC3F1`) among the stores of `0xC3C6`–`0xC481`.
//! `[33B7h]` becomes 7 when item 17 is taken out of the inventory
//! (`0xC25D`) and `FFh` at rest, before items 17 and 22 are put in
//! (`0xC48F`); verb 7 with the operands 17 and 33 and verb 3 on operand 33
//! pick their lines by it (`0xC231`–`0xC288`, `0xC337`). `[33ADh]` picks
//! the line once `[33B7h]` is below 3 and odd (`0xC299`–`0xC2B9`); a
//! `[33ADh]` below 3 is made 1 there (`0xC2AC`). `[338Ah]` is cleared, and
//! the verb made −1 behind it, at `0xC00E` and at `0xC322`.

use super::logic::{
    EFFECT_13, ENTRY, FIRST, HERE, MODE, PENDING, POSE, RESULT, ROOM, SAMPLE_2, SAMPLE_4, SAMPLE_8,
    SECOND, STATE_33AD, STATE_33B6, STATE_33B7, STATUS, STEP, VERB, WALKER, clear_flag, exit_to,
    flagged, install, leave_through, load_far, reply, set_flag, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0BFA;
/// The room's routine, in that segment.
const ROUTINE: u16 = 0x000D;
/// The segment of the room's lines: `1A94h:0000h` "Der Kopierer sollte …",
/// `003Ah` "Mehr als einen …", `0079h` "Im Display erscheint: KEIN PAPIER" and
/// `009Fh` "Im Display erscheint: KEIN TONER" (both with bytes `01h` around
/// the last two words), `00C4h` "Es fehlt immer …", `0113h` "Vorher muß ich
/// …", `013Bh` "Wo habe ich …", `0188h` "Der Kopierer ist einsatzbereit.",
/// `01A8h` "Ich sollte ihn …", `01DDh` "Wenn ich den S.T.Ö.R.-Brief... …",
/// `0261h` "Mal sehen, ... …" and `02A0h` "Oh! Da war …".
const LINES: u16 = 0x1A94;
/// `[38F2h]`:`[38F4h]` holds the pointer to object 99 (`0xC06C`).
const RECORD_99: u16 = 0x38F2;
/// `[3902h]`:`[3904h]` holds the pointer to object 134 (`0xC08C`).
const RECORD_134: u16 = 0x3902;
/// `[38FEh]`:`[3900h]` holds the pointer to object 108 (`0xC09B`).
const RECORD_108: u16 = 0x38FE;
/// `[38F6h]`:`[38F8h]` holds the pointer to object 107 (`0xC0AA`).
const RECORD_107: u16 = 0x38F6;
/// `[38FAh]`:`[38FCh]` holds the pointer to object 98 (`0xC0B9`).
const RECORD_98: u16 = 0x38FA;
/// `[38EEh]`:`[38F0h]` holds the pointer to object 133 (`0xC0C9`).
const RECORD_133: u16 = 0x38EE;
/// `[38EAh]`:`[38ECh]` holds the pointer to object 1 (`0xC0D8`).
const RECORD_1: u16 = 0x38EA;
/// `22h`, which the handler compares the second operand with (`0xC144`):
/// what an id of 134 comes as.
const OPERAND_134: u16 = 34;
/// `21h`, which the handler compares the second operand (`0xC219`) and the
/// first (`0xC304`) with: what an id of 133 comes as.
const OPERAND_133: u16 = 33;
/// Item 16, which the handler asks the inventory for (`0xC2CA`).
const ITEM_16: u16 = 16;
/// Item 17: the first operand of verb 7 is compared with it (`0xC139`), it
/// is taken out of the inventory at `0xC262` and put in at `0xC494`.
const ITEM_17: u16 = 17;
/// Item 22, which is put in the inventory at `0xC49C`.
const ITEM_22: u16 = 22;
/// `[2F5Ch]`:`[2F5Eh]`: entry 1 of the table of samples at `DS:2F58h`,
/// which code 5 of object 99's routine names beside effect 6
/// (`0xC02E`–`0xC038`).
const SAMPLE_1: u16 = 0x2F5C;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// The routine the handler calls near at `0xC0DF` and at `0xC47E`,
/// `0xC504` to `0xC56E`. It does nothing while bit 0 of object 134 is set.
/// Else node 1000 is blocked while bit 0 of object 107 is set and opened
/// while it is clear, node 1001 the same by object 108, and node 1002 is
/// blocked.
fn update_nodes(api: &mut dyn Api) {
    let rec = load_far(api, RECORD_134);
    if flagged(api, rec) {
        return; // 0xC50D
    }
    let walker = api.ds(WALKER);
    let rec = load_far(api, RECORD_107);
    if flagged(api, rec) {
        api.node_block(walker, 1000); // 0xC51A
    } else {
        api.node_open(walker, 1000); // 0xC528
    }
    let rec = load_far(api, RECORD_108);
    if flagged(api, rec) {
        api.node_block(walker, 1001); // 0xC542
    } else {
        api.node_open(walker, 1001); // 0xC550
    }
    api.node_block(walker, 1002); // 0xC55F
}

/// Everything before the frame loop, `0xC04C` to `0xC0E2`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xC04C
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    let rec = api.obj_find(99); // 0xC066
    store_far(api, RECORD_99, rec);
    install(api, rec, SEGMENT, ROUTINE);
    for (id, addr) in [
        (134, RECORD_134),
        (108, RECORD_108),
        (107, RECORD_107),
        (98, RECORD_98),
        (133, RECORD_133),
        (1, RECORD_1),
    ] {
        let rec = api.obj_find(id);
        store_far(api, addr, rec);
    }
    update_nodes(api);
    api.visit_finish_entry();
}

/// Verb 7 with the first operand 0 and the second 34, `0xC14E` to
/// `0xC213`, by `[33B6h]`: at 0 and at 1 dialogue 11 or 12 is begun with
/// object 99 for its speaker, and mode 11 stored; at 2 the byte becomes 3,
/// and the line `0261h` is stored behind mode 1.
fn verb_7_on_134(api: &mut dyn Api) {
    match api.byte(STATE_33B6) {
        state @ 0..=1 => {
            let index = if state == 0 {
                api.set_byte(STATE_33B6, 1); // 0xC155
                11
            } else {
                12 // 0xC1CD
            };
            let sample = load_far(api, SAMPLE_2);
            api.effect_play(sample, 5, 0);
            let speaker = load_far(api, RECORD_99);
            api.dialogue_start(index, speaker); // 0xC178
            api.figure_face(api.ds(WALKER), 3);
            let rec = load_far(api, RECORD_1);
            clear_flag(api, rec);
            api.obj_invalidate(rec);
            let rec = load_far(api, RECORD_99);
            api.obj_invalidate(rec);
            let rec = load_far(api, RECORD_99);
            set_flag(api, rec);
            api.set_word(MODE, 11);
        }
        2 => {
            api.set_byte(STATE_33B6, 3); // 0xC1F7
            api.player_pose_begin();
            api.set_word(MODE, 1);
            reply(api, LINES, 0x261);
        }
        _ => {} // 0xC1F4
    }
}

/// Verb 7 with the first operand 17 and the second 33, `0xC223` to
/// `0xC2FE`: a line by bit 0 of object 133, `[33B7h]`, `[33ADh]` and item
/// 16. Every arm jumps to the mode store at `0xC358`.
fn verb_7_on_133(api: &mut dyn Api) {
    let rec = load_far(api, RECORD_133);
    if flagged(api, rec) {
        reply(api, LINES, 0); // 0xC2F2
    } else {
        match api.byte(STATE_33B7) {
            3 => {
                api.player_pose_begin(); // 0xC238
                let sample = load_far(api, SAMPLE_4);
                api.effect_play(sample, EFFECT_13, 0);
                reply(api, LINES, 0x1DD);
                api.set_byte(STATE_33B7, 7);
                api.inv_take(ITEM_17);
            }
            4.. => reply(api, LINES, 0x3A), // 0xC274
            state if state & 1 == 0 => reply(api, LINES, 0x79), // 0xC28A
            _ => match api.byte(STATE_33AD) {
                // 0xC299
                0..=2 => {
                    reply(api, LINES, 0x9F); // 0xC2A0
                    api.set_byte(STATE_33AD, 1);
                }
                3 => reply(api, LINES, 0xC4), // 0xC2BB
                // 0xC2CA
                _ if api.inv_has(ITEM_16) != 0 => reply(api, LINES, 0x113), // 0xC2D6
                _ => reply(api, LINES, 0x13B),                              // 0xC2E4
            },
        }
    }
    api.set_word(MODE, 1); // 0xC358
}

/// Mode −1, `0xC115` to `0xC366`: verb 3 on operand 33 and verb 7, and the
/// shared answer for anything else. Verb 7 does nothing while `[225Ah]` is
/// not 0 (`0xC128`). At `0xC316` the room word is stored before the entry
/// word.
fn action(api: &mut dyn Api) {
    match api.word(VERB) {
        // 0xC304
        3 if api.word(FIRST) == OPERAND_133 => {
            let rec = load_far(api, RECORD_133); // 0xC30B
            if flagged(api, rec) {
                api.set_word(ROOM, 29); // 0xC316
                api.set_word(ENTRY, 1);
                api.set_word(STEP, 0);
                api.set_word(VERB, 0xFFFF);
                api.set_word(MODE, 0);
            } else {
                if api.byte(STATE_33B7) >= 3 {
                    reply(api, LINES, 0x188); // 0xC33E
                } else {
                    reply(api, LINES, 0x1A8); // 0xC34C
                }
                api.set_word(MODE, 1);
            }
        }
        7 if api.byte(POSE) != 0 => {} // 0xC128
        7 if api.word(FIRST) == 0 && api.word(SECOND) == OPERAND_134 => verb_7_on_134(api), // 0xC144
        7 if api.word(FIRST) == ITEM_17 && api.word(SECOND) == OPERAND_133 => verb_7_on_133(api), // 0xC219
        _ => api.default_response(), // 0xC361
    }
}

/// At rest, and in mode 5 while `[33B6h]` is 3 or `[33B7h]` is 7
/// (`0xC3BC`–`0xC4C2`).
fn at_rest(api: &mut dyn Api) {
    if api.byte(STATE_33B6) == 3 {
        api.player_pose_end(); // 0xC3C6
        let sample = load_far(api, SAMPLE_8);
        api.effect_play(sample, 8, 0);
        api.set_word(MODE, 1);
        reply(api, LINES, 0x2A0);
        api.set_byte(STATE_33B6, 0xFF);
        let rec = load_far(api, RECORD_134);
        clear_flag(api, rec); // 0xC3FA
        api.obj_invalidate(rec);
        let rec = load_far(api, RECORD_134);
        api.hotspot_follow(rec);
        for addr in [RECORD_108, RECORD_107] {
            let rec = load_far(api, addr);
            set_flag(api, rec); // 0xC420, 0xC446
            api.obj_invalidate(rec);
            let rec = load_far(api, addr);
            api.hotspot_follow(rec);
        }
        let rec = load_far(api, RECORD_98);
        set_flag(api, rec); // 0xC46C
        api.obj_invalidate(rec);
        update_nodes(api);
        api.pointer_shape_resync();
    } else if api.byte(STATE_33B7) == 7 {
        api.set_byte(STATE_33B7, 0xFF); // 0xC48F
        api.inv_give(ITEM_17);
        api.inv_give(ITEM_22);
        api.player_pose_end();
        let walker = api.ds(WALKER);
        api.figure_face(walker, 2);
        api.dialogue_start(38, walker);
    }
}

/// One turn of the frame loop, `0xC0E7` to `0xC4D1`, behind its head ([`polled`]). In mode 5 the tests
/// at `0xC369` and `0xC370` stand before the exits: while `[33B6h]` is 3
/// or `[33B7h]` is 7, the words of mode 0 run in their place.
fn frame(api: &mut dyn Api) -> bool {
    // 0xC0F1
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => action(api), // 0xC115
            0 => at_rest(api),     // 0xC3BC
            5 if api.byte(STATE_33B6) == 3 || api.byte(STATE_33B7) == 7 => at_rest(api), // 0xC369
            // 0xC377
            5 => match api.word(FIRST).wrapping_add(100) {
                1 => exit_to(api, 1, 1),    // 0xC38F
                2 => exit_to(api, 2, 24),   // 0xC39E
                11 => exit_to(api, 11, 21), // 0xC3AD
                _ => {}                     // 0xC38C
            },
            _ => {} // 0xC112
        }
    }
    api.frame_pass(); // 0xC4C5
    stays(api)
}

/// Everything after the frame loop, `0xC4D6` to `0xC503`: with the entry
/// word `[2F98h]` at 11, bit 0 of the object at `[33A0h]` is cleared.
fn leave(api: &mut dyn Api) {
    leave_through(api, 11);
}

/// The routine of object 99, `0BFAh:000Dh` (`0xBFAD`–`0xC041`): codes 1
/// to 5 through the table at `0xC042`, and nothing for any other.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    let rec = load_far(api, RECORD_99);
    match code {
        1..=3 => {
            // 0xBFC3, 0xBFD3, 0xBFE3: object 99's `+12h` to 3 and its
            // `+14h` by the code; the three join at `0xBFF1` for the 0 in
            // its `+16h`.
            api.set_far_byte(rec.at(0x12), 3);
            api.set_far_byte(rec.at(0x14), [11, 100, 200][usize::from(code) - 1]);
            api.set_far_word(rec.at(0x16), 0);
        }
        4 => api.set_word(RESULT, 0), // 0xBFFD
        5 => {
            clear_flag(api, rec); // 0xC005
            api.set_word(STEP, 0);
            api.set_word(VERB, 0xFFFF);
            let status = api.word(STATUS);
            api.set_word(STATUS, status | 1);
            api.obj_invalidate(rec);
            let sample = load_far(api, SAMPLE_1);
            api.effect_play(sample, 6, 0);
        }
        _ => {} // 0xC040
    }
    true
}

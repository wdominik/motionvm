//! Room 4.
//!
//! Re-expressed from the handler at `0BA4h:0006h` (image `0xBA46`–`0xBEB8`,
//! with the table of its verb 7 at `0xBEB9`) against [`Api`] alone. The
//! room hands the engine no routine of its own.
//!
//! State: `[33B3h]` goes from 5 to 6 in the entry (`0xBA92`) and, in any
//! turn, once `[2E4Eh]` is above 100 (`0xBAC7`); from 3 to 4 on verb 2 on
//! operand 31 (`0xBB51`); from 0 to 1 with the line `00FAh` (`0xBBCA`,
//! `0xBD88`); to 7 on verb 7 with the operands 0 and 73 while it is 5 or 6
//! (`0xBC10`); to 2 on verb 7 with the first operand 7 (`0xBD0E`); and at
//! rest from 4 to 5 (`0xBE09`) and from 7 to `FFh` (`0xBE1E`). After that
//! last store three tests — `[33B5h]` is 4, `[33B1h]` is `FFh`, `[33BBh]`
//! is not below 2 — stand before two stores, 1 to `[33BAh]` and 3 to
//! `[33BBh]`, and dialogue 41 is begun (`0xBE23`–`0xBE48`).

use super::logic::{
    EFFECT_13, ENTRY, FIRST, HERE, MODE, PENDING, POSE, ROOM, SAMPLE_2, SAMPLE_4, SECOND,
    STATE_33B1, STATE_33B3, STATE_33B5, STATE_33BA, STATE_33BB, VERB, WALKER, clear_flag, exit_to,
    keep, kept, leave, load_far, reply, say, set_flag, stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment of the room's lines: `1A6Ch:0000h` "Warum? Es hängt …", `0022h`
/// "Selbst... mit... dem... Flaschenzug,... …", `0078h` "Nur noch... dieses
/// …", `00D0h` "Die Satellitenschüssel ist einsatzbereit.", `00FAh` "Erst eine
/// genauere …", `017Dh` "So, ... mit …", `01ADh` "Heureka! Der Flaschenzug …",
/// `01E1h` "Ahh! Mal wieder …" and `0214h` "Die Satellitenschüssel muß …".
const LINES: u16 = 0x1A6C;
/// The local pair that holds the pointer to object 129, BP−4 (`0xBA58`).
const RECORD_129: usize = 0;
/// The local pair that holds the pointer to object 130, BP−8 (`0xBA67`).
const RECORD_130: usize = 2;
/// The local pair that holds the pointer to object 131, BP−0Ch (`0xBA76`).
const RECORD_131: usize = 4;
/// The local pair that holds the pointer to object 173, BP−10h (`0xBA85`).
const RECORD_173: usize = 6;
/// `1Fh`, which the handler compares the first operand with (`0xBB26`):
/// what an id of 131 comes as.
const OPERAND_131: u16 = 31;
/// `49h`, which the handler compares the second operand (`0xBB9D`) and the
/// first (`0xBD61`) with: what an id of 173 comes as.
const OPERAND_173: u16 = 73;
/// `[2E4Eh]`: a word the handler stores a number drawn from 0 to 10 in
/// (`0xBB62`, `0xBE72`), zeroes (`0xBE0E`) and compares, unsigned, with
/// 100 (`0xBAC0`) and with 30 (`0xBE5F`).
const WORD_2E4E: u16 = 0x2E4E;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xBA46` to `0xBAAA`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xBA4A
    for (slot, id) in [
        (RECORD_129, 129),
        (RECORD_130, 130),
        (RECORD_131, 131),
        (RECORD_173, 173),
    ] {
        let rec = api.obj_find(id);
        keep(api, slot, rec);
    }
    if api.byte(STATE_33B3) == 5 {
        api.set_byte(STATE_33B3, 6); // 0xBA92
    }
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    api.visit_finish_entry();
}

/// The words at `0xBB56`–`0xBB71` and again at `0xBE66`–`0xBE81`: a
/// number drawn from 0 to 10 goes to `[2E4Eh]`, and effect 5 is played
/// with the sample at `[2F60h]`.
fn effect_5(api: &mut dyn Api) {
    let drawn = api.random(0, 10);
    api.set_word(WORD_2E4E, drawn);
    let sample = load_far(api, SAMPLE_2);
    api.effect_play(sample, 5, 0);
}

/// The words at `0xBACC`–`0xBAD8` and again at `0xBBE3`–`0xBBEF`: bit 0
/// of object 173 is cleared and the object invalidated.
fn clear_173(api: &mut dyn Api) {
    let rec = kept(api, RECORD_173);
    clear_flag(api, rec);
    api.obj_invalidate(rec);
}

/// Verb 7 with the first operand 0 and the second 73, `0xBBA7` to
/// `0xBC21`, by `[33B3h]`: below 5, from 5 to 6, above 6.
fn verb_7_on_173(api: &mut dyn Api) {
    let state = api.byte(STATE_33B3);
    if state < 5 {
        say(api, LINES, 0xFA); // 0xBBAE
        if api.byte(STATE_33B3) == 0 {
            api.set_byte(STATE_33B3, 1); // 0xBBCA
        }
    } else if state <= 6 {
        if state == 5 {
            clear_173(api); // 0xBBE3
        }
        let sample = load_far(api, SAMPLE_4); // 0xBBF7
        api.effect_play(sample, EFFECT_13, 0);
        api.player_pose_begin();
        api.set_byte(STATE_33B3, 7);
        say(api, LINES, 0x78);
    } else {
        say(api, LINES, 0xD0); // 0xBD97
    }
}

/// Verb 7, `0xBB8A` to `0xBD56`: a first operand that is not above 8
/// picks its arm through the table at `0xBEB9`, which has arms of its own
/// for 0, 6, 7 and 8. At `0xBC64` the object whose bit 0 is cleared is
/// followed first, at `0xBCE1` the one whose bit 0 is set.
fn verb_7(api: &mut dyn Api) {
    match api.word(FIRST) {
        0 if api.word(SECOND) == OPERAND_173 => verb_7_on_173(api), // 0xBB9D
        6 => {
            api.player_pose_begin(); // 0xBC27
            api.inv_take(6);
            let second = kept(api, RECORD_130);
            api.obj_invalidate(second);
            set_flag(api, second);
            let first = kept(api, RECORD_129);
            clear_flag(api, first);
            api.obj_invalidate(first);
            api.hotspot_follow(first);
            api.hotspot_follow(second);
            api.pointer_shape_resync();
            say(api, LINES, 0x17D);
        }
        7 => {
            api.player_pose_begin(); // 0xBC8E
            let sample = load_far(api, SAMPLE_4);
            api.effect_play(sample, EFFECT_13, 0);
            api.inv_take(7);
            let third = kept(api, RECORD_131);
            api.obj_invalidate(third);
            let second = kept(api, RECORD_130);
            clear_flag(api, second);
            set_flag(api, third);
            api.obj_invalidate(second);
            api.hotspot_follow(third);
            api.hotspot_follow(second);
            api.pointer_shape_resync();
            say(api, LINES, 0x1AD);
            api.set_byte(STATE_33B3, 2);
        }
        8 => {
            api.player_pose_begin(); // 0xBD16
            api.inv_take(8);
            let first = kept(api, RECORD_129);
            api.obj_invalidate(first);
            set_flag(api, first);
            api.hotspot_follow(first);
            api.pointer_shape_resync();
            say(api, LINES, 0x1E1);
        }
        _ => api.pair_response(), // 0xBD59
    }
}

/// Mode −1 while `[225Ah]` is 0, `0xBB0E` to `0xBDBD`: verbs 2, 3 and 7,
/// and the shared answer for any other. `0xBB43` is the mode store most of
/// the room's lines jump to. Verb 3 on operand 73 stores `[33B3h]` before
/// the mode (`0xBD88`), verb 7 after it (`0xBBCA`).
fn action(api: &mut dyn Api) {
    match api.word(VERB) {
        // 0xBB26
        2 if api.word(FIRST) == OPERAND_131 => {
            if api.byte(STATE_33B3) == 3 {
                api.player_pose_begin(); // 0xBB4C
                api.set_byte(STATE_33B3, 4);
                effect_5(api);
                say(api, LINES, 0x22);
            } else {
                say(api, LINES, 0); // 0xBB37
            }
        }
        2 => api.pair_response(), // 0xBD59
        // 0xBD61
        3 if api.word(FIRST) == OPERAND_173 => {
            match api.byte(STATE_33B3) {
                0..=5 => {
                    reply(api, LINES, 0xFA); // 0xBD72
                    if api.byte(STATE_33B3) == 0 {
                        api.set_byte(STATE_33B3, 1); // 0xBD88
                    }
                    api.set_word(MODE, 1);
                }
                0xFF => say(api, LINES, 0xD0), // 0xBD97
                _ => say(api, LINES, 0x214),   // 0xBDA6
            }
        }
        3 => {}                      // 0xBD68
        7 => verb_7(api),            // 0xBB8A
        _ => api.default_response(), // 0xBDB8
    }
}

/// Mode 0, `0xBDDD` to `0xBE56`: while `[225Ah]` is 3, `0x3EEB` is called
/// and the figure faced to 2 (`0xBDE4`–`0xBDEF`); then `[33B3h]` at 4 and
/// at 7.
fn at_rest(api: &mut dyn Api) {
    if api.byte(POSE) == 3 {
        api.player_pose_end(); // 0xBDE4
        api.figure_face(api.ds(WALKER), 2);
    }
    match api.byte(STATE_33B3) {
        4 => {
            api.set_byte(STATE_33B3, 5); // 0xBE09
            api.set_word(WORD_2E4E, 0);
            let rec = kept(api, RECORD_173);
            set_flag(api, rec);
        }
        7 => {
            api.set_byte(STATE_33B3, 0xFF); // 0xBE1E
            if api.byte(STATE_33B5) == 4
                && api.byte(STATE_33B1) == 0xFF
                && api.byte(STATE_33BB) >= 2
            {
                api.set_byte(STATE_33BA, 1); // 0xBE38
                api.set_byte(STATE_33BB, 3);
            }
            api.dialogue_start(41, Far::NULL); // 0xBE42
            api.set_word(MODE, 11);
        }
        _ => {} // 0xBE89
    }
}

/// One turn of the frame loop, `0xBAAF` to `0xBE95`, behind its head ([`polled`]). The comparison of
/// `[2E4Eh]` with 100 while `[33B3h]` is 5 (`0xBAB9`–`0xBAD8`) comes
/// before the test for a pending walk.
fn frame(api: &mut dyn Api) -> bool {
    if api.byte(STATE_33B3) == 5 && api.word(WORD_2E4E) > 100 {
        api.set_byte(STATE_33B3, 6); // 0xBAC7
        clear_173(api);
    }
    // 0xBAE0
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => {
                // 0xBB04
                if api.byte(POSE) == 0 {
                    action(api);
                }
            }
            0 => at_rest(api), // 0xBDDD
            // 0xBDC0
            5 => {
                if api.word(FIRST).wrapping_add(100) == 1 {
                    exit_to(api, 7, 25); // 0xBDCE
                }
            }
            // 0xBE58: any other mode, while `[33B3h]` is 4 and `[2E4Eh]`
            // above 30.
            _ if api.byte(STATE_33B3) == 4 && api.word(WORD_2E4E) > 30 => effect_5(api),
            _ => {} // 0xBE89
        }
    }
    api.frame_pass(); // 0xBE89
    stays(api)
}

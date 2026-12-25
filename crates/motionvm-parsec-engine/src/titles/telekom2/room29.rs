//! Room 29.
//!
//! Re-expressed from the handler at `0F3Ah:000Eh` (image `0xF3AE`–`0xF57E`)
//! against [`Api`] alone. The room hands the engine no routine of its own.
//!
//! State: `[33B7h]`: verb 7 sets its bit 0 for the first operand 23
//! (`0xF428`) and its bit 1 for the first operand 16 (`0xF47D`). `[33ADh]`:
//! verb 7 with the first operand 16 stores `FFh` (`0xF482`); verb 2 or 3 on
//! operand 63, while bit 0 of the object at `[33A0h]` is clear, makes a 0
//! into 1 (`0xF4C3`–`0xF4CA`).

use super::logic::{
    FIRST, HERE, MODE, ROOM, SAMPLE_6, SELECTED, STATE_33AD, STATE_33B7, STATUS, STEP, VERB,
    clear_flag, exit_to, flagged, keep, kept, leave, load_far, say, set_flag, stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// Object 123, whose record the entry keeps at BP−4 (`0xF3D0`).
const OBJECT_123: u16 = 123;
/// The segment of the room's lines: `1B94h:0000h` "Der Toner ist
/// eingesetzt!", `001Ah` "Hier fehlt der Toner!", `0030h` "Das
/// Papiermagazin ist gefüllt!" and `004Fh` "Hier fehlt Papier!".
const LINES: u16 = 0x1B94;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xF3AE` to `0xF3D6`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xF3B2
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, 0);
    let rec = api.obj_find(OBJECT_123); // 0xF3CA
    keep(api, 0, rec);
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xF3DB` to `0xF55B`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF => {
            // 0xF3F8
            match api.word(VERB) {
                2 | 3 => verbs_2_3(api),     // 0xF49B
                7 => pair(api),              // 0xF413
                _ => api.default_response(), // 0xF50A
            }
            api.set_word(STATUS, api.word(STATUS) | 1); // 0xF50F
        }
        5 if api.word(FIRST) == 74 => {
            // 0xF516
            api.effect_play(load_far(api, SAMPLE_6), 9, 0);
            exit_to(api, 0xFFFF, 6);
            reset(api);
        }
        _ => {}
    }
    api.frame_pass(); // 0xF54F
    stays(api)
}

/// Verbs 2 and 3, `0xF49B`–`0xF502`: operands 63 and 64, each by bit 0 of
/// the object at `[33A0h]`.
fn verbs_2_3(api: &mut dyn Api) {
    let rec = load_far(api, SELECTED);
    let off = match api.word(FIRST) {
        63 if flagged(api, rec) => 0, // 0xF4B5
        63 => {
            // 0xF4C3
            if api.byte(STATE_33AD) == 0 {
                api.set_byte(STATE_33AD, 1);
            }
            0x1A
        }
        64 if flagged(api, rec) => 0x30, // 0xF4E8
        64 => 0x4F,                      // 0xF4F6
        _ => {
            // 0xF50A
            api.default_response();
            return;
        }
    };
    say(api, LINES, off); // 0xF502: the mode store the four share.
}

/// Verb 7, `0xF413`–`0xF499`, by the first operand: 23 and 16.
fn pair(api: &mut dyn Api) {
    let rec = kept(api, 0);
    match api.word(FIRST) {
        23 => {
            // 0xF420
            clear_flag(api, rec);
            api.set_byte(STATE_33B7, api.byte(STATE_33B7) | 1);
            api.obj_invalidate(rec);
            api.hotspot_follow(rec);
        }
        16 => {
            // 0xF475
            api.inv_take(16);
            api.set_byte(STATE_33B7, api.byte(STATE_33B7) | 2);
            api.set_byte(STATE_33AD, 0xFF);
            api.obj_invalidate(rec);
        }
        _ => {
            // 0xF494
            api.pair_response();
            return;
        }
    }
    api.obj_invalidate(load_far(api, SELECTED)); // 0xF447
    let selected = load_far(api, SELECTED);
    set_flag(api, selected);
    reset(api);
}

/// 0 in `[338Ah]`, −1 in the verb word and mode 0 (`0xF460`–`0xF46C`,
/// `0xF53D`–`0xF549`).
fn reset(api: &mut dyn Api) {
    api.set_word(STEP, 0); // 0xF460, 0xF53D
    api.set_word(VERB, 0xFFFF);
    api.set_word(MODE, 0);
}

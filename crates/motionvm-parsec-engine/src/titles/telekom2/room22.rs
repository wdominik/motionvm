//! Room 22.
//!
//! Re-expressed from the handler at `0EBAh:000Fh` (image `0xEBAF`–`0xED2C`)
//! against [`Api`] alone. The room hands the engine no routine of its own.
//!
//! State: the repair sets `[33B0h]` to 2 (`0xEC3E`).

use super::logic::{EFFECT_13, ENTRY, EXIT_1, FIRST, HERE, MODE, REC_FLAGS, ROOM, SAMPLE_4};
use super::logic::{SECOND, STATE_33B0, STATUS, VERB};
use super::logic::{flagged, keep, kept, leave, load_far, reply, stays};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// Object 153, whose bit 0 says that it is repaired. As an operand it
/// reads 53.
const OBJECT_153: u16 = 0x99;
/// Object 153 as an operand.
const OPERAND_153: u16 = 0x35;
/// The item the repair is made with: 0.
const ITEM_0: u16 = 0;
/// The segment of the room's lines: `1B48h:0000h` "Das habe ich schnell
/// repariert!", `0020h` "Der Aufzug müßte jetzt funktionieren.", `0046h` "Das
/// sieht ganz …" and `00B9h` "Wo habe ich …".
const LINES: u16 = 0x1B48;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xEBAF` to `0xEBD8`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xEBB3
    let room = api.word(ROOM);
    api.set_word(HERE, room); // 0xEBBD
    api.visit_enter(room, 0); // 0xEBC1
    let rec = api.obj_find(OBJECT_153); // 0xEBCC
    keep(api, 0, rec);
    api.visit_finish_entry(); // 0xEBD8
}

/// One turn of the frame loop, `0xEBDD` to `0xED09`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    let rec = kept(api, 0);
    match api.word(MODE) {
        0xFFFF => {
            match api.word(VERB) {
                // 0xEC6D: verb 2 on object 153 while it is broken, without
                // the item.
                2 if api.word(FIRST) == OPERAND_153
                    && !flagged(api, rec)
                    && api.inv_has(ITEM_0) == 0 =>
                {
                    reply(api, LINES, 0xB9); // 0xECCA
                    api.set_word(MODE, 1);
                }
                2 => api.pair_response(), // 0xEC8A
                // 0xEC91: verb 3 on object 153.
                3 if api.word(FIRST) == OPERAND_153 => {
                    if flagged(api, rec) {
                        reply(api, LINES, 0x20); // 0xECA2
                    } else if api.inv_has(ITEM_0) != 0 {
                        reply(api, LINES, 0x46); // 0xECBC
                    } else {
                        reply(api, LINES, 0xB9); // 0xECCA
                    }
                    api.set_word(MODE, 1); // 0xECD6
                }
                // 0xEC12: verb 7, the item on object 153 while it is
                // broken: the repair.
                7 if api.word(FIRST) == ITEM_0
                    && api.word(SECOND) == OPERAND_153
                    && !flagged(api, rec) =>
                {
                    let sample = load_far(api, SAMPLE_4);
                    api.effect_play(sample, EFFECT_13, 0); // 0xEC36
                    api.set_byte(STATE_33B0, 2);
                    api.set_word(MODE, 1);
                    reply(api, LINES, 0); // 0xEC49
                    let flags = api.far_byte(rec.at(REC_FLAGS));
                    api.set_far_byte(rec.at(REC_FLAGS), flags | 1); // 0xEC58
                    api.obj_invalidate(rec); // 0xEC61
                }
                7 => api.pair_response(),    // 0xEC8A
                _ => api.default_response(), // 0xECDE
            }
            let status = api.word(STATUS);
            api.set_word(STATUS, status | 1); // 0xECE3
        }
        // 0xECEA: the exit.
        5 if api.word(FIRST) == EXIT_1 => {
            api.set_word(ENTRY, 1);
            api.set_word(ROOM, 0x15);
        }
        _ => {}
    }
    api.frame_pass(); // 0xECFD
    stays(api)
}

//! Room 20.
//!
//! Re-expressed from the handler at `0DFDh:000Dh` (image `0xDFDD`–`0xE17B`)
//! against [`Api`] alone. The room hands the engine no routine of its own.
//!
//! State: `[33B3h]`: at 2 or above 3 the entry gives object 145 frame 1
//! (`0xE016`–`0xE02C`). At 2, verb 7 with the operands 24 and 45 while
//! object 145's bit 0 is set makes it 3 (`0xE06B`–`0xE07C`).

use super::logic::{
    ENTRY, FIRST, HERE, MODE, REC_FRAME, ROOM, SECOND, STATE_33B3, VERB, clear_flag, exit_to,
    flagged, keep, kept, leave, say, stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// Object 145, whose record the entry keeps at BP−4 (`0xE002`). The tests
/// at `0xE064`, `0xE0CD` and `0xE10F` compare an operand with 45, this id
/// less 100.
const OBJECT_145: u16 = 145;
/// Object 124, whose record the entry keeps at BP−8 (`0xE010`). The test
/// at `0xE05D` compares the first operand with 24, this id less 100.
const OBJECT_124: u16 = 124;
/// The segment of the room's lines: `1B18h:0000h` "Es war nicht …", `005Ah`
/// "Da hängt der …", `00E7h` "Da hängt die Schüssel!" and `00FEh` "Das Fenster
/// ist zu".
const LINES: u16 = 0x1B18;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xDFDD` to `0xE034`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xDFE1
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY));
    let object_145 = api.obj_find(OBJECT_145); // 0xDFFC
    keep(api, 0, object_145);
    let object_124 = api.obj_find(OBJECT_124);
    keep(api, 2, object_124);
    if api.byte(STATE_33B3) == 2 || api.byte(STATE_33B3) > 3 {
        api.obj_frame(object_145, 1); // 0xE024
    }
    api.visit_finish_entry(); // 0xE034
}

/// One turn of the frame loop, `0xE039` to `0xE158`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF => action(api), // 0xE056
        // 0xE135
        5 if api.word(FIRST).wrapping_add(100) == 3 => exit_to(api, 3, 16),
        _ => {}
    }
    api.frame_pass(); // 0xE14C
    stays(api)
}

/// `0xE056`–`0xE12E`: verb 7 with the operands 24 and 45, and verb 3 on
/// operand 45; anything else gets the shared answer.
fn action(api: &mut dyn Api) {
    let object_145 = kept(api, 0);
    let off = match api.word(VERB) {
        7 if api.word(FIRST) == OBJECT_124 - 100
            && api.word(SECOND) == OBJECT_145 - 100
            && api.byte(STATE_33B3) == 2
            && flagged(api, object_145) =>
        {
            api.set_byte(STATE_33B3, 3); // 0xE07C
            api.obj_frame(object_145, 2);
            let object_124 = kept(api, 2);
            clear_flag(api, object_124);
            api.hotspot_follow(object_124);
            api.obj_invalidate(object_124);
            0
        }
        3 if api.word(FIRST) == OBJECT_145 - 100 && flagged(api, object_145) => {
            // 0xE0C6
            match api.far_byte(object_145.at(REC_FRAME)) {
                0 => {
                    // 0xE12E
                    api.default_response();
                    return;
                }
                1 => 0x5A, // 0xE0EC
                _ => 0xE7, // 0xE0FA
            }
        }
        3 if api.word(FIRST) == OBJECT_145 - 100 => 0xFE, // 0xE108
        _ => {
            // 0xE12E
            api.default_response();
            return;
        }
    };
    say(api, LINES, off); // 0xE0BD: the mode store the four share.
}

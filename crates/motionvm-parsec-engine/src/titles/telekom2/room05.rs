//! Room 5.
//!
//! Re-expressed from the handler at `0BECh:000Bh` (image `0xBECB`–`0xBFAC`)
//! against [`Api`] alone. The room hands the engine no routine of its own.
//!
//! State: the handler reads and writes none of the bytes at
//! `33ACh`–`33C1h`. It tests bit 0 of the object at `[33A0h]` (`0xBF19`).

use super::logic::{
    ENTRY, FIRST, HERE, MODE, PENDING, ROOM, SELECTED, VERB, exit_to, flagged, leave, load_far,
    say, stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// `20h`, which the handler compares the first operand with (`0xBF12`):
/// what an id of 132 comes as.
const OPERAND_132: u16 = 32;
/// The segment of the room's line: `1A91h:0000h` "Ich sollte ihn …".
const LINES: u16 = 0x1A91;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xBECB` to `0xBEE3`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xBECB
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room); // 0xBED7
    api.visit_enter(room, entry); // 0xBEDB
    api.visit_finish_entry(); // 0xBEE3
}

/// One turn of the frame loop, `0xBEE8` to `0xBF8A`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xBEF2: nothing of the room's own while a walk is pending.
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => {
                // 0xBF0B: verb 3 on operand 32 while bit 0 of the object at
                // `[33A0h]` is clear; no lookup of the room's own.
                let rec = load_far(api, SELECTED); // 0xBF19
                if api.word(VERB) == 3 && api.word(FIRST) == OPERAND_132 && !flagged(api, rec) {
                    say(api, LINES, 0); // 0xBF24
                } else {
                    api.default_response(); // 0xBF38
                }
            }
            5 => match api.word(FIRST).wrapping_add(100) {
                // 0xBF3F: the first operand plus 100 is compared with 1, 2
                // and 3.
                1 => exit_to(api, 1, 16), // 0xBF56
                2 => exit_to(api, 2, 2),  // 0xBF64
                3 => exit_to(api, 3, 13), // 0xBF72
                _ => {}                   // 0xBF7E
            },
            _ => {} // 0xBF7E
        }
    }
    api.frame_pass(); // 0xBF7E
    stays(api)
}

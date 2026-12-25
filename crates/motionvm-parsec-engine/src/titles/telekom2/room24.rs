//! Room 24.
//!
//! Re-expressed from the handler at `0EDAh:0009h` (image `0xEDA9`–`0xEE40`)
//! against [`Api`] alone. The room hands the engine no routine of its own and
//! uses none of the state bytes.

use super::logic::{ENTRY, FIRST, HERE, MODE, ROOM, VERB, exit_to, leave, stays};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// The exit with id 2, as an operand (`cmp [338Eh], −62h`, `0xEE02`).
const EXIT_2: u16 = 0xFF9E;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xEDA9` to `0xEDC1`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xEDA9
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY)); // 0xEDB9
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xEDC6` to `0xEE21`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        // 0xEDDF: verb 3 on operand 54.
        0xFFFF if api.word(VERB) == 3 && api.word(FIRST) == 54 => exit_to(api, 2, 30),
        0xFFFF => api.default_response(), // 0xEDFB
        5 if api.word(FIRST) == EXIT_2 => exit_to(api, 2, 6), // 0xEE02
        _ => {}
    }
    api.frame_pass(); // 0xEE15
    stays(api)
}

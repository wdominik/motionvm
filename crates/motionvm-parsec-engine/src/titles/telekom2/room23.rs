//! Room 23.
//!
//! Re-expressed from the handler at `0ED2h:000Dh` (image `0xED2D`–`0xEDA8`)
//! against [`Api`] alone. The room hands the engine no routine of its own and
//! uses none of the state bytes.

use super::logic::{ENTRY, FIRST, HERE, MODE, ROOM, exit_to, leave, stays};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// The exit with id 8, as an operand (`cmp [338Eh], −5Ch`, `0xED6A`).
const EXIT_8: u16 = 0xFFA4;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xED2D` to `0xED45`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xED2D
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY)); // 0xED3D
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xED4A` to `0xED89`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF => api.default_response(),                     // 0xED63
        5 if api.word(FIRST) == EXIT_8 => exit_to(api, 8, 8), // 0xED6A
        _ => {}
    }
    api.frame_pass(); // 0xED7D
    stays(api)
}

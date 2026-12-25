//! Room 7.
//!
//! Re-expressed from the handler at `0C56h:000Fh` (image `0xC56F`–`0xC61A`)
//! against [`Api`] alone. The room hands the engine no routine of its own.
//!
//! State: the handler reads and writes none of the bytes at
//! `33ACh`–`33C1h`.

use super::logic::{ENTRY, FIRST, HERE, MODE, PENDING, ROOM, exit_to, leave_through, stays};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xC56F` to `0xC587`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xC56F
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room); // 0xC57B
    api.visit_enter(room, entry); // 0xC57F
    api.visit_finish_entry(); // 0xC587
}

/// One turn of the frame loop, `0xC58C` to `0xC5EB`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xC596: nothing of the room's own while a walk is pending.
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xC5AC
            // 0xC5B3: the first operand plus 100 is compared with 1 and 12.
            5 => match api.word(FIRST).wrapping_add(100) {
                1 => exit_to(api, 1, 11),   // 0xC5C5
                12 => exit_to(api, 12, 21), // 0xC5D3
                _ => {}                     // 0xC5C3
            },
            _ => {} // 0xC5AA
        }
    }
    api.frame_pass(); // 0xC5DF
    stays(api)
}

/// Everything after the frame loop, `0xC5ED` to `0xC61A`: with the entry
/// word `[2F98h]` at 12, bit 0 of the object at `[33A0h]` is cleared.
fn leave(api: &mut dyn Api) {
    leave_through(api, 12);
}

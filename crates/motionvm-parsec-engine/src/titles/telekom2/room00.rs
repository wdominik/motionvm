//! Room 0.
//!
//! Re-expressed from the handler at `0B06h:0002h` (image `0xB062`–`0xB152`)
//! against [`Api`] alone. The room hands the engine no routine of its own.

use super::logic::{ENTRY, EXIT_1, FIRST, HERE, MODE, PENDING, ROOM, VERB};
use super::logic::{flagged, keep, kept, leave, reply, stays};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// Object 140, whose bit 0 says whether it is open. As an operand it reads
/// 40.
const OBJECT_140: u16 = 0x8C;
/// The segment of the room's lines: `1A5Bh:0000h` "Ich glaube, ich …" and
/// `1A5Bh:0049h` "Ich sollte sie …".
const LINES: u16 = 0x1A5B;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xB062` to `0xB09A`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xB066
    // 0xB06B: entered nowhere in particular is entered at 999.
    if api.word(ENTRY) == 0 {
        api.set_word(ENTRY, 0x3E7);
    }
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room); // 0xB07F
    api.visit_enter(room, entry); // 0xB083
    let rec = api.obj_find(OBJECT_140); // 0xB08E
    keep(api, 0, rec);
    api.visit_finish_entry(); // 0xB09A
}

/// One turn of the frame loop, `0xB09F` to `0xB12F`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xB0A9: nothing of the room's own while a walk is under way.
    if api.word(PENDING) == 0 {
        let rec = kept(api, 0);
        match api.word(MODE) {
            0xFFFF => {
                // 0xB0BF: verb 3 on object 140 while it is shut.
                if api.word(VERB) == 3 && api.word(FIRST) == 0x28 && !flagged(api, rec) {
                    reply(api, LINES, 0x49); // 0xB0D7
                    api.set_word(MODE, 1);
                } else {
                    api.default_response(); // 0xB0EB
                }
            }
            // 0xB0F2: the exit is taken once object 140 is shut.
            5 if api.word(FIRST) == EXIT_1 => {
                if flagged(api, rec) {
                    api.set_word(MODE, 1); // 0xB103
                    reply(api, LINES, 0);
                } else {
                    api.set_word(ENTRY, 1); // 0xB117
                    api.set_word(ROOM, 0x0D);
                }
            }
            _ => {}
        }
    }
    api.frame_pass(); // 0xB123
    stays(api)
}

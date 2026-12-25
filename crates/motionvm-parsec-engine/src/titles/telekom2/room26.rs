//! Rooms 26 and 27.
//!
//! Re-expressed from the handler at `0A78h:0007h` (image `0xA787`–`0xA82B`),
//! which both slots of the table at `DS:250Ch` point to, against [`Api`]
//! alone. The handler hands the engine no routine of its own and uses none of
//! the state bytes. The segment also holds the routine `0A78h:00ACh`
//! (`0xA82C`–`0xA899`), which `0x5FAE` calls with 26 or 27: [`go`].

use super::logic::{
    self, FIRST, HERE, MODE, ROOM, SAMPLE_6, SELECTED, STATUS, STEP, VERB, exit_back, flagged,
    go_and_note, load_far, reply, stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Far, Logic};

/// `[21E0h]`: 1 from the handler's first instruction on (`0xA787`) and 0
/// from its last store on (`0xA825`).
const ACTIVE: u16 = 0x21E0;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xA787` to `0xA7A3`.
fn enter(api: &mut dyn Api) {
    api.set_word(ACTIVE, 1); // 0xA787
    api.visit_setup();
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, 0); // 0xA79B
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xA7A8` to `0xA806`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF => api.default_response(), // 0xA7C1
        5 if api.word(FIRST) == 74 => {
            // 0xA7C8
            api.effect_play(load_far(api, SAMPLE_6), 9, 0);
            exit_back(api); // 0xA7E3
        }
        _ => {}
    }
    api.frame_pass(); // 0xA7FA
    stays(api)
}

/// Everything after the frame loop, `0xA808` to `0xA82B`: the words every
/// handler ends with, and then 0 in `[21E0h]`.
fn leave(api: &mut dyn Api) {
    logic::leave(api); // 0xA808
    api.set_word(ACTIVE, 0); // 0xA825
}

/// The table of room handlers at `DS:250Ch`, a far pointer a slot.
const HANDLERS: u16 = 0x250C;
/// `DS:2694h`: the line "Upps !".
const LINE_UPPS: u16 = 0x2694;

/// `0A78h:00ACh(room)` (`0xA82C`–`0xA899`), which the shared layer calls at
/// `0x5FAE` with 26 or 27. With bit 0 of the object at [`SELECTED`] clear
/// it leaves mode 3, step 0 and no verb; with the bit set and no handler
/// in the table for `room`, the line "Upps !" in mode 1. Both ask for the
/// status line (`0xA893`). With the bit set and a handler it goes to
/// `room`, noting the room it leaves.
pub(super) fn go(api: &mut dyn Api, room: u16) {
    let object = load_far(api, SELECTED);
    if !flagged(api, object) {
        api.set_word(MODE, 3); // 0xA881
        api.set_word(STEP, 0);
        api.set_word(VERB, 0xFFFF);
    } else if load_far(api, HANDLERS.wrapping_add(room << 2)) == Far::NULL {
        api.set_word(MODE, 1); // 0xA86F
        let line = api.ds(LINE_UPPS);
        reply(api, line.seg, line.off);
    } else {
        go_and_note(api, room); // 0xA84C
        return;
    }
    api.set_word(STATUS, api.word(STATUS) | 1); // 0xA893
}

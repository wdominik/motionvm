//! Room 13.
//!
//! Re-expressed from the handler at `0CFDh:0124h` (image `0xD0F4`–`0xD247`)
//! and the routine it hands the engine for object 139, `0CFDh:0007h`
//! (`0xCFD7`–`0xD0E7`, with its table at `0xD0E8`), against [`Api`] alone.
//!
//! State: `[33ADh]`: at 3, dialogue 1 is begun at rest (`0xD1B9`–`0xD1CA`)
//! and code 5 of the routine makes it 4 and puts item 16 in the inventory
//! (`0xD0BA`–`0xD0C8`). `[33AFh]`: while it is 0 and `[33ADh]` is not 3,
//! dialogue 0 is begun at rest and the byte made 1 (`0xD1D4`–`0xD1ED`).
//! Code 0 of the routine tests five bytes in a row and begins the
//! dialogue of the first test that holds: `[33B0h]` is 1, dialogue 2;
//! `[33B1h]` is 1, dialogue 3; `[33B2h]` is 1, dialogue 4; `[33B3h]` is 1
//! or 2, dialogue 5; `[33AEh]` is 1, dialogue 6 (`0xCFEC`–`0xD056`). Code
//! 4 makes a `[33AEh]` of 1 into 2 (`0xD0A6`–`0xD0AD`).

use super::logic::{
    ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, RESULT, ROOM, STATE_33AD, STATE_33AE,
    STATE_33AF, STATE_33B0, STATE_33B1, STATE_33B2, STATE_33B3, WALKER, exit_to, install,
    leave_through, load_far, say, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0CFD;
/// The room's routine, in that segment.
const ROUTINE: u16 = 0x0007;
/// Object 139, which the entry looks up (`0xD0F9`).
const OBJECT_139: u16 = 139;
/// `8Bh`, the node of the walk asked for at `0xD1F2`–`0xD1FB`.
const NODE_139: u16 = 139;
/// Item 16, which code 5 of the routine puts in the inventory (`0xD0C6`).
const ITEM_16: u16 = 16;
/// `[3912h]`:`[3914h]` holds the pointer to object 139, which the entry
/// tests for null (`0xD102`–`0xD10D`).
const RECORD_139: u16 = 0x3912;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xD0F4` to `0xD143`. Unless the
/// lookup answers null, object 139 gets the routine, a 0 in its `+12h` and
/// frame 0 (`0xD10F`–`0xD128`).
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xD0F4
    let rec = api.obj_find(OBJECT_139);
    store_far(api, RECORD_139, rec);
    if rec != Far::NULL {
        install(api, rec, SEGMENT, ROUTINE); // 0xD10F
        api.set_far_byte(rec.at(0x12), 0);
        api.obj_frame(rec, 0);
    }
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    api.visit_finish_entry();
}

/// Mode 0, `0xD1B9` to `0xD203`: dialogue 1 while `[33ADh]` is 3; else
/// dialogue 0 while `[33AFh]` is 0, and a 1 in that byte. Both go on at
/// `0xD1F2`, to a walk to node 139 and mode 11.
fn at_rest(api: &mut dyn Api) {
    let rec = load_far(api, RECORD_139);
    if api.byte(STATE_33AD) == 3 {
        api.dialogue_start(1, rec); // 0xD1C0
    } else if api.byte(STATE_33AF) == 0 {
        api.dialogue_start(0, rec); // 0xD1DB
        api.set_byte(STATE_33AF, 1);
    } else {
        return; // 0xD1D9
    }
    api.walker_walk_to(api.ds(WALKER), NODE_139, 3); // 0xD1FB
    api.set_word(MODE, 11);
}

/// One turn of the frame loop, `0xD148` to `0xD215`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xD152
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xD170
            0 => at_rest(api),                // 0xD1B9
            // 0xD178
            5 => match api.word(FIRST).wrapping_add(100) {
                1 => exit_to(api, 1, 0),    // 0xD18F
                3 => exit_to(api, 3, 5),    // 0xD19D
                10 => exit_to(api, 10, 21), // 0xD1AB
                _ => {}                     // 0xD18D
            },
            _ => {} // 0xD16D
        }
    }
    api.frame_pass(); // 0xD209
    stays(api)
}

/// Everything after the frame loop, `0xD21A` to `0xD247`: with the entry
/// word `[2F98h]` at 10, bit 0 of the object at `[33A0h]` is cleared.
fn leave(api: &mut dyn Api) {
    leave_through(api, 10);
}

/// Code 0 of the routine, `0xCFEC` to `0xD06A`: the first of five tests
/// that holds picks the dialogue, which `0xCFFD` begins with object 139
/// for its speaker; when none holds, the line at `19D5h:0000h` and mode 1.
fn speak(api: &mut dyn Api) {
    let index = if api.byte(STATE_33B0) == 1 {
        2 // 0xCFF3
    } else if api.byte(STATE_33B1) == 1 {
        3 // 0xD00C
    } else if api.byte(STATE_33B2) == 1 {
        4 // 0xD01F
    } else if matches!(api.byte(STATE_33B3), 1 | 2) {
        5 // 0xD039
    } else if api.byte(STATE_33AE) == 1 {
        6 // 0xD04C
    } else {
        say(api, LINES_TALK, 0); // 0xD058
        return;
    };
    let rec = load_far(api, RECORD_139);
    api.dialogue_start(index, rec); // 0xCFFD
}

/// The routine of object 139, `0CFDh:0007h` (`0xCFD7`–`0xD0E7`): codes 0
/// to 5 through the table at `0xD0E8`.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    match code {
        0 => speak(api), // 0xCFEC
        1..=3 => {
            // 0xD06C, 0xD07C, 0xD08C: object 139's `+12h` to 3 and its
            // `+14h` by the code; the three join at `0xD09A` for the 0 in
            // its `+16h`.
            let rec = load_far(api, RECORD_139);
            api.set_far_byte(rec.at(0x12), 3);
            api.set_far_byte(rec.at(0x14), [20, 100, 200][usize::from(code) - 1]);
            api.set_far_word(rec.at(0x16), 0);
        }
        4 => {
            // 0xD0A6
            if api.byte(STATE_33AE) == 1 {
                api.set_byte(STATE_33AE, 2); // 0xD0AD
            }
            api.set_word(RESULT, 0);
        }
        5 => {
            // 0xD0BA
            if api.byte(STATE_33AD) == 3 {
                api.set_byte(STATE_33AD, 4); // 0xD0C1
                api.inv_give(ITEM_16);
            }
            let rec = load_far(api, RECORD_139); // 0xD0CE
            api.set_far_byte(rec.at(0x12), 0);
            api.obj_frame(rec, 0);
        }
        _ => {} // 0xD0E6
    }
    true
}

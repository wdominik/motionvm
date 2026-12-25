//! Room 3.
//!
//! Re-expressed from the handler at `0B80h:0174h` (image `0xB974`–`0xBA45`)
//! and the routine it hands the engine for object 127, `0B80h:000Eh`
//! (`0xB80E`–`0xB967`, with its table at `0xB968`), against [`Api`] alone.
//!
//! State: `[33B2h]` at 0 becomes 1 in the entry (`0xB9AB`–`0xB9B2`) and
//! `FFh` when dialogue 22 is begun (`0xB841`). Without item 13, code 0 of
//! the routine begins dialogue 21 while the byte is not `FFh` and stores
//! the line at `19D5h:0000h` once it is (`0xB849`–`0xB871`).

use super::logic::{
    ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, RESULT, ROOM, STATE_33B2, VERB, exit_to,
    install, leave, load_far, say, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0B80;
/// The room's routine, in that segment.
const ROUTINE: u16 = 0x000E;
/// Object 127, which the entry looks up (`0xB979`).
const OBJECT_127: u16 = 127;
/// Item 13, which code 0 of the routine asks the inventory for (`0xB823`)
/// and code 4 takes out of it (`0xB912`).
const ITEM_13: u16 = 13;
/// `0Dh`, which the handler compares the first operand with (`0xB9E3`).
const OPERAND_13: u16 = 13;
/// `[38E6h]`:`[38E8h]` holds the pointer to object 127 (`0xB981`).
const RECORD_127: u16 = 0x38E6;
/// `[38E4h]`: code 4 makes it 1 (`0xB8ED`). While it is not 0, a code 1, 2
/// or 3 makes it 0 and stores nothing else (`0xB87A`, `0xB8AC`, `0xB8B3`).
const SKIP_NEXT: u16 = 0x38E4;
/// `DS:28E6h`: the line "Sprechen wir mal …".
const LINE_28E6: u16 = 0x28E6;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xB974` to `0xB9B7`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xB974
    let rec = api.obj_find(OBJECT_127);
    store_far(api, RECORD_127, rec);
    install(api, rec, SEGMENT, ROUTINE); // 0xB98C
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry); // 0xB9A3
    if api.byte(STATE_33B2) == 0 {
        api.set_byte(STATE_33B2, 1); // 0xB9B2
    }
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xB9BC` to `0xBA26`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xB9C6
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            // 0xB9DC: verb 0 on operand 13.
            0xFFFF if api.word(VERB) == 0 && api.word(FIRST) == OPERAND_13 => {
                let line = api.ds(LINE_28E6);
                say(api, line.seg, line.off); // 0xB9EA
            }
            0xFFFF => api.default_response(), // 0xB9FC
            // 0xBA03
            5 if api.word(FIRST).wrapping_add(100) == 1 => exit_to(api, 7, 25), // 0xBA0E
            _ => {}                                                             // 0xBA1A
        }
    }
    api.frame_pass(); // 0xBA1A
    stays(api)
}

/// What codes 1, 2, 3 and 5 of the routine store (`0xB883`–`0xB8A4`,
/// `0xB8BC`–`0xB8DD` for codes 2 and 3, `0xB936`–`0xB957`), which differs
/// in two values: object 127's `+15h` becomes `at_15`, its frame 0, its
/// `+12h` 3 and its `+14h` `at_14`. They join at `0xB95C`–`0xB960` for the
/// 0 in its `+16h`.
fn fields(api: &mut dyn Api, at_15: u8, at_14: u8) {
    let rec = load_far(api, RECORD_127);
    api.set_far_byte(rec.at(0x15), at_15);
    api.obj_frame(rec, 0);
    let rec = load_far(api, RECORD_127);
    api.set_far_byte(rec.at(0x12), 3);
    api.set_far_byte(rec.at(0x14), at_14);
    api.set_far_word(rec.at(0x16), 0);
}

/// The routine of object 127, `0B80h:000Eh` (`0xB80E`–`0xB967`): codes 0
/// to 5 through the table at `0xB968`, which sends codes 2 and 3 to the
/// same place.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    match code {
        0 => {
            // 0xB823
            if api.inv_has(ITEM_13) != 0 {
                let rec = load_far(api, RECORD_127);
                api.dialogue_start(22, rec); // 0xB82F
                api.set_byte(STATE_33B2, 0xFF);
            } else if api.byte(STATE_33B2) != 0xFF {
                let rec = load_far(api, RECORD_127);
                api.dialogue_start(21, rec); // 0xB850
            } else {
                say(api, LINES_TALK, 0); // 0xB865
            }
        }
        // 0xB87A, 0xB8AC: both tests of `[38E4h]` lead to the same store.
        1..=3 if api.word(SKIP_NEXT) != 0 => api.set_word(SKIP_NEXT, 0), // 0xB8B3
        1 => fields(api, 5, 25),                                         // 0xB883
        2 | 3 => fields(api, 5, 100),                                    // 0xB8BC
        4 => {
            let rec = load_far(api, RECORD_127); // 0xB8E4
            api.set_far_byte(rec.at(0x15), 6);
            api.set_word(SKIP_NEXT, 1);
            api.obj_frame(rec, 5);
            let rec = load_far(api, RECORD_127);
            api.obj_invalidate(rec);
            api.inv_take(ITEM_13);
            let rec = load_far(api, RECORD_127);
            api.set_far_byte(rec.at(0x12), 3);
            api.set_far_byte(rec.at(0x14), 100);
            api.set_far_word(rec.at(0x16), 500);
            api.set_word(RESULT, 0);
        }
        5 => fields(api, 4, 55), // 0xB936
        _ => {}                  // 0xB966
    }
    true
}

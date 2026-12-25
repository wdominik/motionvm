//! Room 11.
//!
//! Re-expressed from the handler at `0CCBh:00DCh` (image `0xCD8C`–`0xCE32`)
//! and the routine it hands the engine for object 137, `0CCBh:000Ch`
//! (`0xCCBC`–`0xCD7F`, with its table at `0xCD80`), against [`Api`] alone.
//!
//! State: `[33B9h]` picks what code 0 of the routine does: at 1 dialogue
//! 16 is begun, at 2 dialogue 17, and at any other value the line at
//! `19D5h:0000h` is stored (`0xCCD1`–`0xCD19`). It becomes 2 when dialogue
//! 16 is begun (`0xCCEA`) and 3 on code 4 (`0xCD51`).

use super::logic::{
    ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, RESULT, ROOM, STATE_33B9, exit_to, install,
    leave, load_far, say, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0CCB;
/// The room's routine, in that segment.
const ROUTINE: u16 = 0x000C;
/// Object 137, which the entry looks up (`0xCD91`).
const OBJECT_137: u16 = 137;
/// Item 9, which code 4 of the routine puts in the inventory (`0xCD56`).
const ITEM_9: u16 = 9;
/// `[390Eh]`:`[3910h]` holds the pointer to object 137 (`0xCD9A`).
const RECORD_137: u16 = 0x390E;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xCD8C` to `0xCDC4`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xCD8C
    let rec = api.obj_find(OBJECT_137);
    store_far(api, RECORD_137, rec);
    install(api, rec, SEGMENT, ROUTINE); // 0xCDA5
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xCDC9` to `0xCE13`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xCDD3
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xCDE9
            // 0xCDF0
            5 if api.word(FIRST).wrapping_add(100) == 1 => exit_to(api, 1, 7), // 0xCDFB
            _ => {}                                                            // 0xCE07
        }
    }
    api.frame_pass(); // 0xCE07
    stays(api)
}

/// What codes 1, 2, 3 and 5 of the routine store (`0xCD21`–`0xCD2A`,
/// `0xCD31`–`0xCD3A`, `0xCD41`–`0xCD4A`, `0xCD66`–`0xCD6F`), which differs
/// in one value: object 137's `+12h` becomes 3 and its `+14h` `at_14`. The
/// four join at `0xCD74`–`0xCD78` for the 0 in its `+16h`.
fn fields(api: &mut dyn Api, at_14: u8) {
    let rec = load_far(api, RECORD_137);
    api.set_far_byte(rec.at(0x12), 3);
    api.set_far_byte(rec.at(0x14), at_14);
    api.set_far_word(rec.at(0x16), 0);
}

/// The routine of object 137, `0CCBh:000Ch` (`0xCCBC`–`0xCD7F`): codes 0
/// to 5 through the table at `0xCD80`.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    match code {
        0 => {
            // 0xCCD1
            let rec = load_far(api, RECORD_137);
            match api.byte(STATE_33B9) {
                1 => {
                    api.dialogue_start(16, rec); // 0xCCD8
                    api.set_byte(STATE_33B9, 2);
                }
                2 => api.dialogue_start(17, rec), // 0xCCF9
                _ => say(api, LINES_TALK, 0),     // 0xCD0D
            }
        }
        1 => fields(api, 13), // 0xCD21
        2 => fields(api, 30), // 0xCD31
        3 => fields(api, 50), // 0xCD41
        4 => {
            api.set_byte(STATE_33B9, 3); // 0xCD51
            api.inv_give(ITEM_9);
            api.set_word(RESULT, 0);
        }
        5 => fields(api, 9), // 0xCD66
        _ => {}              // 0xCD7E
    }
    true
}

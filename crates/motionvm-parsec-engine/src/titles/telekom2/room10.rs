//! Room 10.
//!
//! Re-expressed from the handler at `0CA4h:0153h` (image `0xCB93`–`0xCCBB`)
//! and the routine it hands the engine for object 136, `0CA4h:0008h`
//! (`0xCA48`–`0xCB86`, with its table at `0xCB87`), against [`Api`] alone.
//!
//! State: the entry tests five bytes in a row — `[33BAh]` is 0, `[33B3h]`
//! is `FFh`, `[33B1h]` is `FFh`, `[33B5h]` is 4, `[33BBh]` is not below 2
//! — before two stores, 1 to `[33BAh]` and 3 to `[33BBh]`
//! (`0xCBB4`–`0xCBDC`). Then `[33BAh]` at 0 gives object 136 the routine
//! (`0xCBE8`); at any other value the object's bit 0 is cleared and
//! `[33BBh]` made 3 (`0xCBFA`–`0xCC03`). `[33BBh]`: at 0, code 0 of the
//! routine begins dialogue 14 and makes it 1 (`0xCA76`); at any other
//! value it begins dialogue 15. At rest a 1 becomes 2 with item 4 in the
//! inventory and 0 without (`0xCC71`–`0xCC8B`).

use super::logic::{
    ENTRY, FIRST, HERE, MODE, PENDING, REC_FIRST_CEL, RESULT, ROOM, STATE_33B1, STATE_33B3,
    STATE_33B5, STATE_33BA, STATE_33BB, clear_flag, exit_to, install, leave, load_far, stays,
    store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0CA4;
/// The room's routine, in that segment.
const ROUTINE: u16 = 0x0008;
/// Object 136, which the entry looks up (`0xCB98`).
const OBJECT_136: u16 = 136;
/// Item 4, which code 4 of the routine puts in the inventory while
/// `[2202h]` is 14 (`0xCB37`) and the handler asks the inventory for at
/// rest (`0xCC78`).
const ITEM_4: u16 = 4;
/// Item 5, which code 4 of the routine puts in the inventory while
/// `[2202h]` is 15 (`0xCB41`).
const ITEM_5: u16 = 5;
/// `[390Ah]`:`[390Ch]` holds the pointer to object 136 (`0xCBA1`). Its
/// first cel is kept at `+1Ch` (`0xCBB0`).
const RECORD_136: u16 = 0x390A;
/// `+1Ch`: where the entry keeps object 136's first cel `+0Ch` (`0xCBB0`).
const SAVED_CEL: u16 = 0x1C;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xCB93` to `0xCC28`. `[33BBh]` is
/// made 3 at `0xCBDC` and again at `0xCC03`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xCB93
    let rec = api.obj_find(OBJECT_136);
    store_far(api, RECORD_136, rec);
    let cel = api.far_word(rec.at(REC_FIRST_CEL));
    api.set_far_word(rec.at(SAVED_CEL), cel);
    if api.byte(STATE_33BA) == 0
        && api.byte(STATE_33B3) == 0xFF
        && api.byte(STATE_33B1) == 0xFF
        && api.byte(STATE_33B5) == 4
        && api.byte(STATE_33BB) >= 2
    {
        api.set_byte(STATE_33BA, 1); // 0xCBD7
        api.set_byte(STATE_33BB, 3);
    }
    if api.byte(STATE_33BA) == 0 {
        install(api, rec, SEGMENT, ROUTINE); // 0xCBE8
    } else {
        clear_flag(api, rec); // 0xCBFA
        api.set_byte(STATE_33BB, 3);
        api.hotspot_follow(rec);
    }
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xCC2D` to `0xCC9C`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xCC37
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xCC51
            // 0xCC58
            5 if api.word(FIRST).wrapping_add(100) == 1 => exit_to(api, 1, 9), // 0xCC63
            0 if api.byte(STATE_33BB) == 1 => {
                // 0xCC71
                if api.inv_has(ITEM_4) != 0 {
                    api.set_byte(STATE_33BB, 2); // 0xCC84
                } else {
                    api.set_byte(STATE_33BB, 0); // 0xCC8B
                }
            }
            _ => {} // 0xCC90
        }
    }
    api.frame_pass(); // 0xCC90
    stays(api)
}

/// What codes 1, 2, 3 and 5 of the routine store (`0xCA93`–`0xCABF`,
/// `0xCAC7`–`0xCAF0`, `0xCAF8`–`0xCB21`, `0xCB4D`–`0xCB76`), which differs
/// in three values: object 136's `+0Ch` becomes its `+1Ch` plus `add`, its
/// `+15h` `at_15`, its frame 0, its `+12h` 3 and its `+14h` `at_14`. The
/// four join at `0xCB7B`–`0xCB7F` for the 0 in its `+16h`.
fn fields(api: &mut dyn Api, add: u16, at_15: u8, at_14: u8) {
    let rec = load_far(api, RECORD_136);
    let cel = api.far_word(rec.at(SAVED_CEL));
    api.set_far_word(rec.at(REC_FIRST_CEL), cel.wrapping_add(add));
    api.set_far_byte(rec.at(0x15), at_15);
    api.obj_frame(rec, 0);
    let rec = load_far(api, RECORD_136);
    api.set_far_byte(rec.at(0x12), 3);
    api.set_far_byte(rec.at(0x14), at_14);
    api.set_far_word(rec.at(0x16), 0);
}

/// The routine of object 136, `0CA4h:0008h` (`0xCA48`–`0xCB86`): codes 0
/// to 5 through the table at `0xCB87`.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    match code {
        0 => {
            // 0xCA5D
            let rec = load_far(api, RECORD_136);
            if api.byte(STATE_33BB) == 0 {
                api.dialogue_start(14, rec); // 0xCA64
                api.set_byte(STATE_33BB, 1);
            } else {
                api.dialogue_start(15, rec); // 0xCA7E
            }
        }
        1 => fields(api, 2, 4, 13), // 0xCA93
        2 => fields(api, 0, 3, 50), // 0xCAC7
        3 => fields(api, 0, 4, 90), // 0xCAF8
        4 => {
            match api.word(RESULT) {
                // 0xCB28
                14 => {
                    api.inv_give(ITEM_4); // 0xCB37
                }
                15 => {
                    api.inv_give(ITEM_5); // 0xCB41
                }
                _ => {} // 0xCB35
            }
            api.set_word(RESULT, 0); // 0xCB45
        }
        5 => fields(api, 0, 6, 30), // 0xCB4D
        _ => {}                     // 0xCB85
    }
    true
}

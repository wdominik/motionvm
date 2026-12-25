//! Room 14.
//!
//! Re-expressed from the handler at `0D24h:0093h` (image `0xD2D3`–`0xD549`)
//! and the routine it hands the engine for object 253, `0D24h:0008h`
//! (`0xD248`–`0xD2C8`), against [`Api`] alone.
//!
//! State: `[33ACh]`: with its bit 0 set the entry clears object 253's bit 0
//! (`0xD300`); with it clear the entry loads bank 2, sets up the walker at
//! `DS:2278h` and sets the object's bit (`0xD307`–`0xD341`). Outside modes 1
//! and 11 its values 1, 3 and `FFh` select the lines `0000h`, `0038h` and
//! `005Ch`, and any other the walks (`0xD39B`–`0xD3AF`). `[33BFh]`: set to
//! 1 before dialogue 18 (`0xD42C`); with `[3176h]` set, raised by 2 when it
//! is at most 3, else by 1 when it is below 8 (`0xD4A4`–`0xD4BC`).
//! `[33C0h]`: set to 1 on code 4 with result 26 (`0xD2A2`).

use super::logic::{
    self, ENTRY, HERE, MODE, OTHER, OTHER_ROUTINE, REC_FLAGS, RESULT, ROOM, STATE_33AC, STATE_33BF,
    STATE_33C0, VARIANT, WALKER, clear_flag, install, load_far, say, set_flag, stays, store_far,
};
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0D24;
/// The room's routine, in that segment.
const ROUTINE: u16 = 8;
/// Object 253.
const OBJECT_253: u16 = 253;
/// `[3916h]`:`[3918h]`: where the entry keeps object 253's record
/// (`0xD2E2`).
const RECORD_253: u16 = 0x3916;
/// `+28h` of a walker record, which the handler compares with 2 in the
/// figure's (`[2270h]`, `0xD4EA`, `0xD4F9`) and in the other walker's
/// (`[22A0h]`, `0xD44B`, `0xD500`).
const NODE: u16 = 0x28;
/// `[2AF6h]`: cleared after the poll unless the mode is 1 or 11 (`0xD37D`).
const EVENT: u16 = 0x2AF6;
/// `[3176h]`: cleared by the entry (`0xD35E`) and set by the routine on
/// code 4 with result 6 (`0xD29A`). At `0xD497` a nonzero word is cleared
/// and sends both walkers to node 2, and a zero one the figure alone.
const BOTH: u16 = 0x3176;
/// Local 0, which stands for the handler's SI: zero from `0xD364` on, and
/// the index the frame's branches go by.
const SLOT_SI: usize = 0;
/// The segment of the room's lines: `1ADBh:0000h` "Anscheinend keiner da …",
/// `0038h` "Die Stör-Leute sind eingeschlossen!" and `005Ch` "Die Stör-Leute
/// sind verhaftet!".
const LINES: u16 = 0x1ADB;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xD2D3` to `0xD368`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xD2D4
    let rec = api.obj_find(OBJECT_253);
    store_far(api, RECORD_253, rec);
    install(api, rec, SEGMENT, ROUTINE); // 0xD2ED
    if api.byte(STATE_33AC) & 1 != 0 {
        // 0xD300
        clear_flag(api, rec);
    } else {
        // 0xD307
        api.graphics_load(2, 2);
        store_far(api, OTHER_ROUTINE, Far::NULL);
        api.set_byte(OTHER + 0x14, api.byte(WALKER + 0x14).wrapping_sub(2));
        api.set_byte(OTHER + REC_FLAGS, 1);
        api.walker_snap(api.ds(OTHER), 3000, 1);
        let rec = load_far(api, RECORD_253);
        set_flag(api, rec);
    }
    // 0xD346
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY));
    api.visit_finish_entry();
    api.set_word(BOTH, 0);
    api.set_local(SLOT_SI, 0);
    api.set_word(RESULT, 0);
}

/// The head of a turn of the frame loop, `0xD36B` to `0xD383`: a click is
/// dropped but in the modes 1 and 11.
fn head(api: &mut dyn Api) -> bool {
    api.input_poll(); // 0xD36B
    if !matches!(api.word(MODE), 1 | 11) {
        api.set_word(EVENT, 0); // 0xD37D
    }
    true
}

/// One turn of the frame loop, `0xD36B` to `0xD519`.
fn frame(api: &mut dyn Api) -> bool {
    if !matches!(api.word(MODE), 1 | 11) {
        let step = api.local(SLOT_SI);
        match api.byte(STATE_33AC) {
            1 => line(api, step, 0),                              // 0xD3B1
            3 => line(api, step, 0x38),                           // 0xD3D6
            0xFF => line(api, step, 0x5C),                        // 0xD3F4
            _ if api.word(VARIANT) < 2 => single_walk(api, step), // 0xD412
            _ => walks(api, step),                                // 0xD458
        }
    }
    api.frame_pass(); // 0xD50D
    stays(api)
}

/// What `0xD3B1`, `0xD3D6` and `0xD3F4` do alike: the line at `off` and
/// mode 1, then a signed test of the value SI holds before its increment.
/// Above 0, the mode becomes 0 and the room word 8.
fn line(api: &mut dyn Api, step: u16, off: u16) {
    say(api, LINES, off);
    api.set_local(SLOT_SI, step.wrapping_add(1));
    if step.cast_signed() > 0 {
        api.set_word(MODE, 0); // 0xD3CD
        api.set_word(ROOM, 8); // 0xD4F1
    }
}

/// `0xD484`–`0xD492`: begins dialogue `index` with object 253's record,
/// then stores mode 11 and 1 in SI.
fn dialogue(api: &mut dyn Api, index: u16) {
    api.dialogue_start(index, load_far(api, RECORD_253)); // 0xD484
    api.set_word(MODE, 11);
    api.set_local(SLOT_SI, 1);
}

/// `0xD419`–`0xD455`, reached while `[2266h]` is below 2: SI 0, 1 and 2.
fn single_walk(api: &mut dyn Api, step: u16) {
    match step {
        0 => {
            // 0xD42C
            api.set_byte(STATE_33BF, 1);
            dialogue(api, 18);
        }
        1 => {
            // 0xD43D
            api.set_local(SLOT_SI, 2);
            api.walker_walk_to(api.ds(OTHER), 2, 1);
        }
        2 if api.word(OTHER + NODE) == 2 => api.set_word(ROOM, 32), // 0xD44B
        _ => {}                                                     // 0xD429
    }
}

/// `0xD458`–`0xD507`: SI 0 to 3 through the table at `0xD54A`.
fn walks(api: &mut dyn Api, step: u16) {
    match step {
        0 => {
            // 0xD469: the figure is sent to node 253.
            api.walker_walk_to(api.ds(WALKER), 253, 3);
            dialogue(api, 20);
        }
        1 => {
            // 0xD497
            if api.word(BOTH) != 0 {
                api.set_word(BOTH, 0); // 0xD49E
                let value = api.byte(STATE_33BF);
                if value <= 3 {
                    api.set_byte(STATE_33BF, value + 2); // 0xD4AB
                } else if value < 8 {
                    api.set_byte(STATE_33BF, value + 1); // 0xD4BC
                }
                api.set_local(SLOT_SI, 3);
                api.walker_walk_to(api.ds(OTHER), 2, 1);
            } else {
                api.set_local(SLOT_SI, 2); // 0xD4D5
            }
            api.walker_walk_to(api.ds(WALKER), 2, 1); // 0xD4D8
        }
        2 if api.word(WALKER + NODE) == 2 => api.set_word(ROOM, 8), // 0xD4EA
        3 if api.word(WALKER + NODE) == 2 && api.word(OTHER + NODE) == 2 => api.set_word(ROOM, 32), // 0xD4F9
        _ => {} // 0xD45F
    }
}

/// Everything after the frame loop, `0xD51E` to `0xD549`: bank 2 is freed
/// and `102Ch:0AB0h` called ahead of the words every handler ends with.
fn leave(api: &mut dyn Api) {
    api.graphics_free(2); // 0xD51E
    api.pointer_show();
    logic::leave(api); // 0xD52B
}

/// Object 253's routine, `0D24h:0008h`: codes 1 to 5 through the table at
/// `0xD2C9`. Codes 1, 2, 3 and 5 store 3 in the object's `+12h`, a byte of
/// their own in its `+14h` and 0 in its `+16h`.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    // 0xD256, table at 0xD2C9.
    let value = match code {
        1 => 13,  // 0xD25B
        2 => 50,  // 0xD26B
        3 => 100, // 0xD27B
        4 => {
            // 0xD28B
            match api.word(RESULT) {
                6 => api.set_word(BOTH, 1),        // 0xD29A
                26 => api.set_byte(STATE_33C0, 1), // 0xD2A2
                _ => {}
            }
            api.set_word(RESULT, 0); // 0xD2A7
            return true;
        }
        5 => 21, // 0xD2AF
        _ => return true,
    };
    let rec = load_far(api, RECORD_253);
    api.set_far_byte(rec.at(0x12), 3);
    api.set_far_byte(rec.at(0x14), value);
    api.set_far_word(rec.at(0x16), 0); // 0xD2C1
    true
}

//! Room 8.
//!
//! Re-expressed from the handler at `0C61h:000Bh` (image `0xC61B`–`0xC7FA`,
//! with the table of its exits at `0xC7FB`) against [`Api`] alone. The
//! room hands the engine no routine of its own.
//!
//! State: `[33ACh]`: at 1 the entry clears bit 0 of object 8
//! (`0xC637`–`0xC64F`); exit 2 tests its bit 0 (`0xC6D6`). `[33B2h]`:
//! while it is `FFh` and that bit clear, exit 2 stores the line `0088h`
//! and does not leave (`0xC6CF`–`0xC6E9`). `[33BFh]`: while it is not 0
//! and `[2266h]` is below 2, exit 2 stores the line `0000h` and does not
//! leave (`0xC6EB`–`0xC6F9`). `[33B0h]`: at 2, exit 13 does not leave;
//! while `[225Ah]` is 0 it makes the byte `FFh`, stores the line `0021h`
//! and calls `0x3EB8` (`0xC753`–`0xC78C`). `[2266h]`, a word compared
//! unsigned: exit 13 tests it before `[33B0h]`, and while it is not below
//! 2 asks for a walk to node 4 and stores the line `0000h`
//! (`0xC728`–`0xC74B`).

use super::logic::{
    EFFECT_13, ENTRY, FIRST, HERE, MODE, PENDING, POSE, ROOM, SAMPLE_4, STATE_33AC, STATE_33B0,
    STATE_33B2, STATE_33BF, VARIANT, WALKER, clear_flag, exit_to, leave_through, load_far, say,
    stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// Object 8, which the entry looks up while `[33ACh]` is 1 (`0xC63E`).
const OBJECT_8: u16 = 8;
/// Object 13, which the entry looks up while the entry word is above 0,
/// signed (`0xC654`–`0xC65D`).
const OBJECT_13: u16 = 13;
/// The segment of the room's lines: `1AC1h:0000h` "Ich ziehe mich …", `0021h`
/// "Moment... Da hat …" and `0088h` "Besser nicht. Vielleicht …".
const LINES: u16 = 0x1AC1;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xC61B` to `0xC671`. Both lookups
/// follow the shared entry, and bit 0 is cleared through each pointer as
/// it comes back, untested (`0xC64C`, `0xC669`).
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xC61F
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    if api.byte(STATE_33AC) == 1 {
        let rec = api.obj_find(OBJECT_8); // 0xC63E
        clear_flag(api, rec);
    }
    if api.word(ENTRY).cast_signed() > 0 {
        let rec = api.obj_find(OBJECT_13); // 0xC65B
        clear_flag(api, rec);
    }
    api.visit_finish_entry();
}

/// Mode 5, `0xC6A9` to `0xC79F`: the first operand plus 100, less 1 and
/// not above 12, picks its arm through the table at `0xC7FB`, which has
/// arms of its own for 1, 2, 4, 8 and 13. `0xC73F` stores the line
/// `0000h`, and `0xC74B` is the mode store it shares with the line
/// `0088h`.
fn exit(api: &mut dyn Api) {
    match api.word(FIRST).wrapping_add(100) {
        1 => exit_to(api, 1, 12), // 0xC6C0
        2 => {
            // 0xC6CF
            if api.byte(STATE_33B2) == 0xFF && api.byte(STATE_33AC) & 1 == 0 {
                say(api, LINES, 0x88); // 0xC6DD
            } else if api.byte(STATE_33BF) != 0 && api.word(VARIANT) < 2 {
                say(api, LINES, 0); // 0xC6F9
            } else {
                exit_to(api, 2, 14); // 0xC6FB
            }
        }
        4 => exit_to(api, 4, 19), // 0xC719
        8 => exit_to(api, 8, 23), // 0xC70A
        // 0xC728
        13 if api.word(VARIANT) >= 2 => {
            api.walker_walk_to(api.ds(WALKER), 4, 0); // 0xC72F
            say(api, LINES, 0);
        }
        13 if api.byte(STATE_33B0) == 2 => {
            // 0xC753
            if api.byte(POSE) == 0 {
                api.set_byte(STATE_33B0, 0xFF); // 0xC761
                let sample = load_far(api, SAMPLE_4);
                api.effect_play(sample, EFFECT_13, 0);
                say(api, LINES, 0x21);
                api.player_pose_begin();
            }
        }
        13 => exit_to(api, 13, 21), // 0xC793
        _ => {}                     // 0xC7BB
    }
}

/// One turn of the frame loop, `0xC676` to `0xC7C7`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xC680
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xC6A1
            5 => exit(api),                   // 0xC6A9
            // 0xC7A1: at rest while `[225Ah]` is 3.
            0 if api.byte(POSE) == 3 => {
                api.player_pose_end(); // 0xC7A8
                api.figure_face(api.ds(WALKER), 2);
            }
            _ => {} // 0xC7BB
        }
    }
    api.frame_pass(); // 0xC7BB
    stays(api)
}

/// Everything after the frame loop, `0xC7CC` to `0xC7FA`: with the entry
/// word `[2F98h]` at 13, bit 0 of the object at `[33A0h]` is cleared.
fn leave(api: &mut dyn Api) {
    leave_through(api, 13);
}

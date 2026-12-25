//! Room 9.
//!
//! Re-expressed from the handler at `0C81h:00A6h` (image `0xC8B6`–`0xCA37`,
//! with the two tables of its exits at `0xCA38` and `0xCA40`) and the two
//! routines it hands the engine: object 135's, `0C81h:0005h`
//! (`0xC815`–`0xC89A`), and that of objects 20 and 21, `0C81h:008Bh`
//! (`0xC89B`–`0xC8B5`), against [`Api`] alone.
//!
//! State: `[33B9h]` picks what code 0 of object 135's routine does: below
//! 6 dialogue 29 is begun, at 6 dialogue 30, at 7 dialogue 31, and above 7
//! the line at `19D5h:0000h` is stored (`0xC82B`–`0xC885`). It becomes 7
//! when dialogue 30 is begun (`0xC85F`). `[33BEh]` receives the low byte
//! of `[2202h]` on code 4, before the word is cleared (`0xC88D`–`0xC893`).

use super::logic::{
    ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, RESULT, ROOM, STATE_33B9, STATE_33BE,
    clear_flag, exit_to, install, leave_through, load_far, say, set_flag, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0C81;
/// Object 135's routine, in that segment (`0xC955`–`0xC95B`).
const ROUTINE_135: u16 = 0x0005;
/// The routine of objects 20 and 21, in that segment (`0xC910`, `0xC924`).
const ROUTINE_20_21: u16 = 0x008B;
/// Object 135, which the entry looks up (`0xC8BF`).
const OBJECT_135: u16 = 135;
/// Object 20, which the entry looks up (`0xC8CF`).
const OBJECT_20: u16 = 20;
/// Object 21, which the entry looks up (`0xC8DD`).
const OBJECT_21: u16 = 21;
/// `[3906h]`:`[3908h]` holds the pointer to object 135 (`0xC8C8`).
const RECORD_135: u16 = 0x3906;
/// `DS:2908h`: the line "Da mische ich …".
const LINE_2908: u16 = 0x2908;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xC8B6` to `0xC974`. A number drawn
/// from 0 to 4 that is not 0 clears bit 0 of objects 20 and 21; a 0 gives
/// both the routine and sets the bit (`0xC8EB`–`0xC930`).
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xC8BA
    let rec = api.obj_find(OBJECT_135);
    store_far(api, RECORD_135, rec);
    let first = api.obj_find(OBJECT_20);
    let second = api.obj_find(OBJECT_21);
    if api.random(0, 4) != 0 {
        clear_flag(api, first); // 0xC8FB
        clear_flag(api, second);
    } else {
        install(api, first, SEGMENT, ROUTINE_20_21); // 0xC910
        set_flag(api, first);
        install(api, second, SEGMENT, ROUTINE_20_21); // 0xC924
        set_flag(api, second);
    }
    api.hotspot_follow(first); // 0xC93B
    api.hotspot_follow(second);
    let rec = load_far(api, RECORD_135);
    install(api, rec, SEGMENT, ROUTINE_135); // 0xC955
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xC979` to `0xCA04`, behind its head ([`polled`]). In mode 5 the first
/// operand plus 100 is looked for among the four ids in the table at
/// `0xCA38` — 1, 2, 3 and 14 — and the table at `0xCA40` has the arm of
/// each.
fn frame(api: &mut dyn Api) -> bool {
    // 0xC983
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xC999
            // 0xC9A0
            5 => match api.word(FIRST).wrapping_add(100) {
                1 => exit_to(api, 1, 10),   // 0xC9C2
                2 => exit_to(api, 2, 25),   // 0xC9D0
                3 => exit_to(api, 3, 15),   // 0xC9DE
                14 => exit_to(api, 14, 21), // 0xC9EC
                _ => {}                     // 0xC9BC
            },
            _ => {} // 0xC997
        }
    }
    api.frame_pass(); // 0xC9F8
    stays(api)
}

/// Everything after the frame loop, `0xCA09` to `0xCA37`: with the entry
/// word `[2F98h]` at 14, bit 0 of the object at `[33A0h]` is cleared.
fn leave(api: &mut dyn Api) {
    leave_through(api, 14);
}

/// Code 0 of object 135's routine, `0xC82B` to `0xC88B`, by `[33B9h]`.
fn speak(api: &mut dyn Api) {
    let rec = load_far(api, RECORD_135);
    if api.byte(STATE_33B9) < 6 {
        api.dialogue_start(29, rec); // 0xC832
    } else if api.byte(STATE_33B9) == 6 {
        api.dialogue_start(30, rec); // 0xC84D
        api.set_byte(STATE_33B9, 7);
    } else if api.byte(STATE_33B9) == 7 {
        api.dialogue_start(31, rec); // 0xC86D
    } else {
        say(api, LINES_TALK, 0); // 0xC879
    }
}

/// The room's two routines. Object 135's, `0C81h:0005h`
/// (`0xC815`–`0xC89A`), acts on codes 0 and 4 and on no other; that of
/// objects 20 and 21, `0C81h:008Bh` (`0xC89B`–`0xC8B5`), stores the line
/// at `DS:2908h` and mode 1 on code 0 and nothing on any other.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    match off {
        ROUTINE_135 => match code {
            // 0xC815
            0 => speak(api), // 0xC82B
            4 => {
                let low = api.byte(RESULT); // 0xC88D
                api.set_byte(STATE_33BE, low);
                api.set_word(RESULT, 0);
            }
            _ => {} // 0xC899
        },
        ROUTINE_20_21 => {
            // 0xC89B
            if code == 0 {
                // 0xC89E
                let line = api.ds(LINE_2908);
                say(api, line.seg, line.off); // 0xC8A4
            }
        }
        _ => return false,
    }
    true
}

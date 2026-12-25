//! Room 1.
//!
//! Re-expressed from the handler at `0B15h:00C0h` (image `0xB210`–`0xB3AB`)
//! and the routine it hands the engine for objects 125 and 25,
//! `0B15h:0003h` (`0xB153`–`0xB203`), against [`Api`] alone.
//!
//! State:
//! - `[33ADh]`: at 1, verb 2 on object 144 places the order and makes it 2
//!   (`0xB2F3`, `0xB31A`); at 2 the figure speaks dialogue 47 and makes it
//!   3 (`0xB33C`, `0xB35F`).
//! - `[33B1h]`: anything but `FFh`, and verb 2 on object 144 gets the
//!   shared line `19A8h:011Bh`, "Ich bekomme keine Verbindung! …"
//!   (`0xB2E4`).
//! - `[33B6h]`: from 2 on, the entry clears object 125's bit 0 and sets
//!   object 25's (`0xB25A`), and the routine has a line in place of
//!   dialogue 13 (`0xB168`).
//! - `[33B8h]`: set to 1 when object 125 is spoken to while it is 0
//!   (`0xB181`, `0xB188`).

use super::logic::{
    EFFECT_13, ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, REC_FLAGS, RESULT, ROOM,
};
use super::logic::{SAMPLE_4, STATE_33AD, STATE_33B1, STATE_33B6, STATE_33B8, VERB, WALKER};
use super::logic::{install, leave, load_far, reply, stays, store_far};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0B15;
/// The room's routine, in that segment.
const ROUTINE: u16 = 0x0003;

/// Object 125, and `[38DCh]`:`[38DEh]`, where the handler keeps its
/// record.
const OBJECT_125: u16 = 0x7D;
const RECORD_125: u16 = 0x38DC;
/// Object 25, and `[38D8h]`:`[38DAh]` for its record.
const OBJECT_25: u16 = 0x19;
const RECORD_25: u16 = 0x38D8;

/// The segments of the room's lines: `1A63h:0000h` "Klar! Mit BTX …" and
/// `0053h` "Ich wüßte nicht …"; `19D5h:0000h` "Ich wüßte nicht …".
const LINES: u16 = 0x1A63;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xB210` to `0xB2A6`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xB210
    let rec = api.obj_find(OBJECT_125); // 0xB217
    store_far(api, RECORD_125, rec);
    let rec = api.obj_find(OBJECT_25); // 0xB226
    store_far(api, RECORD_25, rec);
    let first = load_far(api, RECORD_125);
    install(api, first, SEGMENT, ROUTINE); // 0xB237
    let second = load_far(api, RECORD_25);
    install(api, second, SEGMENT, ROUTINE); // 0xB247
    // 0xB253: for an entry other than −1, the later stage swaps the two.
    if api.word(ENTRY) != 0xFFFF && api.byte(STATE_33B6) >= 2 {
        let flags = api.far_byte(first.at(REC_FLAGS));
        api.set_far_byte(first.at(REC_FLAGS), flags & 0xFE); // 0xB265
        let flags = api.far_byte(second.at(REC_FLAGS));
        api.set_far_byte(second.at(REC_FLAGS), flags | 1); // 0xB26E
        api.hotspot_follow(first); // 0xB27B
        api.hotspot_follow(second); // 0xB28B
    }
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room); // 0xB29A
    api.visit_enter(room, entry); // 0xB29E
    api.visit_finish_entry(); // 0xB2A6
}

/// One turn of the frame loop, `0xB2AB` to `0xB389`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xB2B5: nothing of the room's own while a walk is under way.
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            // 0xB2D6: verb 2 on object 144 places the order.
            0xFFFF if api.word(VERB) == 2 && api.word(FIRST) == 0x2C => {
                if api.byte(STATE_33B1) != 0xFF {
                    api.fixed_response(); // 0xB2EB
                } else {
                    if api.byte(STATE_33AD) == 1 {
                        let sample = load_far(api, SAMPLE_4);
                        api.effect_play(sample, EFFECT_13, 0); // 0xB306
                        reply(api, LINES, 0); // 0xB30E
                        api.set_byte(STATE_33AD, 2);
                    } else {
                        reply(api, LINES, 0x53); // 0xB321
                    }
                    api.set_word(MODE, 1); // 0xB32D
                }
            }
            0xFFFF => api.default_response(), // 0xB335
            // 0xB33C: at rest with the order placed, the figure turns and
            // speaks of it.
            0 if api.byte(STATE_33AD) == 2 => {
                let walker = api.ds(WALKER);
                api.figure_face(walker, 2); // 0xB349
                api.dialogue_start(0x2F, walker); // 0xB357
                api.set_byte(STATE_33AD, 3);
            }
            // 0xB366: the exit with id 1.
            5 if api.word(FIRST).wrapping_add(0x64) == 1 => {
                api.set_word(ENTRY, 1);
                api.set_word(ROOM, 6);
            }
            _ => {}
        }
    }
    api.frame_pass(); // 0xB37D
    stays(api)
}

/// The routine of objects 125 and 25, `0B15h:0003h`: codes 0 to 5 through
/// the table at `0B15h:00B4h`.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    let rec = load_far(api, RECORD_125);
    match code {
        0 => {
            // 0xB168: spoken to.
            if api.byte(STATE_33B6) < 2 {
                api.dialogue_start(0x0D, rec); // 0xB179
                if api.byte(STATE_33B8) == 0 {
                    api.set_byte(STATE_33B8, 1);
                }
            } else {
                reply(api, LINES_TALK, 0); // 0xB18F
                api.set_word(MODE, 1);
            }
        }
        // 0xB1A3, 0xB1B3, 0xB1C3: object 125's `+12h` to 3 and its `+14h`
        // by the code, then the tail the three share.
        1..=3 => {
            api.set_far_byte(rec.at(0x12), 3);
            api.set_far_byte(rec.at(0x14), [0x15, 0x64, 0xC8][usize::from(code) - 1]);
            api.set_far_word(rec.at(0x16), 0); // 0xB1D5
            api.set_far_byte(rec.at(0x15), 6);
        }
        4 => api.set_word(RESULT, 0), // 0xB1E2
        5 => {
            api.set_far_byte(rec.at(0x12), 0); // 0xB1EE
            api.obj_frame(rec, 0); // 0xB1FA
        }
        _ => {}
    }
    true
}

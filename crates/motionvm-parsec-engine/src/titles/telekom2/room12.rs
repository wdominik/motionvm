//! Room 12.
//!
//! Re-expressed from the handler at `0CE3h:002Fh` (image `0xCE5F`–`0xCFD6`)
//! and the routine it stores in the figure's walker record (`+18h`,
//! `[2260h]`:`[2262h]`), `0CE3h:0003h` (`0xCE33`–`0xCE5E`), against [`Api`]
//! alone.
//!
//! State: `[33C1h]`: while it is not 0, the entry clears it and sets bit 0
//! of object 111 (`0xCE7B`–`0xCE98`). `[33C0h]`: at 0, verb 2 on operand
//! 38 stores the line `0076h` (`0xCEF1`–`0xCEFE`). `[33ACh]` is tested
//! behind it: at 2 or 3 the line `0000h` is stored, at `FFh` the line
//! `0039h`, and at any other value dialogue 52 is begun
//! (`0xCF0D`–`0xCF45`). At rest, while `[3136h]` is 1, a `[33ACh]` of 0
//! becomes 1 (`0xCF8E`), and while `[3136h]` is 3, a `[33ACh]` of 1
//! becomes 0 (`0xCF9C`). `[2260h]`:`[2262h]` is stored once, in the entry
//! (`0xCEA7`–`0xCEAD`).

use super::logic::{
    ENTRY, EXIT_1, FIRST, HERE, MODE, PENDING, RESULT, ROOM, STATE_33AC, STATE_33C0, STATE_33C1,
    VERB, WALKER, WALKER_ROUTINE, exit_to, leave, reply, set_flag, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0CE3;
/// The room's routine, in that segment.
pub(super) const ROUTINE: u16 = 0x0003;
/// The segment of the room's lines: `1AD0h:0000h` "Lieber nicht! Ich …",
/// `0039h` "Wozu? Die Polizei …" and `0076h` "Ich sollte mich …".
const LINES: u16 = 0x1AD0;
/// Object 111, which the entry looks up while `[33C1h]` is not 0
/// (`0xCE87`).
const OBJECT_111: u16 = 111;
/// `26h`, which the handler compares the first operand with (`0xCEEA`):
/// what an id of 138 comes as.
const OPERAND_138: u16 = 38;
/// `[3136h]`: while `[2202h]` is 22, 23 or 24, code 4 of the routine
/// stores that word less 21 here (`0xCE3C`–`0xCE54`). At rest the handler
/// tests it for 1 and for 3 and clears it (`0xCF71`–`0xCFA1`).
const WORD_3136: u16 = 0x3136;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xCE5F` to `0xCEB3`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xCE63
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, entry);
    if api.byte(STATE_33C1) != 0 {
        api.set_byte(STATE_33C1, 0); // 0xCE82
        let rec = api.obj_find(OBJECT_111);
        set_flag(api, rec);
        api.hotspot_follow(rec);
    }
    store_far(
        api,
        WALKER_ROUTINE,
        Far {
            seg: SEGMENT,
            off: ROUTINE,
        },
    ); // 0xCEA7
    api.visit_finish_entry();
}

/// Verb 2 on operand 38, `0xCEF1` to `0xCF53`. The three lines share the
/// mode store at `0xCF04`; dialogue 52 is begun with the figure's walker
/// record for its speaker, and mode 11 stored behind it.
fn verb_2_on_138(api: &mut dyn Api) {
    if api.byte(STATE_33C0) == 0 {
        reply(api, LINES, 0x76); // 0xCEF8
    } else {
        match api.byte(STATE_33AC) {
            2 | 3 => reply(api, LINES, 0),   // 0xCF23
            0xFF => reply(api, LINES, 0x39), // 0xCF31
            _ => {
                api.dialogue_start(52, api.ds(WALKER)); // 0xCF3F
                api.set_word(MODE, 11);
                return;
            }
        }
    }
    api.set_word(MODE, 1); // 0xCF04
}

/// Mode 0, `0xCF71` to `0xCFA1`: nothing while `[3136h]` is 0. Else the
/// word is cleared, whatever it was, behind the two tests of `[33ACh]`
/// for a 1 and for a 3 in it.
fn at_rest(api: &mut dyn Api) {
    match api.word(WORD_3136) {
        0 => return,                                                   // 0xCF76
        1 if api.byte(STATE_33AC) == 0 => api.set_byte(STATE_33AC, 1), // 0xCF87
        3 if api.byte(STATE_33AC) == 1 => api.set_byte(STATE_33AC, 0), // 0xCF95
        _ => {}                                                        // 0xCFA1
    }
    api.set_word(WORD_3136, 0); // 0xCFA1
}

/// One turn of the frame loop, `0xCEB8` to `0xCFB3`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    // 0xCEC2
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF if api.word(VERB) == 2 && api.word(FIRST) == OPERAND_138 => verb_2_on_138(api), // 0xCEE3
            0xFFFF => api.default_response(), // 0xCF55
            // 0xCF5C
            5 if api.word(FIRST) == EXIT_1 => exit_to(api, 1, 8), // 0xCF63
            0 => at_rest(api),                                    // 0xCF71
            _ => {}                                               // 0xCFA7
        }
    }
    api.frame_pass(); // 0xCFA7
    stays(api)
}

/// The routine in the figure's walker record, `0CE3h:0003h`
/// (`0xCE33`–`0xCE5E`), which acts on code 4 alone: while `[2202h]` is 22,
/// 23 or 24, that word less 21 goes to `[3136h]` (`0xCE3C`–`0xCE54`); then
/// `[2202h]` is cleared (`0xCE57`).
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    if code == 4 {
        let result = api.word(RESULT); // 0xCE3C
        if (22..=24).contains(&result) {
            api.set_word(WORD_3136, result - 21); // 0xCE4E
        }
        api.set_word(RESULT, 0); // 0xCE57
    }
    true
}

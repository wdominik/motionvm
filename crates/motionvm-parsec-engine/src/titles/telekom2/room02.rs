//! Room 2.
//!
//! Re-expressed from the handler at `0B3Ah:01B7h` (image `0xB557`–`0xB80D`)
//! and the two routines it hands the engine: object 126's, `0B3Ah:000Ch`
//! (`0xB3AC`–`0xB52F`, with its table at `0xB530`), and that of objects 20
//! to 23, `0B3Ah:019Ch` (`0xB53C`–`0xB556`), against [`Api`] alone.
//!
//! State: `[33B4h]` becomes 1 when dialogue 7 is begun while it is 0
//! (`0xB3DA`) and 2 when dialogue 8 is begun (`0xB3FB`). While it is 2 the
//! entry clears object 126's bit 0 and nulls the pointer to it
//! (`0xB571`–`0xB591`), and the handler's end clears bit 0 through that
//! pointer unless it is null (`0xB7D4`–`0xB7E8`). `[33AEh]`: at 2 object 126's
//! routine begins dialogue 8 and makes it 3 (`0xB3E2`–`0xB400`), at 1 it
//! begins dialogue 9 and makes it 2 (`0xB408`–`0xB421`); `[33B4h]` at 0 is
//! tested before both.

use super::logic::{
    self, ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, REC_FIRST_CEL, RESULT, ROOM, STATE_33AE,
    STATE_33B4, clear_flag, exit_to, install, keep, kept, load_far, say, set_flag, stays,
    store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0B3A;
/// Object 126's routine, in that segment (`0xB5A4`–`0xB5AA`).
const ROUTINE_126: u16 = 0x000C;
/// The routine of objects 20 to 23, in that segment (`0xB617`, `0xB66D`,
/// `0xB6B2`, `0xB6C6`).
const ROUTINE_20_23: u16 = 0x019C;
/// Object 126, which the entry looks up (`0xB562`).
const OBJECT_126: u16 = 126;
/// `[38E0h]`:`[38E2h]` holds the pointer to object 126 (`0xB56A`); the
/// entry nulls it while `[33B4h]` is 2 (`0xB58B`).
const RECORD_126: u16 = 0x38E0;
/// `[2E48h]`: a word the handler zeroes (`0xB5FE`, `0xB74F`) and compares,
/// unsigned, with the limit in SI (`0xB749`).
const WORD_2E48: u16 = 0x2E48;
/// `[2E4Ah]`: a word the handler zeroes (`0xB654`, `0xB78C`) and compares,
/// unsigned, with the limit in DI (`0xB786`).
const WORD_2E4A: u16 = 0x2E4A;
/// The local that stands for SI once the lookups are done, the limit
/// `[2E48h]` is compared with. The local pairs 0 and 2 hold the pointers
/// to objects 20 and 21, BP−10h and BP−0Ch.
const LIMIT_20: usize = 4;
/// The local that stands for DI, the limit `[2E4Ah]` is compared with.
const LIMIT_21: usize = 5;
/// `+1Ch`: where the entry keeps object 126's first cel `+0Ch` (`0xB5B4`).
const SAVED_CEL: u16 = 0x1C;
/// `DS:28BEh`: the line "Lieber nicht, ich …".
const LINE_28BE: u16 = 0x28BE;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xB557` to `0xB706`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xB55D
    let rec = api.obj_find(OBJECT_126);
    store_far(api, RECORD_126, rec);
    if api.byte(STATE_33B4) == 2 {
        clear_flag(api, rec); // 0xB578
        api.hotspot_follow(rec);
        store_far(api, RECORD_126, Far::NULL);
    }
    let rec = load_far(api, RECORD_126);
    if rec != Far::NULL {
        install(api, rec, SEGMENT, ROUTINE_126); // 0xB5A0
        let cel = api.far_word(rec.at(REC_FIRST_CEL));
        api.set_far_word(rec.at(SAVED_CEL), cel);
    }

    // 0xB5B8: SI counts down before each lookup of SI + 20, and each
    // pointer is stored as it is found, at BP−10h + 4·SI (`0xB5D3`). The
    // frame loop reads those of objects 20 and 21 alone, which are the
    // locals kept here.
    let object_23 = api.obj_find(23);
    let object_22 = api.obj_find(22);
    let object_21 = api.obj_find(21);
    let object_20 = api.obj_find(20);
    keep(api, 0, object_20);
    keep(api, 2, object_21);
    if api.random(0, 2) != 0 {
        api.set_local(LIMIT_20, 0xFFFF); // 0xB5F1
        clear_flag(api, object_20);
    } else {
        api.set_word(WORD_2E48, 0); // 0xB5FE
        let limit = api.random(700, 1000);
        api.set_local(LIMIT_20, limit);
        install(api, object_20, SEGMENT, ROUTINE_20_23); // 0xB617
        set_flag(api, object_20);
    }
    api.hotspot_follow(object_20); // 0xB62E
    if api.random(0, 5).cast_signed() > 1 {
        api.set_local(LIMIT_21, 0xFFFF); // 0xB647
        clear_flag(api, object_21);
    } else {
        api.set_word(WORD_2E4A, 0); // 0xB654
        let limit = api.random(700, 1000);
        api.set_local(LIMIT_21, limit);
        install(api, object_21, SEGMENT, ROUTINE_20_23); // 0xB66D
        set_flag(api, object_21);
    }
    api.hotspot_follow(object_21); // 0xB684
    if api.random(0, 8).cast_signed() > 3 {
        clear_flag(api, object_22); // 0xB69D
        clear_flag(api, object_23);
    } else {
        install(api, object_22, SEGMENT, ROUTINE_20_23); // 0xB6AF
        set_flag(api, object_22);
        install(api, object_23, SEGMENT, ROUTINE_20_23); // 0xB6C6
        set_flag(api, object_23);
    }
    api.hotspot_follow(object_22); // 0xB6DD
    api.hotspot_follow(object_23);
    let entry = api.word(ENTRY);
    let room = api.word(ROOM);
    api.set_word(HERE, room); // 0xB6FA
    api.visit_enter(room, entry);
    api.visit_finish_entry();
}

/// The words at `0xB749`–`0xB77E` and again at `0xB786`–`0xB7BB`: the
/// unsigned comparison of the word at `word` with the local `limit`, and
/// what follows when the word is above it: the word is zeroed, a new limit
/// drawn from 700 to 1000, and the object's `+12h` becomes 5, its `+9` 0
/// and its `+0Ah` its `+0Ch`. No word is above a limit of `FFFFh`.
fn over_limit(api: &mut dyn Api, word: u16, limit: usize, rec: Far) {
    if api.word(word) > api.local(limit) {
        api.set_word(word, 0); // 0xB74F, 0xB78C
        let next = api.random(700, 1000);
        api.set_local(limit, next);
        api.set_far_byte(rec.at(0x12), 5);
        api.set_far_byte(rec.at(9), 0);
        let cel = api.far_word(rec.at(REC_FIRST_CEL));
        api.set_far_word(rec.at(0x0A), cel);
        api.obj_invalidate(rec);
    }
}

/// One turn of the frame loop, `0xB70B` to `0xB7CF`, behind its head ([`polled`]). The two comparisons
/// are made even while a walk is pending (`0xB71A`).
fn frame(api: &mut dyn Api) -> bool {
    // 0xB715
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => api.default_response(), // 0xB72B
            // 0xB732
            5 if api.word(FIRST).wrapping_add(100) == 2 => exit_to(api, 2, 5), // 0xB73D
            _ => {}                                                            // 0xB749
        }
    }
    let object_20 = kept(api, 0);
    over_limit(api, WORD_2E48, LIMIT_20, object_20);
    let object_21 = kept(api, 2);
    over_limit(api, WORD_2E4A, LIMIT_21, object_21);
    api.frame_pass(); // 0xB7C3
    stays(api)
}

/// Everything after the frame loop, `0xB7D4` to `0xB80D`: while `[33B4h]`
/// is 2 and the pointer at `[38E0h]` is not null, bit 0 of the object it
/// points to is cleared; then the words every handler ends with (`0xB7ED`).
fn leave(api: &mut dyn Api) {
    let rec = load_far(api, RECORD_126);
    if api.byte(STATE_33B4) == 2 && rec != Far::NULL {
        clear_flag(api, rec); // 0xB7E4
    }
    logic::leave(api); // 0xB7ED
}

/// Code 0 of object 126's routine, `0xB3C1` to `0xB457`: four tests in
/// this order, and the line at `19D5h:0000h` when none of them holds.
fn speak(api: &mut dyn Api, rec: Far) {
    if api.byte(STATE_33B4) == 0 {
        api.dialogue_start(7, rec); // 0xB3C8
        api.set_byte(STATE_33B4, 1);
    } else if api.byte(STATE_33AE) == 2 {
        api.dialogue_start(8, rec); // 0xB3E9
        api.set_byte(STATE_33B4, 2);
        api.set_byte(STATE_33AE, 3);
    } else if api.byte(STATE_33AE) == 1 {
        api.dialogue_start(9, rec); // 0xB40F
        api.set_byte(STATE_33AE, 2);
    } else if api.byte(STATE_33B4) == 1 {
        api.dialogue_start(7, rec); // 0xB430
    } else {
        say(api, LINES_TALK, 0); // 0xB445
    }
}

/// What codes 1, 2, 3 and 5 of object 126's routine store
/// (`0xB45A`–`0xB486`, `0xB48E`–`0xB4B7`, `0xB4BE`–`0xB4E7`,
/// `0xB4F6`–`0xB51F`), which differs in three values: the object's `+0Ch`
/// becomes its `+1Ch` plus `add`, its `+15h` `at_15`, its frame 0, its
/// `+12h` 3 and its `+14h` `at_14`. The four join at `0xB524`–`0xB528` for
/// the 0 in its `+16h`.
fn fields(api: &mut dyn Api, rec: Far, add: u16, at_15: u8, at_14: u8) {
    let cel = api.far_word(rec.at(SAVED_CEL));
    api.set_far_word(rec.at(REC_FIRST_CEL), cel.wrapping_add(add));
    api.set_far_byte(rec.at(0x15), at_15);
    api.obj_frame(rec, 0);
    let rec = load_far(api, RECORD_126);
    api.set_far_byte(rec.at(0x12), 3);
    api.set_far_byte(rec.at(0x14), at_14);
    api.set_far_word(rec.at(0x16), 0);
}

/// The room's two routines. Object 126's, `0B3Ah:000Ch`
/// (`0xB3AC`–`0xB52F`), takes codes 0 to 5 through the table at `0xB530`;
/// that of objects 20 to 23, `0B3Ah:019Ch` (`0xB53C`–`0xB556`), stores the
/// line at `DS:28BEh` and mode 1 on code 0 and nothing on any other.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    match off {
        ROUTINE_126 => {
            // 0xB3AC
            let rec = load_far(api, RECORD_126);
            match code {
                0 => speak(api, rec),             // 0xB3C1
                1 => fields(api, rec, 2, 2, 25),  // 0xB45A
                2 => fields(api, rec, 0, 3, 100), // 0xB48E
                3 => fields(api, rec, 0, 3, 150), // 0xB4BE
                4 => api.set_word(RESULT, 0),     // 0xB4EE
                5 => fields(api, rec, 0, 4, 90),  // 0xB4F6
                _ => {}                           // 0xB52E
            }
        }
        ROUTINE_20_23 => {
            // 0xB53C
            if code == 0 {
                // 0xB53F
                let line = api.ds(LINE_28BE);
                say(api, line.seg, line.off); // 0xB545
            }
        }
        _ => return false,
    }
    true
}

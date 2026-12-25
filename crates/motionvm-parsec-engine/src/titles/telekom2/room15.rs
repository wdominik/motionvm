//! Room 15.
//!
//! Re-expressed from the handler at `0D55h:02F5h` (image `0xD845`–`0xDB63`)
//! and the routines it hands the engine for objects 142, 141 and 136 —
//! `0D55h:0002h` (`0xD552`–`0xD6BC`), `0D55h:0179h` (`0xD6C9`–`0xD753`) and
//! `0D55h:0210h` (`0xD760`–`0xD838`) — against [`Api`] alone.
//!
//! State: `[33BAh]`: the entry makes a 0 into 1, and stores 3 in `[33BBh]`,
//! when `[33B3h]` and `[33B1h]` are `FFh`, `[33B5h]` is 4 and `[33BBh]` is
//! at least 2 (`0xD8CE`–`0xD8F6`). While it is not 0 the entry sets object
//! 136's bit 0 (`0xD906`); a 1 becomes 2 when `[33BCh]` is `FFh` (`0xD92E`),
//! and a 2 becomes 3 when `[33ACh]` is `FFh` (`0xD942`). At 2, once
//! `[2E52h]` is above SI, the frame goes by object 251's bit 0: set, it
//! sets object 250's and clears 251's, and clear, the reverse
//! (`0xDAE1`–`0xDB1F`). It selects object 136's dialogue, and the one begun
//! at 3 makes it `FFh` (`0xD775`–`0xD7D0`, `0xDA6B`–`0xDAC5`); at `FFh`,
//! mode 0 with DI zero stores −1 in the room word (`0xDAD4`). Above 1 it
//! selects the line `003Dh` over `0000h` (`0xD9D6`). `[33AEh]`: code 0 of
//! object 142's routine at 5 makes it 6 and begins dialogue 35, and at 6
//! begins dialogue 36 (`0xD568`–`0xD598`); at any other value it names the
//! line `19D5h:0000h` unless `[33BAh]` is 0 (`0xD59C`, `0xD652`). Code 4 of
//! that routine stores `FFh` (`0xD696`). `[33BCh]`: below 4 it selects
//! dialogue 48 over 49 (`0xD77C`, `0xDA72`). `[33B5h]`: at 4 it selects
//! dialogue 62 over 34 (`0xD631`), 32 over 33 (`0xD6DB`) and the line
//! `007Ch` over `0056h` (`0xDA0E`), and is one of the entry's conditions
//! (`0xD8E3`).

use super::logic::{
    ENTRY, FIRST, HERE, LINES_TALK, MODE, PENDING, RESULT, ROOM, STATE_33AC, STATE_33AE,
    STATE_33B1, STATE_33B3, STATE_33B5, STATE_33BA, STATE_33BB, STATE_33BC, VERB, WALKER,
    clear_flag, exit_to, flagged, install, keep, kept, leave, load_far, say, set_flag, stays,
    store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0D55;
/// `[3922h]`:`[3924h]`: where the entry keeps object 142's record
/// (`0xD859`).
const RECORD_142: u16 = 0x3922;
/// `[391Eh]`:`[3920h]`: the same for object 141 (`0xD869`).
const RECORD_141: u16 = 0x391E;
/// `[391Ah]`:`[391Ch]`: the same for object 136 (`0xD879`).
const RECORD_136: u16 = 0x391A;
/// Object 142's routine, in that segment (`0xD8A8`).
const ROUTINE_142: u16 = 2;
/// Object 141's routine (`0xD8B8`).
const ROUTINE_141: u16 = 0x179;
/// Object 136's routine (`0xD8C8`).
const ROUTINE_136: u16 = 0x210;
/// `[2240h]`:`[2242h]`: the far pointer the routine `0002h` writes the
/// time's text through (`0xD5B3`).
const TIME_TEXT: u16 = 0x2240;
/// `[2E52h]`: zeroed at `0xD950` and `0xDAEE` and compared, unsigned, with
/// SI at `0xDAE8`.
const TICKS: u16 = 0x2E52;
/// Locals 0 and 1, BP−4: object 250's record (`0xD889`).
const RECORD_250: usize = 0;
/// Locals 2 and 3, BP−8: object 251's record (`0xD898`).
const RECORD_251: usize = 2;
/// Local 4, which stands for the handler's SI: what [`TICKS`] is compared
/// with, an answer of `1842h:002Eh` (`0xD96A`, `0xDB30`).
const LIMIT: usize = 4;
/// Local 5, which stands for the handler's DI: `[33BAh]` as the entry
/// leaves it (`0xD983`), cleared at `0xDAD0`.
const AT_ENTRY: usize = 5;
/// The segment of the room's lines: `1AE3h:0000h` "Die Monitore sind …",
/// `003Dh` "Der Empfang ist gestört.", `0056h` "Er scheint sich …" and `007Ch`
/// "Er scheint gute …".
const LINES: u16 = 0x1AE3;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xD845` to `0xD998`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xD84B
    // 0xD850, 0xD860, 0xD870
    for (id, addr) in [(142, RECORD_142), (141, RECORD_141), (136, RECORD_136)] {
        let rec = api.obj_find(id);
        store_far(api, addr, rec);
    }
    let object_250 = api.obj_find(250);
    keep(api, RECORD_250, object_250);
    let object_251 = api.obj_find(251);
    keep(api, RECORD_251, object_251);
    // 0xD89E, 0xD8AE, 0xD8BE
    for (addr, off) in [
        (RECORD_142, ROUTINE_142),
        (RECORD_141, ROUTINE_141),
        (RECORD_136, ROUTINE_136),
    ] {
        let rec = load_far(api, addr);
        install(api, rec, SEGMENT, off);
    }
    if api.byte(STATE_33BA) == 0
        && api.byte(STATE_33B3) == 0xFF
        && api.byte(STATE_33B1) == 0xFF
        && api.byte(STATE_33B5) == 4
        && api.byte(STATE_33BB) >= 2
    {
        api.set_byte(STATE_33BA, 1); // 0xD8F1
        api.set_byte(STATE_33BB, 3);
    }
    if api.byte(STATE_33BA) != 0 {
        let rec = load_far(api, RECORD_136); // 0xD902
        set_flag(api, rec);
        api.hotspot_follow(rec);
    }
    if api.byte(STATE_33BA) == 1 && api.byte(STATE_33BC) == 0xFF {
        api.set_byte(STATE_33BA, 2); // 0xD935
    }
    if api.byte(STATE_33BA) == 2 {
        set_flag(api, object_250); // 0xD93A
        if api.byte(STATE_33AC) == 0xFF {
            api.set_byte(STATE_33BA, 3); // 0xD949
        } else {
            api.set_word(TICKS, 0); // 0xD950
            clear_flag(api, object_251);
            let limit = api.random(5, 15);
            api.set_local(LIMIT, limit);
        }
    }
    if api.byte(STATE_33BA) == 3 {
        set_flag(api, object_250); // 0xD96E
        clear_flag(api, object_251);
    }
    api.set_local(AT_ENTRY, u16::from(api.byte(STATE_33BA))); // 0xD97E
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY));
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xD99D` to `0xDB3E`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => action(api), // 0xD9C8
            // 0xDA39
            5 if api.word(FIRST).wrapping_add(100) == 3 => exit_to(api, 3, 9),
            0 if api.local(AT_ENTRY) != 0 => {
                // 0xDA5A: the figure is sent to node 136.
                api.walker_walk_to(api.ds(WALKER), 136, 2);
                speak_136(api);
                api.set_word(MODE, 11); // 0xDACA
                api.set_local(AT_ENTRY, 0);
            }
            0 if api.byte(STATE_33BA) == 0xFF => api.set_word(ROOM, 0xFFFF), // 0xDAD4
            _ => {}
        }
    }
    // 0xDAE1, which the test for a pending walk at 0xD9A7 jumps to as well.
    if api.byte(STATE_33BA) == 2 && api.word(TICKS) > api.local(LIMIT) {
        api.set_word(TICKS, 0);
        let object_250 = kept(api, RECORD_250);
        let object_251 = kept(api, RECORD_251);
        let limit = if flagged(api, object_251) {
            set_flag(api, object_250); // 0xDAFE
            clear_flag(api, object_251);
            api.random(5, 15)
        } else {
            clear_flag(api, object_250); // 0xDB14
            set_flag(api, object_251);
            api.random(0, 2)
        };
        api.set_local(LIMIT, limit);
    }
    api.frame_pass(); // 0xDB32
    stays(api)
}

/// `0xD9C8`–`0xDA31`: verb 3 on operand 75 or 41 names a line of the
/// room's; anything else gets the shared answer.
fn action(api: &mut dyn Api) {
    let off = match (api.word(VERB), api.word(FIRST)) {
        (3, 75) if api.byte(STATE_33BA) <= 1 => 0,    // 0xD9DD
        (3, 75) => 0x3D,                              // 0xD9EB
        (3, 41) if api.byte(STATE_33B5) == 4 => 0x7C, // 0xDA15
        (3, 41) => 0x56,                              // 0xDA23
        _ => {
            // 0xDA31
            api.default_response();
            return;
        }
    };
    say(api, LINES, off); // 0xD9F7: the mode store the four share.
}

/// Object 136's dialogue by `[33BAh]`. The same tests stand at `0xD775`,
/// code 0 of its routine, and at `0xDA6B` in the frame.
fn speak_136(api: &mut dyn Api) {
    let index = match api.byte(STATE_33BA) {
        0 | 1 if api.byte(STATE_33BC) < 4 => 48, // 0xD783, 0xDA79
        0 | 1 => 49,                             // 0xD798, 0xDA8D
        2 => 50,                                 // 0xD7AB, 0xDAA0
        3 => 51,                                 // 0xD7BE, 0xDAB3
        _ => return,
    };
    api.dialogue_start(index, load_far(api, RECORD_136));
    if index == 51 {
        // 0xD7D0, 0xDAC5
        api.set_byte(STATE_33BA, 0xFF);
    }
}

/// Code 0 of object 142's routine, `0xD568`–`0xD664`.
fn speak_142(api: &mut dyn Api) {
    let index = match api.byte(STATE_33AE) {
        5 => {
            // 0xD56F
            api.set_byte(STATE_33AE, 6);
            35
        }
        6 => 36, // 0xD590
        _ if api.byte(STATE_33BA) != 0 => {
            say(api, LINES_TALK, 0); // 0xD652
            return;
        }
        _ => {
            // 0xD5A6
            time_text(api);
            // 0xD638, 0xD645
            if api.byte(STATE_33B5) == 4 { 62 } else { 34 }
        }
    };
    api.dialogue_start(index, load_far(api, RECORD_142)); // 0xD57E
}

/// `0xD5A6`–`0xD62D`: `1974h:0021h` fills the four bytes at BP−4 of the
/// routine's own frame, and their text is written through [`TIME_TEXT`]:
/// the byte at BP−3 in one digit below 10 and else in two, a colon, the
/// byte at BP−4 in two digits and a zero byte.
fn time_text(api: &mut dyn Api) {
    let time = api.frame_ptr(4);
    api.dos_time(time);
    let mut out = load_far(api, TIME_TEXT);
    let hour = api.far_byte(time.at(1));
    if hour >= 10 {
        api.set_far_byte(out, b'0' + hour / 10); // 0xD5D6
        out = out.at(1);
    }
    api.set_far_byte(out, b'0' + hour % 10);
    api.set_far_byte(out.at(1), b':');
    let minute = api.far_byte(time);
    api.set_far_byte(out.at(2), b'0' + minute / 10);
    api.set_far_byte(out.at(3), b'0' + minute % 10);
    api.set_far_byte(out.at(4), 0);
}

/// The three routines by their offset: codes 0 to 5 through the tables at
/// `0xD6BD`, `0xD754` and `0xD839`. Codes 1, 2, 3 and 5 store 3 in the
/// object's `+12h`, a byte in its `+14h` and 0 in its `+16h`. The `+14h`
/// bytes are in code order 1, 2, 3, 5.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    let (addr, values) = match off {
        // 0xD666, 0xD676, 0xD686, 0xD6A3
        ROUTINE_142 => (RECORD_142, [13, 50, 100, 21]),
        // 0xD702, 0xD712, 0xD722, 0xD73A
        ROUTINE_141 => (RECORD_141, [21, 100, 200, 43]),
        // 0xD7D7, 0xD7E7, 0xD7F7, 0xD81F
        ROUTINE_136 => (RECORD_136, [17, 80, 150, 33]),
        _ => return false,
    };
    match code {
        0 => match off {
            ROUTINE_142 => speak_142(api), // 0xD568
            ROUTINE_141 => {
                // 0xD6DB
                let index = if api.byte(STATE_33B5) == 4 { 32 } else { 33 }; // 0xD6E2, 0xD6F6
                api.dialogue_start(index, load_far(api, addr));
            }
            _ => speak_136(api), // 0xD775
        },
        4 => {
            // 0xD696, 0xD732, 0xD807
            if off == ROUTINE_142 {
                api.set_byte(STATE_33AE, 0xFF);
            }
            api.set_word(RESULT, 0);
        }
        1..=3 | 5 => {
            if code == 5 && off == ROUTINE_136 {
                api.walker_walk_to(api.ds(WALKER), 3, 0); // 0xD80F
            }
            let rec = load_far(api, addr);
            api.set_far_byte(rec.at(0x12), 3);
            let index = if code == 5 { 3 } else { usize::from(code) - 1 };
            api.set_far_byte(rec.at(0x14), values[index]);
            api.set_far_word(rec.at(0x16), 0); // 0xD6B5, 0xD74C, 0xD831
        }
        _ => {}
    }
    true
}

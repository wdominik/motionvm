//! Room 25.
//!
//! Re-expressed from the handler at `0EE4h:00E0h` (image `0xEF20`–`0xF36F`),
//! its near routine `0EE4h:006Bh` (`0xEEAB`–`0xEF17`) and the routines it
//! hands the engine for objects 156 and 157, `0EE4h:0001h` (`0xEE41`–`0xEE78`)
//! and `0EE4h:0039h` (`0xEE79`–`0xEEAA`), against [`Api`] alone.
//!
//! State: `[33AEh]`: below 4 the entry calls `0781h:000Ch` (`0xEF3C`).
//! Result 19 of object 157's routine makes it 4 (`0xEE91`); at 4, verb 2 on
//! operand 58 makes it 5 (`0xF075`–`0xF098`). The near routine goes by it
//! through the table at `0xEF18` (`0xEEB0`). `[33B9h]`: below 8 the entry
//! calls `0781h:005Ch` with `[33BEh]` (`0xEF48`). Verb 2 on operand 57 goes
//! by it through the keys at `0xF370`, making a 0 into 1 and a 5 into 6
//! (`0xEFEC`–`0xF028`). Verb 7 with the operands 9 and 57 makes it 4
//! (`0xF196`); at 4, mode 0 begins dialogue 63 once object 157's `+12h` is
//! 0 and makes it 5 (`0xF29D`–`0xF2C3`). Result 20 makes it 8 (`0xEE9E`)
//! and the near routine `FFh` (`0xEEAB`). `[33BEh]`: at 9 it selects
//! dialogue 46 over 45 (`0xF032`). `[33B1h]`: unless it is `FFh`, the tests
//! at `0xF065`, `0xF0D2` and `0xF2D7` go to the shared line (`0xF2DE`); at
//! `FFh` the first and third reach the near routine (`0xF2E5`). `[33BCh]`:
//! verb 7 with the operands 4 and 56 names the line `0000h` at 0 and
//! `017Dh` at `FFh`, and else stores its bits 2 to 4, inverted, in
//! `[32D6h]` and tests its bit 1 (`0xF0DC`–`0xF118`). Mode 0, unless it is
//! `FFh` or bit 5 of `[32D6h]` is set, makes it `20h` when its bits 2 to 4
//! are all set, and at `20h` makes it `FFh` and begins dialogue 40
//! (`0xF247`–`0xF295`). `0xF2EA`–`0xF32D` sets one of its bits 2 to 4.
//! `[33C0h]`: at 0, exit 1 names the line `02DAh` (`0xF209`). `[33B2h]`:
//! at `FFh`, exit 1 stores room 4, else room 3 (`0xF225`).

use super::logic::{
    EFFECT_13, ENTRY, EXIT_1, FIRST, HERE, MODE, RESULT, ROOM, SAMPLE_4, SECOND, STATE_33AE,
    STATE_33B1, STATE_33B2, STATE_33B9, STATE_33BC, STATE_33BE, STATE_33C0, VERB, exit_to, flagged,
    install, leave, load_far, reply, say, set_flag, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0EE4;
/// The segment of the room's lines: `1B5Ah:0000h` "Ich würde ja …", `002Dh`
/// "Warum? …", `008Dh` "Anscheinend ist kein …", `012Eh` "So! …", `0156h` "Im
/// Augenblick ist nichts auszudrucken!", `017Dh` "Wieso ? …", `01B5h` "Das
/// ging aber …", `01F8h` "Ich schicke noch …", `024Eh` "Ich faxe jetzt …",
/// `029Fh` "Ich faxe jetzt …", `02DAh` "Da hängt ein Schild: …" and `0351h`
/// "Nein danke... …".
const LINES: u16 = 0x1B5A;
/// `[3934h]`:`[3936h]`: where the entry keeps object 157's record
/// (`0xEF64`).
const RECORD_157: u16 = 0x3934;
/// `[3938h]`:`[393Ah]`: the same for object 156 (`0xEF84`).
const RECORD_156: u16 = 0x3938;
/// Object 157's routine, in that segment (`0xEF75`).
const ROUTINE_157: u16 = 0x39;
/// Object 156's routine (`0xEF95`).
const ROUTINE_156: u16 = 1;
/// `[32D6h]`: a word of bits. Object 156's routine sets bit 2, 3 or 4 on
/// code 4, by the result (`0xEE5E`–`0xEE6C`). `0xF10A`–`0xF115` stores the
/// inverse of bits 2 to 4 of `[33BCh]` in it; with bit 1 of `[33BCh]`
/// clear, bit 4 is cleared and the word tested for zero (`0xF11F`,
/// `0xF124`). `0xF2EA`–`0xF332` sets one of the three in `[33BCh]` and
/// clears it here. Bit 5 is set with the lines `024Eh` and `029Fh`
/// (`0xF12B`, `0xF15D`) and cleared with the line `01B5h` (`0xF256`).
const QUEUE: u16 = 0x32D6;
/// Bits 2, 3 and 4 of [`QUEUE`] and of `[33BCh]` (`and ax, 1Ch`, `0xF10F`
/// and `0xF274`; `test [32D6h], 1Ch`, `0xF2EA`).
const TRANSFER: u16 = 0x1C;
/// Bit 5 of [`QUEUE`] (`0xF12B`, `0xF15D`, `0xF24E`, `0xF256`).
const LINE_PENDING: u16 = 0x20;
/// `[32D8h]`: set to 1 on code 4 of object 157's routine with result 20
/// (`0xEE98`). Mode 0 clears a nonzero word and goes on to the test of
/// `[33B1h]` at `0xF2D7` (`0xF2CA`–`0xF2D1`).
const REQUEST: u16 = 0x32D8;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xEF20` to `0xEF9B`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xEF24
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY));
    if api.byte(STATE_33AE) < 4 {
        // 0xEF43
        api.randomize_digits();
    }
    if api.byte(STATE_33B9) < 8 {
        // 0xEF4F
        api.select_substitutions(u16::from(api.byte(STATE_33BE)));
    }
    // 0xEF5B, 0xEF7B
    for (id, addr, off) in [
        (157, RECORD_157, ROUTINE_157),
        (156, RECORD_156, ROUTINE_156),
    ] {
        let rec = api.obj_find(id);
        store_far(api, addr, rec);
        install(api, rec, SEGMENT, off);
    }
    api.visit_finish_entry(); // 0xEF9B
}

/// One turn of the frame loop, `0xEFA0` to `0xF34C`, behind its head ([`polled`]). The mode plus 1 goes
/// through the table at `0xF394`, whose first of 13 entries is mode −1's.
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF => match api.word(VERB) {
            // 0xEFBE
            2 => match api.word(FIRST) {
                // 0xEFD9
                57 => verb_2_on_157(api), // 0xEFEC
                58 if api.byte(STATE_33AE) == 4 => {
                    // 0xF07C
                    api.inv_give(10);
                    effect(api);
                    api.set_byte(STATE_33AE, 5);
                    line(api, 0x12E);
                }
                58 => line(api, 0x156),   // 0xF0AC
                _ => api.pair_response(), // 0xF1C9
            },
            3 if api.word(FIRST) == EXIT_1 => line(api, 0x2DA), // 0xF1D1
            7 => pair(api),                                     // 0xF0BE
            _ => api.default_response(),                        // 0xF1DA
        },
        0 => idle(api),      // 0xF247
        5 => exit(api),      // 0xF1E2
        11 => transfer(api), // 0xF2EA
        _ => {}
    }
    api.frame_pass(); // 0xF340
    stays(api)
}

/// `00B2h:08A0h` with entry 4 of the samples, effect 13 and 0
/// (`0xF084`–`0xF090`, `0xF141`–`0xF14D`).
fn effect(api: &mut dyn Api) {
    api.effect_play(load_far(api, SAMPLE_4), EFFECT_13, 0); // 0xF090, 0xF14D
}

/// The line at `off` and then mode 1: `0xF01F` is the mode store the
/// handler's lines jump to, `0xEF11` the near routine's.
fn line(api: &mut dyn Api, off: u16) {
    say(api, LINES, off); // 0xF01F, 0xEF11
}

/// Verb 2 on operand 57, `0xEFEC`–`0xF06F`, by `[33B9h]`: nine keys at
/// `0xF370` and their offsets at `0xF382`.
fn verb_2_on_157(api: &mut dyn Api) {
    match api.byte(STATE_33B9) {
        0..=3 => {
            if api.byte(STATE_33B9) == 0 {
                // 0xF00E
                api.set_byte(STATE_33B9, 1);
            }
            line(api, 0x8D); // 0xF013
        }
        5..=7 => {
            if api.byte(STATE_33B9) == 5 {
                // 0xF028
                api.set_byte(STATE_33B9, 6);
            }
            api.cancel_action(); // 0xF02D
            let index = if api.byte(STATE_33BE) == 9 { 46 } else { 45 }; // 0xF039, 0xF045
            api.dialogue_start(index, load_far(api, RECORD_157));
            api.set_word(MODE, 11);
        }
        8 | 0xFF => {
            // 0xF060
            api.cancel_action();
            respond(api);
        }
        _ => {} // 0xF007
    }
}

/// What `0xF065` and `0xF2D7` go on to: the shared line unless `[33B1h]`
/// is `FFh` (`0xF2DE`), else the near routine `0EE4h:006Bh`
/// (`0xEEAB`–`0xEF17`), which stores `FFh` in `[33B9h]` and goes by
/// `[33AEh]` through the table at `0xEF18`.
fn respond(api: &mut dyn Api) {
    if api.byte(STATE_33B1) != 0xFF {
        api.fixed_response(); // 0xF2DE
        return;
    }
    api.set_byte(STATE_33B9, 0xFF); // 0xEEAB
    match api.byte(STATE_33AE) {
        0 | 1 => line(api, 0), // 0xEEC3
        n @ (2 | 3) => {
            // 0xEED1, 0xEEEB
            api.dialogue_start(41 + u16::from(n), load_far(api, RECORD_157));
            api.set_word(MODE, 11);
        }
        _ => line(api, 0x2D), // 0xEF05
    }
}

/// Verb 7, `0xF0BE`–`0xF1C9`, by its two operands.
fn pair(api: &mut dyn Api) {
    match (api.word(FIRST), api.word(SECOND)) {
        (4, 56) if api.byte(STATE_33B1) != 0xFF => api.fixed_response(), // 0xF0D2
        (4, 56) => match api.byte(STATE_33BC) {
            // 0xF0DC
            0 => line(api, 0),        // 0xF0EC
            0xFF => line(api, 0x17D), // 0xF0FB
            bits => queue(api, bits), // 0xF10A
        },
        (9, 57) => {
            // 0xF180
            api.inv_take(9);
            api.set_byte(STATE_33B9, 4);
            let rec = load_far(api, RECORD_157);
            set_flag(api, rec); // 0xF19F
            api.cancel_action();
        }
        (0, EXIT_1) => line(api, 0x351), // 0xF1AC
        _ => api.pair_response(),        // 0xF1C9
    }
}

/// `0xF10A`–`0xF17D`, with `[33BCh]` neither 0 nor `FFh`: the inverse of
/// its bits 2 to 4 goes to `[32D6h]`, and its bit 1 selects what follows.
fn queue(api: &mut dyn Api, bits: u8) {
    api.set_word(QUEUE, !u16::from(bits) & TRANSFER); // 0xF115
    if bits & 2 == 0 {
        api.set_word(QUEUE, api.word(QUEUE) & !0x10); // 0xF11F
        if api.word(QUEUE) == 0 {
            api.cancel_action(); // 0xF1A4
        } else {
            api.set_word(QUEUE, api.word(QUEUE) | LINE_PENDING); // 0xF12B
            line(api, 0x24E);
        }
    } else {
        effect(api); // 0xF141
        if api.word(QUEUE) & 4 != 0 {
            api.set_word(QUEUE, api.word(QUEUE) | LINE_PENDING); // 0xF15D
            line(api, 0x29F);
        } else {
            line(api, 0x1F8); // 0xF171
        }
    }
}

/// Mode 5, `0xF1E2`–`0xF23E`, by the first operand plus 100.
fn exit(api: &mut dyn Api) {
    match api.word(FIRST).wrapping_add(100) {
        1 if api.byte(STATE_33C0) == 0 => line(api, 0x2DA), // 0xF209
        1 => {
            // 0xF21F: the test of `[33B2h]` stands between the two stores.
            api.set_word(ENTRY, 1);
            let room = if api.byte(STATE_33B2) == 0xFF { 4 } else { 3 }; // 0xF22C, 0xF235
            api.set_word(ROOM, room);
        }
        2 => exit_to(api, 2, 9),    // 0xF1FA
        7 => api.set_word(MODE, 4), // 0xF23E
        _ => {}
    }
}

/// Mode 0, `0xF247`–`0xF2E8`.
fn idle(api: &mut dyn Api) {
    if api.byte(STATE_33BC) != 0xFF {
        if api.word(QUEUE) & LINE_PENDING != 0 {
            api.set_word(QUEUE, api.word(QUEUE) & !LINE_PENDING); // 0xF256
            api.set_word(MODE, 1);
            reply(api, LINES, 0x1B5);
        } else if u16::from(api.byte(STATE_33BC)) & TRANSFER == TRANSFER {
            api.set_byte(STATE_33BC, 0x20); // 0xF27C
        } else if api.byte(STATE_33BC) == 0x20 {
            api.set_byte(STATE_33BC, 0xFF); // 0xF28A
            api.dialogue_start(40, Far::NULL);
        }
    }
    if api.byte(STATE_33B9) == 4 && api.far_byte(load_far(api, RECORD_157).at(0x12)) == 0 {
        api.dialogue_start(63, Far::NULL); // 0xF2AF
        api.set_word(MODE, 11);
        api.set_byte(STATE_33B9, 5);
    } else if api.word(REQUEST) != 0 {
        api.set_word(REQUEST, 0); // 0xF2D1
        respond(api);
        return;
    }
    transfer(api);
}

/// `0xF2EA`–`0xF33B`, which mode 11 enters at its top and mode 0 runs
/// into: with one of bits 2 to 4 of `[32D6h]` set and object 156's bit 0
/// clear, the lowest of the three that is set is set in `[33BCh]` and
/// cleared in `[32D6h]`, and the object's bit 0 is set.
fn transfer(api: &mut dyn Api) {
    let queue = api.word(QUEUE); // 0xF2EA
    if queue & TRANSFER == 0 {
        return;
    }
    let rec = load_far(api, RECORD_156);
    if flagged(api, rec) {
        return;
    }
    // 0xF305, 0xF319, 0xF32D
    let bit = if queue & 4 != 0 {
        4
    } else if queue & 8 != 0 {
        8
    } else {
        16
    };
    api.set_byte(STATE_33BC, api.byte(STATE_33BC) | bit);
    api.set_word(QUEUE, queue & !u16::from(bit));
    set_flag(api, rec); // 0xF33B
}

/// The routines of objects 156 and 157, `0EE4h:0001h` and `0EE4h:0039h`.
/// Both act on code 4 alone (`0xEE44`, `0xEE7C`), by the result word.
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if !matches!(off, ROUTINE_156 | ROUTINE_157) {
        return false;
    }
    if code == 4 {
        match (off, api.word(RESULT)) {
            (ROUTINE_156, 1) => api.set_word(QUEUE, api.word(QUEUE) | 4), // 0xEE5E
            (ROUTINE_156, 2) => api.set_word(QUEUE, api.word(QUEUE) | 8), // 0xEE65
            (ROUTINE_156, 3) => api.set_word(QUEUE, api.word(QUEUE) | 16), // 0xEE6C
            (ROUTINE_157, 19) => api.set_byte(STATE_33AE, 4),             // 0xEE91
            (ROUTINE_157, 20) => {
                // 0xEE98
                api.set_word(REQUEST, 1);
                api.set_byte(STATE_33B9, 8);
            }
            _ => {}
        }
        api.set_word(RESULT, 0); // 0xEE71, 0xEEA3
    }
    true
}

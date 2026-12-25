//! The routine that goes by the mode word, and the four it calls.
//!
//! Re-expressed from the near routines `05C7h:0801h` (image
//! `0x6471`–`0x667D`), `05C7h:0262h` (`0x5ED2`–`0x5F70`), `05C7h:0301h`
//! (`0x5F71`–`0x5FC5`), `05C7h:05A0h` (`0x6210`–`0x6393`) and `05C7h:076Ah`
//! (`0x63DA`–`0x6470`), and from `05C7h:1843h` (`0x74B3`–`0x74C4`), which
//! the rooms call far, against [`Api`] alone.

use super::logic::{
    FIRST, MODE, PENDING, POSE, REC_FRAME, REC_ROUTINE, REPLY, SAMPLE_2, SAMPLE_4, SAMPLES, SECOND,
    SELECTED, STATE_33AC, STATUS, STEP, VERB, WALKER, clear_flag, flagged, load_far, reply,
    set_flag, store_far,
};
use super::response::{pair_response, random_line};
use super::{LINES, POOL_235C, RECORD_33A4, SELECTED_REGION, WORD_2EF6, WORD_2EF8};
use crate::titles::parsec1993::{Api, Far};

/// 200, the first id `0x5EE6`–`0x5EEC` asks `03F1h:0433h` for.
const FIRST_ID: u16 = 200;
/// An object's record: `+0Ah`, the word `0x5F15` stores the first operand's
/// low byte in, as `0x5F0F` does in the byte at `+9`.
const REC_CEL: u16 = 0x0A;
/// An object's record: `+13h`, the byte `03F1h:0433h` compares with the id
/// it is asked for (`0x4385`–`0x438B`).
const REC_ID: u16 = 0x13;
/// The 7 that `0x6582` and `0x65BC` compare an object's `+13h` with.
const ID_7: u8 = 7;
/// The record at `[33A8h]`: `+4`, the word `0x6558` clears bit 0 of.
const REGION_FLAGS: u16 = 0x04;
/// `[2270h]`: `+28h` of the record at `DS:2248h`. `0316h:0A54h` stores DI
/// in the `+28h` of the record it is given (`0x3CD0`). `0x6478` compares
/// the pending node with it and `0x6607` compares it with −1.
const WALKER_NODE: u16 = WALKER + 0x28;
/// `DS:02F0h`: the line "OK!" (`0x62DE`–`0x62E2`).
const LINE_OK: u16 = 0x02F0;
/// `[2F5Ch]`:`[2F5Eh]`: entry 1 of [`SAMPLES`] (`0x65A3`–`0x65A7`).
const SAMPLE_1: u16 = SAMPLES + 4;
/// `[2F6Ch]`:`[2F6Eh]`: entry 5 of [`SAMPLES`] (`0x64FA`–`0x64FE`,
/// `0x651D`–`0x6521`).
const SAMPLE_5: u16 = SAMPLES + 5 * 4;
/// The id 8 as an operand, 8 less 100 (`cmp [3390h], −5Ch`, `0x628F`).
const OPERAND_8: u16 = 0xFFA4;

/// The near routine `05C7h:0262h` (`0x5ED2`–`0x5F70`), which `0x65E8`
/// calls for mode 6. Asks `03F1h:0433h` for the objects 200, 201 and so
/// on, until one is missing or has bit 0 of its `+2` clear
/// (`0x5EDB`–`0x5EFA`), and goes on at `0x5F4B` with none and at `0x5F04`
/// with one. Both end in setting bit 0 of `[3392h]` (`0x5F69`).
pub(super) fn put_down(api: &mut dyn Api) {
    let mut id = FIRST_ID;
    loop {
        let rec = api.obj_find(id); // 0x5EEC
        if rec == Far::NULL {
            // "Hier ist kein Platz mehr.", and verb 8, "Lege %s ab".
            reply(api, LINES, 0x3F); // 0x5F4B
            api.set_word(MODE, 1);
            api.set_word(STEP, 2);
            api.set_word(VERB, 8);
            break;
        }
        if !flagged(api, rec) {
            // The first operand's low byte goes to `+9` and, as a word,
            // to `+0Ah`; the record to `02DBh:000Bh` and `0251h:07BFh`; the
            // first operand to `044Eh:0479h`.
            set_flag(api, rec); // 0x5F07
            let frame = api.byte(FIRST);
            api.set_far_byte(rec.at(REC_FRAME), frame);
            api.set_far_word(rec.at(REC_CEL), u16::from(frame));
            api.obj_invalidate(rec); // 0x5F1D
            api.hotspot_follow(rec);
            api.inv_take(api.word(FIRST));
            api.set_word(MODE, 0);
            api.set_word(VERB, 0xFFFF);
            break;
        }
        id = id.wrapping_add(1); // 0x5EE5
    }
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x5F69
}

/// The near routine `05C7h:0301h` (`0x5F71`–`0x5FC5`), which `0x65EE`
/// calls for mode 7. Looks the first operand up in the five
/// keys at `0x5FC6` and jumps through the offsets at `0x5FD0`. An operand
/// that is none of the keys stores mode −1 (`0x5FBE`).
pub(super) fn use_one(api: &mut dyn Api) {
    /// The targets at `0x5FD0` of the five keys at `0x5FC6`.
    enum One {
        /// Keys 11 and 12, `0x5F94`: names the line `0221h`, "Hier ziehe ich
        /// …", and stores mode 1.
        Line,
        /// Keys 32 and 40, `0x5FAC` and `0x5FA8`: calls `0A78h:00ACh` with
        /// 27 and with 26.
        Room(u16),
        /// Key 74, `0x5FB6`: stores mode 5.
        Mode5,
    }
    use One::{Line, Mode5, Room};
    /// The five keys at `0x5FC6`, each with its target among the
    /// offsets at `0x5FD0`.
    const KEYS: &[(u16, One)] = &[
        (11, Line),
        (12, Line),
        (32, Room(27)),
        (40, Room(26)),
        (74, Mode5),
    ];
    let first = api.word(FIRST);
    match KEYS
        .iter()
        .find(|(key, _)| *key == first)
        .map(|(_, target)| target)
    {
        Some(Line) => {
            // 0x5F94
            reply(api, LINES, 0x221);
            api.set_word(MODE, 1);
        }
        Some(Room(room)) => api.room26_go(*room), // 0x5FA8, 0x5FAC
        Some(Mode5) => api.set_word(MODE, 5),     // 0x5FB6
        _ => api.set_word(MODE, 0xFFFF),          // 0x5FBE
    }
}

/// The far pointer at `+18h`:`+1Ah` of the record `rec`, and null for a
/// null `rec` (`0x63ED`–`0x6405`, `0x6410`–`0x6428`, `0x6E49`–`0x6E5A`,
/// `0x6E60`–`0x6E71`).
pub(super) fn routine(api: &mut dyn Api, rec: Far) -> Far {
    if rec == Far::NULL {
        return Far::NULL;
    }
    let off = api.far_word(rec.at(REC_ROUTINE));
    let seg = api.far_word(rec.at(REC_ROUTINE + 2));
    Far { seg, off }
}

/// The near routine `05C7h:076Ah` (`0x63DA`–`0x6470`), which `0x65FA`
/// and `0x6660` call for mode 10. Sets bit 0 of `[3392h]`. Takes the far
/// pointer at `+18h`:`+1Ah` of the object at `[33A0h]` and, while it has
/// none, that of the record at `[33A4h]` (`0x63ED`–`0x6428`). With none it
/// draws from the pool at `DS:235Ch` and stores mode 1; else it stores
/// mode 11 and 1 in `[2EF8h]` and calls the pointer with 0 (`0x646B`).
pub(super) fn talk(api: &mut dyn Api) {
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x63DE
    let object = load_far(api, SELECTED);
    let mut pointer = routine(api, object);
    if pointer == Far::NULL {
        let record = load_far(api, RECORD_33A4); // 0x6410
        pointer = routine(api, record);
    }
    if pointer == Far::NULL {
        random_line(api, POOL_235C); // 0x6433
        api.set_word(MODE, 1);
    } else {
        api.set_word(MODE, 11); // 0x645D
        api.set_word(WORD_2EF8, 1);
        api.object_call(pointer, 0); // 0x646B
    }
}

/// `05C7h:1843h` (`0x74B3`–`0x74C4`). Sets bit 0 of `[3392h]` and stores
/// mode 0 and 1 in `[2EF8h]`.
pub(super) fn cancel_action(api: &mut dyn Api) {
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x74B3
    api.set_word(MODE, 0);
    api.set_word(WORD_2EF8, 1);
}

/// The near routine `05C7h:05A0h` (`0x6210`–`0x6393`), which `0x65F4`
/// calls for mode 8. Sets bit 0 of `[3392h]` and goes by the first operand
/// through the jump table at `0x63A8`, of 25 entries; a first operand
/// above 24 stores mode −1 (`0x638C`). An entry that compares the second
/// operand and finds another value calls `05C7h:036Ah` (`0x6236`).
pub(super) fn use_pair(api: &mut dyn Api) {
    /// The entries of the jump table at `0x63A8`, which the first operand
    /// indexes.
    enum Pair {
        /// `0x622C` and `0x638C`: stores mode −1.
        Minus1,
        /// `0x6245`: calls `05C7h:036Ah`.
        Respond,
        /// `0x622F`: with the second operand 2, calls `0AE1h:0212h`.
        Room28,
        /// With this second operand, stores mode −1.
        With(u16),
        /// `0x628F`: with the second operand −92 and bit 0 of the object's
        /// `+2` clear, goes by `[33ACh]`.
        ByState,
        /// `0x6328`: with the second operand 22, stores mode 9 and calls
        /// `04B4h:0CFDh` with 42.
        Dialogue,
    }
    use Pair::{ByState, Dialogue, Minus1, Respond, Room28, With};
    /// The 25 entries of the jump table at `0x63A8`, first operands 0 to
    /// 24.
    const BY_FIRST: &[Pair] = &[
        Minus1,   // 0: 0x622C
        Room28,   // 1: 0x622F
        Respond,  // 2: 0x6245
        Minus1,   // 3: 0x638C, as 5, 10 to 13 and 18 to 22
        With(56), // 4: 0x6247
        Minus1,
        With(29), // 6: 0x6253
        With(30), // 7: 0x625F
        With(28), // 8: 0x626B
        With(57), // 9: 0x6283
        Minus1,
        Minus1,
        Minus1,
        Minus1,
        ByState,  // 14: 0x628F
        Dialogue, // 15: 0x6328
        With(63), // 16: 0x635F
        With(33), // 17: 0x636E
        Minus1,
        Minus1,
        Minus1,
        Minus1,
        Minus1,
        With(64), // 23: 0x637D
        With(45), // 24: 0x6277
    ];
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x6214
    let entry = BY_FIRST
        .get(usize::from(api.word(FIRST)))
        .unwrap_or(&Minus1);
    match entry {
        Minus1 => api.set_word(MODE, 0xFFFF), // 0x638C
        With(second) if api.word(SECOND) == *second => api.set_word(MODE, 0xFFFF),
        Room28 if api.word(SECOND) == 2 => api.room28_go(), // 0x623D
        ByState if api.word(SECOND) == OPERAND_8 => {
            /// The targets at `0x639E` of the five keys at `0x6394`, which
            /// the byte `[33ACh]` is looked up in.
            enum Change {
                /// Keys 0 and 2, `0x62C5`: inverts bit 1 of `[33ACh]` and
                /// names the line "OK!".
                Toggle,
                /// Key 1, `0x62EA`: stores 3 in `[33ACh]` and names the line
                /// `0077h`, "Geschafft! Die S.T.Ö.R …".
                Set,
                /// Keys 3 and `FFh`, `0x6311`: names the line `00A6h`, "Diese
                /// Tür mache …".
                Line,
            }
            use Change::{Line, Set, Toggle};
            /// The five keys at `0x6394`, each with its target among the
            /// offsets at `0x639E`.
            const KEYS: &[(u8, Change)] =
                &[(0, Toggle), (1, Set), (2, Toggle), (3, Line), (255, Line)];
            let object = load_far(api, SELECTED); // 0x6296
            if flagged(api, object) {
                pair_response(api);
                return;
            }
            let state = api.byte(STATE_33AC); // 0x62A3
            match KEYS
                .iter()
                .find(|(key, _)| *key == state)
                .map(|(_, target)| target)
            {
                Some(Toggle) => {
                    api.effect_play(load_far(api, SAMPLES), 2, 0); // 0x62C5
                    api.set_byte(STATE_33AC, api.byte(STATE_33AC) ^ 2);
                    let text = api.ds(LINE_OK);
                    store_far(api, REPLY, text);
                }
                Some(Set) => {
                    api.effect_play(load_far(api, SAMPLES), 2, 0); // 0x62EA
                    api.set_byte(STATE_33AC, 3);
                    reply(api, LINES, 0x77);
                }
                Some(Line) => reply(api, LINES, 0xA6), // 0x6311
                _ => return,
            }
            api.set_word(MODE, 1); // 0x631D
        }
        Dialogue if api.word(SECOND) == 22 => {
            api.set_word(MODE, 9); // 0x6332
            api.effect_play(load_far(api, SAMPLE_4), 3, 0);
            api.dialogue_start(42, Far::NULL);
        }
        _ => pair_response(api), // 0x6236
    }
}

/// The near routine `05C7h:0801h` (`0x6471`–`0x667D`). Zeroes a pending
/// node that equals `[2270h]` (`0x6475`–`0x647E`), and goes to `0x6607`
/// with one that is left. Else it sets bit 0 of `[3392h]` and goes by the
/// mode plus 2 through the jump table of 17 entries at `0x6692`. Modes 2,
/// 3, 4 and 12, and mode 14 after its call, end in mode 0, step 0 and verb
/// −1 (`0x64BF`–`0x64CB`).
pub(super) fn execute_mode(api: &mut dyn Api) -> bool {
    /// The entries of the jump table at `0x6692`, which the mode plus 2
    /// indexes.
    enum Action {
        /// Modes −2 and 13, `0x64D4` and `0x65FF`: stores mode −1.
        Minus1,
        /// Modes −1, 0, 5, 9 and 11, `0x667C`: the routine's end.
        Nothing,
        /// Mode 1, `0x64D7`.
        Speak,
        /// Mode 2, `0x64F6`: hands the object's `+13h` less 100 to
        /// `044Eh:03F3h`.
        Take,
        /// Mode 3, `0x6565`: sets bit 0 of the object's `+2`.
        Open,
        /// Mode 4, `0x659F`: clears bit 0 of the object's `+2`.
        Close,
        /// Mode 6, `0x65E8`: calls `05C7h:0262h`.
        PutDown,
        /// Mode 7, `0x65EE`: calls `05C7h:0301h`.
        UseOne,
        /// Mode 8, `0x65F4`: calls `05C7h:05A0h`.
        UsePair,
        /// Mode 10, `0x65FA`: calls `05C7h:076Ah`.
        Talk,
        /// Mode 12, `0x6519`: hands the object's `+9` to `044Eh:03F3h`.
        TakeFrame,
        /// Mode 14, `0x64A9`: calls `0865h:03E5h` where `[225Ah]` or
        /// `[2EF6h]` is 0.
        Options,
    }
    use Action::{
        Close, Minus1, Nothing, Open, Options, PutDown, Speak, Take, TakeFrame, Talk, UseOne,
        UsePair,
    };
    /// The 17 entries of the jump table at `0x6692`, modes −2 to 14.
    const MODES: &[Action] = &[
        Minus1, Nothing, Nothing, Speak, Take, Open, Close, Nothing, PutDown, UseOne, UsePair,
        Nothing, Talk, Nothing, TakeFrame, Minus1, Options,
    ];
    if api.word(PENDING) == api.word(WALKER_NODE) {
        api.set_word(PENDING, 0); // 0x647E
    }
    if api.word(PENDING) != 0 {
        not_reached(api); // 0x6607
        return true;
    }
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x648E
    let mode = api.word(MODE);
    match MODES.get(usize::from(mode.wrapping_add(2))) {
        Some(Options) if api.byte(POSE) == 0 || api.word(WORD_2EF6) == 0 => {
            // 0x64BA
            if !api.options() {
                return false;
            }
            options_closed(api);
        }
        Some(Minus1) => api.set_word(MODE, 0xFFFF), // 0x65FF
        Some(Speak) => speak(api),                  // 0x64D7
        Some(Take | TakeFrame) => {
            api.effect_play(load_far(api, SAMPLE_5), 4, 0); // 0x64F6, 0x6519
            let object = load_far(api, SELECTED);
            let item = if mode == 2 {
                u16::from(api.far_byte(object.at(REC_ID))).wrapping_sub(100)
            } else {
                u16::from(api.far_byte(object.at(REC_FRAME)))
            };
            api.inv_give(item); // 0x6538
            let object = load_far(api, SELECTED);
            // 0x6547 pushes `[33A2h]` and, as the offset, the BX of 0x653E.
            clear_flag(api, object);
            api.obj_invalidate(Far {
                seg: api.word(SELECTED + 2),
                ..object
            });
            let flags = load_far(api, SELECTED_REGION).at(REGION_FLAGS);
            let bits = api.far_word(flags);
            api.set_far_word(flags, bits & 0xFFFE); // 0x6558
            api.pointer_shape_resync();
            reset(api);
        }
        Some(Open | Close) => {
            let object = if mode == 3 {
                api.effect_play(load_far(api, SAMPLE_2), 5, 0); // 0x6565
                let rec = load_far(api, SELECTED);
                set_flag(api, rec);
                rec
            } else {
                api.effect_play(load_far(api, SAMPLE_1), 6, 0); // 0x659F
                let rec = load_far(api, SELECTED);
                clear_flag(api, rec);
                rec
            };
            if api.far_byte(object.at(REC_ID)) == ID_7 {
                // 0x6589 and 0x65C3 push `[33A2h]` and, as the offset, the
                // BX of 0x6579 and 0x65B3.
                api.hotspot_follow(Far {
                    seg: api.word(SELECTED + 2),
                    ..object
                });
                api.pointer_shape_resync();
            }
            api.obj_invalidate(load_far(api, SELECTED)); // 0x65D5
            reset(api);
        }
        Some(PutDown) => put_down(api), // 0x65E8
        Some(UseOne) => use_one(api),   // 0x65EE
        Some(UsePair) => use_pair(api), // 0x65F4
        Some(Talk) => talk(api),        // 0x65FA
        _ => {}
    }
    true
}

/// `0x64BF`–`0x64CB`, what follows the options in mode 14: the action
/// block at rest.
pub(super) fn options_closed(api: &mut dyn Api) {
    reset(api);
}

/// `0x6607`–`0x6677`, where `05C7h:0801h` goes with a pending node left.
/// Returns at once where `[2270h]` is −1. Else it zeroes the pending node and
/// looks the mode up in the five keys at `0x667E`. A mode that is none of them
/// stores mode 1 and names the line `0059h`, "Da komme ich …"
/// (`0x6665`–`0x6671`). Each of these ends in setting bit 0 of `[3392h]`
/// (`0x6677`).
fn not_reached(api: &mut dyn Api) {
    /// The targets at `0x6688` of the five keys at `0x667E`.
    enum Target {
        /// Key −2, `0x6635`: stores mode −1.
        Minus1,
        /// Key 1, `0x663D`: as [`speak`], and sets bit 0 of `[3392h]`.
        Speak,
        /// Keys 9 and 14, `0x6677`.
        Nothing,
        /// Key 10, `0x6660`: calls `05C7h:076Ah`.
        Talk,
    }
    use Target::{Minus1, Nothing, Speak, Talk};
    /// The five keys at `0x667E`, each with its target among the
    /// offsets at `0x6688`.
    const KEYS: &[(u16, Target)] = &[
        (0xFFFE, Minus1),
        (1, Speak),
        (9, Nothing),
        (10, Talk),
        (14, Nothing),
    ];
    if api.word(WALKER_NODE) == 0xFFFF {
        return;
    }
    api.set_word(PENDING, 0); // 0x660E
    let mode = api.word(MODE);
    match KEYS
        .iter()
        .find(|(key, _)| *key == mode)
        .map(|(_, target)| target)
    {
        Some(Minus1) => api.set_word(MODE, 0xFFFF), // 0x6635
        Some(Speak) => {
            speak(api); // 0x663D
            api.set_word(STATUS, api.word(STATUS) | 1);
        }
        Some(Nothing) => {}
        Some(Talk) => talk(api), // 0x6660
        _ => {
            api.set_word(MODE, 1); // 0x6665
            reply(api, LINES, 0x59);
        }
    }
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x6677
}

/// `0x64D7`–`0x64ED`, and the same at `0x663D`–`0x6653`: hands the far
/// pointer at `[3394h]`:`[3396h]` to `04B4h:10A2h` and stores mode 11 and 1
/// in `[2EF8h]`.
fn speak(api: &mut dyn Api) {
    api.queue_line(load_far(api, REPLY));
    api.set_word(MODE, 11);
    api.set_word(WORD_2EF8, 1);
}

/// `0x64BF`–`0x64CB`: mode 0, step 0 and verb −1.
fn reset(api: &mut dyn Api) {
    api.set_word(MODE, 0);
    api.set_word(STEP, 0);
    api.set_word(VERB, 0xFFFF);
}

//! The routine that hands `[2E42h]` to `05C7h:1970h`, that routine, and
//! the one it calls.
//!
//! Re-expressed from `05C7h:0129h` (image `0x5D99`–`0x5DC6`), which the
//! rooms call far; `05C7h:1970h` (`0x75E0`–`0x770A`), which `0x5DA4` calls;
//! and the near routine `05C7h:1855h` (`0x74C5`–`0x75D5`), which `0x7660`
//! and `0x769C` call, against [`Api`] alone.

use super::logic::{MODE, RESULT, STATUS, STEP, VERB, load_far, store_far};
use super::{FIRST_NAME, ITEM_13, SECOND_NAME, TICKS, WORD_2EF8, WORD_2EFA};
use crate::titles::parsec1993::{Api, Far};

/// `[33BDh]`: the low byte of `[2202h]` plus `F2h`, stored at `0x74E9` and
/// `0x76C5`. `0xADFB` and `0xAE02` read it.
const STATE_33BD: u16 = 0x33BD;
/// `DS:2204h`: far pointers, which the byte stored in `[33BDh]` indexes
/// (`0x74EC`–`0x74F7`, `0x76C8`–`0x76D3`). Entry 2 points to "Befehl vom Chef
/// …", entry 3 to "Anweisung für Helikopter …" and entry 4 to "Hubschrauber
/// sofort zur …".
const TABLE_2204: u16 = 0x2204;
/// `[2208h]`:`[220Ah]`: entry 1 of [`TABLE_2204`], where `0x74FB`–`0x74FE`
/// and `0x76D7`–`0x76DA` store the entry that byte selects.
const ENTRY_1: u16 = TABLE_2204 + 4;
/// Item 22, which `0x7502`–`0x7504` and `0x76DE`–`0x76E0` hand to
/// `044Eh:0479h`: "Blanko Brief" in the table at `DS:22A8h`.
const ITEM_22: u16 = 22;
/// `DS:05AFh`: the string "?" (`0x7556`–`0x7561`).
const QUESTION_MARK: u16 = 0x05AF;
/// `DS:02F4h`: ten far pointers to format strings, which the verb indexes
/// (`0x7572`–`0x757D`, `0x75A1`–`0x75AC`): "Gib %s", "Öffne %s", "Benutze
/// %s", "Betrachte %s", "Sprich mit %s", "Schließe %s", "Nimm %s", "Benutze
/// %s mit %s", "Lege %s ab" and "Spieloptionen anzeigen".
const FORMATS: u16 = 0x02F4;

/// `0x74C9`–`0x751D`, and the same instructions again at `0x76A5`–`0x76F9`.
/// In mode 9, a `[2202h]` of 16, 17 or 18 stores its low byte plus `F2h` in
/// `[33BDh]`, copies the entry of the table at `DS:2204h` that byte selects
/// to entry 1, hands 22 to `044Eh:0479h` and 13 to `044Eh:03F3h`, stores
/// mode 11 and sets bit 0 of `[3392h]`. In mode 9 `[2202h]` is zeroed
/// whatever it held (`0x751D`, `0x76F9`).
fn mode_9_result(api: &mut dyn Api) {
    if api.word(MODE) != 9 {
        return;
    }
    let result = api.word(RESULT);
    if (16..=18).contains(&result) {
        let index = result.to_le_bytes()[0].wrapping_add(0xF2);
        api.set_byte(STATE_33BD, index); // 0x74E9, 0x76C5
        let text = load_far(api, TABLE_2204.wrapping_add(u16::from(index) << 2));
        store_far(api, ENTRY_1, text);
        api.inv_take(ITEM_22); // 0x7504, 0x76E0
        api.inv_give(ITEM_13); // 0x750C, 0x76E8
        api.set_word(MODE, 11);
        api.set_word(STATUS, api.word(STATUS) | 1);
    }
    api.set_word(RESULT, 0); // 0x751D, 0x76F9
}

/// The near routine `05C7h:1855h` (`0x74C5`–`0x75D5`), with a frame of 200
/// bytes. After `0x74C9`–`0x751D` it returns where `[3392h]` is 0. Else it
/// zeroes the byte at BP−C8h and, for a step of 1 to 5, has `1977h:003Ch`
/// format the verb's string at `DS:02F4h` into the frame, by the step
/// through the jump table at `0x75D6`. It hands the frame and 1 to
/// `044Eh:05D4h` (`0x75BE`–`0x75C6`) and zeroes `[3392h]`.
pub(super) fn update_status(api: &mut dyn Api) {
    /// The targets in the jump table at `0x75D6`, which the step less 1
    /// indexes.
    enum Names {
        /// Step 1, `0x7546`: "?" twice in mode 0 or with a null first name
        /// pointer (`0x755C`), and else as step 2.
        Conditional,
        /// Step 2, `0x7566`: the first name pointer and then "?"
        /// (`0x7556`).
        First,
        /// Steps 3 and 5, `0x7568` and `0x7591`: both name pointers.
        Both,
        /// Step 4, `0x756A`: the first name pointer alone.
        Single,
    }
    use Names::{Both, Conditional, First, Single};
    /// The five entries of the jump table at `0x75D6`, steps 1 to 5.
    const STEPS: &[Names] = &[Conditional, First, Both, Single, Both];
    mode_9_result(api);
    if api.word(STATUS) == 0 {
        return;
    }
    let buffer = api.frame_ptr(200);
    api.set_far_byte(buffer, 0); // 0x752D
    let step = api.word(STEP);
    if let Some(names) = STEPS.get(usize::from(step.wrapping_sub(1))) {
        let question_mark = api.ds(QUESTION_MARK);
        let name = load_far(api, FIRST_NAME);
        let (first, second) = match names {
            Conditional if api.word(MODE) == 0 || name == Far::NULL => {
                (question_mark, Some(question_mark)) // 0x755C
            }
            Conditional | First => (name, Some(question_mark)), // 0x7556
            Single => (name, None),                             // 0x756A
            Both => (name, Some(load_far(api, SECOND_NAME))),   // 0x7591
        };
        let format = load_far(api, FORMATS.wrapping_add(api.word(VERB) << 2));
        api.format_status(buffer, format, first, second); // 0x7587, 0x75B6
    }
    api.panel_status(buffer, 1); // 0x75BE
    api.set_word(STATUS, 0);
}

/// `05C7h:1970h(elapsed)` (`0x75E0`–`0x770A`). Hands `elapsed` to
/// `04B4h:090Ah` and goes by the answer plus 1 through the jump
/// table at `0x770B`; an answer outside −1 to 2 returns at once. Each
/// branch ends, for an `elapsed` other than 0, in `02DBh:02B4h` and
/// `0316h:0778h` with it (`0x766A`–`0x7672`). The routine answers 0
/// (`0x7706`), which its caller does not read (`0x5DA7`–`0x5DA8`).
pub(super) fn advance(api: &mut dyn Api, elapsed: u16) {
    /// The targets in the jump table at `0x770B`, which the answer of
    /// `04B4h:090Ah` plus 1 indexes.
    enum Answer {
        /// Answers −1 and 0, `0x7600`.
        UpTo0,
        /// Answer 1, `0x767B`.
        One,
        /// Answer 2, `0x76A5`.
        Two,
    }
    use Answer::{One, Two, UpTo0};
    /// The four entries of the jump table at `0x770B`, answers −1 to 2.
    const ANSWERS: &[Answer] = &[UpTo0, UpTo0, One, Two];
    let answer = api.dialogue_tick(elapsed).wrapping_add(1); // 0x75E8
    match ANSWERS.get(usize::from(answer)) {
        Some(UpTo0) => {
            if api.word(WORD_2EF8) != 0 {
                // 0x7607: a step other than 0 becomes 0, and the verb −1.
                api.set_word(STATUS, api.word(STATUS) | 1);
                if api.word(STEP) != 0 {
                    api.set_word(STEP, 0);
                    api.set_word(VERB, 0xFFFF);
                }
                api.set_word(WORD_2EF8, 0);
            }
            if api.word(MODE) == 11 {
                // 0x762C: mode 11 becomes mode 0.
                api.set_word(WORD_2EFA, 1);
                api.set_word(STATUS, api.word(STATUS) | 1);
                api.set_word(MODE, 0);
                api.set_word(STEP, 0);
                api.set_word(VERB, 0xFFFF);
            }
            if api.word(WORD_2EFA) != 0 {
                api.panel_register(); // 0x7650
                api.set_word(WORD_2EFA, 0);
                api.set_word(STATUS, api.word(STATUS) | 1);
            }
            update_status(api); // 0x7660
        }
        Some(One) => {
            if api.word(WORD_2EFA).cast_signed() > 1 {
                api.panel_register(); // 0x7682
                api.panel_suspend();
                api.pointer_shape_resync();
                api.set_word(WORD_2EFA, 1);
                api.set_word(STATUS, api.word(STATUS) | 1);
            }
            update_status(api); // 0x769C
        }
        Some(Two) => mode_9_result(api), // 0x76A5
        None => return,
    }
    if elapsed != 0 {
        api.advance_objects(elapsed); // 0x766B
        api.advance_walkers(elapsed);
    }
}

/// `05C7h:0129h` (`0x5D99`–`0x5DC6`). Takes the value of `[2E42h]` out of
/// `[2E42h]` and calls `05C7h:1970h` with it (`0x5D99`–`0x5DA4`). Then
/// calls `03F1h:01E6h` and `04B4h:0CC6h`; `044Eh:004Ah` unless that
/// answered above 1, signed (`0x5DB2`–`0x5DB7`); `0795h:000Bh`; and
/// `1458h:1FA4h`.
pub(super) fn frame_pass(api: &mut dyn Api) {
    let elapsed = api.word(TICKS);
    api.set_word(TICKS, api.word(TICKS).wrapping_sub(elapsed)); // 0x5D9D
    advance(api, elapsed);
    api.room_redraw(); // 0x5DA8
    if api.dialogue_paint().cast_signed() <= 1 {
        api.panel_refresh(); // 0x5DB7
    }
    api.present_tiles(); // 0x5DBC
    api.tiles_clear();
}

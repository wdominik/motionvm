//! The routine that goes by the answers of `04B4h:0660h` and `044Eh:02F0h`
//! and by the words `[2AF6h]` and `[2AFAh]`.
//!
//! Re-expressed from `05C7h:16EFh` (image `0x735F`–`0x74A0`), which the
//! rooms call far, against [`Api`] alone.

use super::action::{execute_mode, options_closed};
use super::hit::hit;
use super::logic::{MODE, STATUS, STEP, VERB, WALKER, load_far, store_far};
use super::selection::{pending_less_2000, region_8000, select_item, toggle_verb};
use super::{CODE, EVENT, REGION, SELECTED_REGION, WORD_2EFA};
use crate::titles::parsec1993::{Api, Far};

/// `0100h` in [`CODE`] with the event word at −1: `0x73C0`–`0x73C3` goes to
/// the stores of `0x73E2`–`0x73F4`.
const CODE_0100: u16 = 0x0100;
/// `040Ah` in [`CODE`] with the event word at −1: `0x73C5`–`0x73C8` goes to
/// the two calls of `11DBh:166Dh` (`0x73CD`–`0x73D9`).
const CODE_040A: u16 = 0x040A;
/// `26D6h`, the argument of the first of those calls (`0x73CD`).
const PERIOD_26D6: u16 = 0x26D6;
/// `0952h`, the argument of the second (`0x73D6`).
const PERIOD_0952: u16 = 0x0952;
/// Bits 15 and 14 of [`CODE`], which `0x741B`–`0x742B` compares with
/// `4000h`, `8000h` and `C000h`.
const BITS_15_14: u16 = 0xC000;
/// The low fourteen bits of [`CODE`], the node handed to `0316h:051Ch`
/// (`0x7431`–`0x743C`).
const NODE_BITS: u16 = 0x3FFF;

/// `05C7h:16EFh` (`0x735F`–`0x74A0`). Calls `11DBh:1949h` and
/// `04B4h:0660h`; its answers 1 and 2 store in `[2EFAh]` and return
/// (`0x7375`, `0x737D`). Any other is followed by `05C7h:0801h` and
/// `044Eh:02F0h`, whose answer goes to `05C7h:0A44h` or `05C7h:0AC0h`
/// (`0x7386`–`0x73A5`). Then `[2AF6h]` plus 1 goes through the jump
/// table at `0x74A1`. The routine answers 0 (`0x749E`).
pub(super) fn dispatch(api: &mut dyn Api) {
    api.timer_check(); // 0x735F
    match api.dialogue_input() {
        1 => {
            api.set_word(WORD_2EFA, api.word(WORD_2EFA) | 1); // 0x7375
            return;
        }
        2 => {
            api.set_word(WORD_2EFA, 2); // 0x737D
            return;
        }
        _ => {}
    }
    // 0x7386
    if execute_mode(api) {
        rest(api);
    }
}

/// The dispatcher from where the options return to it, `0x64BF`: the
/// action block at rest, and what follows the mode's action. For an
/// engine whose options stay up when their call is back
/// ([`Api::options`]): this is called when they have closed.
pub(super) fn resumed(api: &mut dyn Api) {
    options_closed(api);
    rest(api);
}

/// The dispatcher behind the mode's action, `0x7389`–`0x74A0`.
fn rest(api: &mut dyn Api) {
    /// The targets in the jump table at `0x74A1`, which the event word
    /// plus 1 indexes.
    enum Slot {
        /// Event −1, `0x73BD`: goes by `[2AFAh]`.
        Code,
        /// Events 0 to 4, `0x749E`: the routine's end.
        Nothing,
        /// Events 5 to 7, `0x73FC`.
        Region,
    }
    use Slot::{Code, Nothing, Region};
    /// The nine entries of the jump table at `0x74A1`, events −1 to 7.
    const SLOTS: &[Slot] = &[
        Code, Nothing, Nothing, Nothing, Nothing, Nothing, Region, Region, Region,
    ];
    // 0x7389: an answer of `0100h` or more, signed, goes on less `0100h`,
    // and one of 0 to `FFh` as it is.
    let answer = api.panel_input();
    if answer.cast_signed() >= 0x100 {
        toggle_verb(api, answer.wrapping_sub(0x100)); // 0x739A
    } else if answer.cast_signed() > -1 {
        select_item(api, answer); // 0x73A5
    }
    // 0x73A9
    match SLOTS.get(usize::from(api.word(EVENT).wrapping_add(1))) {
        Some(Code) => match api.word(CODE) {
            CODE_040A => {
                api.timer_period(PERIOD_26D6); // 0x73CD
                api.timer_period(PERIOD_0952);
            }
            CODE_0100 => {
                // 0x73E2: mode 14, and verb 9, "Spieloptionen anzeigen".
                api.set_word(MODE, 14);
                api.set_word(VERB, 9);
                api.set_word(STEP, 1);
                api.set_word(STATUS, api.word(STATUS) | 1);
            }
            _ => {}
        },
        Some(Region) => region_event(api), // 0x73FC
        _ => {}
    }
}

/// `0x73FC`–`0x7498`, events 5 to 7. Sets bit 0 of `[3392h]`. A far
/// pointer at `[2B08h]` that is not null is copied to `[33A8h]`, and bits
/// 15 and 14 of `[2AFAh]` select the branch (`0x7418`–`0x742B`); with a
/// null one, `0x745F`–`0x7490` follows. Each path but that of bits 00
/// (`0x742D`) ends in the store of 0 in `[2AF6h]` (`0x7498`).
fn region_event(api: &mut dyn Api) {
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x73FC
    let region = load_far(api, REGION);
    if region == Far::NULL {
        // 0x745F: a mode other than 0 becomes 0, with step 0 and verb −1.
        if api.word(MODE) != 0 {
            api.set_word(STEP, 0); // 0x7466
            api.set_word(VERB, 0xFFFF);
            api.set_word(MODE, 0);
        }
        pending_less_2000(api); // 0x7478
    } else {
        store_far(api, SELECTED_REGION, region); // 0x7411
        let code = api.word(CODE);
        match code & BITS_15_14 {
            0x4000 => {
                // `0316h:051Ch` with the low fourteen bits and −1.
                api.walker_walk_to(api.ds(WALKER), code & NODE_BITS, 0xFFFF); // 0x742F
            }
            0x8000 => region_8000(api), // 0x7446
            0xC000 => {
                // Step 0 where the verb is negative after the call.
                hit(api); // 0x744B
                if api.word(VERB).cast_signed() < 0 {
                    api.set_word(STEP, 0); // 0x7455
                }
            }
            _ => return, // 0x742D
        }
    }
    api.set_word(EVENT, 0); // 0x7498
}

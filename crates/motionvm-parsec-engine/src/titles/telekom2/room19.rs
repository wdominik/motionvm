//! Room 19.
//!
//! Re-expressed from the handler at `0DE2h:000Bh` (image `0xDE2B`–`0xDFCC`)
//! against [`Api`] alone. The room hands the engine no routine of its own and
//! uses none of the state bytes.

use super::logic::{
    HERE, MODE, REPLY, RESULT, ROOM, VARIANT, leave, load_far, reply, stays, store_far,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Far, Logic};

/// Item 11, which the entry asks the inventory for (`0xDE31`); results 29
/// and 30 put it in and take it out (`0xDF89`, `0xDF8D`).
const ITEM_11: u16 = 11;
/// Item 12, asked for when item 11 is not there (`0xDE3D`); results 27 and
/// 28 put it in and take it out (`0xDF7C`, `0xDF85`).
const ITEM_12: u16 = 12;
/// Local 0, which stands for the handler's DI: 1 when the inventory has
/// item 11 or item 12, else 0 (`0xDE50`).
const HAS_ITEM: usize = 0;
/// Local 1, which stands for the handler's SI: zero from `0xDE7E` on, and
/// incremented in each turn outside mode 11 (`0xDE9A`, `0xDED3`).
const SLOT_SI: usize = 1;
/// The three pairs of far pointers at `DS:29D4h`, `29DCh` and `29E4h`, indexed
/// at `0xDF05`, `0xDF30` and `0xDF4B` by an answer of `1842h:002Eh(0, 1)`.
/// They point to `1B06h:0040h` "Ziemlich ungepflegt hier! …" and `0072h` "Ich
/// wüßte nicht …"; `0099h` "Außerdem ist kein …" and `00BDh` "Noch nicht mal
/// …"; `00E3h` "Sehr unhygienisch!" and `00F7h` "Also verschwinden wir
/// lieber!".
const PAIRS: [u16; 3] = [0x29D4, 0x29DC, 0x29E4];
/// The segment of the line named at `0xDEE3`: `1B06h:0000h` "Das Licht
/// geht nicht. …".
const LINES: u16 = 0x1B06;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xDE2B` to `0xDE7E`.
fn enter(api: &mut dyn Api) {
    let has = api.inv_has(ITEM_11) != 0 || api.inv_has(ITEM_12) != 0; // 0xDE31
    api.set_local(HAS_ITEM, u16::from(has));
    if has {
        api.graphics_free(1); // 0xDE56
        api.set_word(VARIANT, api.word(VARIANT) ^ 2);
    }
    api.visit_setup(); // 0xDE63
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, 0);
    api.visit_finish_entry();
    api.set_local(SLOT_SI, 0);
}

/// One turn of the frame loop, `0xDE80` to `0xDFA7`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    if api.word(MODE) != 11 {
        let step = api.local(SLOT_SI);
        if api.local(HAS_ITEM) != 0 {
            api.set_local(SLOT_SI, step.wrapping_add(1)); // 0xDE98
            if step == 0 {
                api.set_word(MODE, 11); // 0xDEA2
                let index = if api.word(VARIANT) < 2 { 65 } else { 64 }; // 0xDEAF, 0xDEC0
                api.dialogue_start(index, Far::NULL);
            } else {
                api.set_word(ROOM, 8); // 0xDE9F
            }
        } else {
            api.set_word(MODE, 1); // 0xDECB
            api.set_local(SLOT_SI, step.wrapping_add(1));
            // 0xDEDE, table at 0xDFD5.
            match step {
                0 => reply(api, LINES, 0), // 0xDEE3
                1..=3 => {
                    // 0xDEF1, 0xDF1F, 0xDF3A
                    let choice = api.random(0, 1);
                    let table = PAIRS[usize::from(step) - 1];
                    let line = load_far(api, table.wrapping_add(choice << 2));
                    store_far(api, REPLY, line);
                    if step == 1 && choice == 0 {
                        // 0xDF1A
                        api.set_local(SLOT_SI, 5);
                    }
                }
                _ => api.set_word(ROOM, 8), // 0xDF5C
            }
        }
    }
    // 0xDF62, table at 0xDFCD.
    let result = api.word(RESULT);
    if result != 0 {
        match result {
            27 => api.inv_give(ITEM_12), // 0xDF7C
            28 => api.inv_take(ITEM_12), // 0xDF85
            29 => api.inv_give(ITEM_11), // 0xDF89
            30 => api.inv_take(ITEM_11), // 0xDF8D
            _ => {}
        }
        api.set_word(RESULT, 0); // 0xDF95
    }
    api.frame_pass(); // 0xDF9B
    stays(api)
}

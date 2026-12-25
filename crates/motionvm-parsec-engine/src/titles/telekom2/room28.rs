//! Room 28.
//!
//! Re-expressed from the handler at `0AE1h:000Dh` (image `0xAE1D`–`0xB019`)
//! against [`Api`] alone. The room hands the engine no routine of its own. The
//! segment also holds the routine `0AE1h:0212h` (`0xB022`–`0xB061`), which
//! `0x623D` calls: [`go`].
//!
//! State: verb 4 goes by its operand, 59 to 62, and hands an index to
//! `04B4h:0EFFh` (`0xAF63`). `[33B8h]`: at 1, operand 59 makes it `FFh`,
//! stores 2 in `[33B6h]` and hands on 23 (`0xAE8B`–`0xAEA0`); else it names
//! the line `0000h` (`0xAEA5`). `[33ACh]`: at 3, operand 60 makes it `FFh`
//! and hands on 25 (`0xAEC7`–`0xAEDA`). `[33B1h]`: at 1 or 2, operand 61
//! makes it 2 and hands on 26 (`0xAEF5`–`0xAF0C`); else it names the line
//! `004Ch` (`0xAF10`). `[33BCh]`: operand 62 hands on 27 at 0 and 28 when
//! its low two bits are 01 (`0xAF39`–`0xAF59`); the result 21 in `[2202h]`
//! sets its bit 1 (`0xAFCA`).

use super::logic::{
    FIRST, HERE, MODE, POSE, RESULT, ROOM, SAMPLE_6, SAMPLE_8, STATE_33AC, STATE_33B1, STATE_33B6,
    STATE_33B8, STATE_33BC, STEP, VERB, exit_back, go_and_note, leave, load_far, say, stays,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Logic};

/// The segment of the room's lines: `1A4Fh:0000h` "Im Augenblick bin …" and
/// `004Ch` "Meine Kollegen haben …".
const LINES: u16 = 0x1A4F;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xAE1D` to `0xAE33`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xAE1D
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, 0);
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xAE38` to `0xAFF7`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF if api.word(VERB) == 4 && (59..=62).contains(&api.word(FIRST)) => action(api), // 0xAE55
        0xFFFF => api.default_response(), // 0xAE5C
        5 if api.word(FIRST) == 74 => {
            // 0xAF82
            api.effect_play(load_far(api, SAMPLE_6), 9, 0);
            exit_back(api); // 0xAF9D
        }
        _ => {}
    }
    let result = api.word(RESULT); // 0xAFB4
    if result != 0 {
        match result {
            21 => api.set_byte(STATE_33BC, api.byte(STATE_33BC) | 2), // 0xAFCA
            500 => api.effect_play(load_far(api, SAMPLE_8), 7, 0),    // 0xAFD1
            _ => {}
        }
        api.set_word(RESULT, 0);
    }
    api.frame_pass(); // 0xAFEB
    stays(api)
}

/// Verb 4 on operands 59 to 62, `0xAE64`–`0xAF7D`, through the table at
/// `0xB01A`. Each of its four entries calls `00B2h:08A0h` ahead of its
/// tests.
fn action(api: &mut dyn Api) {
    let operand = api.word(FIRST);
    api.effect_play(load_far(api, SAMPLE_6), 9, 0); // 0xAE77, 0xAEB3, 0xAEE1, 0xAF25
    let index = match operand {
        59 if api.byte(STATE_33B8) == 1 => {
            // 0xAE92
            api.set_byte(STATE_33B8, 0xFF);
            api.set_byte(STATE_33B6, 2);
            23
        }
        59 => {
            say(api, LINES, 0); // 0xAEA5
            return;
        }
        60 if api.byte(STATE_33AC) == 3 => {
            // 0xAED1
            api.set_byte(STATE_33AC, 0xFF);
            25
        }
        61 if matches!(api.byte(STATE_33B1), 1 | 2) => {
            // 0xAF03
            api.set_byte(STATE_33B1, 2);
            26
        }
        61 => {
            say(api, LINES, 0x4C); // 0xAF10
            return;
        }
        62 if api.byte(STATE_33BC) == 0 => 27,     // 0xAF40
        62 if api.byte(STATE_33BC) & 3 == 1 => 28, // 0xAF55
        _ => 24,                                   // 0xAF5D
    };
    api.dialogue_at(index, 69, 50); // 0xAF63
    api.set_word(MODE, 11);
    api.set_word(STEP, 0);
    api.set_word(VERB, 0xFFFF);
}

/// `0AE1h:0212h()` (`0xB022`–`0xB061`), which the shared layer calls at
/// `0x623D`. In room 28 itself it is the answer for two operands that do
/// nothing together (`0xB029`). From a room of 20 or above (signed,
/// `0xB035`), or with the figure's pose byte at 0, it goes to room 28,
/// noting the room it leaves; otherwise it does nothing.
pub(super) fn go(api: &mut dyn Api) {
    let here = api.word(HERE);
    if here == 28 {
        api.pair_response(); // 0xB029
    } else if here.cast_signed() >= 20 || api.byte(POSE) == 0 {
        go_and_note(api, 28); // 0xB03E
    }
}

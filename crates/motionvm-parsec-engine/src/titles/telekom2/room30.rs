//! Room 30.
//!
//! Re-expressed from the handler at `0F57h:009Ch` (image `0xF60C`–`0xF9AC`)
//! and its near routine `0F57h:000Fh` (`0xF57F`–`0xF60B`) against [`Api`]
//! alone. The room hands the engine no routine of its own.
//!
//! State: `[33B1h]`: the entry makes a 0 into 1 (`0xF62A`). The near
//! routine returns at once from 3 on (`0xF57F`) and stores 3 when its tests
//! of the six objects pass (`0xF5F4`). From 3 on, mode −1 names the line
//! `006Ah` (`0xF6C9`). At 3, mode 0 makes it `FFh` and begins dialogue 39
//! (`0xF91B`–`0xF94C`). `[33B3h]`, `[33B5h]`, `[33BBh]`, `[33BAh]`: between
//! those two, when `[33B3h]` is `FFh`, `[33B5h]` is 4 and `[33BBh]` is at
//! least 2, 1 is stored in `[33BAh]` and 3 in `[33BBh]`
//! (`0xF927`–`0xF941`).

use super::logic::{
    EFFECT_13, ENTRY, FIRST, HERE, MODE, REC_FIRST_CEL, REC_FRAME, ROOM, SAMPLE_4, SAMPLE_6,
    SAMPLE_8, SECOND, STATE_33B1, STATE_33B3, STATE_33B5, STATE_33BA, STATE_33BB, STEP, VERB,
    clear_flag, exit_to, flagged, leave, load_far, reply, say, set_flag, stays, store_far,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment of the room's lines: `1B9Bh:0000h` "Geschafft! …", `006Ah` "Die
/// digitale Vermittlungstelle funktioniert doch!", `009Ch` "Leider ist hier
/// …", `0113h` "Der Steckplatz ist leer." and `012Ch` "Hier steckt ein
/// Modul.".
const LINES: u16 = 0x1B9B;
/// `DS:393Ch`: six far pointers, to the records of objects 165 to 170
/// (`0xF63F`, `0xF667`).
const RECORDS: u16 = 0x393C;
/// Object 165, the first of the six.
const OBJECT_165: u16 = 165;
/// What the handler takes off an operand for an index into [`RECORDS`]
/// (`sub bx, 41h`, `0xF729`, `0xF7F9`, `0xF8A3`): object 165's id less
/// 100.
const OPERAND_165: u16 = 65;
/// Item 18. Verb 7's first operand less 18 is tested for 0 to 3
/// (`0xF704`), and 18 plus an object's `+9` is the item put into the
/// inventory (`0xF797`, `0xF857`).
const FIRST_ITEM: u16 = 18;
/// An object's record: `+0Ah`, where the entry stores [`REC_FIRST_CEL`] plus
/// `+9` (`0xF699`).
const CEL: u16 = 10;
/// `[3376h]`: incremented at `0xF898` and compared, signed, with 32 at
/// `0xF95C`; above 32 it becomes 16 (`0xF963`).
const CHANGES: u16 = 0x3376;

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Entry `index` of [`RECORDS`].
fn record(api: &dyn Api, index: u16) -> Far {
    load_far(api, RECORDS + (index << 2))
}

/// Everything before the frame loop, `0xF60C` to `0xF6A0`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xF612
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY));
    if api.byte(STATE_33B1) == 0 {
        // 0xF631
        api.set_byte(STATE_33B1, 1);
    }
    let first = api.obj_find(OBJECT_165); // 0xF636
    store_far(api, RECORDS, first);
    let base = api.far_word(first.at(REC_FIRST_CEL)); // 0xF64A
    // 0xF651 puts 6 in SI, and 0xF69D decrements it ahead of each turn: 5
    // down to 1.
    for i in (1..=5).rev() {
        let rec = api.obj_find(OBJECT_165 + i);
        store_far(api, RECORDS + (i << 2), rec);
        let frame = u16::from(api.far_byte(rec.at(REC_FRAME)));
        api.set_far_word(rec.at(REC_FIRST_CEL), base);
        api.set_far_word(rec.at(CEL), base.wrapping_add(frame));
    }
    api.visit_finish_entry(); // 0xF6A0
}

/// One turn of the frame loop, `0xF6A5` to `0xF987`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF if api.byte(STATE_33B1) >= 3 => line(api, 0x6A), // 0xF6C9
        0xFFFF => action(api),                                  // 0xF6E5
        5 if api.word(FIRST) == 74 => {
            // 0xF8EF
            api.effect_play(load_far(api, SAMPLE_6), 9, 0);
            exit_to(api, 0xFFFF, 24);
        }
        0 => idle(api), // 0xF91B
        _ => {}
    }
    api.frame_pass(); // 0xF97B
    stays(api)
}

/// The line at `off` and then mode 1; `0xF6DC` is the mode store the
/// handler's lines jump to.
fn line(api: &mut dyn Api, off: u16) {
    say(api, LINES, off); // 0xF6DC
}

/// `0xF6E5`–`0xF8E7`: verbs 3, 6 and 7. Each of the four tables at
/// `0xF9AD`, `0xF9B9`, `0xF9C5` and `0xF9D1` holds one address in all of
/// its entries.
fn action(api: &mut dyn Api) {
    let first = api.word(FIRST);
    let index = first.wrapping_sub(OPERAND_165);
    match api.word(VERB) {
        3 if index < 6 => {
            // 0xF89F
            let rec = record(api, index);
            let off = if flagged(api, rec) { 0x12C } else { 0x113 }; // 0xF8C9, 0xF8D8
            line(api, off);
        }
        6 if index < 6 => {
            // 0xF7F5
            let rec = record(api, index);
            if flagged(api, rec) {
                remove(api, index); // 0xF834
                api.obj_invalidate(record(api, index));
                changed(api);
            } else {
                api.set_word(VERB, 3); // 0xF82B
                line(api, 0x113);
            }
        }
        7 => {
            // 0xF700
            let item = first.wrapping_sub(FIRST_ITEM);
            let target = api.word(SECOND).wrapping_sub(OPERAND_165);
            if item < 4 && target < 6 {
                place(api, target, item); // 0xF750
            } else {
                api.pair_response(); // 0xF748
            }
        }
        _ => api.default_response(), // 0xF8E7
    }
}

/// `0xF750`–`0xF7EF`: verb 7 with one of the four items on one of the six
/// objects.
fn place(api: &mut dyn Api, index: u16, item: u16) {
    api.effect_play(load_far(api, SAMPLE_8), 14, 0); // 0xF75C
    let rec = record(api, index);
    if flagged(api, rec) {
        remove(api, index); // 0xF774
    }
    api.inv_take(api.word(FIRST)); // 0xF7AF
    api.obj_invalidate(record(api, index));
    let rec = record(api, index);
    set_flag(api, rec);
    api.obj_frame(rec, item); // 0xF7EA
    changed(api);
}

/// `0xF774`–`0xF7AA` and `0xF834`–`0xF86A`: `00B2h:08A0h`, the item 18
/// plus the object's `+9` into the inventory, and the object's bit 0
/// cleared.
fn remove(api: &mut dyn Api, index: u16) {
    api.effect_play(load_far(api, SAMPLE_8), 14, 0); // 0xF780, 0xF840
    let rec = record(api, index);
    let item = FIRST_ITEM + u16::from(api.far_byte(rec.at(REC_FRAME)));
    api.inv_give(item);
    let rec = record(api, index);
    clear_flag(api, rec); // 0xF7AA, 0xF86A
}

/// `0xF884`–`0xF898`: −1 in the verb word, 0 in `[338Ah]`, `05C7h:1843h`,
/// the near routine, and `[3376h]` incremented.
fn changed(api: &mut dyn Api) {
    api.set_word(VERB, 0xFFFF); // 0xF884
    api.set_word(STEP, 0);
    api.cancel_action();
    check(api);
    api.set_word(CHANGES, api.word(CHANGES).wrapping_add(1));
}

/// Mode 0, `0xF91B`–`0xF978`.
fn idle(api: &mut dyn Api) {
    if api.byte(STATE_33B1) == 3 {
        api.set_byte(STATE_33B1, 0xFF); // 0xF922
        if api.byte(STATE_33B3) == 0xFF && api.byte(STATE_33B5) == 4 && api.byte(STATE_33BB) >= 2 {
            api.set_byte(STATE_33BA, 1); // 0xF93C
            api.set_byte(STATE_33BB, 3);
        }
        api.dialogue_start(39, Far::NULL); // 0xF946
        api.set_word(MODE, 11);
    } else if api.word(CHANGES).cast_signed() > 32 {
        api.set_word(CHANGES, 16); // 0xF963
        line(api, 0x9C);
    } else {
        check(api); // 0xF978
    }
}

/// The near routine `0F57h:000Fh` (`0xF57F`–`0xF60B`). With `[33B1h]`
/// below 3, bit 0 clear in objects 165, 167 and 170, and bit 0 set in
/// objects 166, 168 and 169 with their `+9` at 1, 0 and 3, it calls
/// `00B2h:08A0h`, stores 3 in `[33B1h]` and mode 1 and names the line
/// `0000h`.
fn check(api: &mut dyn Api) {
    if api.byte(STATE_33B1) >= 3 {
        return;
    }
    // 0xF589, 0xF594, 0xF5A6, 0xF5B1, 0xF5C3, 0xF5D5
    for (index, expected) in (0..6).zip([None, Some(1), None, Some(0), Some(3), None]) {
        let rec = record(api, index);
        if flagged(api, rec) != expected.is_some()
            || expected.is_some_and(|frame| api.far_byte(rec.at(REC_FRAME)) != frame)
        {
            return;
        }
    }
    api.effect_play(load_far(api, SAMPLE_4), EFFECT_13, 0); // 0xF5E0
    api.set_byte(STATE_33B1, 3);
    api.set_word(MODE, 1);
    reply(api, LINES, 0);
}

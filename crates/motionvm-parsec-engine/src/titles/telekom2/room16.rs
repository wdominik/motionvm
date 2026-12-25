//! Room 16.
//!
//! Re-expressed from the handler at `0DB6h:005Bh` (image `0xDBBB`–`0xDE2A`)
//! and the routine `0DB6h:0004h` (`0xDB64`–`0xDBBA`), whose far pointer the
//! entry stores in the second walker's `+18h`, `[2290h]`:`[2292h]`, against
//! [`Api`] alone.
//!
//! State: `[33B5h]`: at 0 the entry loads bank 2, sets up the walker at
//! `DS:2278h` with the routine, hands node 1000 to `0316h:0C87h`
//! (`0xDC04`) and adds the region (`0xDBC0`–`0xDC12`). Code 0 of the routine makes it 1 (`0xDB99`). On
//! the way out a 1 becomes 2, and at 0 or 1 the region is removed and bank
//! 2 freed (`0xDDE6`–`0xDE09`). At 2, verb 7 with the operands 0 and 43
//! makes it 3 (`0xDC88`–`0xDC8F`); up to 2 it selects the line `0077h`
//! over `00D6h` (`0xDCD0`). At 3, mode 0 (`0xDCFD`) and the way out
//! (`0xDE0F`) call `0316h:0D8Bh` and make it 4. `[33B3h]`, `[33B1h]`,
//! `[33BBh]`, `[33BAh]`: when the first two are `FFh` and `[33BBh]` is at
//! least 2, 1 is stored in `[33BAh]` and 3 in `[33BBh]`
//! (`0xDD11`–`0xDD2B`). `[33AEh]`: exit 2 makes a 0 into 1 (`0xDD66`) and,
//! unless the byte is `FFh`, names the line `0119h` (`0xDD72`). `[33B0h]`:
//! with `[33AEh]` at `FFh`, exit 2 names the line `0159h` when it is `FFh`
//! and else stores entry 2 and room 33 (`0xDD79`–`0xDD9A`).

use super::logic::{
    EFFECT_13, ENTRY, FIRST, HERE, MODE, OTHER, OTHER_ROUTINE, PENDING, POSE, RESULT, ROOM,
    ROOM_ROWS, SAMPLE_4, SECOND, STATE_33AE, STATE_33B0, STATE_33B1, STATE_33B3, STATE_33B5,
    STATE_33BA, STATE_33BB, VERB, WALKER, exit_to, load_far, reply, stays, store_far,
};
use crate::titles::parsec1993::logic::polled;
use crate::titles::parsec1993::{Api, Far, Logic};

/// The segment the handler is linked at, as the table at `DS:250Ch` names
/// it.
pub(super) const SEGMENT: u16 = 0x0DB6;
/// The room's routine, in that segment.
pub(super) const ROUTINE: u16 = 4;
/// The segment of the room's lines, from `1AEDh:002Eh` on; `1AEDh:0000h` is
/// the region the entry adds (`0xDC0C`) and the way out removes (`0xDDF9`).
/// The lines: `002Eh` "Die Klimaanlage ist …", `0077h` "Der Regler sieht …",
/// `00D6h` "Die Anlage arbeitet …", `0119h` "Ohne einen guten …" and `0159h`
/// "Nein, danke! …".
const LINES: u16 = 0x1AED;
/// `1AEDh:0000h`, the far pointer handed to `102Ch:0210h` at `0xDC12` and
/// to `102Ch:09B0h` at `0xDDFF`.
const REGION: Far = Far { seg: LINES, off: 0 };

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback,
};

/// Everything before the frame loop, `0xDBBB` to `0xDC2D`.
fn enter(api: &mut dyn Api) {
    api.visit_setup(); // 0xDBBB
    if api.byte(STATE_33B5) == 0 {
        api.graphics_load(2, 3); // 0xDBC7
        store_far(
            api,
            OTHER_ROUTINE,
            Far {
                seg: SEGMENT,
                off: ROUTINE,
            },
        );
        api.set_byte(OTHER + 2, 1);
        api.set_byte(OTHER + 0x14, api.byte(WALKER + 0x14).wrapping_sub(2));
        api.walker_snap(api.ds(OTHER), 3000, 0);
        api.node_block(api.ds(WALKER), 1000);
        api.region_add(REGION);
    }
    let room = api.word(ROOM); // 0xDC1A
    api.set_word(HERE, room);
    api.visit_enter(room, api.word(ENTRY));
    api.visit_finish_entry();
}

/// One turn of the frame loop, `0xDC32` to `0xDDCE`, behind its head ([`polled`]).
fn frame(api: &mut dyn Api) -> bool {
    if api.word(PENDING) == 0 {
        match api.word(MODE) {
            0xFFFF => action(api), // 0xDC60
            0 if api.byte(STATE_33B5) == 3 => {
                // 0xDCFD
                end_pose(api);
                if api.byte(STATE_33B3) == 0xFF
                    && api.byte(STATE_33B1) == 0xFF
                    && api.byte(STATE_33BB) >= 2
                {
                    api.set_byte(STATE_33BA, 1); // 0xDD26
                    api.set_byte(STATE_33BB, 3);
                }
                api.dialogue_start(37, api.ds(WALKER)); // 0xDD30
            }
            5 => exit(api), // 0xDD41
            _ => {}
        }
    }
    api.frame_pass(); // 0xDDC2
    stays(api)
}

/// `0xDC60`–`0xDCF5`: verbs 7 and 3; any other verb gets the shared
/// answer.
fn action(api: &mut dyn Api) {
    match api.word(VERB) {
        7 if api.byte(POSE) != 0 => {} // 0xDC70
        7 if api.word(FIRST) == 0 && api.word(SECOND) == 43 && api.byte(STATE_33B5) == 2 => {
            // 0xDC7A
            api.set_byte(STATE_33B5, 3);
            api.player_pose_begin();
            api.effect_play(load_far(api, SAMPLE_4), EFFECT_13, 0);
            api.set_word(MODE, 1);
            reply(api, LINES, 0x2E);
        }
        7 => api.pair_response(), // 0xDCC2
        3 => {
            // 0xDCCA
            api.set_word(MODE, 1);
            let off = if api.byte(STATE_33B5) <= 2 {
                0x77
            } else {
                0xD6
            }; // 0xDCD7, 0xDCE6
            reply(api, LINES, off);
        }
        _ => api.default_response(), // 0xDCF5
    }
}

/// `0xDD41`–`0xDDBC`: mode 5 by the first operand plus 100, 1 to 3.
fn exit(api: &mut dyn Api) {
    match api.word(FIRST).wrapping_add(100) {
        1 => exit_to(api, 1, 5), // 0xDD58
        2 => {
            // 0xDD66
            if api.byte(STATE_33AE) == 0 {
                api.set_byte(STATE_33AE, 1);
            }
            if api.byte(STATE_33AE) != 0xFF {
                api.set_word(MODE, 1); // 0xDDA2
                reply(api, LINES, 0x119);
            } else if api.byte(STATE_33B0) == 0xFF {
                api.set_word(MODE, 1); // 0xDD80
                reply(api, LINES, 0x159);
            } else {
                exit_to(api, 2, 33); // 0xDD94
            }
        }
        3 => exit_to(api, 3, 20), // 0xDDB6
        _ => {}
    }
}

/// `0316h:0D8Bh`, and then 4 in `[33B5h]` (`0xDD07`–`0xDD0C`,
/// `0xDE16`–`0xDE1B`).
fn end_pose(api: &mut dyn Api) {
    api.player_pose_end(); // 0xDD07, 0xDE16
    api.set_byte(STATE_33B5, 4);
}

/// Everything after the frame loop, `0xDDD3` to `0xDE2A`: the words every
/// handler ends with, and between the first and the second of them the
/// tests of `[33B5h]`.
fn leave(api: &mut dyn Api) {
    let out = api.ds(ROOM_ROWS.wrapping_add(api.word(HERE) << 5)); // 0xDDD3
    api.objs_save_state(out);
    if api.byte(STATE_33B5) <= 1 {
        if api.byte(STATE_33B5) == 1 {
            // 0xDDF4
            api.set_byte(STATE_33B5, 2);
        }
        api.region_remove(REGION); // 0xDDF9
        api.graphics_free(2);
    }
    if api.byte(STATE_33B5) == 3 {
        // 0xDE0F
        end_pose(api);
    }
    api.visit_leave(); // 0xDE20
    api.slot_unload();
}

/// The routine `0DB6h:0004h`: codes 0, 4 and 5 (`0xDB67`–`0xDB76`).
fn callback(api: &mut dyn Api, off: u16, code: u16) -> bool {
    if off != ROUTINE {
        return false;
    }
    let other = api.ds(OTHER);
    match code {
        0 => {
            // 0xDB7A
            api.walker_walk_to(other, 3001, 3);
            api.dialogue_start(10, other);
            api.set_byte(STATE_33B5, 1);
        }
        4 => api.set_word(RESULT, 0), // 0xDBA0
        5 => {
            api.walker_walk_to(other, 3000, 0); // 0xDBA8
        }
        _ => {}
    }
    true
}

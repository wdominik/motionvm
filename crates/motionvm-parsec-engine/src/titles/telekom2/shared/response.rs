//! Three routines that name a line in `[3394h]`:`[3396h]` and store mode 1.
//!
//! Re-expressed from `05C7h:036Ah` (image `0x5FDA`–`0x6051`), `05C7h:03E2h`
//! (`0x6052`–`0x6069`) and `05C7h:03FAh` (`0x606A`–`0x61FF`) against
//! [`Api`] alone. All three end in `retf`, and the rooms call them far;
//! `0x60C5`, `0x6237` and `0x72B6` call the first and `0x7295` the third
//! from within the segment, each after a `push cs`.

use super::Verb::{Close, Combine, Give, Look, Open, Take, Talk, Use};
use super::logic::{
    FIRST, MODE, REC_FRAME, REPLY, SECOND, SELECTED, STATE_33AE, STATE_33BC, STATUS, STEP, VERB,
    flagged, load_far, reply, store_far,
};
use super::{FIRST_NAME, ITEM_LINES, ITEM_NAMES, LINES, WORD_21E0};
use super::{POOL_23D8, POOL_24D8, POOL_230C, POOL_235C, POOL_2398, POOL_2470, Pool};
use crate::titles::parsec1993::{Api, Far};

/// `DS:2454h` with `[2504h]`, 6 in the image (`0x6024`–`0x603B`). Entry 0
/// points to `19D5h:0568h` "Am Ende machen …" and entry 6 to `0526h` "Ich
/// wüßte nicht, wozu.".
const POOL_2454: Pool = Pool {
    limit: 0x2504,
    table: 0x2454,
};
/// Item 5, which `0x6126` and `0x69F7` compare the first operand with.
/// Entry 5 of the table at `DS:22A8h` points to "Faxliste".
const ITEM_5: u16 = 5;
/// Item 10, which `0x612B` and `0x69FC` compare the first operand with.
/// Entry 10 of the table at `DS:22A8h` points to "Bauplan".
const ITEM_10: u16 = 10;

/// `05C7h:03E2h` (`0x6052`–`0x6069`). Names the line `19A8h:011Bh`, "Ich
/// bekomme keine Verbindung! …", stores mode 1 and sets bit 0 of
/// `[3392h]`.
pub(super) fn fixed_response(api: &mut dyn Api) {
    reply(api, LINES, 0x011B); // 0x6052
    api.set_word(MODE, 1);
    api.set_word(STATUS, api.word(STATUS) | 1);
}

/// Hands 0 and the word at the pool's `limit` to `1842h:002Eh` and copies
/// the far pointer the answer selects in the pool's `table` to
/// `[3394h]`:`[3396h]` (as at `0x6024`–`0x6042`).
pub(super) fn random_line(api: &mut dyn Api, pool: Pool) {
    let index = api.random(0, api.word(pool.limit));
    let line = load_far(api, pool.table.wrapping_add(index << 2));
    store_far(api, REPLY, line);
}

/// `05C7h:036Ah` (`0x5FDA`–`0x6051`). For a first operand of 0 it names
/// the line `0183h`, "Wieso? Ist doch in Ordnung!"; for 15, the line
/// `01E4h` with a second operand of 17, 23 or 64 and the line `019Fh` with
/// any other; for any other first operand it draws from the pool at
/// `DS:2454h`. Then it stores mode 1 and sets bit 0 of `[3392h]`
/// (`0x6046`–`0x604C`).
pub(super) fn pair_response(api: &mut dyn Api) {
    match api.word(FIRST) {
        0 => reply(api, LINES, 0x183), // 0x5FE8
        15 => match api.word(SECOND) {
            17 | 23 | 64 => reply(api, LINES, 0x1E4), // 0x6008
            _ => reply(api, LINES, 0x19F),            // 0x6016
        },
        _ => random_line(api, POOL_2454), // 0x6024
    }
    api.set_word(MODE, 1); // 0x6046
    api.set_word(STATUS, api.word(STATUS) | 1);
}

/// Entry `item` of the far pointers at `DS:base` (`shl bx, 2`, as at
/// `0x60F5`–`0x60FC` and `0x6111`–`0x6118`).
pub(super) fn item_pointer(api: &dyn Api, base: u16, item: u16) -> Far {
    load_far(api, base.wrapping_add(item << 2))
}

/// `0x6123`–`0x615B`, and the same tests again at `0x69F4`–`0x6A1E`. With the
/// first operand at 5, a `[33BCh]` of 0 becomes 1 (`0x613D`, `0x6A0A`). With
/// it at 10, a `[33AEh]` other than `FFh` names the line `023Fh`, "Hmm... Das
/// ist …" (`0x614F`, `0x6A18`).
pub(super) fn after_look(api: &mut dyn Api) {
    match api.word(FIRST) {
        ITEM_5 if api.byte(STATE_33BC) == 0 => api.set_byte(STATE_33BC, 1),
        ITEM_10 if api.byte(STATE_33AE) != 0xFF => reply(api, LINES, 0x23F),
        _ => {}
    }
}

/// `05C7h:03FAh` (`0x606A`–`0x61FF`). Sets bit 0 of `[3392h]` and goes by
/// the verb through the jump table at `0x6200`. Verbs 0, 1, 4, 5 and 6
/// draw from a pool each, and verbs 2 and 7 call `05C7h:036Ah` (`0x60C4`).
/// Verb 3 draws from its pool unless `[21E0h]` is not 0 and the first
/// operand is 100 or more, signed (`0x60CB`–`0x60DA`). All of these store
/// mode 1 (`0x61F9`); a verb above 7 stores verb −1, step 0 and mode 0.
pub(super) fn default_response(api: &mut dyn Api) {
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x606A
    /// The eight entries of the jump table at `0x6200`, which the verb
    /// indexes. Entries 2 and 7 are both `0x60C4`.
    const TABLE_6200: &[super::Verb] = &[Give, Open, Use, Look, Talk, Close, Take, Combine];
    match TABLE_6200.get(usize::from(api.word(VERB))).copied() {
        Some(Give) => random_line(api, POOL_230C), // 0x6082
        Some(Open) => random_line(api, POOL_2470), // 0x60A7
        Some(Use | Combine) => pair_response(api), // 0x60C4
        Some(Look) if api.word(WORD_21E0) != 0 && api.word(FIRST).cast_signed() >= 100 => {
            // The object at `[33A0h]` with bit 0 of its `+2` clear names
            // the line `0022h`, "Hier kann ich etwas ablegen."; with the bit
            // set, the byte at its `+9` becomes the first operand, and that
            // item's entries of the tables at `DS:031Ch` and `DS:22A8h` go to
            // `[3394h]`:`[3396h]` and to the first name pointer.
            let rec = load_far(api, SELECTED); // 0x60DF
            if flagged(api, rec) {
                let item = u16::from(api.far_byte(rec.at(REC_FRAME)));
                api.set_word(FIRST, item); // 0x60F0
                let text = item_pointer(api, ITEM_LINES, item);
                store_far(api, REPLY, text);
                api.set_word(MODE, 1);
                let name = item_pointer(api, ITEM_NAMES, item);
                store_far(api, FIRST_NAME, name);
                after_look(api); // 0x6123
            } else {
                reply(api, LINES, 0x22); // 0x615E
            }
        }
        Some(Look) => random_line(api, POOL_24D8), // 0x616D
        Some(Talk) => random_line(api, POOL_235C), // 0x618B
        Some(Close) => random_line(api, POOL_23D8), // 0x61A9
        Some(Take) => random_line(api, POOL_2398), // 0x61C7
        _ => {
            api.set_word(VERB, 0xFFFF); // 0x61E5
            api.set_word(STEP, 0);
            api.set_word(MODE, 0);
            return;
        }
    }
    api.set_word(MODE, 1); // 0x61F9
}

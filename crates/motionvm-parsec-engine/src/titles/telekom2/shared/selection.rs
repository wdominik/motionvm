//! The routines for an answer of `044Eh:02F0h` and for a `[2AFAh]` with
//! bit 15 set and bit 14 clear.
//!
//! Re-expressed from the near routines `05C7h:0A44h` (image
//! `0x66B4`–`0x672F`), `05C7h:0AC0h` (`0x6730`–`0x6A2C`) and `05C7h:0DCDh`
//! (`0x6A3D`–`0x6C67`), which `0x739A`, `0x73A5` and `0x7446` call, against
//! [`Api`] alone.

use super::Verb::{Close, Combine, Give, Look, Open, Take, Talk, Use};
use super::logic::{
    FIRST, MODE, PENDING, REPLY, SECOND, STATUS, STEP, VERB, WALKER, load_far, store_far,
};
use super::response::{after_look, item_pointer, random_line};
use super::{
    CODE, FIRST_NAME, ID_BITS, ITEM_13, ITEM_LINES, ITEM_NAMES, NODE_2000, POOL_23D8, POOL_24D8,
    POOL_230C, POOL_235C, POOL_2398, POOL_2470, Pool, REGION, REGION_LINE_1, REGION_LINE_2,
    REGION_LINE_3, REGION_LINE_5, REGION_LINE_6, REGION_NAME, SECOND_NAME, WORD_2EF6, WORD_21E0,
};
use crate::titles::parsec1993::{Api, Far};

/// `DS:0380h`: a byte an item. `0x6770` tests its bit 7, `0x67EC` its bit
/// 0, and `0x6801` and `0x684D` its bit 1.
const ITEM_FLAGS: u16 = 0x0380;
/// `DS:23CCh` with `[24FEh]`, 2 in the image: verb 6 on an item (`0x691B`).
/// Entry 0 points to `19D5h:049Ah` "Schon getan!", entry 1 to `04A7h` "Nein,
/// ich will …" and entry 2 to `04D0h` "Was, schon wieder?".
const POOL_23CC: Pool = Pool {
    limit: 0x24FE,
    table: 0x23CC,
};
/// `DS:2440h` with `[2502h]`, 4 in the image: verbs 2 and 7 (`0x681C`,
/// `0x689C`, `0x6B54`). Entry 1 points to `19D5h:0510h` "Ich wüßte nicht,
/// wie." and entry 3 to `055Ch` "Benutzen???".
const POOL_2440: Pool = Pool {
    limit: 0x2502,
    table: 0x2440,
};
/// `DS:24E4h` with `[250Ah]`, 4 in the image: verb 0 on an item (`0x678C`).
/// Entry 0 points to `19D5h:06FDh` "Jetzt hab ich …" and entry 4 to `0770h`
/// "Lieber nicht, es …".
const POOL_24E4: Pool = Pool {
    limit: 0x250A,
    table: 0x24E4,
};

/// The near routine `05C7h:0A44h(verb)` (`0x66B4`–`0x672F`), which `0x739A`
/// calls with the answer of `044Eh:02F0h` less `0100h`. With the verb word
/// at `verb` and the step at 1 it stores step 0 and verb −1, and else step
/// 1 and `verb`. Then it stores −1 in both operands, mode 0 and null in
/// both name pointers and sets bit 0 of `[3392h]` (`0x66DF`–`0x6708`), and
/// `0x670E`–`0x6726` follows.
pub(super) fn toggle_verb(api: &mut dyn Api, verb: u16) {
    if api.word(VERB) == verb && api.word(STEP) == 1 {
        api.set_word(STEP, 0); // 0x66D3
        api.set_word(VERB, 0xFFFF);
    } else {
        api.set_word(STEP, 1); // 0x66C7
        api.set_word(VERB, verb);
    }
    api.set_word(FIRST, 0xFFFF); // 0x66DF
    api.set_word(SECOND, 0xFFFF);
    api.set_word(STATUS, api.word(STATUS) | 1);
    api.set_word(MODE, 0);
    store_far(api, FIRST_NAME, Far::NULL);
    store_far(api, SECOND_NAME, Far::NULL);
    pending_less_2000(api); // 0x670E
}

/// `0x670E`–`0x6726`, and the same at `0x7478`–`0x7490`: a pending node of
/// 2000 or more, signed, is replaced by itself less 2000 and handed to
/// `0316h:051Ch` with −1.
pub(super) fn pending_less_2000(api: &mut dyn Api) {
    let node = api.word(PENDING);
    if node.cast_signed() >= NODE_2000.cast_signed() {
        let target = node.wrapping_sub(NODE_2000);
        api.set_word(PENDING, target);
        api.walker_walk_to(api.ds(WALKER), target, 0xFFFF);
    }
}

/// The near routine `05C7h:0AC0h(item)` (`0x6730`–`0x6A2C`), which `0x73A5`
/// calls with the answer of `044Eh:02F0h`. Sets bit 0 of `[3392h]`, goes by
/// the verb through the jump table at `0x6A2D` and ends by zeroing the
/// pending node (`0x6A24`). A verb above 7 goes to `0x694C`; entry 3 of the
/// table and that path, through `0x6983` or `0x6988`, share the branch at
/// `0x69B6`.
pub(super) fn select_item(api: &mut dyn Api, item: u16) {
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x6737
    match super::verb(api.word(VERB)) {
        Some(Give) => {
            api.set_word(STEP, 2); // 0x674F
            if api.word(WORD_21E0) != 0 {
                // 0x675C: mode 6, and verb 8, "Lege %s ab".
                api.set_word(MODE, 6);
                api.set_word(VERB, 8);
                api.set_word(STEP, 0);
            } else if api.byte(ITEM_FLAGS.wrapping_add(item)) & 0x80 != 0 {
                api.set_word(MODE, 0); // 0x6777
            } else if item == ITEM_13 {
                api.set_word(MODE, 0xFFFF); // 0x6784
            } else {
                random_line(api, POOL_24E4); // 0x678C
                api.set_word(MODE, 1);
            }
            select_first(api, item);
        }
        Some(Open) => item_reply(api, item, POOL_2470), // 0x67CF
        Some(Use) => {
            let flags = api.byte(ITEM_FLAGS.wrapping_add(item));
            if flags & 1 != 0 {
                api.set_word(STEP, 4); // 0x67F3
                api.set_word(MODE, 7);
                select_first(api, item);
            } else if flags & 2 != 0 {
                // 0x6808: verb 7, "Benutze %s mit %s".
                api.set_word(STEP, 2);
                api.set_word(MODE, 0);
                api.set_word(VERB, 7);
                select_first(api, item);
            } else {
                item_reply(api, item, POOL_2440); // 0x681C
            }
        }
        Some(Combine) => combine(api, item),            // 0x684D
        Some(Talk) => item_reply(api, item, POOL_235C), // 0x68E1
        Some(Close) => item_reply(api, item, POOL_23D8), // 0x68FE
        Some(Take) => item_reply(api, item, POOL_23CC), // 0x691B
        Some(Look) => look(api, item),                  // 0x69B6
        _ if api.word(WORD_21E0) != 0 => {
            // 0x6953: mode 6, and verb 8 after the stores of 0x695F–0x6973.
            api.set_word(STEP, 0);
            api.set_word(MODE, 6);
            select_first(api, item);
            api.set_word(VERB, 8);
        }
        // 0x6980: items 18 to 21, "rotes Modul", "blaues Modul", "grünes
        // Modul" and "gelbes Modul" in the table at `DS:22A8h`.
        _ if (18..=21).contains(&item.cast_signed()) => {
            api.set_word(STEP, 2); // 0x698A
            select_first(api, item);
            api.set_word(VERB, 7);
            api.set_word(MODE, 0);
        }
        _ => look(api, item), // 0x69B6
    }
    api.set_word(PENDING, 0); // 0x6A24
}

/// `0x67B4`–`0x67C8`: `item` becomes the first operand, and its entry of
/// the table at `DS:22A8h` the first name pointer. The same stores stand at
/// `0x695F`–`0x6973`, `0x6990`–`0x69A4` and `0x69DC`–`0x69F0`.
fn select_first(api: &mut dyn Api, item: u16) {
    api.set_word(FIRST, item);
    let name = item_pointer(api, ITEM_NAMES, item);
    store_far(api, FIRST_NAME, name);
}

/// Draws from `pool`, stores mode 1 and step 2 and goes on at `0x67B4`:
/// `0x6837`–`0x684A` for verbs 1 and 2, `0x6936`–`0x6949` for verbs 4, 5
/// and 6.
fn item_reply(api: &mut dyn Api, item: u16, pool: Pool) {
    random_line(api, pool);
    api.set_word(MODE, 1);
    api.set_word(STEP, 2);
    select_first(api, item);
}

/// `0x684D`–`0x68DE`, verb 7. An item with bit 1 of its flag byte clear
/// becomes the second operand, with a line drawn from the pool at
/// `DS:2440h`, mode 1 and step 3. Else a first operand below the item,
/// signed, makes the item the second operand, and one above it becomes the
/// second operand itself, with the item the first; both store step 5 and
/// mode 8. An item that equals the first operand stores nothing (`0x6872`).
fn combine(api: &mut dyn Api, item: u16) {
    let first = api.word(FIRST);
    if api.byte(ITEM_FLAGS.wrapping_add(item)) & 2 == 0 {
        api.set_word(SECOND, item); // 0x6898
        random_line(api, POOL_2440);
        api.set_word(MODE, 1);
        api.set_word(STEP, 3);
    } else if first.cast_signed() < item.cast_signed() {
        api.set_word(STEP, 5); // 0x685A
        api.set_word(MODE, 8);
        api.set_word(SECOND, item);
    } else {
        if first.cast_signed() > item.cast_signed() {
            api.set_word(SECOND, first); // 0x6878
            let name = load_far(api, FIRST_NAME);
            store_far(api, SECOND_NAME, name);
            api.set_word(STEP, 5);
            api.set_word(MODE, 8);
            select_first(api, item);
        }
        return;
    }
    // 0x68CA: the item's entry of the table at `DS:22A8h`.
    let name = item_pointer(api, ITEM_NAMES, item);
    store_far(api, SECOND_NAME, name);
}

/// `0x69B6`–`0x6A1E`: the item's entry of the table at `DS:031Ch` becomes
/// the line, with mode 1, step 2 and verb 3, "Betrachte %s"; then the
/// stores of `0x69DC`–`0x69F0` and the tests of `0x69F4`–`0x6A1E`.
fn look(api: &mut dyn Api, item: u16) {
    let text = item_pointer(api, ITEM_LINES, item);
    store_far(api, REPLY, text);
    api.set_word(MODE, 1);
    api.set_word(STEP, 2);
    api.set_word(VERB, 3);
    select_first(api, item);
    after_look(api);
}

/// The far pointer at `+field` of the record at `[2B08h]` (`les bx,
/// [2B08h]` and two loads, as at `0x6AF3`–`0x6AFB`).
pub(super) fn region_field(api: &mut dyn Api, field: u16) -> Far {
    let at = load_far(api, REGION).at(field);
    Far {
        seg: api.far_word(at.at(2)),
        off: api.far_word(at),
    }
}

/// The near routine `05C7h:0DCDh` (`0x6A3D`–`0x6C67`), which `0x7446` calls
/// for a `[2AFAh]` with bit 15 set and bit 14 clear. Sets bit 0 of
/// `[3392h]`, stores the pending node (`0x6A43`–`0x6AA2`) and, for a step
/// other than 1, step 0 and verb −1. Then it goes by the verb through the
/// jump table at `0x6C68` and ends in step 2, the record's `+12h` as the
/// first name pointer, and mode 1 (`0x6C47`–`0x6C60`).
pub(super) fn region_8000(api: &mut dyn Api) {
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x6A3E
    if api.word(WORD_2EF6) != 0 {
        // 0x6A4A: the id goes to `0316h:051Ch` as the node, with bits 13
        // and 12 of `[2AFAh]`. An id of 0, or an answer of 0, leaves 0 for
        // the pending node, after a pending node of 2000 or more has gone
        // to `0316h:051Ch` less 2000 and with −1.
        let code = api.word(CODE);
        let mut node = code & ID_BITS;
        if node != 0 && api.walker_walk_to(api.ds(WALKER), node, (code >> 12) & 3) == 0 {
            node = 0; // 0x6A79
        }
        let pending = api.word(PENDING);
        if node == 0 && pending.cast_signed() >= NODE_2000.cast_signed() {
            api.walker_walk_to(api.ds(WALKER), pending.wrapping_sub(NODE_2000), 0xFFFF); // 0x6A94
        }
        api.set_word(PENDING, node); // 0x6A9C
    } else {
        api.set_word(PENDING, 0); // 0x6AA2
    }
    if api.word(STEP) != 1 {
        api.set_word(STEP, 0); // 0x6AAF
        api.set_word(VERB, 0xFFFF);
    }
    match super::verb(api.word(VERB)) {
        Some(Give) => random_line(api, POOL_230C), // 0x6ACE
        Some(Open) => region_reply(api, REGION_LINE_1, POOL_2470), // 0x6AF3
        Some(Use) => region_reply(api, REGION_LINE_2, POOL_2440), // 0x6B35
        Some(Combine) => {
            api.set_word(VERB, 2); // 0x6B2F
            region_reply(api, REGION_LINE_2, POOL_2440);
        }
        Some(Look) => region_reply(api, REGION_LINE_3, POOL_24D8), // 0x6B78
        Some(Talk) => random_line(api, POOL_235C),                 // 0x6BB5
        Some(Close) => region_reply(api, REGION_LINE_5, POOL_23D8), // 0x6BD3
        Some(Take) => region_reply(api, REGION_LINE_6, POOL_2398), // 0x6C0D
        _ => {
            api.set_word(VERB, 3); // 0x6B72
            region_reply(api, REGION_LINE_3, POOL_24D8);
        }
    }
    api.set_word(STEP, 2); // 0x6C47
    let name = region_field(api, REGION_NAME);
    store_far(api, FIRST_NAME, name);
    api.set_word(MODE, 1);
}

/// Copies the far pointer at `+field` of the record at `[2B08h]` to
/// `[3394h]`:`[3396h]` and, where it is null, draws from `pool` (as at
/// `0x6AF3`–`0x6B2D`).
fn region_reply(api: &mut dyn Api, field: u16, pool: Pool) {
    let line = region_field(api, field);
    store_far(api, REPLY, line);
    if line == Far::NULL {
        random_line(api, pool);
    }
}

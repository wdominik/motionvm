//! The routine for a `[2AFAh]` with bits 15 and 14 set.
//!
//! Re-expressed from the near routine `05C7h:1008h` (image
//! `0x6C78`–`0x72BC`), which `0x744B` calls, against [`Api`] alone. The id
//! that goes to the lookups and to `0316h:051Ch` is the low twelve bits of
//! `[2AFAh]`; the operands in `[338Eh]` and `[3390h]` are the id less 100.

use super::Verb::{Close, Combine, Give, Look, Open, Take, Talk, Use};
use super::action::routine;
use super::logic::{
    FIRST, MODE, PENDING, REPLY, SECOND, SELECTED, STATE_33AC, STATUS, STEP, VERB, WALKER, flagged,
    load_far, say, store_far,
};
use super::response::{default_response, pair_response, random_line};
use super::selection::region_field;
use super::{
    CODE, EVENT, FIRST_NAME, ID_BITS, LINES, NODE_2000, POOL_24D8, POOL_230C, POOL_235C,
    RECORD_33A4, REGION_LINE_1, REGION_LINE_2, REGION_LINE_3, REGION_LINE_5, REGION_LINE_6,
    REGION_NAME, SECOND_NAME, WORD_2EF6, WORD_21E0,
};
use crate::titles::parsec1993::{Api, Far};

/// An object's record: `+0`, the byte `0x7049` and `0x7214` compare with 4.
const REC_KIND: u16 = 0x00;
/// The 4 of those two compares.
const KIND_4: u8 = 4;
/// The id 8, which `0x7001` and `0x70FE` compare SI with ahead of the
/// lookups of `[33ACh]`.
const ID_8: u16 = 8;

/// The class kept in DI, by the id in SI (`0x6CE9`–`0x6D2C`). The later
/// branches test for classes 1, 3, 4 and 5; classes 0, 2 and 6 take the
/// default branch of each (entry 1 of the table at `0x72E3` goes to
/// `0x71A1` and on to `0x7247`).
fn hit_class(api: &dyn Api, id: u16) -> u16 {
    match id.cast_signed() {
        ..=0 => 0,                                  // 0x6CED
        1..=14 => 1,                                // 0x6CF6
        15..=99 => 2,                               // 0x6D00
        100..=124 => 3,                             // 0x6D0A
        125..=199 => 4,                             // 0x6D15
        200..=239 if api.word(WORD_21E0) != 0 => 5, // 0x6D27
        _ => 6,                                     // 0x6D2C
    }
}

/// The near routine `05C7h:1008h` (`0x6C78`–`0x72BC`). Sets bit 0 of
/// `[3392h]`, zeroes `[2AF6h]` and stores the id less 100 as the second
/// operand under verb 7 and the first under any other (`0x6C91`–`0x6CE3`).
/// After `0x6D2F`–`0x6DB6` it goes by the verb through the jump
/// table at `0x734F`, a verb above 7 at `0x6EB2`. A line named by then
/// stores mode 1 (`0x723F`); with none, `0x6FDE` goes by the verb again.
pub(super) fn hit(api: &mut dyn Api) {
    /// Ids 59 to 62: SI less 59 indexes the jump table at `0x7347`, whose
    /// four entries are all `0x6E91`.
    const TABLE_7347: &[u16] = &[59, 60, 61, 62];
    api.set_word(STATUS, api.word(STATUS) | 1); // 0x6C7E
    api.set_word(EVENT, 0);
    let id = api.word(CODE) & ID_BITS;
    if api.word(VERB) == 7 {
        let name = region_field(api, REGION_NAME); // 0x6C98
        store_far(api, SECOND_NAME, name); // 0x6CA4
        api.set_word(SECOND, id.wrapping_sub(100));
        api.set_word(STEP, 3);
    } else {
        let name = region_field(api, REGION_NAME); // 0x6CBB
        store_far(api, FIRST_NAME, name); // 0x6CC7
        api.set_word(FIRST, id.wrapping_sub(100));
        if api.word(STEP) != 1 {
            api.set_word(VERB, 0xFFFF); // 0x6CDD
        }
        api.set_word(STEP, 2);
    }
    let class = hit_class(api, id);
    if !walk_to_id(api, id) {
        return;
    }
    let object = api.obj_find(id); // 0x6D81
    store_far(api, SELECTED, object);
    // 0x6D94: `03F1h:04A4h` is asked where `03F1h:0433h` has answered null.
    let record = if object == Far::NULL {
        api.record_find(id)
    } else {
        Far::NULL
    };
    store_far(api, RECORD_33A4, record);
    store_far(api, REPLY, Far::NULL); // 0x6DB0
    // 0x6E49 and 0x6ECC load `[33A0h]`:`[33A2h]`.
    let object = load_far(api, SELECTED);
    // 0x6DCA
    match super::verb(api.word(VERB)) {
        Some(Give) => random_line(api, POOL_230C),     // 0x6DCF
        Some(Open) => region_line(api, REGION_LINE_1), // 0x6DF4
        Some(Use) => region_line(api, REGION_LINE_2),  // 0x6E11
        Some(Look) => region_line(api, REGION_LINE_3), // 0x6E1F
        Some(Talk) => {
            // 0x6E49: a far pointer at `+18h` of either record.
            if routine(api, object) != Far::NULL || routine(api, record) != Far::NULL {
                api.set_word(MODE, 10); // 0x6E77
                return;
            }
            if TABLE_7347.contains(&id) {
                api.set_word(MODE, 0xFFFF); // 0x728C
                return;
            }
            random_line(api, POOL_235C); // 0x6E94
        }
        Some(Close) => region_line(api, REGION_LINE_5), // 0x6E2D
        Some(Take) => region_line(api, REGION_LINE_6),  // 0x6E3B
        Some(Combine) => store_far(api, REPLY, Far::NULL), // 0x6E02
        _ => {
            if without_verb(api, id, class, object) {
                return;
            }
        }
    }
    // 0x6FD2
    if load_far(api, REPLY) != Far::NULL {
        api.set_word(MODE, 1); // 0x723F
    } else {
        no_line(api, id, class);
    }
}

/// `0x6D2F`–`0x6D7A`. With `[2EF6h]` not 0, the id becomes the pending node
/// and, unless it is 0, goes to `0316h:051Ch` with bits 13 and 12 of
/// `[2AFAh]`. Where that answers 0, an id below 240 names the line `0059h`,
/// "Da komme ich …", stores mode 1, zeroes the pending node and ends the
/// routine (`0x6D5F`–`0x6D77`): `false`. An id of 240 or more there, and a
/// `[2EF6h]` of 0, zero the pending node (`0x6D7A`).
fn walk_to_id(api: &mut dyn Api, id: u16) -> bool {
    if api.word(WORD_2EF6) != 0 {
        api.set_word(PENDING, id); // 0x6D36
        if id == 0 || api.walker_walk_to(api.ds(WALKER), id, (api.word(CODE) >> 12) & 3) != 0 {
            return true;
        }
        if id.cast_signed() < 240 {
            say(api, LINES, 0x59); // 0x6D5F
            api.set_word(PENDING, 0);
            return false;
        }
    }
    api.set_word(PENDING, 0); // 0x6D7A
    true
}

/// Copies the far pointer at `+field` of the record at `[2B08h]` to
/// `[3394h]`:`[3396h]` (as at `0x6DF4`–`0x6DFC` and `0x6DEA`–`0x6DED`).
fn region_line(api: &mut dyn Api, field: u16) {
    let text = region_field(api, field);
    store_far(api, REPLY, text);
}

/// `0x6EDC`–`0x6F15`, and the same at `0x70A3`–`0x70DC`: asks
/// `0316h:051Ch` for node id + 2000 with −1. An answer other than 0 makes
/// id + 2000 the pending node (`0x6F12`, `0x70D9`); after 0, `0316h:051Ch`
/// gets the id with bits 13 and 12 of `[2AFAh]`.
fn walk_2000(api: &mut dyn Api, id: u16) {
    let target = id.wrapping_add(NODE_2000);
    if api.walker_walk_to(api.ds(WALKER), target, 0xFFFF) != 0 {
        api.set_word(PENDING, target); // 0x6F12, 0x70D9
    } else {
        api.walker_walk_to(api.ds(WALKER), id, (api.word(CODE) >> 12) & 3);
    }
}

/// The targets in the jump table of 30 entries at `0x730B`, which the id
/// less 145 indexes (`0x6F64`–`0x6F73`). Each is named for the verb it
/// stores.
#[derive(Clone, Copy)]
enum IdTarget {
    /// `0x6F9F`: mode 3 and verb 1 where bit 0 of the object's `+2` is
    /// clear, and else as `0x6FB9`.
    Open,
    /// `0x6FB9`: the far pointer at `+22h` of the record at `[2B08h]`, and
    /// verb 3.
    Look,
    /// `0x6F81`: verb 2 and mode 7.
    Use,
    /// `0x6F78`: verb 4, and mode −1 at `0x728C`.
    Talk,
    /// `0x6F90`: verb 6 and mode −1.
    Take,
}

/// `0x6EB2`–`0x6FCC`, a verb above 7. Class 1 goes to `0x6ECC`, class 5 to
/// `0x726A`, class 4 through the jump table at `0x730B`, and every other
/// class to `0x6FB9`. `true` for a path that ends the routine, `false` for
/// one that goes on at `0x6FD2`.
fn without_verb(api: &mut dyn Api, id: u16, class: u16, object: Far) -> bool {
    /// The 30 entries of the jump table at `0x730B`, ids 145 to 174.
    const BY_ID: &[IdTarget] = {
        use IdTarget::{Look, Open, Take, Talk, Use};
        &[
            Open, Look, Look, Use, Use, Use, Use, Use, Look, Look, Look, Look, Look, Look, Talk,
            Talk, Talk, Talk, Look, Look, Take, Take, Take, Take, Take, Take, Use, Use, Look, Use,
        ]
    };
    if class == 1 {
        // 0x6ECC. With no object, as `walk_2000` where `[2EF6h]` is not 0
        // and a pending node of 0 where it is; then, as for an object with
        // bit 0 of its `+2` set, the `+1Eh` of the record at `[2B08h]` and
        // verb 2. For an object with the bit clear, the `+1Ah` and verb 1.
        if object == Far::NULL {
            if api.word(WORD_2EF6) != 0 {
                walk_2000(api, id); // 0x6EDC
            } else {
                api.set_word(PENDING, 0); // 0x6F17
            }
        } else if !flagged(api, object) {
            region_line(api, REGION_LINE_1); // 0x6F2A
            api.set_word(VERB, 1);
            return false;
        }
        region_line(api, REGION_LINE_2); // 0x6F46
        api.set_word(VERB, 2);
        return false;
    }
    if class == 5 {
        mode_12(api); // 0x6EC6
        return true;
    }
    if class == 4 {
        match BY_ID.get(usize::from(id.wrapping_sub(145))) {
            Some(IdTarget::Talk) => {
                api.set_word(VERB, 4); // 0x6F78
                api.set_word(MODE, 0xFFFF);
                return true;
            }
            Some(IdTarget::Use) => {
                api.set_word(VERB, 2); // 0x6F81
                api.set_word(MODE, 7);
            }
            Some(IdTarget::Take) => {
                api.set_word(VERB, 6); // 0x6F90
                api.set_word(MODE, 0xFFFF);
            }
            Some(IdTarget::Open) if !flagged(api, object) => {
                api.set_word(MODE, 3); // 0x6FAA
                api.set_word(VERB, 1);
            }
            _ => {
                look_line(api);
                return false;
            }
        }
        api.set_word(STEP, 0); // 0x7270
        return true;
    }
    look_line(api);
    false
}

/// `0x6FB9`–`0x6FCC`: the far pointer at `+22h` of the record at
/// `[2B08h]` becomes the line, and the verb 3.
fn look_line(api: &mut dyn Api) {
    region_line(api, REGION_LINE_3);
    api.set_word(VERB, 3);
}

/// `0x6FDE`–`0x72B6`, with no line named: the verb less 1 goes through the
/// jump table of seven entries at `0x72FD`, and a verb outside 1 to 7 ends
/// the routine (`0x6FE8`).
fn no_line(api: &mut dyn Api, id: u16, class: u16) {
    let object = load_far(api, SELECTED);
    /// Ids 165 to 171: SI less 165 indexes the jump table at `0x72BD`,
    /// whose seven entries are all `0x728C`.
    const TABLE_72BD: &[u16] = &[165, 166, 167, 168, 169, 170, 171];
    /// The seven entries of the jump table at `0x72FD`, verbs 1 to 7.
    const TABLE_72FD: &[super::Verb] = &[Open, Use, Look, Talk, Close, Take, Combine];
    match TABLE_72FD
        .get(usize::from(api.word(VERB).wrapping_sub(1)))
        .copied()
    {
        Some(Open) => open_or_close(api, id, class, object, true), // 0x6FF2
        Some(Use) => use_by_class(api, id, class, object),         // 0x7081
        Some(Look) => {
            // 0x71A4: ids 132 and 140 with bit 0 of the object's `+2` set.
            if matches!(id, 132 | 140) && flagged(api, object) {
                api.set_word(VERB, 2); // 0x71BD
                api.set_word(MODE, 7);
            } else {
                api.set_word(MODE, 13); // 0x71CC
                random_line(api, POOL_24D8);
            }
        }
        Some(Talk) => api.set_word(MODE, 0xFFFE), // 0x71F7, 0x7247
        Some(Close) => open_or_close(api, id, class, object, false), // 0x71F9
        Some(Take) => match class {
            3 => api.set_word(MODE, 2),                                  // 0x7262
            5 => mode_12(api),                                           // 0x726A
            4 if TABLE_72BD.contains(&id) => api.set_word(MODE, 0xFFFF), // 0x728C
            _ => default_response(api),                                  // 0x7295
        },
        Some(Combine) if matches!(class, 1 | 3 | 4) => api.set_word(MODE, 8), // 0x72AD
        Some(Combine) => pair_response(api),                                  // 0x72B6
        _ => {}
    }
}

/// `0x726A`–`0x7270`: mode 12 and step 0.
fn mode_12(api: &mut dyn Api) {
    api.set_word(MODE, 12);
    api.set_word(STEP, 0);
}

/// For the id 8, looks the byte `[33ACh]` up in four keys, 1, 2, 3 and
/// `FFh`: the keys at `0x72ED` under verb 1 (`0x7001`–`0x7023`) and
/// the keys at `0x72D3` under verb 2 (`0x70FE`–`0x7120`). Keys 1 and 3
/// name the line `00A6h` (`0x7027`), keys 2 and `FFh` the line `0100h`
/// (`0x712A`); both store mode 1 (`0x723F`). `false` for another id and
/// for a byte that is none of the keys.
fn id_8_line(api: &mut dyn Api, id: u16) -> bool {
    /// The four keys, each with the offset of the line its target names:
    /// `00A6h`, "Diese Tür mache …", and `0100h`, "Die Tür ist
    /// abgeschlossen.".
    const KEYS: &[(u8, u16)] = &[(1, 0xA6), (2, 0x100), (3, 0xA6), (255, 0x100)];
    if id != ID_8 {
        return false;
    }
    let state = api.byte(STATE_33AC);
    let Some(&(_, line)) = KEYS.iter().find(|&&(key, _)| key == state) else {
        return false;
    };
    say(api, LINES, line);
    true
}

/// Verb 1, `0x6FF2`–`0x7078`, for `open`, and verb 5, `0x71F9`–`0x7245`.
/// Class 1 under verb 1 first does as [`id_8_line`]. An object of class 1
/// or 4 whose byte `+0` is 4 goes by bit 0 of its `+2` to a line or to
/// mode 3 or 4. Every other case stores mode −2 at `0x7247`, where
/// `0x7089`, `0x71A1` and `0x71F7` jump as well.
fn open_or_close(api: &mut dyn Api, id: u16, class: u16, object: Far, open: bool) {
    if open && class == 1 && id_8_line(api, id) {
        return;
    }
    if !matches!(class, 1 | 4) || object == Far::NULL || api.far_byte(object.at(REC_KIND)) != KIND_4
    {
        // From 0x6FFE, 0x7042 and 0x704F under verb 1, and from 0x7205,
        // 0x720E and 0x7218 under verb 5.
        api.set_word(MODE, 0xFFFE); // 0x7247
    } else if flagged(api, object) == open {
        // "Ist doch schon offen!" under verb 1 with the bit set, and "Ist
        // doch schon zu!" under verb 5 with the bit clear.
        say(api, LINES, if open { 0x15A } else { 0x170 }); // 0x7059, 0x7233
    } else {
        // Step 0 where `[2EF6h]` is 0.
        api.set_word(MODE, if open { 3 } else { 4 }); // 0x7068, 0x7221
        if api.word(WORD_2EF6) == 0 {
            api.set_word(STEP, 0); // 0x7270
        }
    }
}

/// Verb 2, `0x7081`–`0x719E`: the class less 1 goes through the jump
/// table at `0x72E3`, of five entries, and classes 0 and 6 store mode −2
/// (`0x7089`).
fn use_by_class(api: &mut dyn Api, id: u16, class: u16, object: Far) {
    /// The targets in the jump table at `0x72E3`.
    enum ByClass {
        /// Class 1, `0x7093`.
        Class1,
        /// Class 2, `0x71A1`: mode −2 at `0x7247`.
        Class2,
        /// Class 3, `0x715B`: verb 7, step 2 and mode 0.
        Class3,
        /// Class 4, `0x7170`: mode 7 at `0x71C3`.
        Class4,
        /// Class 5, `0x7192`: names the line `0000h`, "Sollte ich vorher …",
        /// and stores mode 1.
        Class5,
    }
    use ByClass::{Class1, Class2, Class3, Class4, Class5};
    /// The five entries of the jump table at `0x72E3`, classes 1 to 5.
    const TABLE_72E3: &[ByClass] = &[Class1, Class2, Class3, Class4, Class5];
    match TABLE_72E3.get(usize::from(class.wrapping_sub(1))) {
        Some(Class1) => {
            if object == Far::NULL {
                if api.word(WORD_2EF6) != 0 {
                    walk_2000(api, id); // 0x70A3
                } else {
                    api.set_word(PENDING, 0); // 0x70DE
                    if api.word(WORD_2EF6) == 0 {
                        api.set_word(STEP, 0);
                    }
                }
            } else if !flagged(api, object) {
                if !id_8_line(api, id) {
                    api.set_word(VERB, 1); // 0x7139
                    api.set_word(MODE, 3);
                    if api.word(WORD_2EF6) == 0 {
                        api.set_word(STEP, 0);
                    }
                }
                return;
            }
            api.set_word(MODE, 5); // 0x7152
        }
        Some(Class3) => {
            api.set_word(VERB, 7); // 0x715B
            api.set_word(STEP, 2);
            api.set_word(MODE, 0);
        }
        // 0x7178 always jumps: class 4 is an id of 125 to 199, and the four
        // entries of the jump table at 0x72CB stand for SI less 59 at 0 to
        // 3 (0x7172). 0x717A to 0x718D is not reached.
        Some(Class4) => api.set_word(MODE, 7), // 0x71C3
        Some(Class5) => say(api, LINES, 0),    // 0x7192
        _ => api.set_word(MODE, 0xFFFE),       // 0x7247
    }
}

//! What the riddles draw anew: the digits and the words of segment
//! `0781h`.

use super::{Engine, helpers, random};
use crate::titles::parsec1993::Far;

/// `DS:222Ch`: far pointers to the five numbers, each a string whose first
/// byte stays.
const NUMBERS: u16 = 0x222C;
/// `DS:2218h`: far pointers to the five words that stand.
const WORDS: u16 = 0x2218;
/// `DS:0CC4h`: far pointers to the sixteen words to draw from.
const POOL: u16 = 0xCC4;

/// The far pointer in entry `n` of the table at `DS:table`.
fn slot(api: &dyn Engine, table: u16, n: u16) -> Far {
    let at = table.wrapping_add(n << 2);
    Far {
        off: api.word(at),
        seg: api.word(at.wrapping_add(2)),
    }
}

/// `0781h:000Ch()` (`0x0781C`–`0x0786B`): every byte of the five numbers
/// behind their first one drawn anew, from `0` to `9`.
pub(crate) fn digits(api: &mut dyn Engine) {
    for n in 0..5 {
        let mut at = slot(api, NUMBERS, n).at(1);
        let left = helpers::string_length(api, at).cast_signed(); // 0x0783A
        for _ in 0..left {
            let [digit, _] = random::random(api, 0x30, 0x39).to_le_bytes();
            api.set_far_byte(at, digit);
            at = at.at(1);
        }
    }
}

/// `0781h:005Ch(case)` (`0x0786C`–`0x07950`): the five words. Cases 7 to
/// 11 have some of their own at the end (the table at `0x07951`): 7 and 8
/// three each, 10 two and 11 one; case 9 leaves the fifth as it was. Those
/// ahead are drawn from the pool, one that already stands ahead again
/// (`0x078CA`–`0x0791B`).
pub(crate) fn words(api: &mut dyn Engine, case: u16) {
    let (drawn, own) = match case {
        7 => (2, Some(0xD04)),  // 0x07891
        8 => (2, Some(0xD10)),  // 0x0789E
        9 => (4, None),         // 0x078AB
        10 => (3, Some(0xD1C)), // 0x078AE
        11 => (4, Some(0xD24)), // 0x078BB
        _ => (5, None),
    };
    for n in 0..drawn {
        loop {
            let pick = random::random(api, 0, 15);
            let word = slot(api, POOL, pick);
            store(api, n, word);
            if (0..n).all(|earlier| slot(api, WORDS, earlier) != word) {
                break;
            }
        }
    }
    if let Some(own) = own {
        for n in drawn..5 {
            let word = slot(api, own, n - drawn); // 0x0792C
            store(api, n, word);
        }
    }
}

/// Entry `n` of [`WORDS`] stored.
fn store(api: &mut dyn Engine, n: u16, word: Far) {
    let at = WORDS.wrapping_add(n << 2);
    api.set_word(at.wrapping_add(2), word.seg);
    api.set_word(at, word.off);
}

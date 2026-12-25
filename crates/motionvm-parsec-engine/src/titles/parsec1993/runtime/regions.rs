//! The list of regions the pointer is tested against: routines of segment
//! `102Ch`.
//!
//! The list is linked through the far pointer in a region's first two
//! words, from the head at `[0288h]` to a null pointer.

use crate::titles::parsec1993::{Api, Far};

/// `[0288h]`: the far pointer to the first region.
const HEAD: u16 = 0x288;
/// `[01A8h]`: a word both routines hold at `FFFFh` while they work on the
/// list and put back after.
const BUSY: u16 = 0x1A8;
/// `[0188h]`: a word both routines set to `FFFFh`.
const WORD_0188: u16 = 0x188;

/// Reads the far pointer stored at `at`.
fn link(api: &mut dyn Api, at: Far) -> Far {
    Far {
        off: api.far_word(at),
        seg: api.far_word(at.at(2)),
    }
}

/// `0x10CA0`–`0x10CC6`: the place whose link points to `region`, the head
/// or a region of the list, or nothing where the list ends before one
/// does.
fn before(api: &mut dyn Api, region: Far) -> Option<Far> {
    let mut at = api.ds(HEAD);
    loop {
        let next = link(api, at);
        if next == Far::NULL {
            return None; // 0x10CC5
        }
        if next == region {
            return Some(at);
        }
        at = next;
    }
}

/// `0x10CC7`–`0x10CDF`: takes `region` out of the list, the link that
/// pointed to it taking the region's own. Says whether it was there.
fn unlink(api: &mut dyn Api, region: Far) -> bool {
    let Some(at) = before(api, region) else {
        return false;
    };
    let next = link(api, region);
    api.set_far_word(at.at(2), next.seg); // 0x10CD8
    api.set_far_word(at, next.off);
    true
}

/// `102Ch:0210h(region)` (`0x104D0`–`0x104F2`): puts `region` at the head
/// of the list, taken out of it first where it was there
/// (`0x10CE0`–`0x10CF4`).
pub(crate) fn add(api: &mut dyn Api, region: Far) {
    let busy = api.word(BUSY);
    api.set_word(BUSY, 0xFFFF); // 0x104D8
    unlink(api, region);
    // 0x10CE8: the old head becomes the region's link.
    let head = api.word(HEAD);
    api.set_word(HEAD, region.off);
    api.set_far_word(region, head);
    let head = api.word(HEAD.wrapping_add(2));
    api.set_word(HEAD.wrapping_add(2), region.seg);
    api.set_far_word(region.at(2), head);
    api.set_word(WORD_0188, 0xFFFF);
    api.set_word(BUSY, busy);
}

/// `102Ch:09B0h(region)` (`0x10C70`–`0x10C95`): takes `region` out of the
/// list. Returns 1 where it was there and zero else.
pub(crate) fn remove(api: &mut dyn Api, region: Far) -> u16 {
    let busy = api.word(BUSY);
    api.set_word(BUSY, 0xFFFF); // 0x10C78
    api.set_word(WORD_0188, 0xFFFF);
    let found = unlink(api, region);
    api.set_word(BUSY, busy);
    u16::from(found)
}

/// `102Ch:0233h(count)` (`0x104F3`–`0x10527`): takes the first `count`
/// regions out of the list, or all of them where there are fewer. Their
/// own links stay as they are.
pub(crate) fn remove_first(api: &mut dyn Api, count: u16) {
    let busy = api.word(BUSY);
    api.set_word(BUSY, 0xFFFF); // 0x104FA
    api.set_word(WORD_0188, 0xFFFF);
    let head = api.ds(HEAD);
    let mut first = link(api, head);
    for _ in 0..count {
        if first == Far::NULL {
            break;
        }
        first = link(api, first); // 0x10510
    }
    api.set_word(HEAD, first.off); // 0x10519
    api.set_word(HEAD.wrapping_add(2), first.seg);
    api.set_word(BUSY, busy);
}

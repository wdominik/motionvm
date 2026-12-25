//! The pointer's kind: a routine of segment `00B2h`.

use super::Engine;

/// `DS:2B26h`: the kind the pointer was last given.
const KIND: u16 = 0x2B26;
/// `DS:01C6h`: the first shape of the pointer's own table, the one a kind
/// is copied to.
const FIRST: u16 = 0x1C6;
/// The shapes of kinds 1 to 4 in `DGROUP`, by the table at `00B2h:0717h`
/// (`0x1202`–`0x1230`).
const SHAPES: [u16; 4] = [0xC6, 0x106, 0x146, 0x166];

/// `00B2h:06C3h(kind)` (`0x11E3`–`0x1236`): notes the kind, has the shape
/// of a kind from 1 to 4 copied over the table's first one, and answers
/// the kind noted before. Any other kind is noted and copies nothing
/// (`0x11F5`–`0x11F9`).
pub(crate) fn kind(api: &mut dyn Engine, kind: u16) -> u16 {
    let before = api.word(KIND);
    api.set_word(KIND, kind);
    if let Some(&shape) = SHAPES.get(usize::from(kind.wrapping_sub(1))) {
        let (from, to) = (api.ds(shape), api.ds(FIRST));
        api.pointer_shape_copy(from, to); // 0x120A
    }
    before
}

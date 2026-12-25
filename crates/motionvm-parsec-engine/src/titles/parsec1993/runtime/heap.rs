//! The far heap: the blocks the program asks the library for.
//!
//! The original's heap (`187Ah`) hands out whole paragraphs of the
//! memory above the program, a block's bytes at offset 0 of a segment of
//! its own. Here a block is a run of bytes with an address in the same
//! megabyte, above where the program's stack ends, so that the far
//! pointers the logic keeps, adds to and hands back name the bytes they
//! named there. Where a block lies is the runtime's own: the original's
//! addresses depend on the machine it runs on.

use std::collections::BTreeMap;

use crate::titles::parsec1993::Far;

/// The first address handed out: above the program's image and stack.
const FLOOR: u32 = 0x3_0000;
/// The end of the memory there is to hand out: the screen's segment.
const CEILING: u32 = 0xA_0000;

/// The blocks handed out.
pub(super) struct Heap {
    /// Each block's bytes by its linear address.
    blocks: BTreeMap<u32, Vec<u8>>,
}

impl Heap {
    /// A heap with nothing handed out.
    pub(super) fn new() -> Self {
        Heap {
            blocks: BTreeMap::new(),
        }
    }

    /// A block of `size` bytes, each `fill`, rounded up to whole
    /// paragraphs with one more before it, as the original keeps a
    /// paragraph of its own ahead of each block. It goes to the lowest
    /// place that has the room. Null where none has.
    pub(super) fn allocate(&mut self, size: u32, fill: u8) -> Far {
        let length = size.div_ceil(16).max(1) * 16;
        let mut base = FLOOR + 16;
        for (&at, bytes) in &self.blocks {
            if base + length + 16 <= at {
                break;
            }
            base = at + u32::try_from(bytes.len()).unwrap_or(u32::MAX) + 16;
        }
        let Ok(seg) = u16::try_from(base >> 4) else {
            return Far::NULL;
        };
        if base + length > CEILING {
            return Far::NULL;
        }
        let Ok(bytes) = usize::try_from(length) else {
            return Far::NULL;
        };
        self.blocks.insert(base, vec![fill; bytes]);
        Far { off: 0, seg }
    }

    /// Lets go of the block `at` points to the start of, for a later one
    /// to lie there.
    pub(super) fn release(&mut self, at: Far) {
        self.blocks.remove(&linear(at));
    }

    /// The byte a far pointer names, where it lies in a block.
    pub(super) fn byte(&mut self, at: Far) -> Option<&mut u8> {
        let address = linear(at);
        let (&base, bytes) = self.blocks.range_mut(..=address).next_back()?;
        bytes.get_mut(usize::try_from(address - base).ok()?)
    }

    /// The bytes from a far pointer to the end of the block it lies in.
    pub(super) fn span(&mut self, at: Far) -> Option<&mut [u8]> {
        let address = linear(at);
        let (&base, bytes) = self.blocks.range_mut(..=address).next_back()?;
        bytes.get_mut(usize::try_from(address - base).ok()?..)
    }

    /// Every block with its linear address, for a test.
    #[cfg(test)]
    pub(super) fn blocks(&self) -> impl Iterator<Item = (usize, &[u8])> {
        self.blocks
            .iter()
            .map(|(&at, bytes)| (usize::try_from(at).unwrap_or(usize::MAX), bytes.as_slice()))
    }

    /// The bytes handed out and still held.
    #[cfg(test)]
    pub(super) fn held(&self) -> u32 {
        self.blocks
            .values()
            .map(|b| u32::try_from(b.len()).unwrap_or(u32::MAX))
            .sum()
    }
}

/// The linear address of a far pointer.
pub(super) fn linear(at: Far) -> u32 {
    (u32::from(at.seg) << 4) + u32::from(at.off)
}

#[cfg(test)]
mod tests {
    use super::Heap;
    use crate::titles::parsec1993::Far;

    /// A block that is let go makes room for one no larger, and a run may
    /// ask for blocks without end as long as it lets them go.
    #[test]
    fn a_released_block_makes_room() {
        let mut heap = Heap::new();
        let first = heap.allocate(0x100, 1);
        let second = heap.allocate(0x100, 2);
        let third = heap.allocate(0x100, 3);
        heap.release(second);
        assert_ne!(heap.allocate(0x101, 0), second, "too large for the gap");
        assert_eq!(heap.allocate(0xF1, 4), second);
        assert_eq!(heap.byte(first.at(0xFF)).copied(), Some(1));
        assert_eq!(heap.byte(third).copied(), Some(3));
        assert_eq!(heap.byte(first.at(0x100)), None, "the paragraph between");
        for _ in 0..100 {
            let block = heap.allocate(0x2_0000, 0);
            assert_ne!(block, Far::NULL);
            heap.release(block);
        }
        assert_eq!(heap.allocate(0x7_0000, 0), Far::NULL);
    }
}

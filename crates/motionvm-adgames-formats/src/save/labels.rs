//! Fixed `SAVED.FIL` rows from the index helpers `0x12310` / `0x12364`.
//!
//! All 110 bytes remain opaque, including NUL padding and bytes after a label.
//! Menu text scanning and copy-through-NUL editing belong to the caller.

use crate::{Error, Result};

/// Number of save labels read by `0x12310` from `SAVED.FIL`.
pub const SLOT_COUNT: usize = 10;
/// Byte width of each raw label row written by `0x12364`, including NUL padding.
pub const LABEL_LEN: usize = 11;
/// Total byte count of the ten label rows read and written by `0x12310` / `0x12364`.
pub const LABEL_BYTES: usize = SLOT_COUNT * LABEL_LEN;

/// Opaque `SAVED.FIL` label rows preserved by the index helpers `0x12310` / `0x12364`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotLabels {
    bytes: [u8; LABEL_BYTES],
}

impl SlotLabels {
    /// The reader requests 110 bytes and ignores any trailing input.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let bytes = bytes
            .first_chunk()
            .ok_or_else(|| Error::format("slot labels require 110 bytes"))?;
        Ok(Self { bytes: *bytes })
    }

    /// Borrow the complete 110-byte label table written by `0x12364`.
    pub fn as_bytes(&self) -> &[u8; LABEL_BYTES] {
        &self.bytes
    }

    /// Borrow one zero-based label slot, retaining all eleven bytes and rejecting invalid slots.
    pub fn row(&self, slot: usize) -> Result<&[u8; LABEL_LEN]> {
        self.bytes
            .as_chunks::<LABEL_LEN>()
            .0
            .get(slot)
            .ok_or_else(|| Error::format("save slot is outside 0..10"))
    }

    /// Mutable raw rows; the caller owns text interpretation and edit policy.
    pub fn as_bytes_mut(&mut self) -> &mut [u8; LABEL_BYTES] {
        &mut self.bytes
    }
}

#[cfg(test)]
#[path = "labels_tests.rs"]
mod tests;

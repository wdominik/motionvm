//! Reading fields out of bytes a file supplied, checked as they are read.
//!
//! A reader that indexes a slice or adds to an offset makes a place where a
//! damaged file could carry the read past the end, or the offset past
//! `usize`, before anything checked. These do the check and the read in one
//! step, so a reader built on them refuses a short file with the offset it
//! was at and has no arithmetic of its own to get wrong: [`bytes`] and
//! [`slice()`] for a field at an offset, [`records`] for a table of records,
//! [`Record`] for the fields of one, whose offsets the compiler holds inside
//! it, and [`Cursor`] for a file read field by field.

use crate::error::{Error, Result};

/// The refusal for a read of `need` bytes at `off` that `d` does not hold.
pub(crate) fn past_end(d: &[u8], off: usize, need: usize) -> Error {
    Error::Truncated {
        off,
        need,
        have: d.len(),
    }
}

/// `N` bytes at `off`.
pub(crate) fn bytes<const N: usize>(d: &[u8], off: usize) -> Result<&[u8; N]> {
    d.get(off..)
        .and_then(|rest| rest.first_chunk())
        .ok_or_else(|| past_end(d, off, N))
}

/// `len` bytes at `off`.
pub(crate) fn slice(d: &[u8], off: usize, len: usize) -> Result<&[u8]> {
    d.get(off..)
        .and_then(|rest| rest.get(..len))
        .ok_or_else(|| past_end(d, off, len))
}

/// Everything from `off` on — nothing, when `off` is the end.
pub(crate) fn tail(d: &[u8], off: usize) -> Result<&[u8]> {
    d.get(off..).ok_or_else(|| past_end(d, off, 0))
}

/// `count` records of `N` bytes each, back to back from `off`.
pub(crate) fn records<const N: usize>(d: &[u8], off: usize, count: usize) -> Result<&[[u8; N]]> {
    d.get(off..)
        .and_then(|rest| rest.as_chunks().0.get(..count))
        .ok_or_else(|| past_end(d, off, count.saturating_mul(N)))
}

/// A little-endian `u16` at `off`.
pub(crate) fn u16le(d: &[u8], off: usize) -> Result<u16> {
    bytes(d, off).map(|b| u16::from_le_bytes(*b))
}

/// A little-endian `u32` at `off`.
pub(crate) fn u32le(d: &[u8], off: usize) -> Result<u32> {
    bytes(d, off).map(|b| u32::from_le_bytes(*b))
}

/// A 32-bit offset or count read out of a file, as an index into it.
///
/// Lossless on every target this workspace builds for, all of which have a
/// `usize` at least 32 bits wide; `usize` has no `From<u32>` because Rust
/// does not promise that for every target it has.
pub(crate) fn wide(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// A record read whole, whose fields sit at constant offsets inside it.
///
/// A field is named by its offset and width as constants, and the pair is
/// held inside the record at compile time — the proof a bare index into
/// the array cannot give, since a slice index is checked at run time
/// whatever it was computed from.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Record<'a, const LEN: usize>(pub(crate) &'a [u8; LEN]);

impl<const LEN: usize> Record<'_, LEN> {
    /// The `N` bytes at `AT`, which the constants place inside the record.
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "held inside the record by the assertion on the constants"
    )]
    pub(crate) fn bytes<const AT: usize, const N: usize>(self) -> [u8; N] {
        const {
            assert!(AT + N <= LEN, "a field lies inside its record");
        }
        std::array::from_fn(|i| self.0[AT + i])
    }

    pub(crate) fn u8<const AT: usize>(self) -> u8 {
        let [b] = self.bytes::<AT, 1>();
        b
    }

    pub(crate) fn u16<const AT: usize>(self) -> u16 {
        u16::from_le_bytes(self.bytes::<AT, 2>())
    }

    pub(crate) fn i16<const AT: usize>(self) -> i16 {
        i16::from_le_bytes(self.bytes::<AT, 2>())
    }

    pub(crate) fn u32<const AT: usize>(self) -> u32 {
        u32::from_le_bytes(self.bytes::<AT, 4>())
    }

    pub(crate) fn i32<const AT: usize>(self) -> i32 {
        i32::from_le_bytes(self.bytes::<AT, 4>())
    }
}

/// A read position inside a byte slice, moved by each read that succeeds.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    /// A cursor over `data`, standing at `at` — which may be past the end;
    /// the first read then says so.
    pub(crate) fn new(data: &'a [u8], at: usize) -> Self {
        Self { data, at }
    }

    /// Where the next read starts.
    pub(crate) fn at(&self) -> usize {
        self.at
    }

    /// Whether every byte has been read.
    pub(crate) fn is_empty(&self) -> bool {
        self.at >= self.data.len()
    }

    /// `N` bytes, as an array.
    pub(crate) fn array<const N: usize>(&mut self) -> Result<&'a [u8; N]> {
        let taken = bytes(self.data, self.at)?;
        self.advance(N);
        Ok(taken)
    }

    /// `len` bytes.
    pub(crate) fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let taken = slice(self.data, self.at, len)?;
        self.advance(len);
        Ok(taken)
    }

    pub(crate) fn u8(&mut self) -> Result<u8> {
        let [b] = *self.array()?;
        Ok(b)
    }

    pub(crate) fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(*self.array()?))
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(*self.array()?))
    }

    pub(crate) fn i16(&mut self) -> Result<i16> {
        Ok(i16::from_le_bytes(*self.array()?))
    }

    pub(crate) fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(*self.array()?))
    }

    /// Moves past `n` bytes without reading them, as far past the end as
    /// that goes; the next read then says so.
    pub(crate) fn skip(&mut self, n: usize) {
        self.at = self.at.saturating_add(n);
    }

    /// The bytes not yet read.
    pub(crate) fn rest(&self) -> &'a [u8] {
        self.data.get(self.at..).unwrap_or_default()
    }

    /// Moves past `n` bytes that a read has just taken, which bounded the sum
    /// by the data's length.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "bounded by the read that succeeded just before"
    )]
    fn advance(&mut self, n: usize) {
        self.at += n;
    }
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;

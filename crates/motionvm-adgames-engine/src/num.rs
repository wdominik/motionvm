//! Register interpretations and stores that deliberately retain low bits,
//! and the conversions between the program's dwords and the host's indices.

/// Interpret a byte as signed without changing its bits.
pub(crate) const fn signed_byte(value: u8) -> i8 {
    value.cast_signed()
}

/// Read an animation word with the signed comparisons used by the room handlers.
pub(crate) const fn signed_word(value: u16) -> i16 {
    value.cast_signed()
}

/// Read a DWORD as signed, as the program does for deadline comparisons.
pub(crate) const fn signed_dword(value: u32) -> i32 {
    value.cast_signed()
}

/// Store a signed quantity in a DWORD without changing its bits.
pub(crate) const fn unsigned_dword(value: i32) -> u32 {
    value.cast_unsigned()
}

/// Sign-extend a signed index to host width, retaining its unsigned bits.
/// Raw MEMORY state and wrapping counters retain negative bit patterns until
/// their consuming arithmetic or memory-access checks.
#[expect(
    clippy::as_conversions,
    reason = "a sign extension to `isize`, at least 32 bits on every supported target"
)]
pub(crate) const fn sign_extended_index(value: i32) -> usize {
    (value as isize).cast_unsigned()
}

/// A signed table index or object number as a host index. Every caller has
/// bounded it first, at the latest by the table it indexes; one below zero
/// becomes an index past every table, which indexing refuses, so offsets are
/// added before the conversion or only where the caller's bound rules a
/// negative out.
pub(crate) fn index(value: i32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// An unsigned dword offset or count as a host index, lossless on every
/// supported target.
#[expect(
    clippy::as_conversions,
    reason = "a widening on every supported target; `usize` has no `From<u32>`"
)]
pub(crate) const fn wide(value: u32) -> usize {
    value as usize
}

/// A count or position the engine holds, as the signed dword the program
/// keeps it in. Every caller's value is bounded by a table, a screen or a
/// string far inside an `i32`.
pub(crate) fn count(value: usize) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

/// Keep only the low byte, as a byte register or store does.
#[expect(
    clippy::as_conversions,
    reason = "a byte register or store keeps the low eight bits"
)]
pub(crate) const fn low_byte(value: i32) -> u8 {
    value as u8
}

/// Keep the low sixteen bits as a signed word, as a word store does.
#[expect(
    clippy::as_conversions,
    reason = "a word store keeps the low sixteen bits"
)]
pub(crate) const fn wrap_i16(value: i32) -> i16 {
    value as i16
}

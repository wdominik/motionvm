//! Filename hash used by `.NDX` / `.TOC`.
//!
//! Measured on every record in `FILES.NDX` (165), `DIALOG.NDX` (1643), and
//! `SPEECH.NDX` (830): NDX offset 16 is this function on the name bytes before
//! the first NUL, and offset 20 is `hash % 257`.

/// Original NDX hash: `h = (h << 1) + byte` in 32-bit wrap.
pub fn name_hash(name: &[u8]) -> u32 {
    let mut h: u32 = 0;
    for &b in name {
        h = h.wrapping_shl(1).wrapping_add(u32::from(b));
    }
    h
}

/// TOC slot. Original: `hash % 257`.
pub fn toc_bucket(hash: u32) -> u32 {
    hash % 257
}

#[cfg(test)]
#[path = "hash_tests.rs"]
mod tests;

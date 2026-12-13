//! 768-byte VGA palettes (256 × RGB, components 0..=63).
//!
//! The 6→8-bit widening is a display convention, not game logic. It is
//! `(c << 2) | (c >> 4)`, the formula DOSBox-X applies, so a frame compares
//! byte for byte with a capture of the original running under it.
//! `(c * 255) / 63` differs by ±1 on most components, and a multiply kept in
//! eight bits would collapse colors outright.

const VGA_ENTRIES: usize = 256;
/// Byte length of 256 VGA palette entries, each an RGB triple.
pub const VGA_BYTES: usize = VGA_ENTRIES * 3;

/// Scale one 6-bit DAC component to 8-bit (DOSBox-X widening).
pub fn scale6(c: u8) -> u8 {
    // CRAZY.EXE `0x11540` masks DAC input before the fade multiplication.
    let c = c & 0x3F;
    (c << 2) | (c >> 4)
}

/// RGB888 from a 768-byte 6-bit palette.
pub fn rgb888(pal: &[u8; VGA_BYTES], index: u8) -> [u8; 3] {
    // 256 entries of three: every index names one.
    let [r, g, b] = pal
        .as_chunks::<3>()
        .0
        .get(usize::from(index))
        .copied()
        .unwrap_or_default();
    [scale6(r), scale6(g), scale6(b)]
}

/// Pack 0RGB as `0x00RRGGBB` for the present path.
pub fn argb(pal: &[u8; VGA_BYTES], index: u8) -> u32 {
    let [r, g, b] = rgb888(pal, index);
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

#[cfg(test)]
#[path = "palette_tests.rs"]
mod tests;

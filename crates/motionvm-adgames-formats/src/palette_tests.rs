//! Verifies DOSBox-X DAC widening and CRAZY.EXE's input mask at `0x11540`.

use super::*;

#[test]
fn full_dac() {
    assert_eq!(scale6(63), 255);
    assert_eq!(scale6(0), 0);
    assert_eq!(scale6(32), 130);
}

#[test]
fn palette_63_is_255() {
    assert_eq!(scale6(63), 255);
}

#[test]
fn palette_components_discard_bits_above_the_dac_width() {
    assert_eq!(scale6(64), 0);
    let mut palette = [0; VGA_BYTES];
    palette[..3].copy_from_slice(&[64, 127, 96]);
    assert_eq!(rgb888(&palette, 0), [0, 255, 130]);
    assert_eq!(argb(&palette, 0), 0x0000_FF82);
}

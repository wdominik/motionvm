//! BIOS INT8 midnight rollover and DWORD/byte wrapping behavior.

use super::*;

#[test]
fn bios_midnight_reset_retains_dword_and_byte_widths() {
    let mut bios = BiosClock::new(BiosClock::TICKS_PER_DAY - 1);
    assert!(bios.advance_irq());
    assert_eq!(bios.ticks(), 0);
    assert_eq!(bios.midnight_rollovers(), 1);
    assert_eq!(bios.midnight_rollovers(), 1);
    assert!(!bios.advance_irq());
    assert_eq!(bios.ticks(), 1);
    assert_eq!(bios.take_midnight_rollovers(), 1);
    assert_eq!(bios.take_midnight_rollovers(), 0);

    bios.ticks = BiosClock::TICKS_PER_DAY;
    bios.midnight_rollovers = u8::MAX;
    assert!(bios.advance_irq());
    assert_eq!(bios.midnight_rollovers(), 0);
    bios.set_origin(u32::MAX);
    assert!(!bios.advance_irq());
    assert_eq!(bios.ticks(), 0);
}

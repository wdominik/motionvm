//! PIT/PIC edges against pinned DOSBox-X behavior and launcher `0x1B1FC` arithmetic.

use super::*;

#[test]
fn mode3_installation_distinguishes_counter_output_from_pic_input() {
    let mut clock = PitMode3::default();
    let old_period = AIL_PIT_DIVISOR * VGA_DOT_CLOCK_HZ;
    assert_eq!(clock.next_period_units(), Some(old_period));
    assert_eq!(clock.advance_units(old_period / 2), 0);
    assert!(!clock.output_high());
    assert!(clock.irq_input_high());
    assert!(!clock.irq_pending());

    clock.write_control();
    assert!(clock.output_high());
    assert!(!clock.irq_input_high());
    assert!(!clock.irq_pending());
    assert_eq!(clock.next_period_units(), None);
    clock.write_count(0);
    assert!(!clock.irq_pending());
    clock.write_count(0x40);
    assert!(clock.irq_input_high());
    assert!(clock.irq_pending());
    assert_eq!(clock.divisor(), 0x4000);
    assert_eq!(clock.phase_units(), 0);
    assert_eq!(clock.next_period_units(), Some(0x4000 * VGA_DOT_CLOCK_HZ));
    assert!(clock.take_pending_irq());
    assert!(!clock.take_pending_irq());
    assert_eq!(clock.phase_units(), 0);
}

#[test]
fn mode3_high_half_installation_does_not_invent_a_pending_irq() {
    let mut clock = PitMode3::default();
    let half = AIL_PIT_DIVISOR * VGA_DOT_CLOCK_HZ / 2;
    clock.advance_units(half - 1);
    assert!(clock.output_high());
    clock.program(0x4000);
    assert!(!clock.take_pending_irq());
    let period = 0x4000 * VGA_DOT_CLOCK_HZ;
    assert_eq!(clock.advance_units(period - 1), 0);
    assert!(!clock.take_pending_irq());
    assert_eq!(clock.advance_units(1), 1);
    assert!(clock.take_pending_irq());
}

#[test]
fn mode3_pulses_coalesce_and_control_low_clears_an_old_request() {
    let mut clock = PitMode3::new(0x4000);
    let period = 0x4000 * VGA_DOT_CLOCK_HZ;
    assert_eq!(clock.advance_units(period * 3 + period / 2), 3);
    assert!(clock.irq_pending());
    clock.write_control();
    assert!(!clock.irq_pending());
    assert_eq!(clock.advance_units(period * 2), 0);
    clock.write_count(0xff);
    assert!(!clock.irq_pending());
    clock.write_count(0xff);
    assert_eq!(clock.divisor(), 0xffff);
    assert!(clock.take_pending_irq());
    assert!(!clock.take_pending_irq());
    assert_eq!(clock.advance_units(65_535 * VGA_DOT_CLOCK_HZ), 1);
    assert!(clock.take_pending_irq());
    clock.program(launcher_pit_divisor(9_943));
    assert_eq!(clock.divisor(), 9_943);
    assert!(!clock.take_pending_irq());
}

#[test]
fn mode3_time_partitioning_preserves_phase_and_edge_count() {
    let mut clock = PitMode3::default();
    let mut pulses = 0;
    let mut elapsed = 0;
    for duration in [1, 7, 91_731, 9_943 * VGA_DOT_CLOCK_HZ, u64::MAX / 4] {
        pulses += clock.advance_units(duration);
        elapsed += duration;
    }
    let period = AIL_PIT_DIVISOR * VGA_DOT_CLOCK_HZ;
    assert_eq!(pulses, elapsed / period);
    assert_eq!(clock.phase_units(), elapsed % period);
    assert_eq!(clock.next_period_units(), Some(period - elapsed % period));
    assert!(clock.take_pending_irq());
    assert!(!clock.take_pending_irq());
}

#[test]
fn launcher_restoration_retains_signed_division_by_255() {
    assert_eq!(launcher_pit_divisor(9_943), 0x26d7);
    assert_eq!(launcher_pit_divisor(255), 0x01ff);
    assert_eq!(launcher_pit_divisor(65_535), 0x01ff);
    assert_eq!(launcher_pit_divisor(u32::MAX), 0x00ff);
    assert_eq!(PitMode3::new(0).divisor(), 65_536);
    assert_eq!(PitMode3::new(1).divisor(), 65_537);
}

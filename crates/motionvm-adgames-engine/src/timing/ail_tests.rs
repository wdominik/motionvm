//! AIL ISR thresholds and child chaining against original accumulator samples.

use super::*;
use crate::timing::BiosClock;

#[test]
fn ail_reset_preserves_the_original_fast_irq_sequence() {
    let mut clock = AilClock::default();
    assert_eq!(AIL_PIT_DIVISOR, 9_943);
    assert_eq!(clock.accumulator_us(), 0);
    assert_eq!(clock.elapsed_pit_cycles(), 0);
    assert_eq!(clock.elapsed_units(), 0);

    for fast_irqs in [7, 7, 6, 7, 6, 7, 7, 6] {
        let before = clock;
        let expected = fast_irqs * AIL_PIT_DIVISOR * VGA_DOT_CLOCK_HZ;
        assert_eq!(clock.next_interval_units(), expected);
        assert_eq!(clock.next_interval_units(), expected);
        assert_eq!(clock, before, "peeking must not consume a legacy interval");
        assert_eq!(clock.advance(), expected);
    }
}

#[test]
fn individual_fast_irqs_match_the_original_unsigned_threshold() {
    let mut clock = AilClock::default();
    for irq in 1..=1_000_u64 {
        let before = (irq - 1) * u64::from(AIL_MINIMUM_PERIOD_US);
        let after = irq * u64::from(AIL_MINIMUM_PERIOD_US);
        let expected =
            after / u64::from(AIL_LEGACY_PERIOD_US) != before / u64::from(AIL_LEGACY_PERIOD_US);
        assert_eq!(clock.step_fast_irq(), expected);
        assert_eq!(clock.elapsed_pit_cycles(), irq * AIL_PIT_DIVISOR);
        assert_eq!(
            u64::from(clock.accumulator_us()),
            after % u64::from(AIL_LEGACY_PERIOD_US)
        );
    }
}

#[test]
fn peeking_and_advancing_preserve_a_partially_consumed_fast_interval() {
    for consumed in 0..7 {
        let mut clock = AilClock::default();
        for _ in 0..consumed {
            assert!(!clock.step_fast_irq());
        }
        let before = clock;
        let remaining = (7 - consumed) * AIL_PIT_DIVISOR * VGA_DOT_CLOCK_HZ;
        assert_eq!(clock.next_interval_units(), remaining);
        assert_eq!(clock, before);
        assert_eq!(clock.advance(), remaining);
        assert_eq!(clock.elapsed_pit_cycles(), 7 * AIL_PIT_DIVISOR);
        assert_eq!(clock.accumulator_us(), 3_406);
    }
}

#[test]
fn chained_child_irqs_reproduce_the_retained_original_accumulator() {
    // Sampled from the original running under DOSBox: the child's
    // installation and its IRQ 755.
    let mut clock = AilClock {
        accumulator_us: 2_041,
        elapsed_pit_cycles: 0,
    };
    let mut parent_callbacks = 0;
    for child_irq in 1..=755 {
        if child_irq % 4 == 0 && clock.service_irq() {
            parent_callbacks += 1;
        }
    }
    assert_eq!(parent_callbacks, 28);
    assert_eq!(clock.accumulator_us(), 30_745);
    assert_eq!(clock.elapsed_pit_cycles(), 0);
    assert_eq!(clock.elapsed_units(), 0);

    // At the later main PIT restoration, the original accumulator is
    // 39078. Its following 233 hardware IRQs produce 36 callbacks.
    assert!(!clock.service_irq());
    assert_eq!(clock.accumulator_us(), 39_078);
    let callbacks = (0..233).filter(|_| clock.step_fast_irq()).count();
    assert_eq!(callbacks, 36);
    assert_eq!(clock.accumulator_us(), 3_367);
    assert_eq!(clock.elapsed_pit_cycles(), 233 * AIL_PIT_DIVISOR);
}

#[test]
fn ail_legacy_callback_expires_at_equality_without_advancing_time() {
    let mut clock = AilClock {
        accumulator_us: AIL_LEGACY_PERIOD_US - AIL_MINIMUM_PERIOD_US,
        elapsed_pit_cycles: 123,
    };
    assert!(clock.service_irq());
    assert_eq!(clock.accumulator_us(), 0);
    assert_eq!(clock.elapsed_pit_cycles(), 123);
}

#[test]
fn ail_elapsed_time_matches_the_independent_aggregate_formula() {
    let mut clock = AilClock::default();
    for callbacks in 1..=100_000_u64 {
        let interval = clock.next_interval_units();
        assert_eq!(clock.advance(), interval);
        let requested_us = callbacks * u64::from(AIL_LEGACY_PERIOD_US);
        let fast_irqs = requested_us.div_ceil(u64::from(AIL_MINIMUM_PERIOD_US));
        let pit_cycles = fast_irqs * AIL_PIT_DIVISOR;
        assert_eq!(clock.elapsed_pit_cycles(), pit_cycles);
        assert_eq!(
            clock.elapsed_units(),
            u128::from(pit_cycles) * u128::from(VGA_DOT_CLOCK_HZ)
        );
        assert_eq!(
            u64::from(clock.accumulator_us()),
            fast_irqs * u64::from(AIL_MINIMUM_PERIOD_US) - requested_us
        );
        assert!(clock.accumulator_us() < AIL_MINIMUM_PERIOD_US);
    }
}

#[test]
fn bios_seed_clock_advances_only_when_the_old_irq_chain_reaches_it() {
    let mut bios = BiosClock::new(0x000a_12ff);
    let mut ail = AilClock {
        accumulator_us: 2_041,
        elapsed_pit_cycles: 0,
    };
    for child_irq in 1..=755 {
        if child_irq % 4 == 0 && ail.service_irq() {
            bios.advance_irq();
        }
    }
    assert_eq!(bios.ticks(), 0x000a_131b);
    assert_eq!(
        crate::num::low_byte(crate::num::signed_dword(bios.ticks())),
        27
    );
    assert_eq!(bios.midnight_rollovers(), 0);
}

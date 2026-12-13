//! Exact sample totals against rational PIT and VGA interval arithmetic.

use super::*;
use crate::timing::{AilClock, PIT_INPUT_HZ, PIT_INTERVAL_UNITS, VgaClock, VgaEvent};

#[test]
fn ail_audio_and_vga_totals_follow_physical_pit_cycles() {
    for sample_rate in [22_050, 44_100, 48_000] {
        let mut ail = AilClock::default();
        let mut vga = VgaClock::default();
        let mut audio = SubTickAudioBudget::default();
        let mut frames = 0_u64;
        let mut retraces = 0_u64;
        for _ in 0..10_000 {
            let duration = ail.advance();
            let mut previous = 0;
            for (at, event) in vga.events_for(duration) {
                frames += u64::try_from(audio.frames(sample_rate, at - previous)).unwrap();
                retraces += u64::from(event == VgaEvent::Retrace);
                previous = at;
            }
            frames += u64::try_from(audio.frames(sample_rate, duration - previous)).unwrap();
            assert_eq!(
                frames,
                ail.elapsed_pit_cycles() * u64::from(sample_rate) / PIT_INPUT_HZ
            );
            assert_eq!(
                u128::from(retraces),
                ail.elapsed_units() / u128::from(PIT_INPUT_HZ * 800 * 449)
            );
        }
    }
}

#[test]
fn splitting_audio_at_beam_events_preserves_the_exact_total_budget() {
    let mut clock = VgaClock::default();
    let mut audio = SubTickAudioBudget::default();
    let mut total = 0u64;
    for tick in 1..=10_000u64 {
        let mut previous = 0;
        for (at, _) in clock.events() {
            assert!(at > previous && at <= PIT_INTERVAL_UNITS);
            total += u64::try_from(audio.frames(22_050, at - previous)).unwrap();
            previous = at;
        }
        total += u64::try_from(audio.frames(22_050, PIT_INTERVAL_UNITS - previous)).unwrap();
        assert_eq!(total, tick * 65_536 * 22_050 / 1_193_182);
    }
}

#[test]
fn audio_budget_has_no_accumulating_rounding_error() {
    for rate in [22050, 44100, 48000] {
        let mut budget = TickAudioBudget::default();
        let mut total = 0u64;
        for ticks in 1..=10_000u64 {
            total += u64::try_from(budget.frames(rate)).unwrap();
            assert_eq!(total, ticks * u64::from(rate) * 65536 / 1193182);
        }
    }
}

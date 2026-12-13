//! VGA event phase and exact totals against the mode-13h dot/line timing model.

use super::*;
use crate::timing::AilClock;

#[test]
fn source_completion_queries_preserve_phase_and_include_deadline_equality() {
    for phase in [
        0,
        VgaClock::COMPLETE - 1,
        VgaClock::COMPLETE,
        VgaClock::FRAME - 1,
    ] {
        let clock = VgaClock { remainder: phase };
        let event = clock.next_event();
        assert_eq!(clock.next_event(), event, "querying must not advance time");
        for deadline in [0, 1, event.0, VgaClock::FRAME, VgaClock::FRAME * 7] {
            let at = clock.frame_complete_at_or_after(deadline);
            assert!(at > 0 && at >= deadline);
            assert_eq!((phase + at) % VgaClock::FRAME, VgaClock::COMPLETE);
            assert!(at <= VgaClock::FRAME || at - VgaClock::FRAME < deadline);
            let mut advancing = VgaClock { remainder: phase };
            assert_eq!(
                advancing.events_for(at).last(),
                Some(&(at, VgaEvent::FrameComplete))
            );
            assert_eq!(clock.frame_complete_at_or_after(at), at);
            assert_eq!(
                clock.frame_complete_at_or_after(at + 1),
                at + VgaClock::FRAME
            );
        }
    }
}

#[test]
fn variable_irq_intervals_do_not_change_the_vga_event_stream() {
    let mut ail = AilClock::default();
    let mut partitioned = VgaClock::default();
    let mut combined = VgaClock::default();
    let mut events = Vec::new();
    let mut elapsed = 0;
    assert!(partitioned.events_for(0).is_empty());
    for _ in 0..1_000 {
        let duration = ail.advance();
        for (at, event) in partitioned.events_for(duration) {
            assert!(at > 0 && at <= duration);
            events.push((elapsed + at, event));
        }
        elapsed += duration;
    }
    assert_eq!(events, combined.events_for(elapsed));
    assert_eq!(u128::from(elapsed), ail.elapsed_units());
    assert_eq!(
        partitioned.events_for(ail.next_interval_units()),
        combined.events_for(ail.next_interval_units())
    );
}

#[test]
fn vga_edges_do_not_drift_against_the_pit() {
    let mut clock = VgaClock::default();
    let mut total = 0u64;
    for ticks in 1..=100_000u64 {
        let edges = clock.retraces();
        assert!((3..=4).contains(&edges));
        total += u64::from(edges);
        assert_eq!(total, ticks * 65_536 * 25_175_000 / (1_193_182 * 800 * 449));
    }
}

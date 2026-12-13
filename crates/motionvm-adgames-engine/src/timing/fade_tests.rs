//! Four-retrace DAC pacing against `0x11528` / `0x11580`.

use super::*;

#[test]
fn each_palette_write_follows_four_distinct_retraces() {
    for increasing in [false, true] {
        let mut ramp = FadeRamp::new(increasing);
        let levels: Vec<u8> = if increasing {
            (0..=16).collect()
        } else {
            (0..16).rev().collect()
        };
        for level in levels {
            for _ in 0..3 {
                assert_eq!(ramp.retrace(), None);
            }
            assert_eq!(ramp.retrace(), Some(level));
        }
        assert!(ramp.finished());
        assert_eq!(ramp.retrace(), None);
    }
}

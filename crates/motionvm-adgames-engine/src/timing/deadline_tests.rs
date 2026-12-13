//! Signed deadline equality, zero, and sign-boundary behavior.

use super::*;

#[test]
fn signed_deadlines_preserve_equality_zero_and_the_sign_boundary() {
    for (deadline, now, before, inclusive) in [
        (0, 0, false, true),
        (0, 1, true, true),
        (10, 10, false, true),
        (11, 10, false, false),
        (0x8000_0001, 0x7FFF_FFFF, true, true),
        (0x7FFF_FFFF, 0x8000_0000, false, false),
        (0, 0x8000_0000, false, false),
        (u32::MAX, 0, true, true),
    ] {
        assert_eq!(signed_tick_before(deadline, now), before);
        assert_eq!(signed_tick_at_or_before(deadline, now), inclusive);
    }
}

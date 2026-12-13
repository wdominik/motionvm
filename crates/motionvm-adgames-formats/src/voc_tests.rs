//! Verifies the VOC type-1 time-constant rate.

#[test]
fn tc_211() {
    assert_eq!(1_000_000 / (256 - 211u32), 22222);
}

#[test]
fn voc_tc_211() {
    assert_eq!(1_000_000 / (256 - 211u32), 22222);
}

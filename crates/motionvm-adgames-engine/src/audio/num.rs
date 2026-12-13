//! Floating-point conversions used by the audio mixer.

/// Retain the byte produced by the driver's integer volume chain.
#[expect(
    clippy::as_conversions,
    reason = "the volume chain at 0x11B48 stores only the low byte before masking the OPL attenuation to six bits"
)]
pub(super) fn level_byte(value: u32) -> u8 {
    value as u8
}

/// Truncate the playback position toward zero, saturating at the host index
/// bounds; NaN maps to zero, matching Rust's floating-point cast semantics.
#[expect(
    clippy::as_conversions,
    reason = "the sample cursor truncates toward zero, saturates out-of-range positions, and maps NaN to zero"
)]
pub(super) fn sample_index(position: f64) -> usize {
    position as usize
}

/// Round the signed OPL accumulator to the nearest representable f32, ties even.
#[expect(
    clippy::as_conversions,
    reason = "OPL mixing converts the signed sample sum directly to f32 before normalization, with nearest ties-even rounding"
)]
pub(super) fn sample_sum(value: i32) -> f32 {
    value as f32
}

/// Round the unsigned mixing divisor to the nearest representable f32, ties even.
#[expect(
    clippy::as_conversions,
    reason = "OPL mixing converts the sample count directly to f32 before division, with nearest ties-even rounding"
)]
pub(super) fn sample_count(value: u32) -> f32 {
    value as f32
}

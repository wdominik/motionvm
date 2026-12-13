//! Shared rational units for PIT cycles, VGA events, and audio budgets.

pub(crate) const PIT_INPUT_HZ: u64 = 1_193_182;
/// Modeled VGA dot-clock frequency in hertz.
pub(crate) const VGA_DOT_CLOCK_HZ: u64 = 25_175_000;

/// Rational time unit used by both beam events and headless audio.
pub const TIME_UNITS_PER_SECOND: u64 = PIT_INPUT_HZ * VGA_DOT_CLOCK_HZ;

/// One PIT period at the BIOS's divisor of 65 536, the period the tests step
/// the clocks by.
#[cfg(test)]
pub(crate) const PIT_INTERVAL_UNITS: u64 = 65_536 * VGA_DOT_CLOCK_HZ;

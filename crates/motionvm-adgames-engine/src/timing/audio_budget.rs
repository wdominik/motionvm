//! Fractional sample budgets for hardware intervals and BIOS ticks.

use super::units::TIME_UNITS_PER_SECOND;

/// Mix between hardware boundaries so a voice can end before the next
/// room/dialogue poll, rather than only after a complete BIOS interval.
#[derive(Default, Debug)]
pub struct SubTickAudioBudget {
    remainder: u64,
}

impl SubTickAudioBudget {
    /// Convert elapsed rational units to audio frames while retaining the remainder.
    pub fn frames(&mut self, sample_rate: u32, elapsed_units: u64) -> usize {
        self.remainder += elapsed_units * u64::from(sample_rate);
        let frames = self.remainder / TIME_UNITS_PER_SECOND;
        self.remainder %= TIME_UNITS_PER_SECOND;
        // The frames of one wait, far inside a `usize`.
        usize::try_from(frames).unwrap_or(usize::MAX)
    }
}

/// Integer audio budget for a BIOS/PIT tick (divisor 65536).
#[derive(Default)]
#[cfg(test)]
struct TickAudioBudget {
    remainder: u64,
}
#[cfg(test)]
impl TickAudioBudget {
    fn frames(&mut self, sample_rate: u32) -> usize {
        self.remainder += u64::from(sample_rate) * 65_536;
        let frames = self.remainder / 1_193_182;
        self.remainder %= 1_193_182;
        // The frames of one wait, far inside a `usize`.
        usize::try_from(frames).unwrap_or(usize::MAX)
    }
}

#[cfg(test)]
#[path = "audio_budget_tests.rs"]
mod tests;

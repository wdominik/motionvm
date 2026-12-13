//! Mode-3 PIT counting, programming, and edge-triggered IRQ requests.

use super::ail::AIL_PIT_DIVISOR;
use super::units::VGA_DOT_CLOCK_HZ;

/// Source-scoped DOSBox-X mode-3 PIT counter and edge-triggered IRQ0 input.
///
/// The counter output and PIC input are distinct: periodic `PIT0_Event`
/// forces a low/high pulse, while the mode-control write samples the output.
/// Completing the count then raises the input and can create a pending IRQ
/// without consuming a full period, as the original's first child IRQ shows
/// under DOSBox. CPU delivery and EOI stay outside.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PitMode3 {
    divisor: u32,
    phase_units: u64,
    irq_input_high: bool,
    irq_pending: bool,
    waiting_for_count: bool,
    write_low: Option<u8>,
}

impl Default for PitMode3 {
    fn default() -> Self {
        // 9943, a word.
        Self::new(u16::try_from(AIL_PIT_DIVISOR).unwrap_or(u16::MAX))
    }
}

impl PitMode3 {
    /// Select a phase-zero epoch with an already-acknowledged high input.
    /// This does not establish the original DOS process-loading phase.
    pub(crate) fn new(divisor: u16) -> Self {
        Self {
            divisor: Self::effective_count(divisor),
            phase_units: 0,
            irq_input_high: true,
            irq_pending: false,
            waiting_for_count: false,
            write_low: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn divisor(&self) -> u32 {
        self.divisor
    }

    #[cfg(test)]
    pub(crate) fn phase_units(&self) -> u64 {
        self.phase_units
    }

    /// DOSBox-X uses exact half-periods, including odd counts such as 9943.
    pub(crate) fn output_high(&self) -> bool {
        self.waiting_for_count || self.phase_units < self.period_units() / 2
    }

    #[cfg(test)]
    pub(crate) fn irq_input_high(&self) -> bool {
        self.irq_input_high
    }

    pub(crate) fn irq_pending(&self) -> bool {
        self.irq_pending
    }

    /// The periodic event is removed between control and completed count.
    pub(crate) fn next_period_units(&self) -> Option<u64> {
        (!self.waiting_for_count).then(|| self.period_units() - self.phase_units)
    }

    /// Advance physical time. Return periodic pulses, not delivered handlers.
    /// Multiple pulses coalesce in the PIC request bit until consumed.
    pub(crate) fn advance_units(&mut self, elapsed_units: u64) -> u64 {
        let period = self.period_units();
        let phase = self.phase_units + elapsed_units % period;
        let periods = elapsed_units / period + u64::from(phase >= period);
        self.phase_units = phase % period;
        if self.waiting_for_count {
            return 0;
        }
        if periods != 0 {
            self.drive_irq_input(false);
            self.drive_irq_input(true);
        }
        periods
    }

    /// Port 43h, value 36h: sample old output before setting new-mode state.
    pub(crate) fn write_control(&mut self) {
        self.drive_irq_input(self.output_high());
        self.waiting_for_count = true;
        self.write_low = None;
    }

    /// Port 40h after `write_control`: low byte first, then high byte.
    /// Count-only updates without a preceding control word are out of scope.
    pub(crate) fn write_count(&mut self, value: u8) {
        assert!(
            self.waiting_for_count,
            "mode control must precede count bytes"
        );
        if let Some(low) = self.write_low.take() {
            self.divisor = Self::effective_count(u16::from_le_bytes([low, value]));
            self.phase_units = 0;
            self.drive_irq_input(true);
            self.waiting_for_count = false;
        } else {
            self.write_low = Some(value);
        }
    }

    /// Execute the three writes at the caller's current hardware boundary.
    /// Use the individual writes when advancing time between instructions.
    pub(crate) fn program(&mut self, divisor: u16) {
        self.write_control();
        let [low, high] = divisor.to_le_bytes();
        self.write_count(low);
        self.write_count(high);
    }

    /// Accept a pending request without advancing time or lowering its input.
    pub(crate) fn take_pending_irq(&mut self) -> bool {
        std::mem::take(&mut self.irq_pending)
    }

    fn period_units(&self) -> u64 {
        u64::from(self.divisor) * VGA_DOT_CLOCK_HZ
    }

    fn effective_count(value: u16) -> u32 {
        // Pinned timer.cpp write_latch: zero means 65536, and mode3 count1
        // is represented as 65537. All shipping transitions use >1.
        match value {
            0 => 65_536,
            1 => 65_537,
            _ => u32::from(value),
        }
    }

    fn drive_irq_input(&mut self, high: bool) {
        if high {
            if !self.irq_input_high {
                self.irq_pending = true;
            }
        } else {
            // Pinned pic.cpp lower_irq clears the request, not just input.
            self.irq_pending = false;
        }
        self.irq_input_high = high;
    }
}

/// Main launcher `0x1B1FC..0x1B216`: low byte and signed quotient by 255.
/// Preserve the original divisor-restoration calculation, including its bug.
pub(crate) const fn launcher_pit_divisor(saved_divisor: u32) -> u16 {
    u16::from_le_bytes([
        crate::num::low_byte(crate::num::signed_dword(saved_divisor)),
        crate::num::low_byte((crate::num::signed_dword(saved_divisor)) / 255),
    ])
}

#[cfg(test)]
#[path = "pit_tests.rs"]
mod tests;

//! AIL timer accumulation and physical PIT time for the selected FM driver.

#[cfg(test)]
use super::units::VGA_DOT_CLOCK_HZ;

/// Shipping FM driver service 100 requests 120 Hz; `0x43CD3` truncates
/// `1_000_000 / 120` to this microsecond accumulator increment.
pub(crate) const AIL_MINIMUM_PERIOD_US: u32 = 8_333;
/// Reserved timer slot 16, initialized at `0x43B16`.
pub(crate) const AIL_LEGACY_PERIOD_US: u32 = 54_925;
/// `0x43904`: the requested period and physical PIT divisor remain distinct.
pub(crate) const AIL_PIT_DIVISOR: u64 = (1_000_000_u64 / 120) * 10_000 / 8_380;

/// AIL's legacy IRQ cadence with the original selected FM driver.
///
/// The default epoch is the accumulator reset when AIL programs the
/// minimum timer period (`0x43982..0x439AB`). It does not establish an offset
/// against the game's earlier IRQ hook or against VGA zero.
/// Normal sound toggles keep this allocated timer and do not reset its phase.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct AilClock {
    accumulator_us: u32,
    elapsed_pit_cycles: u64,
}

impl AilClock {
    /// Duration until the next legacy callback, without consuming it.
    #[cfg(test)]
    pub(crate) fn next_interval_units(&self) -> u64 {
        self.next_interval().0 * VGA_DOT_CLOCK_HZ
    }

    /// Service one invocation of the original AIL ISR without advancing time.
    ///
    /// `0x43751..0x4376D` adds the requested minimum period and subtracts the
    /// legacy period once on expiry. A child chains this same ISR every fourth
    /// child IRQ; its hardware period must not replace either AIL operand.
    /// The caller owns physical elapsed time and delivery of a pending IRQ.
    pub(crate) fn service_irq(&mut self) -> bool {
        self.accumulator_us += AIL_MINIMUM_PERIOD_US;
        if self.accumulator_us >= AIL_LEGACY_PERIOD_US {
            self.accumulator_us -= AIL_LEGACY_PERIOD_US;
            true
        } else {
            false
        }
    }

    /// Consume one complete normal AIL hardware period and service its IRQ.
    ///
    /// This accounts divisor 9943. Use `service_irq` for a child chain or an
    /// already-pending IRQ, whose delivery does not consume this interval.
    #[cfg(test)]
    pub(crate) fn step_fast_irq(&mut self) -> bool {
        self.elapsed_pit_cycles += AIL_PIT_DIVISOR;
        self.service_irq()
    }

    /// Advance to the next legacy callback and return its rational duration.
    #[cfg(test)]
    pub(crate) fn advance(&mut self) -> u64 {
        let before = self.elapsed_pit_cycles;
        while !self.step_fast_irq() {}
        (self.elapsed_pit_cycles - before) * VGA_DOT_CLOCK_HZ
    }

    /// Cycles consumed by normal `step_fast_irq` and `advance` calls only.
    /// External IRQ service has no implicit physical duration.
    #[cfg(test)]
    pub(crate) fn elapsed_pit_cycles(&self) -> u64 {
        self.elapsed_pit_cycles
    }

    /// Use a wider total so the rational clock does not overflow after a week.
    #[cfg(test)]
    pub(crate) fn elapsed_units(&self) -> u128 {
        u128::from(self.elapsed_pit_cycles) * u128::from(VGA_DOT_CLOCK_HZ)
    }

    #[cfg(test)]
    pub(crate) fn accumulator_us(&self) -> u32 {
        self.accumulator_us
    }

    #[cfg(test)]
    fn next_interval(&self) -> (u64, u32) {
        let mut accumulator_us = self.accumulator_us;
        let mut pit_cycles = 0;
        loop {
            pit_cycles += AIL_PIT_DIVISOR;
            accumulator_us += AIL_MINIMUM_PERIOD_US;
            if accumulator_us >= AIL_LEGACY_PERIOD_US {
                // ISR 0x43751..0x4376D subtracts once per fast IRQ, before
                // slot 16 chains the previous handler at 0x43791.
                accumulator_us -= AIL_LEGACY_PERIOD_US;
                return (pit_cycles, accumulator_us);
            }
        }
    }
}

#[cfg(test)]
#[path = "ail_tests.rs"]
mod tests;

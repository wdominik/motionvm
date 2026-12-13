//! BIOS tick and midnight counters advanced only by chained interrupts.

/// BIOS data-area tick counter, advanced by chained INT8 calls only.
/// The minigames read its raw low byte at physical 0x46C for their RNG seed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BiosClock {
    ticks: u32,
    midnight_rollovers: u8,
}

impl BiosClock {
    pub(crate) const TICKS_PER_DAY: u32 = 0x0018_00b0;

    /// Preserve an explicitly supplied BIOS DWORD, without civil-time fitting.
    pub(crate) const fn new(ticks: u32) -> Self {
        Self {
            ticks,
            midnight_rollovers: 0,
        }
    }

    /// Select a new explicit origin and clear this model's midnight flag.
    pub(crate) fn set_origin(&mut self, ticks: u32) {
        *self = Self::new(ticks);
    }

    /// Read the raw modeled BIOS DWORD tick counter.
    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    #[cfg(test)]
    pub(crate) fn midnight_rollovers(&self) -> u8 {
        self.midnight_rollovers
    }

    /// Pinned BIOS INT8: increment DWORD; at/above 1800B0h, reset and flag.
    /// This method is not called for child interrupts that do not reach BIOS.
    pub(crate) fn advance_irq(&mut self) -> bool {
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks >= Self::TICKS_PER_DAY {
            self.ticks = 0;
            self.midnight_rollovers = self.midnight_rollovers.wrapping_add(1);
            true
        } else {
            false
        }
    }

    /// INT1A/AH00 clears this byte; direct memory reads leave it unchanged.
    #[cfg(test)]
    pub(crate) fn take_midnight_rollovers(&mut self) -> u8 {
        std::mem::take(&mut self.midnight_rollovers)
    }
}

#[cfg(test)]
#[path = "bios_tests.rs"]
mod tests;

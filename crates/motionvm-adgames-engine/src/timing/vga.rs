//! VGA source-frame completion and retrace events in rational time.

use super::units::PIT_INPUT_HZ;
#[cfg(test)]
#[cfg(test)]
use super::units::PIT_INTERVAL_UNITS;

/// VGA events in rational elapsed time, independent of the IRQ interval length.
#[derive(Default, Debug)]
pub(crate) struct VgaClock {
    remainder: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// A completed source frame or a vertical-retrace publication boundary.
pub(crate) enum VgaEvent {
    /// The VGA source-frame cache is complete.
    FrameComplete,
    /// The vertical-retrace edge publishes the prepared frame.
    Retrace,
}

impl VgaClock {
    const FRAME: u64 = PIT_INPUT_HZ * 800 * 449;
    // DOSBox-X 2026.10.01 completes its 400-line source cache at 399.25
    // lines (first scanline at Htotal/4); retrace starts at 412.
    const COMPLETE: u64 = PIT_INPUT_HZ * (800 * 449 - (800 * 412 - (399 * 800 + 200)));

    /// Distance to the next hardware event, without advancing the beam.
    pub(crate) fn next_event(&self) -> (u64, VgaEvent) {
        if self.remainder < Self::COMPLETE {
            (Self::COMPLETE - self.remainder, VgaEvent::FrameComplete)
        } else {
            (Self::FRAME - self.remainder, VgaEvent::Retrace)
        }
    }

    /// First future source-frame completion at or after a relative deadline.
    /// A screenshot requested by an IRQ is consumed at this boundary.
    pub(crate) fn frame_complete_at_or_after(&self, deadline: u64) -> u64 {
        let first = if self.remainder < Self::COMPLETE {
            Self::COMPLETE - self.remainder
        } else {
            Self::FRAME - self.remainder + Self::COMPLETE
        };
        first + deadline.saturating_sub(first).div_ceil(Self::FRAME) * Self::FRAME
    }

    /// The clock origin is a retrace edge; the phase the original starts at
    /// is not inferred from captured pictures.
    #[cfg(test)]
    pub(crate) fn events(&mut self) -> Vec<(u64, VgaEvent)> {
        self.events_for(PIT_INTERVAL_UNITS)
    }

    /// Advance by the supplied duration; event offsets are relative to this
    /// interval's start. A zero duration leaves the beam clock unchanged.
    pub(crate) fn events_for(&mut self, elapsed_units: u64) -> Vec<(u64, VgaEvent)> {
        let mut remaining = elapsed_units;
        let mut events = Vec::with_capacity(8);
        loop {
            let (distance, event) = self.next_event();
            if remaining < distance {
                self.remainder += remaining;
                return events;
            }
            remaining -= distance;
            self.remainder = match event {
                VgaEvent::FrameComplete => Self::COMPLETE,
                VgaEvent::Retrace => 0,
            };
            events.push((elapsed_units - remaining, event));
        }
    }

    #[cfg(test)]
    pub(crate) fn retraces(&mut self) -> u32 {
        u32::try_from(
            self.events()
                .iter()
                .filter(|&&(_, event)| event == VgaEvent::Retrace)
                .count(),
        )
        .expect("one VGA frame contains one retrace")
    }
}

#[cfg(test)]
#[path = "vga_tests.rs"]
mod tests;

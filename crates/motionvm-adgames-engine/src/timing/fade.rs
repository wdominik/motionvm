//! DAC fade levels paced by the four-retrace waits.

/// A six-bit DAC component at a fade level out of 16: the component scaled
/// and shifted down four bits, its low byte written to the DAC as the
/// program's byte store writes it.
pub(crate) fn faded(component: u8, level: u8) -> u8 {
    let [low, _] = ((u16::from(component & 63) * u16::from(level)) >> 4).to_le_bytes();
    low
}

/// `0x11528` / `0x11580`: write a DAC level after four retrace waits.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FadeRamp {
    next_level: u8,
    increasing: bool,
    waits: u8,
    finished: bool,
}

impl FadeRamp {
    pub(crate) fn new(increasing: bool) -> Self {
        Self {
            next_level: if increasing { 0 } else { 15 },
            increasing,
            waits: 4,
            finished: false,
        }
    }

    pub(crate) fn retrace(&mut self) -> Option<u8> {
        if self.finished {
            return None;
        }
        self.waits -= 1;
        if self.waits != 0 {
            return None;
        }
        self.waits = 4;
        let level = self.next_level;
        self.finished = level == if self.increasing { 16 } else { 0 };
        if !self.finished {
            if self.increasing {
                self.next_level += 1;
            } else {
                self.next_level -= 1;
            }
        }
        Some(level)
    }

    pub(crate) fn finished(self) -> bool {
        self.finished
    }
}

#[cfg(test)]
#[path = "fade_tests.rs"]
mod tests;

//! The timer: what one of its interrupts counts.
//!
//! The library in segment `11DBh` hooks interrupt 8 and runs the timer
//! chip on a period of its own, `cs:[0096h]` cycles of the chip's
//! 1 193 182 a second. Every interrupt, its handler (`11DBh:0A3Fh`,
//! `0x127EF`, and the same counting from `0x128A7` on where callbacks are
//! registered) takes that period off three countdowns and, for every time
//! one goes under, counts into the record a client has registered
//! (`11DBh:170Fh`, the far pointer at `cs:[00DEh]`):
//!
//! - every `4A9h` cycles the word `+0`, a thousand a second (`0x1280D`);
//! - every `26D6h` cycles the words `+2`, `+4` and `+6`, 120 a second
//!   (`0x1281F`);
//! - every `2E9Ah` cycles the words `+8` to `+0Eh`, a hundred a second
//!   (`0x12838`), and with every tenth of those, counted down in the byte
//!   `cs:[00ECh]` (`0x1284B`), the words `+10h` to `+16h`.
//!
//! The period is also added to the word `cs:[00E4h]`, and where that
//! carries the handler leaves through the machine's own handler, which so
//! runs once in 65 536 cycles as it does on a chip left alone (`0x12866`,
//! `0x1288A`).
//!
//! Behind the counting, the callbacks (`0x12A9E`): a countdown of their
//! own, `cs:[0110h]`, gives the hundredths the interrupt crossed, and each
//! registered slot (`11DBh:1402h`) takes them off its countdown; a slot
//! that goes under is called with how many of its intervals went by.

use super::Engine;
use crate::titles::parsec1993::Far;

/// The cycles of the chip in a thousandth of a second, as the handler
/// counts them (`0x12816`).
pub(crate) const THOUSANDTH: u16 = 0x4A9;
/// The cycles in a tick, 120 a second (`0x1282F`).
pub(crate) const TICK: u16 = 0x26D6;
/// The cycles in a hundredth of a second (`0x12852`, and `0x12AAD` for
/// the callbacks).
pub(crate) const HUNDREDTH: u16 = 0x2E9A;

/// What the handler keeps from one interrupt to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Timer {
    /// `cs:[00E6h]`: the cycles left of a thousandth.
    pub(crate) thousandth: u16,
    /// `cs:[00E8h]`: the cycles left of a tick.
    pub(crate) tick: u16,
    /// `cs:[00EAh]`: the cycles left of a hundredth.
    pub(crate) hundredth: u16,
    /// `cs:[00ECh]`: the hundredths left of a tenth. Registering a record
    /// sets it to 10 (`0x134EA`).
    pub(crate) tenth: i8,
    /// `cs:[00E4h]`: the cycles since the machine's own handler ran.
    pub(crate) machine: u16,
    /// `cs:[0110h]`: the cycles left of a hundredth for the callbacks.
    pub(crate) callbacks: u16,
}

/// What one interrupt counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Counted {
    /// For the record's word `+0`.
    pub(crate) thousandths: u16,
    /// For the words `+2`, `+4` and `+6`.
    pub(crate) ticks: u16,
    /// For the words `+8` to `+0Eh`.
    pub(crate) hundredths: u16,
    /// For the words `+10h` to `+16h`.
    pub(crate) tenths: u16,
    /// Whether the machine's own handler runs.
    pub(crate) machine: bool,
    /// The hundredths the callbacks' slots are counted down by.
    pub(crate) callbacks: u16,
}

/// One countdown's turn (`0x1280D`–`0x1281D` and its like): `cycles` come
/// off, and where that goes under zero, the period is added back until
/// the sum carries. Returns how many times it was added. A countdown that
/// lands on zero has not gone under; a sum that lands on zero has carried.
fn under(left: &mut u16, cycles: u16, period: u16) -> u16 {
    let (rest, short) = left.overflowing_sub(cycles);
    *left = rest;
    let mut count = 0u16;
    if short {
        loop {
            count = count.wrapping_add(1);
            let (sum, carry) = left.overflowing_add(period);
            *left = sum;
            if carry {
                break;
            }
        }
    }
    count
}

impl Timer {
    /// One interrupt after `cycles` of the chip (`0x1280D`–`0x12866`,
    /// `0x12A9E`–`0x12AB2`). The tenth's byte is counted down with every
    /// hundredth, and where that leaves it at zero or below, as a signed
    /// byte and with the borrow out of `80h` taken for below, a tenth is
    /// counted and ten are added to it (`0x1284B`, `0x12881`).
    pub(crate) fn interrupt(&mut self, cycles: u16) -> Counted {
        let thousandths = under(&mut self.thousandth, cycles, THOUSANDTH);
        let ticks = under(&mut self.tick, cycles, TICK);
        let (mut hundredths, mut tenths) = (0u16, 0u16);
        let (rest, short) = self.hundredth.overflowing_sub(cycles);
        self.hundredth = rest;
        if short {
            loop {
                hundredths = hundredths.wrapping_add(1);
                let (less, over) = self.tenth.overflowing_sub(1);
                self.tenth = less;
                if over || less <= 0 {
                    tenths = tenths.wrapping_add(1); // 0x12875
                    self.tenth = self.tenth.wrapping_add(10);
                }
                let (sum, carry) = self.hundredth.overflowing_add(HUNDREDTH);
                self.hundredth = sum;
                if carry {
                    break;
                }
            }
        }
        let (sum, machine) = self.machine.overflowing_add(cycles);
        self.machine = sum;
        let callbacks = under(&mut self.callbacks, cycles, HUNDREDTH);
        Counted {
            thousandths,
            ticks,
            hundredths,
            tenths,
            machine,
            callbacks,
        }
    }
}

/// Counts what an interrupt counted into the record at `record`: twelve
/// words, in the four groups of the handler.
pub(crate) fn count(api: &mut dyn Engine, record: Far, counted: &Counted) {
    let groups = [
        (0u16, 1u16, counted.thousandths),
        (2, 3, counted.ticks),
        (8, 4, counted.hundredths),
        (0x10, 4, counted.tenths),
    ];
    for (first, words, by) in groups {
        for i in 0..words {
            let at = record.at(first.wrapping_add(i << 1));
            let sum = api.far_word(at).wrapping_add(by);
            api.set_far_word(at, sum);
        }
    }
}

/// A callback's slot, ten bytes of the library's table: the far pointer
/// to the routine, and from `+4` on what is kept here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slot {
    /// `+4`: the hundredths left of the interval.
    pub(crate) countdown: u16,
    /// `+6`: the intervals gone by while the callbacks could not be
    /// called.
    pub(crate) pending: u16,
    /// `+8`: the interval in hundredths; zero for a slot not in use.
    pub(crate) reload: u16,
}

impl Slot {
    /// A slot as `11DBh:1402h` registers it (`0x130B1`–`0x130D0`).
    pub(crate) fn every(interval: u16) -> Self {
        Slot {
            countdown: interval,
            pending: 0,
            reload: interval,
        }
    }

    /// The slot's turn in an interrupt that crossed `hundredths`
    /// (`0x12AD6`–`0x12AF7`): they come off the countdown, and for every
    /// time the interval is added back until the sum carries, one more
    /// interval has gone by. Returns the count the callback is called
    /// with, the pending ones included, or `None` where there is none or
    /// the slot is not in use.
    pub(crate) fn advance(&mut self, hundredths: u16) -> Option<u16> {
        if self.reload == 0 {
            return None;
        }
        let mut count = self.pending;
        let (rest, short) = self.countdown.overflowing_sub(hundredths);
        self.countdown = rest;
        if short {
            loop {
                count = count.wrapping_add(1); // 0x12AEF
                let (sum, carry) = self.countdown.overflowing_add(self.reload);
                self.countdown = sum;
                if carry {
                    break;
                }
            }
        } else if count == 0 {
            return None;
        }
        self.pending = 0;
        Some(count)
    }
}

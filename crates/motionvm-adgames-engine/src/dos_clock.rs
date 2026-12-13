//! DOS INT21h/2Ch (`0x46633`) supplies local civil time, independently of
//! the game's IRQ counter. Preserve the helper's hour/minute/second layout.

use crate::timing::{BiosClock, PIT_INPUT_HZ};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// DOS civil-time components returned by INT 21h function 2Ch.
pub struct DosTime {
    /// Hour within the civil day, 0 through 23.
    pub hour: u8,
    /// Minute within the hour, 0 through 59.
    pub minute: u8,
    /// Second within the minute, 0 through 59.
    pub second: u8,
    /// Hundredth of a second, 0 through 99.
    pub centisecond: u8,
}

impl DosTime {
    /// Midnight, the anchor a run without a supplied local time starts from.
    pub const MIDNIGHT: Self = Self {
        hour: 0,
        minute: 0,
        second: 0,
        centisecond: 0,
    };

    /// Parse a validated `HH:MM:SS` civil time with zero centiseconds.
    pub fn parse(value: &str) -> crate::Result<Self> {
        let bytes = value.as_bytes();
        if bytes.len() != 8
            || bytes[2] != b':'
            || bytes[5] != b':'
            || [0, 1, 3, 4, 6, 7]
                .iter()
                .any(|&i| !bytes[i].is_ascii_digit())
        {
            return Err(crate::Error::format("DOS time must be HH:MM:SS"));
        }
        let pair = |i: usize| (bytes[i] - b'0') * 10 + bytes[i + 1] - b'0';
        let time = Self {
            hour: pair(0),
            minute: pair(3),
            second: pair(6),
            centisecond: 0,
        };
        if time.hour > 23 || time.minute > 59 || time.second > 59 {
            return Err(crate::Error::format("DOS time is outside a civil day"));
        }
        Ok(time)
    }
}

/// Civil time as INT 21h function 2Ch reports it: a start anchor the front
/// door supplies once, advanced by emulated time. The engine never reads the
/// computer's clock, so a run is reproducible from its anchor; a run given no anchor
/// starts at midnight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DosClock {
    start: DosTime,
}

impl Default for DosClock {
    fn default() -> Self {
        Self::starting_at(DosTime::MIDNIGHT)
    }
}

impl DosClock {
    /// A clock that reads `start` at elapsed time zero.
    pub const fn starting_at(start: DosTime) -> Self {
        Self { start }
    }

    /// Read civil time at the current hardware boundary, including time spent
    /// inside a blocking fade. The IRQ count is not an elapsed-time measure.
    pub fn read(self, elapsed_units: u128) -> DosTime {
        let start = self.start;
        let start = ((u64::from(start.hour) * 60 + u64::from(start.minute)) * 60
            + u64::from(start.second))
            * 100
            + u64::from(start.centisecond);
        let elapsed = elapsed_units * 100 / u128::from(crate::timing::TIME_UNITS_PER_SECOND);
        let time = (u128::from(start) + elapsed) % 8_640_000;
        let [hour, minute, second, centisecond] = [
            time / 360_000,
            time / 6_000 % 60,
            time / 100 % 60,
            time % 100,
        ]
        // Each field is below 100, the time being reduced to one day.
        .map(|value| u8::try_from(value).unwrap_or(u8::MAX));
        DosTime {
            hour,
            minute,
            second,
            centisecond,
        }
    }
}

/// `0x1A5C8..0x1A626`: SECOND from the first read, MINUTE from the second.
/// The program reads the clock twice, so a minute rollover can yield 5900.
pub(crate) fn account_pin(first: DosTime, second: DosTime) -> [u8; 4] {
    [
        b'0' + first.second / 10,
        b'0' + first.second % 10,
        b'0' + second.minute / 10,
        b'0' + second.minute % 10,
    ]
}

impl BiosClock {
    /// Select a boot-like epoch from whole RTC seconds, not ongoing civil time.
    /// This mirrors pinned BIOS initialization, but does not establish how many
    /// BIOS IRQs elapsed before the original game's first frame.
    pub fn from_time(time: DosTime) -> Self {
        let seconds =
            (u64::from(time.hour) * 60 + u64::from(time.minute)) * 60 + u64::from(time.second);
        // A day is some 1.6 million ticks, far inside a dword.
        Self::new(u32::try_from(seconds * PIT_INPUT_HZ / 65_536).unwrap_or(u32::MAX))
    }
}

#[cfg(test)]
#[path = "dos_clock_tests.rs"]
mod tests;

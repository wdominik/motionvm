//! Exact waits and a civil start anchor, independent of any host clock.

use std::num::NonZeroU64;
use std::time::Duration;

/// A nonnegative rational number of seconds. The denominator is nonzero by
/// construction and stays constant for one started game, including across
/// changes of pace. Zero units is a step with no wait after it, which is not
/// the same as no pace at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactDuration {
    units: u64,
    units_per_second: NonZeroU64,
}

impl ExactDuration {
    /// Preserves the family's operands without reducing or rounding them.
    pub const fn new(units: u64, units_per_second: NonZeroU64) -> Self {
        Self {
            units,
            units_per_second,
        }
    }

    /// The numerator, in the family's chosen units.
    pub const fn units(self) -> u64 {
        self.units
    }

    /// The fixed number of those units in a second.
    pub const fn units_per_second(self) -> NonZeroU64 {
        self.units_per_second
    }

    /// The truncated nanosecond projection of this interval alone.
    /// Hosts pacing a sequence must carry the fractional remainder between
    /// intervals instead of repeatedly using this projection.
    pub fn truncated(self) -> Duration {
        let rate = self.units_per_second.get();
        // A fraction of a second: below 10^9 nanoseconds, inside a `u32`.
        let nanos = u128::from(self.units % rate) * 1_000_000_000 / u128::from(rate);
        Duration::new(self.units / rate, u32::try_from(nanos).unwrap_or_default())
    }
}

/// A validated proleptic Gregorian local date and time, without a UTC offset.
///
/// The anchor a run's civil clock starts from. A family advances it by the
/// run's own simulated time — [`LocalDateTime::after`] — and never reads a
/// system clock while running, so a run is reproducible from its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDateTime {
    year: u16,
    month: u8,
    day: u8,
    nanos_since_midnight: u64,
}

impl LocalDateTime {
    /// Builds a civil time, rejecting out-of-range fields (including leap
    /// seconds). Midnight belongs to the following day, never hour 24.
    pub fn from_ymd_hms_nano(
        year: u16,
        month: u8,
        day: u8,
        h: u8,
        m: u8,
        s: u8,
        ns: u32,
    ) -> crate::Result<Self> {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days = match month {
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => 0,
        };
        if !(1..=9999).contains(&year) || day == 0 || day > days {
            return Err("invalid local date".into());
        }
        if h >= 24 || m >= 60 || s >= 60 || ns >= 1_000_000_000 {
            return Err("invalid local time of day".into());
        }
        Ok(Self {
            year,
            month,
            day,
            nanos_since_midnight: (u64::from(h) * 3600 + u64::from(m) * 60 + u64::from(s))
                * 1_000_000_000
                + u64::from(ns),
        })
    }

    /// Civil year in 1..=9999.
    pub const fn year(self) -> u16 {
        self.year
    }

    /// Civil month in 1..=12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Day within the validated month.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Nanoseconds since local midnight, always less than one day.
    pub const fn nanos_since_midnight(self) -> u64 {
        self.nanos_since_midnight
    }

    /// What a clock started at this anchor reads once `elapsed` of simulated
    /// time has passed — across midnights, month ends and leap days. A run
    /// that outlasts the year 9999 reads its last nanosecond from then on.
    pub fn after(self, elapsed: Duration) -> Self {
        let total = u128::from(self.nanos_since_midnight) + elapsed.as_nanos();
        let day_nanos = u128::from(NANOS_PER_DAY);
        let days = i64::try_from(total / day_nanos)
            .ok()
            .and_then(|d| days_from_civil(self.year, self.month, self.day).checked_add(d))
            .filter(|&d| d <= days_from_civil(9999, 12, 31));
        let Some(days) = days else {
            return Self {
                year: 9999,
                month: 12,
                day: 31,
                nanos_since_midnight: NANOS_PER_DAY - 1,
            };
        };
        let (year, month, day) = civil_from_days(days);
        Self {
            year,
            month,
            day,
            // Less than a day, which a `u64` holds.
            nanos_since_midnight: u64::try_from(total % day_nanos).unwrap_or(NANOS_PER_DAY - 1),
        }
    }
}

/// Nanoseconds in a civil day; local time here has no leap seconds.
const NANOS_PER_DAY: u64 = 86_400 * 1_000_000_000;

/// Days from 1970-01-01 to a valid date, negative before it.
///
/// Howard Hinnant's `days_from_civil`: the year is moved to begin on March 1,
/// where a leap day is the last day of its year and the 146 097-day era is
/// the calendar's whole 400-year cycle, so no month table is needed.
fn days_from_civil(year: u16, month: u8, day: u8) -> i64 {
    let (month, day) = (i64::from(month), i64::from(day));
    let year = i64::from(year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let yoe = year - era * 400; // year of era, 0..=399
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1; // day of year from March, 0..=365
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // day of era, 0..=146096
    era * 146_097 + doe - 719_468
}

/// The inverse of [`days_from_civil`], for a day count between year 1 and
/// year 9999, which every intermediate below stays far within.
fn civil_from_days(days: i64) -> (u16, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // day of era, 0..=146096
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // year of era, 0..=399
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // day of year from March, 0..=365
    let mp = (5 * doy + 2) / 153; // month from March, 0..=11
    let day = doy - (153 * mp + 2) / 5 + 1; // 1..=31
    let month = (mp + 2) % 12 + 1; // 1..=12
    let year = yoe + era * 400 + i64::from(month <= 2);
    // Each inside its field for the days this is handed.
    (
        u16::try_from(year).unwrap_or(9999),
        u8::try_from(month).unwrap_or(12),
        u8::try_from(day).unwrap_or(31),
    )
}

/// Deterministic headless and test anchor: 2000-01-01 at 12:00:00 exactly.
impl Default for LocalDateTime {
    fn default() -> Self {
        Self {
            year: 2000,
            month: 1,
            day: 1,
            nanos_since_midnight: 43_200_000_000_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_fields_are_validated_without_normalization() {
        for (h, m, s, n) in [
            (24, 0, 0, 0),
            (0, 60, 0, 0),
            (0, 0, 60, 0),
            (0, 0, 0, 1_000_000_000),
        ] {
            assert!(LocalDateTime::from_ymd_hms_nano(2000, 1, 1, h, m, s, n).is_err());
        }
        assert_eq!(
            LocalDateTime::from_ymd_hms_nano(2000, 1, 1, 0, 0, 0, 0)
                .unwrap()
                .nanos_since_midnight(),
            0
        );
        assert_eq!(
            LocalDateTime::from_ymd_hms_nano(2000, 1, 1, 23, 59, 59, 999_999_999)
                .unwrap()
                .nanos_since_midnight(),
            86_399_999_999_999
        );
        assert_eq!(
            LocalDateTime::default(),
            LocalDateTime::from_ymd_hms_nano(2000, 1, 1, 12, 0, 0, 0).unwrap()
        );
    }

    #[test]
    fn dates_validate_month_lengths_and_gregorian_centuries() {
        for (y, m, d) in [
            (0, 1, 1),
            (10000, 1, 1),
            (2000, 0, 1),
            (2000, 13, 1),
            (2000, 1, 0),
            (2000, 4, 31),
            (1900, 2, 29),
            (2001, 2, 29),
        ] {
            assert!(LocalDateTime::from_ymd_hms_nano(y, m, d, 0, 0, 0, 0).is_err());
        }
        for (y, m, d) in [(2000, 2, 29), (2024, 2, 29), (1, 1, 1), (9999, 12, 31)] {
            let date = LocalDateTime::from_ymd_hms_nano(y, m, d, 23, 59, 59, 999_999_999).unwrap();
            assert_eq!((date.year(), date.month(), date.day()), (y, m, d));
        }
    }

    /// Known days: the epoch, a game's release date, a leap day, both sides
    /// of the 2000 boundary, and the two ends of the representable range.
    #[test]
    fn known_dates_come_back() {
        for (days, date) in [
            (0, (1970, 1, 1)),
            (9051, (1994, 10, 13)),
            (11_016, (2000, 2, 29)),
            (10_591, (1998, 12, 31)),
            (19_723, (2024, 1, 1)),
            (-1, (1969, 12, 31)),
            (-719_162, (1, 1, 1)),
            (2_932_896, (9999, 12, 31)),
        ] {
            assert_eq!(civil_from_days(days), date);
            assert_eq!(days_from_civil(date.0, date.1, date.2), days);
        }
    }

    /// Walking a day at a time over the whole range never skips or repeats
    /// a date, and every date maps back to its day.
    #[test]
    fn consecutive_days_are_consecutive_dates() {
        let mut last = civil_from_days(-719_162);
        for days in -719_161..=2_932_896 {
            let next = civil_from_days(days);
            let (y, m, d) = last;
            assert!(
                next == (y, m, d + 1) || next == (y, m + 1, 1) || next == (y + 1, 1, 1),
                "{last:?} is followed by {next:?}"
            );
            assert!(LocalDateTime::from_ymd_hms_nano(next.0, next.1, next.2, 0, 0, 0, 0).is_ok());
            assert_eq!(days_from_civil(next.0, next.1, next.2), days);
            last = next;
        }
    }

    #[test]
    fn the_clock_advances_across_midnight_month_and_year_ends() {
        let at = |y, mo, d, h, mi, s, n| {
            LocalDateTime::from_ymd_hms_nano(y, mo, d, h, mi, s, n).unwrap()
        };
        let eve = at(1999, 12, 31, 23, 59, 59, 999_999_999);
        assert_eq!(eve.after(Duration::ZERO), eve);
        assert_eq!(
            eve.after(Duration::from_nanos(1)),
            at(2000, 1, 1, 0, 0, 0, 0)
        );
        assert_eq!(
            at(2024, 2, 28, 12, 0, 0, 0).after(Duration::from_secs(86_400)),
            at(2024, 2, 29, 12, 0, 0, 0)
        );
        assert_eq!(
            at(2023, 2, 28, 12, 0, 0, 0).after(Duration::from_secs(86_400)),
            at(2023, 3, 1, 12, 0, 0, 0)
        );
        assert_eq!(
            LocalDateTime::default().after(Duration::from_secs(400 * 365 * 86_400 + 97 * 86_400)),
            at(2400, 1, 1, 12, 0, 0, 0),
            "one Gregorian cycle"
        );
    }

    #[test]
    fn a_run_past_the_year_9999_stops_at_its_last_nanosecond() {
        let last = LocalDateTime::from_ymd_hms_nano(9999, 12, 31, 23, 59, 59, 999_999_999).unwrap();
        assert_eq!(last.after(Duration::from_nanos(1)), last);
        assert_eq!(LocalDateTime::default().after(Duration::MAX), last);
    }

    #[test]
    fn rational_projection_handles_zero_and_the_full_operand_range() {
        assert!(NonZeroU64::new(0).is_none());
        for (units, rate) in [(0, 3), (1, 3), (u64::MAX, 1), (u64::MAX, u64::MAX)] {
            let exact = ExactDuration::new(units, NonZeroU64::new(rate).unwrap());
            assert_eq!(exact.units(), units);
            assert_eq!(
                exact.truncated().as_nanos(),
                u128::from(units) * 1_000_000_000 / u128::from(rate)
            );
        }
    }
}

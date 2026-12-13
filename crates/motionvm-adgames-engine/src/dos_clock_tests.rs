//! Civil-time parsing, elapsed time, and PIN reads against `0x1A5C8` / `0x46633`.
//! BIOS boot origins follow the pinned BIOS whole-second initialization rule.

use super::*;

#[test]
fn pin_uses_second_then_minute_with_zero_padding() {
    let time = DosTime {
        hour: 13,
        minute: 4,
        second: 7,
        centisecond: 98,
    };
    assert_eq!(account_pin(time, time), *b"0704");
}

#[test]
fn distinct_clock_reads_preserve_a_minute_rollover() {
    let before = DosTime {
        hour: 23,
        minute: 59,
        second: 59,
        centisecond: 99,
    };
    let after = DosTime {
        hour: 0,
        minute: 0,
        second: 0,
        centisecond: 0,
    };
    assert_eq!(account_pin(before, after), *b"5900");
}

#[test]
fn replay_clock_uses_elapsed_time_and_wraps_at_midnight() {
    let clock = DosClock::starting_at(DosTime::parse("23:59:59").unwrap());
    assert_eq!(clock.read(0).second, 59);
    let units_per_second = u128::from(crate::timing::TIME_UNITS_PER_SECOND);
    let after = clock.read(units_per_second * 104 / 100);
    assert_eq!(
        (after.hour, after.minute, after.second, after.centisecond),
        (0, 0, 0, 4)
    );
    assert_eq!(clock.read(44 * units_per_second).second, 43);
}

#[test]
fn rejects_ambiguous_or_invalid_clock_inputs() {
    for value in [
        "1:00:00",
        "24:00:00",
        "00:60:00",
        "00:00:60",
        "12:00:00x",
        "１２:00:00",
    ] {
        assert!(DosTime::parse(value).is_err(), "accepted {value}");
    }
}

#[test]
fn bios_civil_origin_uses_whole_seconds_and_does_not_resynchronize() {
    let time = DosTime {
        hour: 12,
        minute: 34,
        second: 56,
        centisecond: 99,
    };
    let mut bios = BiosClock::from_time(time);
    assert_eq!(
        bios.ticks(),
        u32::try_from(45_296 * PIT_INPUT_HZ / 65_536).unwrap()
    );
    assert_eq!(
        bios,
        BiosClock::from_time(DosTime {
            centisecond: 0,
            ..time
        })
    );
    let origin = bios.ticks();
    bios.advance_irq();
    assert_eq!(bios.ticks(), origin + 1);
    bios.set_origin(123);
    assert_eq!(bios, BiosClock::new(123));
}

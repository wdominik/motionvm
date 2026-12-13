//! Independent PIT and VGA clocks, without accumulated floating-point drift.
//!
//! Mode 13h uses a 25.175 MHz dot clock, 800 dots per line, and 449 lines.
//! The game changes addressing, not those timing registers (`0x1002E`).
//! `0x10010` waits for a distinct vertical-retrace edge on every call.

//! Civil-time conversion belongs to `crate::dos_clock`; hardware clocks share
//! rational units without depending on civil time.

mod ail;
mod audio_budget;
mod bios;
mod deadline;
mod fade;
mod pit;
mod units;
mod vga;

#[cfg(test)]
pub(crate) use ail::{AIL_LEGACY_PERIOD_US, AIL_MINIMUM_PERIOD_US};
pub(crate) use ail::{AIL_PIT_DIVISOR, AilClock};
pub use audio_budget::SubTickAudioBudget;
pub use bios::BiosClock;
pub(crate) use deadline::{signed_tick_at_or_before, signed_tick_before};
pub(crate) use fade::{FadeRamp, faded};
pub(crate) use pit::{PitMode3, launcher_pit_divisor};
pub(crate) use units::PIT_INPUT_HZ;
pub use units::TIME_UNITS_PER_SECOND;
#[cfg(test)]
pub(crate) use units::{PIT_INTERVAL_UNITS, VGA_DOT_CLOCK_HZ};
pub(crate) use vga::{VgaClock, VgaEvent};

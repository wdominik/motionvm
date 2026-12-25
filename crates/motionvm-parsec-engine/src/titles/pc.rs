//! What the machine around the programs does by itself, the same for every
//! generation: the timer chip's rate, the screen's, and the BIOS's day.

/// The timer chip's cycles in a second.
pub(crate) const PIT_HZ: u64 = 1_193_182;
/// The VGA's vertical retrace in mode 13h: 25.175 MHz over 800 × 449
/// clocks, 70.086 Hz. Counted against the chip's rate in integers, it comes
/// every `RETRACE_NUM / RETRACE_DEN` of the chip's cycles.
pub(crate) const RETRACE_NUM: u64 = PIT_HZ * 800 * 449;
/// See [`RETRACE_NUM`].
pub(crate) const RETRACE_DEN: u64 = 25_175_000;
/// Ticks in a day: the BIOS's own INT 8 clears the count at `1800B0h`
/// and flags midnight, so `0:046Ch` runs from 0 to `1800AFh`.
pub(crate) const BIOS_TICKS_PER_DAY: u32 = 0x1800B0;

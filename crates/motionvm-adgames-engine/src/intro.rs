//! Intro `0x3C528` — the 56-case switch at `0x3C448`, case for case (wait
//! tail `0x3DE16`, input loop
//! `0x3DF33`, helpers `0x3C2E0` / `0x3C388` / `0x3C3E0`).
//!
//! Location 48. Hotspot slots (static, `0x550F0 + 48*72`): slot 2 is a
//! near-fullscreen polygon — clicking it skips to the next case; slots 0/1
//! are two small quads used by the bomb-scene easter eggs (case 12 enables,
//! case 13 disables all three). Esc ends the intro; `c` during case 8 sets
//! the debug flag `[0x68EDF]`, which swaps the kidnapping dialogue for
//! alternate lines and shows the unspoken stage directions.

mod cases;
mod continuations;
mod speech;
mod tables;

pub(crate) use cases::run_case;
pub(crate) use continuations::resume_case;

pub(crate) const N_CASES: u32 = 56;

/// Locals of `0x3C528` that live across cases; deadlines are absolute game ticks.
#[derive(Debug, Clone)]
pub(crate) struct IntroState {
    /// `0x3C528` ESI: current intro switch case, 0..0x37.
    pub(crate) case: u32,
    /// `[ebp-8]`: 0x63 tick wait, 0x6F tick+aux wait, else frame threshold.
    pub(crate) wait_kind: i32,
    /// `[ebp-4]` object id for frame waits.
    pub(crate) wait_sprite: i32,
    /// `[ebp-0xC]` tick deadline for 0x63/0x6F.
    pub(crate) deadline: u32,
    /// `[ebp-0x20]` easter-egg aux timer (0 = off): hide obj 0x24 + VOC.
    pub(crate) easter_egg_deadline: u32,
    /// `[ebp-0x14]` a speech line was queued while `[0x68ED6] == 2`.
    pub(crate) pending_line: bool,
    /// `[ebp-0x10]` dialogue subtitle duration (prologue: 0x64).
    pub(crate) dialogue_duration: u32,
    /// `[ebp-0x18]` credits line duration (prologue: 0xA0).
    pub(crate) credits_duration: u32,
}

impl Default for IntroState {
    fn default() -> Self {
        Self {
            case: 0,
            wait_kind: 0,
            wait_sprite: 0,
            deadline: 0,
            easter_egg_deadline: 0,
            pending_line: false,
            dialogue_duration: 0x64,
            credits_duration: 0xA0,
        }
    }
}

/// Wait-tail `0x3DE16` speech shortcut: these cases cut the deadline to
/// ticks+10 once the queued VOC finished (`[0x68ED6] == 2` only).
pub(crate) fn speech_shortcut_case(case: u32) -> bool {
    matches!(case, 0x10..=0x12 | 0x15 | 0x1D..=0x2A)
}

#[cfg(test)]
#[path = "intro_tests.rs"]
mod tests;

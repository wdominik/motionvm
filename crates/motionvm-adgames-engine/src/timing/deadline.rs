//! Signed absolute DWORD deadline comparisons used by callers.

/// JGE/JL deadlines compare absolute signed DWORDs. This deliberately
/// preserves their sign-boundary behavior, rather than using modular ordering.
/// Whether zero is inactive belongs to each original caller.
pub(crate) const fn signed_tick_before(deadline: u32, ticks: u32) -> bool {
    (crate::num::signed_dword(deadline)) < (crate::num::signed_dword(ticks))
}

/// JG deadlines also expire at equality; zero remains caller-owned.
pub(crate) const fn signed_tick_at_or_before(deadline: u32, ticks: u32) -> bool {
    (crate::num::signed_dword(deadline)) <= (crate::num::signed_dword(ticks))
}

#[cfg(test)]
#[path = "deadline_tests.rs"]
mod tests;

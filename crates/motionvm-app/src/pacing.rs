//! How the game's own waits become the window's: steps gathered into batches
//! worth presenting, each wait converted to host time exactly, with the
//! fraction of a nanosecond carried to the next so a long run does not drift.

use motionvm_playable::{ExactDuration, PcmSink, Playable};
use std::num::NonZeroU64;
use std::time::Duration;

/// The pace to fall back on for a step the game wants no wait after.
///
/// `frame_duration` answering `None` is the game's "do not wait at all", and
/// free-running the loop on it would burn a core for pictures no display
/// shows. It is the window's pace, not the game's: no simulated time passes
/// for it.
pub(crate) const FRAME: Duration = Duration::from_millis(40);

/// The shortest a presented picture is allowed to last.
///
/// During a curtain the game's clock runs a band at a time — down to 5 ms on
/// a title screen, two hundred pictures a second. The original could afford
/// that: its present was a write to VGA memory. Here every present walks the
/// whole physical window, and no display shows two hundred pictures a second
/// anyway; 120 is the fastest panel this runs on. So [`batch`] gathers steps
/// until they add up to at least this before presenting. The fade's
/// wall-clock pace is untouched — it just arrives in pictures a screen can
/// actually show.
///
/// A threshold, not a rounding: a game whose every step lasts a hair less
/// than this is shown two steps to a picture, at half its own picture rate,
/// with its pace unchanged.
const MIN_PRESENT: Duration = Duration::from_nanos(1_000_000_000 / 120);

/// How late a batch may start and still be made up: a hiccup of up to a
/// tenth of a second is caught up, so the sound does not fall behind the
/// device; a longer stall, which catching up would turn into fast-forward,
/// is not. The sound queue measures its own patience in the same unit.
pub(crate) const SLACK: Duration = Duration::from_millis(SLACK_MS);

/// [`SLACK`] in milliseconds, for the sound queue's frame arithmetic.
pub(crate) const SLACK_MS: u64 = 100;

/// The guards on one batch; neither is a tuning knob. A bare step count
/// would be a fade's band count in disguise, and it is the wrong guard on its
/// own: a step that takes long in wall-clock time — a location loading, a
/// savegame written — would still run several of itself before the window
/// drew anything or read an event. Steps that take no game time are why a
/// count is needed at all. So a batch stops on either, and what the two protect is the
/// event loop's responsiveness rather than any property of a game.
const STEPS: u64 = 64;
const BUDGET: Duration = Duration::from_millis(20);

#[derive(Default)]
pub(crate) struct Pacer {
    rate: Option<NonZeroU64>,
    /// Numerator of the fractional nanosecond, over `rate`.
    remainder: u64,
}

impl Pacer {
    /// Difference of consecutive truncated cumulative times. The intermediate
    /// fits u128 even at the full u64 operand range; no total-time counter can
    /// overflow during a long run. Unpaced waits preserve the exact remainder.
    fn wait(&mut self, wait: Option<ExactDuration>) -> Result<Duration, String> {
        let Some(wait) = wait else { return Ok(FRAME) };
        let rate = wait.units_per_second();
        if self.rate.is_some_and(|previous| previous != rate) {
            return Err("the game changed its wait denominator after start".into());
        }
        self.rate = Some(rate);
        let scaled = u128::from(wait.units()) * 1_000_000_000 + u128::from(self.remainder);
        let nanos = scaled / u128::from(rate.get());
        // The remainder is below the rate, a `u64`; the nanoseconds past
        // the whole seconds are below 10^9, a `u32`.
        self.remainder = u64::try_from(scaled % u128::from(rate.get())).unwrap_or_default();
        Ok(Duration::new(
            u64::try_from(nanos / 1_000_000_000).unwrap_or(u64::MAX),
            u32::try_from(nanos % 1_000_000_000).unwrap_or_default(),
        ))
    }
}

/// What one batch came to.
pub(crate) struct Batch {
    /// The game's own time the batch covered, which becomes the wait before
    /// the next one.
    pub(crate) spent: Duration,
    /// Whether the game ran to its end inside it.
    pub(crate) finished: bool,
}

/// Steps the game until its waits are worth a picture — [`MIN_PRESENT`] —
/// or a guard trips, and says how long that picture should stand.
///
/// No input is touched here: it was delivered in event order before the
/// batch, keystrokes and presses wait in the game's own latches, and each
/// native step takes its own. Each step consumes the wait reported before it
/// and reports the next one.
pub(crate) fn batch(
    game: &mut dyn Playable,
    pcm: &mut dyn PcmSink,
    pacer: &mut Pacer,
    steps: &mut u64,
    mut elapsed: impl FnMut() -> Duration,
) -> Result<Batch, String> {
    let mut spent = Duration::ZERO;
    for _ in 0..STEPS {
        *steps += 1;
        game.step(pcm)
            .map_err(|e| format!("the game stopped: {e}"))?;
        if game.finished() {
            return Ok(Batch {
                spent: FRAME,
                finished: true,
            });
        }
        spent = spent
            .checked_add(pacer.wait(game.frame_duration())?)
            .ok_or("the game's wait exceeds the host duration range")?;
        if spent >= MIN_PRESENT || elapsed() >= BUDGET {
            break;
        }
    }
    Ok(Batch {
        spent,
        finished: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cumulative_waits_have_no_per_interval_drift() {
        let mut pacer = Pacer::default();
        let rate = NonZeroU64::new(3001).unwrap();
        let mut units = 0u128;
        let mut actual = Duration::ZERO;
        for n in 0..100_000 {
            let next = n % 17;
            units += u128::from(next);
            actual += pacer.wait(Some(ExactDuration::new(next, rate))).unwrap();
            assert_eq!(actual.as_nanos(), units * 1_000_000_000 / 3001);
        }
    }

    #[test]
    fn unpaced_waits_preserve_remainders_and_rate_changes_are_refused() {
        let mut pacer = Pacer::default();
        let third = Some(ExactDuration::new(1, NonZeroU64::new(3).unwrap()));
        let mut total = pacer.wait(third).unwrap();
        total += pacer.wait(None).unwrap();
        total += pacer.wait(third).unwrap();
        total += pacer.wait(third).unwrap();
        assert_eq!(total, Duration::from_secs(1) + FRAME);
        assert!(
            pacer
                .wait(Some(ExactDuration::new(1, NonZeroU64::new(7).unwrap())))
                .is_err()
        );
    }
}

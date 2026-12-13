//! A game's sound as the contract carries it: finished PCM rendered by the
//! game as its time passes, and the exact sample accounting front doors
//! share to do that.

use crate::{ExactDuration, Result};
use std::num::{NonZeroU32, NonZeroU64};

/// How a game renders its sound, fixed before it starts. The window chooses
/// it: the device's rate, unless the game names one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioConfig {
    /// Stereo PCM frames per simulated second.
    pub render_rate: NonZeroU32,
    /// The most sound one step renders, in frames: a long wait is split
    /// into steps this long, which render sound and nothing else.
    pub quantum_frames: NonZeroU32,
}

impl Default for AudioConfig {
    /// CD quality, in hundredths of a second.
    fn default() -> Self {
        const RATE: NonZeroU32 = NonZeroU32::new(44_100).unwrap();
        const QUANTUM: NonZeroU32 = NonZeroU32::new(441).unwrap();
        Self {
            render_rate: RATE,
            quantum_frames: QUANTUM,
        }
    }
}

/// Where a game's finished sound goes: stereo frames, in order, at the rate
/// [`StartConfig::audio`](crate::StartConfig::audio) fixed. A sink may drop
/// what it is given — a window without a device does — but a game renders
/// every frame regardless, so that nothing it does depends on whether anyone
/// listens. Writing never waits on a device and never reaches back into the
/// game.
pub trait PcmSink {
    /// Copies or consumes these frames before returning.
    fn write(&mut self, frames: &[[i16; 2]]);
}

impl PcmSink for () {
    fn write(&mut self, _frames: &[[i16; 2]]) {}
}

/// Splits a game's waits into the sample counts rendered for them, for a
/// front door whose engine steps from one native wait to the next — see
/// [`PcmClock::advance`]. Exact: a wait is counted over a common multiple of
/// its denominator and the render rate, so native deadlines and quantum
/// boundaries both fall on whole units, and the fraction of a sample one wait
/// leaves over is carried into the next.
#[derive(Debug)]
pub struct PcmClock {
    config: AudioConfig,
    /// The game's own denominator, which may not change once it is set.
    native: Option<NonZeroU64>,
    /// A multiple of both the game's denominator and the render rate.
    base: Option<NonZeroU64>,
    pending: Option<u64>,
    remainder: u64,
}

impl PcmClock {
    /// Begins without a pending wait: synchronous startup does not invent an
    /// interval before the first native step.
    pub fn new(config: AudioConfig) -> Self {
        Self {
            config,
            native: None,
            base: None,
            pending: None,
            remainder: 0,
        }
    }

    /// Installs the next native wait after executing that native step.
    /// `None` grants host pacing freedom but contributes no simulation time.
    pub fn set_wait(&mut self, wait: Option<ExactDuration>) -> Result<()> {
        let Some(wait) = wait else {
            self.pending = None;
            return Ok(());
        };
        let native = wait.units_per_second();
        if self.native.is_some_and(|n| n != native) {
            return Err("native wait denominator changed after start".into());
        }
        // The least common multiple rather than the product: both kinds of
        // boundary still fall on whole units, and a denominator as fine as a
        // dot clock's leaves room for waits of minutes rather than seconds.
        let rate = u64::from(self.config.render_rate.get());
        let base = (native.get() / gcd(native.get(), rate))
            .checked_mul(rate)
            .and_then(NonZeroU64::new)
            .ok_or("audio wait denominator overflow")?;
        let units = wait
            .units()
            .checked_mul(base.get() / native)
            .ok_or("audio wait numerator overflow")?;
        self.native = Some(native);
        self.base = Some(base);
        self.pending = Some(units);
        Ok(())
    }

    /// The next audio or native boundary, whichever comes first.
    pub fn frame_duration(&self) -> Option<ExactDuration> {
        let base = self.base?;
        let units = self.pending?;
        let native_base = base.get() / u64::from(self.config.render_rate.get());
        let quantum = u128::from(self.config.quantum_frames.get()) * u128::from(native_base);
        let quantum = u64::try_from(quantum).unwrap_or(u64::MAX);
        Some(ExactDuration::new(units.min(quantum), base))
    }

    /// Consumes the previously reported interval. Returns its exact sample
    /// count and whether the game's own wait is over with it. Render those
    /// frames before the game runs on: they are the sound of the wait.
    pub fn consume(&mut self) -> (usize, bool) {
        let Some(wait) = self.frame_duration() else {
            return (0, true);
        };
        let scaled = u128::from(wait.units()) * u128::from(self.config.render_rate.get())
            + u128::from(self.remainder);
        let base = u128::from(wait.units_per_second().get());
        // At most a quantum of frames, and a remainder below the
        // denominator, which is a `u64`.
        let frames = usize::try_from(scaled / base).unwrap_or(usize::MAX);
        self.remainder = u64::try_from(scaled % base).unwrap_or_default();
        let rest = self.pending.map_or(0, |pending| pending - wait.units());
        self.pending = Some(rest);
        (frames, rest == 0)
    }

    /// One step: the whole of [`Playable::step`](crate::Playable::step) for
    /// a front door whose engine runs from one wait to the next. Renders the interval the last
    /// reported wait covered into `pcm`, a block at a time through `render`;
    /// then, once that native wait is over, runs `native` and installs the
    /// wait it reports. `render` is handed silence to fill, so a game with
    /// nothing to play passes a closure that leaves it alone.
    pub fn advance(
        &mut self,
        pcm: &mut dyn PcmSink,
        mut render: impl FnMut(&mut [[i16; 2]]),
        native: impl FnOnce() -> Result<Option<ExactDuration>>,
    ) -> Result<()> {
        let (mut frames, native_due) = self.consume();
        let mut block = [[0; 2]; 1024];
        while frames > 0 {
            let out = &mut block[..frames.min(1024)];
            out.fill([0; 2]);
            render(out);
            pcm.write(out);
            frames -= out.len();
        }
        if native_due {
            self.set_wait(native()?)?;
        }
        Ok(())
    }
}

/// Euclid's greatest common divisor.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quanta_preserve_total_time_samples_remainder_and_native_boundaries() {
        let mut reference = None;
        for quantum in [1, 17, 441, 4096, u32::MAX] {
            let mut clock = PcmClock::new(AudioConfig {
                quantum_frames: NonZeroU32::new(quantum).unwrap(),
                ..AudioConfig::default()
            });
            assert_eq!(clock.consume(), (0, true));
            let mut units = 0u128;
            let mut samples = 0u128;
            let mut elapsed = 0u128;
            let mut checkpoints = Vec::new();
            for n in [0, 7, 510, 1, 17, 0, 1020, 3] {
                clock
                    .set_wait(Some(ExactDuration::new(n, NonZeroU64::new(1020).unwrap())))
                    .unwrap();
                units += u128::from(n);
                let base = u128::from(clock.frame_duration().unwrap().units_per_second().get());
                loop {
                    let wait = clock.frame_duration().unwrap();
                    elapsed += u128::from(wait.units());
                    let (frames, native) = clock.consume();
                    assert!(u64::try_from(frames).unwrap() <= u64::from(quantum));
                    samples += u128::try_from(frames).unwrap();
                    if native {
                        break;
                    }
                }
                assert_eq!(samples, units * 44_100 / 1020);
                assert_eq!(elapsed * 1020, units * base, "exactly the time asked for");
                checkpoints.push((samples, clock.remainder));
            }
            match &reference {
                Some(r) => assert_eq!(&checkpoints, r),
                None => reference = Some(checkpoints),
            }
        }
    }

    #[test]
    fn unpaced_and_zero_waits_do_not_invent_samples_or_clear_fractions() {
        let mut clock = PcmClock::new(AudioConfig::default());
        clock
            .set_wait(Some(ExactDuration::new(1, NonZeroU64::new(3001).unwrap())))
            .unwrap();
        assert_eq!(clock.consume(), (14, true));
        let remainder = clock.remainder;
        clock.set_wait(None).unwrap();
        assert_eq!(clock.consume(), (0, true));
        assert_eq!(clock.remainder, remainder);
        clock
            .set_wait(Some(ExactDuration::new(0, NonZeroU64::new(3001).unwrap())))
            .unwrap();
        assert_eq!(clock.consume(), (0, true));
        assert_eq!(clock.remainder, remainder);
        assert!(
            clock
                .set_wait(Some(ExactDuration::new(0, NonZeroU64::new(7).unwrap())))
                .is_err()
        );
    }

    /// A denominator as fine as the PIT's times a VGA dot clock still takes
    /// waits of minutes at any common rate, and a change of denominator is
    /// refused even where both would share a common multiple with the rate.
    #[test]
    fn fine_denominators_take_long_waits_and_changes_are_refused() {
        let dot = NonZeroU64::new(1_193_182 * 25_175_000).unwrap();
        for rate in [22_050, 44_100, 48_000, 96_000] {
            let mut clock = PcmClock::new(AudioConfig {
                render_rate: NonZeroU32::new(rate).unwrap(),
                quantum_frames: NonZeroU32::new(rate / 100).unwrap(),
            });
            let minutes = 20 * 60 * dot.get();
            clock
                .set_wait(Some(ExactDuration::new(minutes, dot)))
                .unwrap();
            let mut frames = 0;
            loop {
                let (n, due) = clock.consume();
                frames += n;
                if due {
                    break;
                }
            }
            assert_eq!(frames, usize::try_from(20 * 60 * rate).unwrap());
        }
        let mut clock = PcmClock::new(AudioConfig::default());
        clock
            .set_wait(Some(ExactDuration::new(1, NonZeroU64::new(441).unwrap())))
            .unwrap();
        assert!(
            clock
                .set_wait(Some(ExactDuration::new(1, NonZeroU64::new(147).unwrap())))
                .is_err(),
            "441 and 147 share the multiple 44 100 with the rate"
        );
    }

    #[test]
    fn unrepresentable_waits_are_errors_instead_of_saturated_time() {
        for (u, b) in [(u64::MAX, 1), (0, u64::MAX)] {
            let mut clock = PcmClock::new(AudioConfig::default());
            assert!(
                clock
                    .set_wait(Some(ExactDuration::new(u, NonZeroU64::new(b).unwrap())))
                    .is_err()
            );
        }
    }
}

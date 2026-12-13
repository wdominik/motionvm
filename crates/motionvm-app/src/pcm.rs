//! The finished sound on its way from the game to the device: a ring of
//! frames with one writer, the game's step, and one reader, the device's
//! callback. Neither ever waits for the other — each frame is one atomic
//! word, and the two ends only publish how far they have got — so a callback
//! never misses its deadline because the game was writing, and the game
//! never stalls because the device was reading.
//!
//! Playback starts, and starts again after running dry, once 40 ms are there
//! — or two of the device's blocks, where a device asks for larger ones, so a
//! callback never drains what the next step has not yet had time to refill.
//! That prefill is the delay between the game and the speaker, and the
//! reader keeps it there: a queue that has not once come down to within a
//! block of its prefill for a tenth of a second
//! ([`SLACK`](crate::pacing::SLACK)) — behind a device that stalled while
//! the game went on — is cut back to the prefill, so a stall costs one skip
//! and not a lasting delay. The ring has room for the largest prefill and
//! more than that tenth of a second on top.
//!
//! The game is paced by the system's clock and the device plays by its own,
//! and no two clocks agree: a few parts in a million either way would, over
//! an hour or so, run the queue dry or pile it up. So the writer watches the
//! queue's average and, when it strays more than half a block from where it
//! settles, trims the window's waits by a thousandth until it is back
//! ([`Queue::trim`]) — the game's own time stays exact; only how it maps onto
//! the wall follows the device.

use crate::pacing::SLACK_MS;
use crate::scale::wide;
use motionvm_playable::PcmSink;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

/// What the two ends share. Positions count frames since the start and wrap;
/// a slot is a position modulo the ring's length.
struct Ring {
    /// One stereo frame per slot, packed by [`pack`].
    slots: Box<[AtomicU32]>,
    /// Frames the reader has taken. Stored by the reader only.
    head: AtomicUsize,
    /// Frames the writer has put in. Stored by the writer only.
    tail: AtomicUsize,
    /// The least the reader waits for before playback starts: 40 ms. The
    /// reader raises its own to two device blocks where those are larger.
    prefill: usize,
    /// The writer's position when play was last held or resumed; the reader
    /// skips to it when it sees `generation` change.
    cut: AtomicUsize,
    generation: AtomicU64,
    paused: AtomicBool,
    /// Where the queue settles while playing — the prefill and half a block,
    /// in frames — or 0 while it is not; stored by the reader.
    settle: AtomicUsize,
    /// How far from `settle` the average may stray before the writer trims.
    band: AtomicUsize,
    underruns: AtomicU64,
    overruns: AtomicU64,
}

/// A stereo frame as one word, the left sample in the low half.
fn pack([left, right]: [i16; 2]) -> u32 {
    let ([a, b], [c, d]) = (left.to_le_bytes(), right.to_le_bytes());
    u32::from_le_bytes([a, b, c, d])
}

fn unpack(word: u32) -> [i16; 2] {
    let [a, b, c, d] = word.to_le_bytes();
    [i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d])]
}

/// The writer's end. Without an output device it is the empty default, and
/// writing to it discards the frames: the game renders them all the same.
#[derive(Default)]
pub(crate) struct Queue {
    ring: Option<Arc<Ring>>,
    /// The queue's running average while playing, in 256ths of a frame.
    average: Option<u64>,
}

impl Queue {
    /// A ring for sound rendered at `render_rate` and played at `device_rate`,
    /// and the reader the device's callback owns.
    pub(crate) fn new(render_rate: u32, device_rate: u32) -> (Self, Drain) {
        // Room for a prefill of two 100-ms device blocks with as much again
        // on top — four tenths of a second, at four bytes a frame.
        let capacity = frames(u64::from(render_rate) * 4 * SLACK_MS / 1000).max(1);
        let ring = Arc::new(Ring {
            slots: (0..capacity).map(|_| AtomicU32::new(0)).collect(),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            prefill: wide(render_rate / 25).clamp(1, capacity),
            cut: AtomicUsize::new(0),
            generation: AtomicU64::new(0),
            paused: AtomicBool::new(false),
            settle: AtomicUsize::new(0),
            band: AtomicUsize::new(0),
            underruns: AtomicU64::new(0),
            overruns: AtomicU64::new(0),
        });
        (
            Self {
                ring: Some(ring.clone()),
                average: None,
            },
            Drain {
                ring,
                render_rate: u64::from(render_rate),
                device_rate: u64::from(device_rate),
                phase: 0,
                current: None,
                prefill: 0,
                block: 0,
                low: usize::MAX,
                watched: 0,
                window: (u64::from(device_rate) * SLACK_MS).div_ceil(1000),
                primed: false,
                starved: false,
                generation: 0,
            },
        )
    }

    /// Holds or resumes playback. Both drop what is queued, so a held game
    /// falls silent at once and resumes with fresh sound after its prefill;
    /// what the device was already given cannot be called back.
    pub(crate) fn pause(&self, paused: bool) {
        if let Some(ring) = &self.ring {
            ring.paused.store(paused, Ordering::Relaxed);
            ring.cut
                .store(ring.tail.load(Ordering::Relaxed), Ordering::Relaxed);
            ring.generation.fetch_add(1, Ordering::Release);
        }
    }

    /// How long the window should take for `spent` of the game's time, after
    /// a batch has written it: `spent` itself while the queue keeps to where
    /// it settles; a thousandth less while its average lags — the device's
    /// clock runs ahead of the system's — and a thousandth more while it
    /// leads. The average is taken over some sixty batches, so a callback
    /// landing just before or after the sample does not move it.
    pub(crate) fn trim(&mut self, spent: Duration) -> Duration {
        let Some(ring) = &self.ring else {
            return spent;
        };
        let settle = ring.settle.load(Ordering::Relaxed);
        if settle == 0 {
            self.average = None;
            return spent;
        }
        let level = ring
            .tail
            .load(Ordering::Relaxed)
            .wrapping_sub(ring.head.load(Ordering::Acquire));
        let level = long(level) << 8;
        let average = self.average.get_or_insert(level);
        *average = *average - *average / 64 + level / 64;
        let average = frames(*average >> 8);
        let band = ring.band.load(Ordering::Relaxed);
        if average + band < settle {
            spent.saturating_sub(spent / 1000)
        } else if average > settle + band {
            spent + spent / 1000
        } else {
            spent
        }
    }

    /// Device frames of silence after the sound ran dry, and render frames
    /// dropped because the ring was full. Waiting for the first fill, or
    /// refilling after a pause, is not counted: that silence is by design.
    pub(crate) fn counts(&self) -> (u64, u64) {
        self.ring.as_ref().map_or((0, 0), |ring| {
            (
                ring.underruns.load(Ordering::Relaxed),
                ring.overruns.load(Ordering::Relaxed),
            )
        })
    }
}

impl PcmSink for Queue {
    /// Puts in what fits and counts the rest as dropped.
    fn write(&mut self, frames: &[[i16; 2]]) {
        let Some(ring) = &self.ring else { return };
        let len = ring.slots.len();
        let tail = ring.tail.load(Ordering::Relaxed);
        let free = len - tail.wrapping_sub(ring.head.load(Ordering::Acquire));
        let (fits, dropped) = frames.split_at(frames.len().min(free));
        for (n, frame) in fits.iter().enumerate() {
            ring.slots[tail.wrapping_add(n) % len].store(pack(*frame), Ordering::Relaxed);
        }
        ring.tail
            .store(tail.wrapping_add(fits.len()), Ordering::Release);
        ring.overruns
            .fetch_add(long(dropped.len()), Ordering::Relaxed);
    }
}

/// The frames between the reader's position and the writer's, as one
/// callback sees them.
struct Frames<'a> {
    slots: &'a [AtomicU32],
    head: usize,
    tail: usize,
}

impl Frames<'_> {
    fn len(&self) -> usize {
        self.tail.wrapping_sub(self.head)
    }

    fn front(&self) -> Option<[i16; 2]> {
        (self.len() > 0)
            .then(|| unpack(self.slots[self.head % self.slots.len()].load(Ordering::Relaxed)))
    }

    fn pop_front(&mut self) -> Option<[i16; 2]> {
        let frame = self.front()?;
        self.head = self.head.wrapping_add(1);
        Some(frame)
    }
}

/// The reader's end, owned by the device's callback. Equal rates pass every
/// frame through bit for bit; otherwise linear interpolation, with its phase
/// carried from one callback to the next.
pub(crate) struct Drain {
    ring: Arc<Ring>,
    render_rate: u64,
    device_rate: u64,
    phase: u64,
    current: Option<[i16; 2]>,
    /// What playback waits for: the ring's own prefill, or two of the
    /// largest blocks the device has asked for, in render frames.
    prefill: usize,
    /// The largest block the device has asked for, in render frames.
    block: usize,
    /// The lowest the queue has been at the start of a callback since
    /// playback started or was last checked, in render frames.
    low: usize,
    /// Device frames played since then.
    watched: u64,
    /// How many device frames make a check: a tenth of a second.
    window: u64,
    primed: bool,
    /// The ring ran dry while playing and has not refilled yet.
    starved: bool,
    generation: u64,
}

impl Drain {
    /// Fills one device block — `channels` samples to a frame — without
    /// waiting, allocating or rendering anything.
    pub(crate) fn fill<T>(&mut self, out: &mut [T], channels: usize, convert: fn(i16) -> T) {
        for sample in out.iter_mut() {
            *sample = convert(0);
        }
        let ring = self.ring.clone();
        let device_frames = long(out.len() / channels.max(1));
        // Callbacks need not all ask for the same amount; the largest one
        // seen is what the queue has to ride out.
        self.block = self.block.max(frames(
            (device_frames * self.render_rate).div_ceil(self.device_rate),
        ));
        self.prefill = ring.prefill.max(2 * self.block).min(ring.slots.len() / 2);
        let mut frames = Frames {
            slots: &ring.slots,
            head: ring.head.load(Ordering::Relaxed),
            tail: 0,
        };
        let generation = ring.generation.load(Ordering::Acquire);
        if self.generation != generation {
            // Skip to the cut, but never back: if this callback is late to
            // see it, the frames it already played stay played.
            let cut = ring.cut.load(Ordering::Relaxed);
            if cut.wrapping_sub(frames.head) <= ring.slots.len() {
                frames.head = cut;
            }
            self.current = None;
            self.phase = 0;
            self.primed = false;
            self.starved = false;
            self.generation = generation;
        }
        frames.tail = ring.tail.load(Ordering::Acquire);
        if !ring.paused.load(Ordering::Relaxed) {
            if self.primed {
                self.low = self.low.min(frames.len());
                self.watched += device_frames;
                if self.watched >= self.window {
                    if self.low > self.prefill + self.block {
                        let dropped = self.low - self.prefill;
                        frames.head = frames.head.wrapping_add(dropped);
                        ring.overruns.fetch_add(long(dropped), Ordering::Relaxed);
                    }
                    self.low = usize::MAX;
                    self.watched = 0;
                }
            } else {
                self.low = usize::MAX;
                self.watched = 0;
            }
            self.play(&mut frames, out, channels, convert);
        }
        ring.head.store(frames.head, Ordering::Release);
        let playing = self.primed && !ring.paused.load(Ordering::Relaxed);
        ring.settle.store(
            if playing {
                self.prefill + self.block / 2
            } else {
                0
            },
            Ordering::Relaxed,
        );
        ring.band.store((self.block / 2).max(1), Ordering::Relaxed);
    }

    fn play<T>(
        &mut self,
        frames: &mut Frames<'_>,
        out: &mut [T],
        channels: usize,
        convert: fn(i16) -> T,
    ) {
        let mut missed = 0;
        for output in out.chunks_mut(channels.max(1)) {
            if !self.primed && frames.len() >= self.prefill {
                self.primed = true;
                self.starved = false;
            }
            let frame = if self.primed { self.next(frames) } else { None };
            let Some(frame) = frame else {
                self.starved |= self.primed;
                missed += u64::from(self.starved);
                self.primed = false;
                self.current = None;
                self.phase = 0;
                continue;
            };
            match output.len() {
                1 => output[0] = convert(frame[0].midpoint(frame[1])),
                _ => {
                    output[0] = convert(frame[0]);
                    output[1] = convert(frame[1]);
                }
            }
        }
        self.ring.underruns.fetch_add(missed, Ordering::Relaxed);
    }

    fn next(&mut self, frames: &mut Frames<'_>) -> Option<[i16; 2]> {
        if self.render_rate == self.device_rate {
            return frames.pop_front();
        }
        while self.phase >= self.device_rate {
            self.current = Some(frames.pop_front()?);
            self.phase -= self.device_rate;
        }
        let current = match self.current {
            Some(frame) => frame,
            None => {
                let frame = frames.pop_front()?;
                self.current = Some(frame);
                frame
            }
        };
        let next = frames.front()?;
        let mut out = [0; 2];
        let rate = signed(self.device_rate);
        let phase = signed(self.phase);
        for i in 0..2 {
            out[i] = sample(
                (i64::from(current[i]) * (rate - phase) + i64::from(next[i]) * phase) / rate,
            );
        }
        self.phase += self.render_rate;
        Some(out)
    }
}

/// A count the queue keeps, as the `u64` its rates and averages are worked
/// in. Lossless on every target this workspace builds for.
#[expect(
    clippy::as_conversions,
    reason = "a widening on every target this builds for; `u64` has no `From<usize>`"
)]
fn long(n: usize) -> u64 {
    n as u64
}

/// A frame count worked out in `u64` from the rates, as the `usize` the
/// queue counts in. Every caller's value is bounded by the queue, a few
/// tenths of a second of frames.
#[expect(
    clippy::as_conversions,
    reason = "a frame count bounded by the queue's capacity"
)]
fn frames(n: u64) -> usize {
    n as usize
}

/// A rate, or the phase below it, as the `i64` the interpolation weighs
/// samples in. Each is a `u32` the queue keeps widened.
#[expect(
    clippy::as_conversions,
    reason = "a `u32` rate or phase, widened to `u64` and back inside `i64`"
)]
fn signed(n: u64) -> i64 {
    n as i64
}

/// A point between two samples, weighed by the phase: never outside the two,
/// so always an `i16`.
#[expect(
    clippy::as_conversions,
    reason = "a weighted mean of two `i16` samples, inside their range"
)]
fn sample(v: i64) -> i16 {
    v as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A queue that stays well above its prefill — here because it was
    /// filled at once — is cut back to it after a tenth of a second of
    /// playback; the frames skipped count as dropped.
    #[test]
    fn a_standing_excess_is_cut_back_to_the_prefill() {
        // Forty frames of room, four of prefill, two-frame callbacks; a
        // check every ten device frames.
        let (mut queue, mut drain) = Queue::new(100, 100);
        let mut out = [9; 4];
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(out, [0; 4]);
        assert_eq!(queue.counts(), (0, 0), "waiting for the first fill");
        queue.write(&(0..45).map(|n| [n, -n]).collect::<Vec<_>>());
        assert_eq!(queue.counts(), (0, 5), "what does not fit is dropped");
        for n in (0..10).step_by(2) {
            drain.fill(&mut out, 2, |s| s);
            assert_eq!(out, [n, -n, n + 1, -(n + 1)]);
        }
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(out, [36, -36, 37, -37], "cut to the newest four");
        assert_eq!(queue.counts(), (0, 31));
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(out, [38, -38, 39, -39]);
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(out, [0; 4]);
        assert_eq!(queue.counts(), (2, 31), "silence after running dry");
    }

    /// Fed as fast as it plays, a queue a block above its prefill is where
    /// it belongs, and nothing is cut however long it runs.
    #[test]
    fn a_steady_queue_is_left_alone() {
        let (mut queue, mut drain) = Queue::new(100, 100);
        let mut out = [0; 4];
        queue.write(&[[0, 0]; 4]);
        for n in 1..=500 {
            queue.write(&[[n, -n]; 2]);
            drain.fill(&mut out, 2, |s| s);
        }
        assert_eq!(queue.counts(), (0, 0));
    }

    #[test]
    fn channel_mapping_keeps_stereo_mixes_mono_and_silences_extra_channels() {
        for channels in [1, 2, 4] {
            let (mut queue, mut drain) = Queue::new(100, 100);
            queue.write(&[[100, -50]; 8]);
            let mut out = vec![9; channels * 4];
            drain.fill(&mut out, channels, |s| s);
            for frame in out.chunks(channels) {
                match channels {
                    1 => assert_eq!(frame, [25]),
                    2 => assert_eq!(frame, [100, -50]),
                    _ => assert_eq!(frame, [100, -50, 0, 0]),
                }
            }
        }
    }

    #[test]
    fn resampling_is_independent_of_callback_partition() {
        for (rate, device) in [(44100, 48000), (48000, 22050), (44100, 44100)] {
            let run = |block: usize| {
                let (mut queue, mut drain) = Queue::new(rate, device);
                // Within prefill and slack at every partition below, and
                // more than the 1500 device frames read take.
                queue.write(&(0..6000).map(|n| [n, -n]).collect::<Vec<_>>());
                let mut out = vec![0; 3000];
                for part in out.chunks_mut(block * 2) {
                    drain.fill(part, 2, |s| s);
                }
                assert_eq!(queue.counts(), (0, 0));
                out
            };
            assert_eq!(run(1), run(137));
            assert_eq!(run(700), run(137));
        }
    }

    #[test]
    fn pause_flushes_without_consuming_simulation_and_resume_re_primes() {
        let (mut queue, mut drain) = Queue::new(100, 100);
        queue.write(&[[100, 100]; 6]);
        queue.pause(true);
        let mut out = [9; 4];
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(out, [0; 4]);
        assert_eq!(queue.counts(), (0, 0));
        queue.pause(false);
        queue.write(&[[200, 200]; 4]);
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(out, [200; 4]);
        Queue::default().write(&[[123, 123]; 10]);
    }

    #[test]
    fn interpolation_uses_the_integer_phase_and_preserves_channel_signs() {
        let (mut queue, mut drain) = Queue::new(100, 200);
        queue.write(&(0..9).map(|n| [n * 100, -n * 100]).collect::<Vec<_>>());
        let mut out = [0; 16];
        drain.fill(&mut out, 2, |s| s);
        assert_eq!(
            out,
            [
                0, 0, 50, -50, 100, -100, 150, -150, 200, -200, 250, -250, 300, -300, 350, -350
            ]
        );
        assert_eq!(queue.counts(), (0, 0));
    }

    /// A device that asks for 100 ms at a time, fed in 10-ms steps by a
    /// writer that is late across one callback in every ten: playback waits
    /// for two of those blocks, so the late step is made up before the ring
    /// can run dry. Waiting for 40 ms alone, it would start on the first
    /// callback and be short by the late step on the next.
    #[test]
    fn a_device_with_large_blocks_never_runs_dry_on_a_late_step() {
        let (mut queue, mut drain) = Queue::new(48_000, 48_000);
        let mut out = vec![0; 2 * 4_800];
        let mut heard = 0;
        for tick in 1..=300 {
            if tick % 10 == 0 {
                drain.fill(&mut out, 2, |s| s);
                heard += out.chunks(2).filter(|f| f != &[0, 0]).count();
                // The step due before this callback comes after it.
                queue.write(&[[1, 1]; 960]);
            } else if tick % 10 != 9 {
                queue.write(&[[1, 1]; 480]);
            }
        }
        assert_eq!(queue.counts(), (0, 0));
        assert_eq!(
            heard,
            28 * 4_800,
            "silent only until the first two blocks are there"
        );
    }

    /// A device whose clock runs half a thousandth fast, or slow, against
    /// the system's, played for half an hour: trimmed, the queue neither runs
    /// dry nor piles up; untrimmed, the same run does one or the other.
    #[test]
    fn the_trim_follows_a_device_clock_that_drifts() {
        let run = |drift: f64, trimmed: bool| {
            let (mut queue, mut drain) = Queue::new(44_100, 44_100);
            let mut out = vec![0; 2 * 512];
            let (mut writer, mut reader) = (0.0f64, 0.0f64);
            let callback = 512.0 / 44_100.0 / (1.0 + drift);
            while reader < 1800.0 {
                if writer <= reader {
                    queue.write(&[[1, 1]; 441]);
                    let wait = Duration::from_millis(10);
                    writer += if trimmed { queue.trim(wait) } else { wait }.as_secs_f64();
                } else {
                    drain.fill(&mut out, 2, |s| s);
                    reader += callback;
                }
            }
            queue.counts()
        };
        for drift in [5e-4, -5e-4] {
            assert_eq!(run(drift, true), (0, 0), "trimmed at {drift}");
            assert_ne!(run(drift, false), (0, 0), "untrimmed at {drift}");
        }
    }

    /// One writer and one reader at once: every frame the reader plays is
    /// one the writer wrote, whole, and later than the one before it. Some
    /// may be dropped on a full ring; none is torn, repeated or reordered.
    #[test]
    fn frames_cross_threads_whole_and_in_order() {
        let (mut queue, mut drain) = Queue::new(48_000, 48_000);
        let writer = std::thread::spawn(move || {
            let frames: Vec<[i16; 2]> = (1..=i16::MAX).map(|n| [n, -n]).collect();
            for chunk in frames.chunks(441) {
                queue.write(chunk);
                std::thread::yield_now();
            }
        });
        let mut heard = Vec::new();
        let mut out = vec![0; 1024];
        let mut listen = |drain: &mut Drain| {
            drain.fill(&mut out, 2, |s| s);
            heard.extend(out.chunks(2).filter(|f| f != &[0, 0]).map(|f| [f[0], f[1]]));
        };
        while !writer.is_finished() {
            listen(&mut drain);
        }
        assert!(writer.join().is_ok());
        for _ in 0..16 {
            listen(&mut drain);
        }
        assert!(heard.len() >= 1920, "at least the last prefill is heard");
        for frame in &heard {
            assert_eq!(frame[0], -frame[1], "a frame is never torn");
        }
        for pair in heard.array_windows::<2>() {
            assert!(pair[1][0] > pair[0][0], "out of order: {pair:?}");
        }
    }
}

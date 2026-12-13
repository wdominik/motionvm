//! Device output drains finished PCM only. Synthesis remains with the
//! simulation even when this optional device cannot be opened.

use crate::pcm::Drain;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use motionvm_playable::AudioConfig;
use std::num::NonZeroU32;

/// Holds the stream open. Dropping it stops the music, so it has to live as
/// long as the game does.
pub(crate) struct Sound {
    _stream: cpal::Stream,
}

/// What the output device settled on — a diagnostic, so it speaks only
/// under `MOTIONVM_PERF`, the same switch the frame timing answers to.
fn tell_output(rate: u32, channels: usize, format: cpal::SampleFormat) {
    if std::env::var_os("MOTIONVM_PERF").is_some() {
        eprintln!("sound: {rate} Hz, {channels} channel(s), {format:?}");
    }
}

/// The opened output device, with what it wants to be fed.
///
/// One value instead of loose pieces, because the channel count and the rate
/// are the config's own facts: carried separately they could disagree with
/// it, and the accessors make that impossible.
pub(crate) struct Output {
    device: cpal::Device,
    config: cpal::StreamConfig,
    format: cpal::SampleFormat,
}

impl Output {
    /// The device's channel count.
    fn channels(&self) -> usize {
        usize::from(self.config.channels)
    }

    /// The device's output rate, independent of the simulation render rate.
    pub(crate) fn rate(&self) -> u32 {
        self.config.sample_rate
    }
}

/// The rate a run renders at when neither the family nor a device names one.
const FALLBACK_RATE: NonZeroU32 = NonZeroU32::new(44_100).unwrap();

/// Opens the output and fixes the render configuration from it: the family's
/// own rate if it names one, the device's otherwise, so a family with no rate
/// of its own is rendered straight at the device's and never resampled.
///
/// Whether a device exists changes only where the finished PCM goes, never
/// how the game advances: without one, the game still renders every sample
/// and the queue discards them. Silence is no reason to stop — the game is
/// playable without it — so a missing device is a line on stderr.
pub(crate) fn start(
    preferred: Option<NonZeroU32>,
    quiet: bool,
) -> (AudioConfig, crate::pcm::Queue, Option<Sound>) {
    let out = if quiet {
        None
    } else {
        output()
            .inspect_err(|e| super::note(&format!("sound is off: {e}")))
            .ok()
    };
    let render_rate = preferred
        .or_else(|| out.as_ref().and_then(|o| NonZeroU32::new(o.rate())))
        .unwrap_or(FALLBACK_RATE);
    // A hundredth of a second of sound per step at most: short enough to keep
    // the queue near its prefill, long enough not to step for nothing.
    let config = AudioConfig {
        render_rate,
        quantum_frames: NonZeroU32::new(render_rate.get().div_ceil(100)).unwrap_or(NonZeroU32::MIN),
    };
    if std::env::var_os("MOTIONVM_PERF").is_some() {
        super::note(&format!(
            "audio: {} Hz render, {} frames quantum",
            config.render_rate, config.quantum_frames
        ));
    }
    let Some(out) = out else {
        return (config, crate::pcm::Queue::default(), None);
    };
    let (queue, drain) = crate::pcm::Queue::new(render_rate.get(), out.rate());
    match spawn(&out, drain) {
        Ok(sound) => (config, queue, Some(sound)),
        Err(e) => {
            super::note(&format!("sound is off: {e}"));
            (config, crate::pcm::Queue::default(), None)
        }
    }
}

/// The default output device and what it wants to be fed.
pub(crate) fn output() -> Result<Output, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no output device")?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("no output format: {e}"))?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    Ok(Output {
        device,
        config,
        format,
    })
}

/// Builds and starts the stream for whichever sample format the device
/// settled on, wraps it in the guard that keeps it alive, and reports what
/// the device settled on.
pub(crate) fn spawn(out: &Output, source: Drain) -> Result<Sound, String> {
    let (channels, rate) = (out.channels(), out.rate());
    let stream = match out.format {
        cpal::SampleFormat::F32 => build(&out.device, out.config, source, channels, |s| {
            f32::from(s) / 32768.0
        }),
        cpal::SampleFormat::I16 => build(&out.device, out.config, source, channels, |s| s),
        other => return Err(format!("unsupported sample format {other:?}")),
    }?;
    stream
        .play()
        .map_err(|e| format!("the stream would not start: {e}"))?;
    tell_output(rate, channels, out.format);
    Ok(Sound { _stream: stream })
}

/// One builder for both sample formats: PCM consumption is identical, only the
/// last step out of `i16` differs.
fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut source: Drain,
    channels: usize,
    convert: fn(i16) -> T,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + Send + 'static,
{
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                source.fill(data, channels, convert);
            },
            |e| eprintln!("sound: {e}"),
            None,
        )
        .map_err(|e| format!("the stream would not open: {e}"))
}

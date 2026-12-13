//! Creative Voice File 1.10 (DIALOGUE, SPEECH, and FILES VOC records).
//!
//! Header 26 bytes, version 0x010A. Type 1 = first PCM brick (`pack = 0`);
//! **type 2 = continuation**, more samples at the current rate. Sample rate
//! `1_000_000 / (256 - tc)`.

use crate::error::{Error, Result};
use crate::read::{self, Cursor, Record};

const HEADER: &[u8] = b"Creative Voice File\x1a";

/// Decoded mono unsigned PCM and its VOC sample rate, with continuation blocks concatenated.
#[derive(Debug, Clone)]
pub struct VocSample {
    /// Samples per second from the type-1 time constant.
    pub rate: u32,
    /// Unsigned 8-bit PCM (type 1 + type 2 concatenated).
    pub pcm: Vec<u8>,
}

impl VocSample {
    /// Return playback duration in seconds, or zero for a zero sample rate.
    pub fn duration_secs(&self) -> f32 {
        if self.rate == 0 {
            0.0
        } else {
            sample_count(self.pcm.len()) / sample_rate(self.rate)
        }
    }

    /// Decode supported PCM, continuation, and silence blocks while validating their file extents.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 26 || !data.starts_with(HEADER) {
            return Err(Error::format("not a Creative Voice File"));
        }
        let header_size = usize::from(read::u16le(data, 20)?);
        if header_size < 26 || header_size > data.len() {
            return Err(Error::format("VOC header size"));
        }
        let mut blocks = Cursor::new(data, header_size);
        let mut rate = 0u32;
        let mut pcm = Vec::new();
        // A block starts with its type and a 24-bit size; fewer than those
        // four bytes left end the file as a type 0 does.
        while let Ok(&[typ, s0, s1, s2]) = blocks.array::<4>() {
            if typ == 0 {
                break;
            }
            let body = blocks
                .take(read::wide(u32::from_le_bytes([s0, s1, s2, 0])))
                .map_err(|_| Error::format("VOC block overruns file"))?;
            match typ {
                1 => {
                    let [tc, pack, samples @ ..] = body else {
                        return Err(Error::format("VOC type-1 too small"));
                    };
                    if *pack != 0 {
                        return Err(Error::format(format!("VOC pack {pack} not 0")));
                    }
                    rate = time_constant_rate(*tc);
                    pcm.extend_from_slice(samples);
                }
                2 => pcm.extend_from_slice(body),
                // Silence: u16le length in samples, then a tc byte.
                3 => {
                    if rate > 0
                        && let [lo, hi, ..] = *body
                    {
                        let n = u16::from_le_bytes([lo, hi]);
                        pcm.extend(std::iter::repeat_n(0x80, usize::from(n)));
                    }
                }
                // New format: u32le rate, bits, channels, then PCM.
                9 => {
                    if let Some(head) = body.first_chunk::<12>() {
                        let head = Record(head);
                        let r = head.u32::<0>();
                        if r > 0 {
                            rate = r;
                        }
                        if head.u8::<4>() == 8 && head.u8::<5>() == 1 {
                            pcm.extend_from_slice(body.get(12..).unwrap_or_default());
                        }
                    }
                }
                _ => {}
            }
        }
        if pcm.is_empty() || rate == 0 {
            return Err(Error::format("VOC has no type-1 PCM"));
        }
        Ok(Self { rate, pcm })
    }
}

#[cfg(test)]
#[path = "voc_tests.rs"]
mod tests;

/// The sample rate a type-1 block's time constant names.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "256 - tc is 1 to 256 for every byte"
)]
fn time_constant_rate(tc: u8) -> u32 {
    1_000_000 / (256 - u32::from(tc))
}

/// Round the PCM byte count directly to f32, nearest with ties to even.
#[expect(
    clippy::as_conversions,
    reason = "VOC duration divides separately rounded f32 sample count and rate; preserve direct usize-to-f32 rounding"
)]
fn sample_count(value: usize) -> f32 {
    value as f32
}

/// Round the sample rate directly to f32, nearest with ties to even.
#[expect(
    clippy::as_conversions,
    reason = "VOC duration divides separately rounded f32 sample count and rate; preserve direct u32-to-f32 rounding"
)]
fn sample_rate(value: u32) -> f32 {
    value as f32
}

//! Miles AIL XMI (`FORM XDIR` / `CAT XMID`) from `FILES.RSC`.
//!
//! Measured on `zoff01.xmi`: `FORM XDIR` + `INFO` (u16le track count) +
//! `CAT XMID` containing `FORM XMID` with `TIMB` then `EVNT`.
//!
//! EVNT timing is XMIDI: each byte `< 0x80` supplies a countdown of at least
//! one callback tick, then a MIDI event (status always present, no running status). A
//! note-on carries its duration as a VLQ after the velocity; there are no
//! note-offs in the stream. Playback owns the pending-note slots. Tempo is **not**
//! stored in these files; AIL treats the stream as 120 Hz ticks (PPQN 60 at
//! 120 BPM, as the original driver's writes are timed). Timbres come from `sample.ad` through the
//! `a32sbfm.dll` model.
//!
//! The timing is the shipped Sound Blaster FM driver's, `a32sbfm.dll`, SHA-256
//! `618e4200dab19ed492035c0a21a1af1be70ba7bed91378164603b350c523ab11`.
//! Addresses refer to its preferred image, separately from CRAZY.EXE.

use crate::error::{Error, Result};
use crate::read::{self, Cursor};

/// A MIDI channel event with a delay relative to the preceding decoded event.
#[derive(Debug, Clone, Copy)]
pub struct MidiEvent {
    /// Delay in XMIDI ticks before this event.
    pub delay: u64,
    /// MIDI status byte, including the channel in its low nibble.
    pub status: u8,
    /// First MIDI data byte, such as a note number or controller index.
    pub data1: u8,
    /// Second MIDI data byte, or zero for a one-byte event.
    pub data2: u8,
    /// Wrapping DWORD duration for a note-on; zero for other events.
    pub duration: u32,
}

/// XMI track metadata and the decoded event stream used for playback.
#[derive(Debug, Clone)]
pub struct XmiSong {
    /// Track count from the INFO chunk, defaulting to one when absent.
    pub track_count: u16,
    /// Events from the last EVNT chunk, with durations attached and stream order preserved.
    pub events: Vec<MidiEvent>,
}

impl XmiSong {
    /// Read XMI containers and preserve note durations in the relative-delay stream.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 16 || !data.starts_with(b"FORM") {
            return Err(Error::format("XMI: no FORM"));
        }
        let mut events = Vec::new();
        let mut track_count = 1u16;
        walk_iff(data, 0, &mut |tag, body| {
            if tag == *b"INFO"
                && let [lo, hi, ..] = *body
            {
                track_count = u16::from_le_bytes([lo, hi]);
            }
            if tag == *b"EVNT" {
                events = parse_evnt(body);
            }
        })?;
        if events.is_empty() {
            return Err(Error::format("XMI: no EVNT notes"));
        }
        Ok(Self {
            track_count,
            events,
        })
    }
}

/// Visits the chunks from `at` on, and those inside each container, in file
/// order. A chunk's head needs eight bytes; fewer left end the walk.
fn walk_iff(data: &[u8], at: usize, visit: &mut impl FnMut([u8; 4], &[u8])) -> Result<()> {
    let mut chunks = Cursor::new(data, at);
    while let Ok(&[t0, t1, t2, t3, s0, s1, s2, s3]) = chunks.array::<8>() {
        let tag = [t0, t1, t2, t3];
        let size = read::wide(u32::from_be_bytes([s0, s1, s2, s3]));
        if tag == *b"FORM" || tag == *b"CAT " || tag == *b"LIST" {
            // The container's own type, then its chunks, inside its size.
            chunks
                .take(4)
                .map_err(|_| Error::format("XMI container truncated"))?;
            let inner_end = chunks
                .at()
                .saturating_add(size.saturating_sub(4))
                .min(data.len());
            walk_iff(
                data.get(..inner_end).unwrap_or_default(),
                chunks.at(),
                visit,
            )?;
            chunks = Cursor::new(data, inner_end);
        } else {
            let body = chunks
                .take(size)
                .map_err(|_| Error::format("XMI chunk overruns"))?;
            visit(tag, body);
        }
        if size % 2 == 1 {
            chunks.skip(1);
        }
    }
    Ok(())
}

/// Decode resource bytes only: pending-note allocation and expiry belong to playback.
fn parse_evnt(body: &[u8]) -> Vec<MidiEvent> {
    let mut events = Vec::new();
    let mut delay = 0u64;
    let mut stream = Cursor::new(body, 0);
    loop {
        let status = loop {
            match stream.u8() {
                Err(_) => return events,
                // `0x13234..0x1323C` leaves dispatch even for zero; `0x1317F`
                // resumes on a subsequent callback, without a DWORD total limit.
                Ok(wait @ ..0x80) => delay = delay.saturating_add(u64::from(wait.max(1))),
                Ok(status) => break status,
            }
        };
        match status {
            0xFF => {
                // The meta event's type, then its length as a VLQ.
                if stream.u8().is_err() {
                    break;
                }
                let mut len = 0usize;
                while let Ok(byte) = stream.u8() {
                    len = (len << 7) | usize::from(byte & 0x7F);
                    if byte & 0x80 == 0 {
                        break;
                    }
                }
                stream.skip(len);
            }
            0xF0 | 0xF7 => while stream.u8().is_ok_and(|byte| byte != 0xF7) {},
            _ => {
                let data_len = if matches!(status & 0xF0, 0xC0 | 0xD0) {
                    1
                } else {
                    2
                };
                let Ok(data) = stream.take(data_len) else {
                    break;
                };
                let duration = if status & 0xF0 == 0x90 {
                    read_note_duration(&mut stream)
                } else {
                    0
                };
                events.push(MidiEvent {
                    delay,
                    status,
                    data1: data.first().copied().unwrap_or(0),
                    data2: data.get(1).copied().unwrap_or(0),
                    duration,
                });
                delay = 0;
            }
        }
    }
    events
}

/// `0x12EE7..0x12EF3`: EBX shifts and ORs wrap during VLQ decoding.
fn read_note_duration(stream: &mut Cursor<'_>) -> u32 {
    let mut duration = 0u32;
    while let Ok(b) = stream.u8() {
        duration = duration.wrapping_shl(7) | u32::from(b & 0x7F);
        if b & 0x80 == 0 {
            break;
        }
    }
    duration
}

#[cfg(test)]
#[path = "xmi_tests.rs"]
mod tests;

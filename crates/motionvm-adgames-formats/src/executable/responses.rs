//! Original default-response pointer tables used by `0x193A8` and `0x19400`.
//!
//! Only the tables are read here. Choosing a row by the DOS time and speaking
//! it with `PlayLine` is the caller's code, as it is the original's.

use crate::le::LeImage;
use crate::{Error, Result};

/// One original text/voice pointer pair, decoded without rewriting its text.
#[derive(Clone, Debug)]
pub struct Response {
    /// Original CP437 subtitle decoded from the response's text pointer.
    pub text: String,
    /// Original ASCII voice-resource filename decoded from its paired pointer.
    pub voice: String,
}

/// Two arrays of ten rows copied by the original helpers.
#[derive(Debug)]
pub struct DefaultResponses {
    /// Talk responses from pointer tables `0x11038` and `0x11060`, used by `0x193A8`.
    pub talk: [Response; 10],
    /// Failed-use responses from `0x11088` and `0x110B0`, used by `0x19400`.
    pub use_failure: [Response; 10],
}

impl DefaultResponses {
    /// Decode the paired text/voice tables used by `0x193A8` and `0x19400`.
    pub fn load(exe: &LeImage) -> Result<Self> {
        Ok(Self {
            talk: read_table(exe, 0x11038, 0x11060)?,
            use_failure: read_table(exe, 0x11088, 0x110B0)?,
        })
    }
}

fn read_table(exe: &LeImage, text_table: u32, voice_table: u32) -> Result<[Response; 10]> {
    let texts = exe.va_slice(text_table, 40)?.as_chunks::<4>().0;
    let voices = exe.va_slice(voice_table, 40)?.as_chunks::<4>().0;
    let rows = texts
        .iter()
        .zip(voices)
        .map(|(text, voice)| {
            Ok(Response {
                text: read_original_string(exe, u32::from_le_bytes(*text), false)?,
                voice: read_original_string(exe, u32::from_le_bytes(*voice), true)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    rows.try_into()
        .map_err(|_| Error::format("default response table must contain ten rows"))
}

fn read_original_string(exe: &LeImage, displacement: u32, filename: bool) -> Result<String> {
    let va = displacement
        .checked_add(0x50000)
        .ok_or_else(|| Error::format("default response pointer overflow"))?;
    // All shipping response strings fit the 256-byte channel buffer.
    // Refuse truncated/unterminated input instead of inventing replacement text.
    let mut raw = Vec::new();
    // An address saturated at the top of the space is never mapped.
    for offset in 0..256 {
        let byte = exe.va_byte(va.saturating_add(offset))?;
        if byte == 0 {
            if filename && !raw.is_ascii() {
                return Err(Error::format("default response filename must be ASCII"));
            }
            return Ok(raw.into_iter().map(crate::text::decode_byte).collect());
        }
        raw.push(byte);
    }
    Err(Error::format(
        "default response string is not terminated within its buffer",
    ))
}

//! Quit-sequence strings the credits of `CRAZY.EXE` address.
//!
//! Unlike dialogue strings, these reads propagate unreadable bytes and reject
//! an unterminated 256-byte channel buffer.

use crate::le::LeImage;
use crate::{Error, Result};

/// Decode a NUL-terminated CP437 credit string relative to data base `0x50000`.
pub fn read_string(exe: &LeImage, displacement: u32) -> Result<String> {
    let va = displacement
        .checked_add(0x50000)
        .ok_or_else(|| Error::format("quit sequence pointer overflow"))?;
    let mut text = String::new();
    // An address saturated at the top of the space is never mapped.
    for offset in 0..256 {
        let byte = exe.va_byte(va.saturating_add(offset))?;
        if byte == 0 {
            return Ok(text);
        }
        text.push(crate::text::decode_byte(byte));
    }
    Err(Error::format(
        "quit sequence string exceeds its channel buffer",
    ))
}

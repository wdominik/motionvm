//! Ten-byte dialogue records and strings from shipping `CRAZY.EXE`.
//!
//! SHA-256: `9341f4748ed467a95500ffb95f5beea1d6890fd11699e72d97a75e0c6b66b31d`.
//! The reader at `0x19BD4` uses adjacent data for the final speaker byte.
//! String reads stop silently on unreadable bytes and cap at 512 bytes.

use crate::le::LeImage;
use crate::read::Record;
use crate::{Error, Result};

/// One script line (decoded 10-byte record).
#[derive(Debug, Clone)]
pub struct Line {
    /// Voice resource number at `+0`, consumed by dialogue reader `0x19BD4`.
    pub voc_no: u32,
    /// `+4` == 1: the NPC speaks; else the player.
    pub npc: bool,
    /// CP437 subtitle addressed by the data-object displacement at `+6` (`0x19BD4`).
    pub text: String,
}

/// Read `n` 10-byte records at `table_va` from the EXE data object.
pub fn read_script(exe: &LeImage, table_va: u32, n: usize) -> Result<Vec<Line>> {
    Ok(exe
        .va_records::<10>(table_va, n)?
        .iter()
        .map(|record| {
            let record = Record(record);
            Line {
                voc_no: record.u32::<0>(),
                npc: record.u8::<4>() == 1,
                // The data object's base added as the 32-bit pointer it is.
                text: read_cstr(exe, record.u32::<6>().wrapping_add(0x50000)),
            }
        })
        .collect())
}

/// Read the speaker byte addressed by `0x19C92..0x19CA6`.
/// The mouth-close branch reads index `n` after the last of `n` lines,
/// before testing the line count. This byte belongs to adjacent original data;
/// it must not become an extra line or a fabricated player-speaker sentinel.
pub fn read_speaker_byte(exe: &LeImage, table_va: u32, line_index: usize) -> Result<u8> {
    let speaker_va = u32::try_from(line_index)
        .ok()
        .and_then(|index| index.checked_mul(10))
        .and_then(|offset| table_va.checked_add(offset))
        .and_then(|address| address.checked_add(4))
        .ok_or_else(|| Error::format("dialogue speaker address overflow"))?;
    exe.va_byte(speaker_va)
}

/// Reads at most 512 bytes, stopping silently on NUL or an unreadable address.
pub fn read_cstr(exe: &LeImage, va: u32) -> String {
    let mut out = String::new();
    // An address saturated at the top of the space is never mapped.
    for i in 0..0x200 {
        match exe.va_byte(va.saturating_add(i)) {
            Ok(0) | Err(_) => break,
            Ok(b) => out.push(crate::text::decode_byte(b)),
        }
    }
    out
}

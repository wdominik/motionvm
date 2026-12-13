//! AIL 3 Global Timbre Library (`sample.ad` in FILES.RSC) and the FM
//! driver tables of `a32sbfm.dll`.
//!
//! Driver 9 (`a32sbfm.dll`) carries the GTL suffix "AD" in its descriptor,
//! so the game loads **sample.ad** (sample.opl belongs to the OPL3
//! drivers). Format, which the original driver's writes repeat byte for byte:
//! index of `{u8 patch, u8 bank, u32le offset}` terminated by FF FF, then
//! records `{u16le length(=14), u8 transpose, 11 register data bytes}`.
//! Data layout: mod 0x20/0x40/0x60/0x80/0xE0, **`[5] = 0xC0` (FB/CNT)**,
//! car 0x20/0x40/0x60/0x80/0xE0. Bank 127 = percussion (patch is the MIDI
//! key, the played note is `transpose`).

use crate::error::{Error, Result};
use crate::read::{self, Record};

/// One 14-byte GTL timbre's transpose byte and eleven OPL register values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timbre {
    /// Pitch transpose byte; bank 127 uses it as the percussion note.
    pub transpose: u8,
    /// Modulator registers, feedback/connection byte, then carrier registers.
    pub data: [u8; 11],
}

/// Ordered bank/patch timbres decoded from the AIL Global Timbre Library.
#[derive(Clone, Debug)]
pub struct Gtl {
    entries: Vec<(u8, u8, Timbre)>,
}

impl Gtl {
    /// Decode the GTL index and its 14-byte records, rejecting missing timbres.
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut entries = Vec::new();
        for index in data.as_chunks::<6>().0 {
            let index = Record(index);
            let (patch, bank) = (index.u8::<0>(), index.u8::<1>());
            if patch == 0xFF && bank == 0xFF {
                break;
            }
            let record = read::bytes::<14>(data, read::wide(index.u32::<2>()))
                .map_err(|_| Error::format("GTL record out of range"))?;
            let record = Record(record);
            let len = record.u16::<0>();
            if len != 14 {
                return Err(Error::format(format!("GTL record length {len}")));
            }
            entries.push((
                bank,
                patch,
                Timbre {
                    transpose: record.u8::<2>(),
                    data: record.bytes::<3, 11>(),
                },
            ));
        }
        if entries.is_empty() {
            return Err(Error::format("GTL: no timbres"));
        }
        Ok(Self { entries })
    }

    /// Return the first timbre matching a MIDI bank and patch pair.
    pub fn get(&self, bank: u8, patch: u8) -> Option<&Timbre> {
        self.entries
            .iter()
            .find(|(b, p, _)| *b == bank && *p == patch)
            .map(|(_, _, t)| t)
    }
}

/// The FM driver's pitch/velocity tables, read from the shipped
/// `a32sbfm.dll` (located by content — the byte patterns are unique):
/// `FNUM[192]` i16, 16 fine steps per semitone (negative = fnum−1024 with
/// block+1); `OCT[96]` = key/12; `NOTE[96]` = key%12; `VELTAB[16]` =
/// 82+3i indexed by velocity>>3.
#[derive(Clone, Debug)]
pub struct FmTables {
    /// 192 signed pitch values with sixteen fine steps per semitone.
    pub fnum: [i16; 192],
    /// Octave for each of the 96 keys, stored as `key / 12`.
    pub oct: [u8; 96],
    /// Semitone within the octave for each key, stored as `key % 12`.
    pub note: [u8; 96],
    /// Sixteen velocity levels, indexed by the MIDI velocity shifted right three bits.
    pub veltab: [u8; 16],
}

impl FmTables {
    /// Locate and decode the shipped FM driver's unique pitch and velocity table patterns.
    pub fn from_driver(dll: &[u8]) -> Result<Self> {
        // FNUM: semitone-aligned entries 690, 731 sixteen entries apart.
        let fnum_off = dll
            .windows(34)
            .take(dll.len().saturating_sub(48))
            .position(|w| {
                w.starts_with(&690i16.to_le_bytes())
                    && w.get(32..) == Some(&731i16.to_le_bytes()[..])
            })
            .ok_or_else(|| Error::format("a32sbfm: FNUM table not found"))?;
        let oct_pat: Vec<u8> = (0..96u8).map(|k| k / 12).collect();
        let note_pat: Vec<u8> = (0..96u8).map(|k| k % 12).collect();
        let vel_pat: Vec<u8> = (82u8..).step_by(3).take(16).collect();
        let find = |pat: &[u8]| {
            dll.windows(pat.len())
                .position(|w| w == pat)
                .ok_or_else(|| Error::format("a32sbfm: table not found"))
        };
        let oct_off = find(&oct_pat)?;
        let note_off = find(&note_pat)?;
        let vel_off = find(&vel_pat)?;
        let mut fnum = [0i16; 192];
        for (f, bytes) in fnum.iter_mut().zip(read::records::<2>(dll, fnum_off, 192)?) {
            *f = i16::from_le_bytes(*bytes);
        }
        let oct = *read::bytes(dll, oct_off)?;
        let note = *read::bytes(dll, note_off)?;
        let veltab = *read::bytes(dll, vel_off)?;
        Ok(Self {
            fnum,
            oct,
            note,
            veltab,
        })
    }
}

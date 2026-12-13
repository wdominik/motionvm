//! Original child records and executable tables supplied as bytes.
//!
//! File selection, loading, interpretation, and frame scheduling belong to callers.

pub mod ladder;
pub mod mastermind;
pub mod memory;
pub mod mplay;
pub mod puzzle;

use crate::le::LeImage;
use crate::read::{self, Cursor};
use crate::{Error, Result};

/// Where every child program's data object is preferred.
const DATA_BASE: u32 = 0x20000;

/// Refuses an executable that is not the shipped build a reader's tables
/// were read from: its size, its code and data objects at `0x10000` and
/// `0x20000`, and the bytes the reader relies on at the addresses given.
fn verify_build(image: &LeImage, name: &str, size: usize, expected: &[(u32, &[u8])]) -> Result<()> {
    let [code, data] = image.objects.as_slice() else {
        return Err(Error::format(format!("unsupported {name} object layout")));
    };
    if image.bytes.len() != size || code.reloc_base != 0x10000 || data.reloc_base != DATA_BASE {
        return Err(Error::format(format!("unsupported {name} object layout")));
    }
    for &(address, bytes) in expected {
        if image.va_slice(address, bytes.len())? != bytes {
            return Err(Error::format(format!(
                "unsupported {name} bytes at {address:#x}"
            )));
        }
    }
    Ok(())
}

/// `N` signed DWORDs at a displacement into the data object.
fn integers<const N: usize>(image: &LeImage, displacement: u32) -> Result<[i32; N]> {
    image.va_dwords(DATA_BASE.saturating_add(displacement))
}

/// The fixup operands the random seed depends on, in the fixup records of
/// the code's second page: the operand at `seed` reads the BIOS tick byte
/// at linear `0x46C` and must not be relocated; the operand at `palette`
/// names the palette's file name and must be, against the data object,
/// to `palette_target`.
fn verify_seed_relocation(
    bytes: &[u8],
    name: &str,
    seed: i16,
    palette: i16,
    palette_target: [u8; 2],
) -> Result<()> {
    let header = read::wide(read::u32le(bytes, 0x3c)?);
    let field = |at: usize| read::u32le(bytes, header.saturating_add(at)).map(read::wide);
    let pages = header.saturating_add(field(104)?);
    let records = header.saturating_add(field(108)?);
    let page = |at: usize| {
        read::u32le(bytes, pages.saturating_add(at)).map(|n| records.saturating_add(read::wide(n)))
    };
    let (start, end) = (page(4)?, page(8)?);
    let mut fixups = Cursor::new(read::slice(bytes, start, end.saturating_sub(start))?, 0);
    let mut palette_relocated = false;
    while !fixups.is_empty() {
        let [kind, flags] = *fixups.array()?;
        if kind != 7 || !matches!(flags, 0 | 0x10) {
            return Err(Error::format(format!("unsupported {name} fixup encoding")));
        }
        let source = i16::from_le_bytes(*fixups.array()?);
        let object = fixups.u8()?;
        let target = fixups.take(if flags == 0x10 { 4 } else { 2 })?;
        if source == seed {
            return Err(Error::format(format!(
                "{name} BIOS seed operand is relocated"
            )));
        }
        if source == palette {
            palette_relocated = object == 2 && target == palette_target;
        }
    }
    if !palette_relocated {
        return Err(Error::format(format!(
            "{name} palette operand relocation is missing"
        )));
    }
    Ok(())
}

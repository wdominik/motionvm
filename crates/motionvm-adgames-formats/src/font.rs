//! Bitmap font (`.FNT`).
//!
//! Boot loads all four named slots through `0x405C0`; CRAZY1/2/3 are
//! byte-identical, while CRAZY4 has height 9. Glyph blit `0x407EC` uses
//! 32-byte slots in RAM; this type keeps the on-disk column layout.

use crate::error::{Error, Result};
use crate::read::{self, Cursor};

/// Packed on-disk glyph columns loaded by `0x405C0`, before runtime slot expansion.
#[derive(Debug, Clone)]
pub struct Font {
    /// Glyph height in pixels from header word `+0`, loaded by `0x405C0`.
    pub height: u16,
    /// Uninterpreted header word at `+2`, retained from the `0x405C0` input.
    pub field_a: u16,
    /// Stored last-row index at header `+4`, distinct from the height word.
    pub last_row_index: u16,
    /// Per-byte glyph widths at file offset `+6`, including the trailing blank column.
    pub widths: [u8; 256],
    /// Packed glyph columns after offset `+262`, with bit zero at the top of each byte.
    pub glyphs: Vec<u8>,
}

impl Font {
    /// Read the font layout consumed by `0x405C0`, validating the complete glyph payload.
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut header = Cursor::new(data, 0);
        let height = header.u16()?;
        let field_a = header.u16()?;
        let last_row_index = header.u16()?;
        let widths = *header.array::<256>()?;
        let glyphs = read::tail(data, header.at())?.to_vec();
        let col_bytes = usize::from(height).div_ceil(8);
        let expected = glyph_bytes(&widths, col_bytes);
        if glyphs.len() != expected {
            return Err(Error::FontPayload {
                size: glyphs.len(),
                expected,
                height,
                col_bytes,
            });
        }
        Ok(Self {
            height,
            field_a,
            last_row_index,
            widths,
            glyphs,
        })
    }

    fn col_bytes(&self) -> usize {
        (usize::from(self.height)).div_ceil(8)
    }

    fn glyph_offset(&self, ch: u8) -> usize {
        let before = self.widths.get(..usize::from(ch)).unwrap_or_default();
        glyph_bytes(before, self.col_bytes())
    }

    /// `true` = foreground. Row 0 is the top of the cell. Bit 0 of byte 0 is top.
    pub fn glyph_pixel(&self, ch: u8, x: u8, y: u16) -> bool {
        let w = self.widths.get(usize::from(ch)).copied().unwrap_or(0);
        if x >= w || y >= self.height {
            return false;
        }
        let at = self
            .glyph_offset(ch)
            .saturating_add(usize::from(x).saturating_mul(self.col_bytes()))
            .saturating_add(usize::from(y / 8));
        let Some(&b) = self.glyphs.get(at) else {
            return false;
        };
        b.checked_shr(u32::from(y % 8)).is_some_and(|b| b & 1 == 1)
    }
}

/// The bytes of glyphs of `widths` columns, `col_bytes` each: at most 256
/// columns of 255 by 8 192, far inside a `usize`.
fn glyph_bytes(widths: &[u8], col_bytes: usize) -> usize {
    widths
        .iter()
        .map(|&w| usize::from(w).saturating_mul(col_bytes))
        .fold(0, usize::saturating_add)
}

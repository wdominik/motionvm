//! Packed 8-bit images and `.BMS` offset tables.
//!
//! Record: `uint16 le width`, `uint16 le height`, then `width*height` palette
//! indices. Pixel order in `BITMAPS.RSC` is **column-major**:
//! `pixel(x, y) = data[x * height + y]`.

use crate::error::{Error, Result};
use crate::read::{self, Record};

/// Little-endian dimensions preceding an uncompressed indexed image.
#[derive(Debug, Clone, Copy)]
pub struct ImageHeader {
    /// Number of pixel columns, stored at header offset `+0`.
    pub width: u16,
    /// Number of pixels per column, stored at header offset `+2`.
    pub height: u16,
}

impl ImageHeader {
    /// Read the four-byte dimensions; return `None` for a truncated header.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let header = Record(bytes.first_chunk::<4>()?);
        Some(Self {
            width: header.u16::<0>(),
            height: header.u16::<2>(),
        })
    }

    /// The pixels' byte count: two 16-bit factors, whose product fits a
    /// `u32`.
    fn pixel_bytes(self) -> usize {
        read::wide(u32::from(self.width).wrapping_mul(u32::from(self.height)))
    }
}

/// Borrowed column-major image payload paired with its decoded dimensions.
#[derive(Debug, Clone, Copy)]
pub struct ImageRef<'a> {
    /// Dimensions used to interpret the borrowed pixel columns.
    pub header: ImageHeader,
    /// Palette indices in column order, excluding the four-byte header.
    pub pixels: &'a [u8],
}

impl ImageRef<'_> {
    /// Column-major sample. Out of range is 0.
    pub fn pixel(self, x: u16, y: u16) -> u8 {
        if x >= self.header.width || y >= self.header.height {
            return 0;
        }
        let i = usize::from(x)
            .checked_mul(usize::from(self.header.height))
            .and_then(|column| column.checked_add(usize::from(y)));
        i.and_then(|i| self.pixels.get(i)).copied().unwrap_or(0)
    }
}

/// Read an image at its RSC byte offset, rejecting zero dimensions or truncated pixels.
pub fn image_at(rsc: &[u8], offset: u32) -> Result<ImageRef<'_>> {
    let mut at = read::Cursor::new(rsc, read::wide(offset));
    let header =
        ImageHeader::parse(at.take(4)?).ok_or_else(|| Error::format("truncated image header"))?;
    if header.width == 0 || header.height == 0 {
        return Err(Error::format(format!(
            "zero dimension {}x{}",
            header.width, header.height
        )));
    }
    let pixels = at
        .take(header.pixel_bytes())
        .map_err(|_| Error::ImageOverrun {
            width: header.width,
            height: header.height,
            offset,
            end: at.at().saturating_add(header.pixel_bytes()),
            size: rsc.len(),
        })?;
    Ok(ImageRef { header, pixels })
}

/// Reads little-endian offsets, rejecting a partial four-byte entry.
pub fn read_bms(data: &[u8]) -> Result<Vec<u32>> {
    if !data.len().is_multiple_of(4) {
        return Err(Error::BmsSize { size: data.len() });
    }
    Ok(data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect())
}

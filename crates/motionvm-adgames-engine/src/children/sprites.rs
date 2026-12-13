//! The sprite sheet and the palette, which the child programs load from
//! their folders the same way.

use crate::data::bitmap::read_bms;
use crate::{Error, Result};
use motionvm_adgames_formats::bitmap::{ImageHeader, ImageRef, image_at};
use std::fs;
use std::path::Path;

/// One bitmap out of a child's `BITMAPS.RSC`, copied out of the file.
pub(super) struct Sprite {
    pub(super) header: ImageHeader,
    pub(super) pixels: Vec<u8>,
}

impl Sprite {
    /// The bitmap at `offset` in `resource`.
    pub(super) fn at(resource: &[u8], offset: u32) -> Result<Self> {
        let image = image_at(resource, offset)?;
        Ok(Self {
            header: image.header,
            pixels: image.pixels.to_vec(),
        })
    }

    pub(super) fn image(&self) -> ImageRef<'_> {
        ImageRef {
            header: self.header,
            pixels: &self.pixels,
        }
    }
}

/// The `count` bitmaps that `directory/bms` points at in the folder's
/// `BITMAPS.RSC`, of which the one at `background` is the full-screen
/// picture behind the program.
pub(super) fn sheet(
    directory: &Path,
    bms: &str,
    count: usize,
    background: usize,
) -> Result<Vec<Sprite>> {
    let offsets = read_bms(&directory.join(bms))?;
    if offsets.len() != count {
        return Err(Error::format(format!(
            "{bms} must contain {count} bitmap offsets"
        )));
    }
    let path = directory.join("BITMAPS.RSC");
    let resource = fs::read(&path).map_err(|error| Error::io(&path, error))?;
    let sprites = offsets
        .into_iter()
        .map(|offset| Sprite::at(&resource, offset))
        .collect::<Result<Vec<_>>>()?;
    if sprites
        .get(background)
        .is_none_or(|sprite| sprite.header.width != 320 || sprite.header.height != 200)
    {
        return Err(Error::format(format!(
            "{bms}: bitmap {background} must be the 320 by 200 background"
        )));
    }
    Ok(sprites)
}

/// The folder's `VGA.PAL`, 256 six-bit RGB triples.
pub(super) fn vga_palette(directory: &Path) -> Result<[u8; 768]> {
    let path = directory.join("VGA.PAL");
    fs::read(&path)
        .map_err(|error| Error::io(&path, error))?
        .try_into()
        .map_err(|_| Error::format(format!("{}: a palette is 768 bytes", path.display())))
}

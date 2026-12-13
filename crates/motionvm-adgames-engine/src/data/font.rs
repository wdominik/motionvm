//! Runtime font slots and the glyph-width adjustment at `0x405C0`.

use motionvm_adgames_formats::font::Font;

/// 80-byte filename header plus reloaded glyph memory.
#[derive(Debug, Clone)]
pub(crate) struct FontSlot {
    pub(crate) filename: [u8; 80],
    pub(crate) font: Font,
}

impl FontSlot {
    pub(crate) fn original(index: usize, font: Font) -> Self {
        let mut filename = [0; 80];
        let name = format!("crazy{}.fnt", index + 1);
        filename[..name.len()].copy_from_slice(name.as_bytes());
        Self { filename, font }
    }
}

/// Width behavior of the font loader and renderer.
pub(crate) trait RuntimeFont {
    /// Drops the trailing file column from blit and advance.
    fn run_width(&self, ch: u8) -> i32 {
        i32::from(self.run_columns(ch))
    }

    /// Number of drawable columns after the trailing file column is removed.
    fn run_columns(&self, ch: u8) -> u8;
}

impl RuntimeFont for Font {
    /// Runtime width: the loader `0x405C0` decrements every file width by
    /// one — the trailing blank column is dropped from blit and advance
    /// (the 1-px gap comes from the next glyph's leading blank column).
    fn run_columns(&self, ch: u8) -> u8 {
        self.widths[usize::from(ch)].saturating_sub(1)
    }
}

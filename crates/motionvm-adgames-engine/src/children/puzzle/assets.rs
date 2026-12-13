//! SUB2/PUZZLE tables and original bitmap/palette resources.

use crate::Result;
use crate::children::sprites::{Sprite, sheet, vga_palette};
use crate::data::le::load_le;
use std::path::Path;

pub(super) struct Assets {
    pub(super) sprites: Vec<Sprite>,
    pub(super) palette: [u8; 768],
    pub(super) boards: [[u8; 16]; 5],
}

impl Assets {
    pub(super) fn load(root: &Path) -> Result<Self> {
        let directory = root.join("SUB2");
        let exe = load_le(&directory.join("PUZZLE.EXE"))?;
        let boards = motionvm_adgames_formats::children::puzzle::read_boards(&exe)?;
        let sprites = sheet(&directory, "PUZZLE.BMS", 18, 17)?;
        let palette = vga_palette(&directory)?;
        Ok(Self {
            sprites,
            palette,
            boards,
        })
    }
}

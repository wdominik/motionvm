//! SUB7/MMIND tables and original bitmap/palette resources.

use crate::Result;
use crate::children::sprites::{Sprite, sheet, vga_palette};
use crate::data::le::load_le;
use motionvm_adgames_formats::children::mastermind::Tables;
use std::path::Path;

pub(super) struct Assets {
    pub(super) sprites: Vec<Sprite>,
    pub(super) palette: [u8; 768],
    pub(super) guess: [i32; 4],
    pub(super) pool: [i32; 10],
}

impl Assets {
    pub(super) fn load(root: &Path) -> Result<Self> {
        let directory = root.join("SUB7");
        let exe = load_le(&directory.join("MMIND.EXE"))?;
        let Tables { guess, pool } = Tables::read(&exe)?;
        let sprites = sheet(&directory, "MMIND.BMS", 61, 60)?;
        let palette = vga_palette(&directory)?;
        Ok(Self {
            sprites,
            palette,
            guess,
            pool,
        })
    }
}

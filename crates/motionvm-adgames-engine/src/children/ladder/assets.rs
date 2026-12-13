//! Shipping SUB1 tables and assets, apart from the game logic that reads them.
//!
//! VLADDER.EXE object 1 has preferred base 0x10000; object 2 is 0x20000.
//! The names in the shipped `.MAP` locate the tables; their bytes are checked
//! where they are read.

use crate::Result;
use crate::children::sprites::{Sprite, sheet, vga_palette};
use crate::data::le::load_le;
use motionvm_adgames_formats::children::ladder::{
    BoardTables, MotionTables, read_animation_indices,
};
pub(super) use motionvm_adgames_formats::children::ladder::{CELLS, COLUMNS, LEVELS, ROWS};
use std::path::Path;

pub(super) struct Assets {
    pub(super) boards: [[u8; CELLS]; LEVELS],
    pub(super) cursors: [u8; LEVELS],
    pub(super) steps: [i32; LEVELS],
    pub(super) start_x: [i32; LEVELS],
    pub(super) start_y: [i32; LEVELS],
    pub(super) end_x: [i32; LEVELS],
    pub(super) end_y: [i32; LEVELS],
    pub(super) rotations: [u8; 16],
    pub(super) direction_order: [i32; 4],
    pub(super) direction_select: [i32; 16],
    pub(super) direction_index: [i32; 9],
    pub(super) delta_x: [i32; 4],
    pub(super) delta_y: [i32; 4],
    pub(super) animations: [[usize; 4]; LEVELS],
    pub(super) random_seed: u32,
    pub(super) sprites: Vec<Sprite>,
    pub(super) palette: [u8; 768],
}

impl Assets {
    pub(super) fn load(root: &Path) -> Result<Self> {
        let directory = root.join("SUB1");
        let image = load_le(&directory.join("VLADDER.EXE"))?;
        let BoardTables {
            boards,
            cursors,
            start_x,
            start_y,
            end_x,
            end_y,
            rotations,
        } = BoardTables::read(&image)?;
        let sprites = sheet(&directory, "VLADDER.BMS", 49, 22)?;
        let animation_indices = read_animation_indices(&image)?;
        let palette = vga_palette(&directory)?;
        let MotionTables {
            steps,
            direction_order,
            direction_select,
            direction_index,
            delta_x,
            delta_y,
            animations,
            random_seed,
        } = MotionTables::read(&image, animation_indices)?;
        Ok(Self {
            boards,
            cursors,
            start_x,
            start_y,
            end_x,
            end_y,
            rotations,
            steps,
            direction_order,
            direction_select,
            direction_index,
            delta_x,
            delta_y,
            animations,
            random_seed,
            sprites,
            palette,
        })
    }
}

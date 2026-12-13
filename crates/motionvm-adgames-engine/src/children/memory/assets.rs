//! MEMORY resource loading and ordered calls to the pure executable readers.

use crate::Result;
use crate::children::sprites::{Sprite, sheet, vga_palette};
use crate::data::le::load_le;
pub(super) use motionvm_adgames_formats::children::memory::Transfer;
use motionvm_adgames_formats::children::memory::{InitialTables, MemoryObject, SwapFrame, Tables};
use std::path::Path;

pub(super) struct Assets {
    pub(super) objects: [MemoryObject; 9],
    pub(super) doors: [[i32; 2]; 9],
    pub(super) questions: [usize; 9],
    pub(super) door_states: [i32; 9],
    pub(super) transfers: [Transfer; 14],
    pub(super) swap_frames: [SwapFrame; 19],
    pub(super) initial: [i32; 13],
    pub(super) flags: [u8; 6],
    pub(super) response: [i32; 5],
    pub(super) sprites: Vec<Sprite>,
    pub(super) palette: [u8; 768],
}

impl Assets {
    pub(super) fn load(root: &Path) -> Result<Self> {
        let directory = root.join("SUB3");
        let image = load_le(&directory.join("MEMORY.EXE"))?;
        let tables = InitialTables::read(&image)?;
        let sprites = sheet(&directory, "MEMORY.BMS", 108, 106)?;
        let palette = vga_palette(&directory)?;
        let Tables {
            objects,
            doors,
            questions,
            door_states,
            transfers,
            swap_frames,
            initial,
            response,
            flags,
        } = Tables::read(&image, tables)?;
        Ok(Self {
            objects,
            doors,
            questions,
            door_states,
            transfers,
            swap_frames,
            initial,
            response,
            flags,
            sprites,
            palette,
        })
    }
}

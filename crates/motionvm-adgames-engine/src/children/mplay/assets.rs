//! MPLAY variant selection and resource loading in original validation order.

use crate::children::sprites::Sprite;
use crate::data::bitmap::read_bms;
use crate::data::le::load_le;
use crate::{Error, Result};
use motionvm_adgames_formats::bitmap::ImageHeader;
use motionvm_adgames_formats::children::mplay::{Layout, Program, Tables, verify_executable};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Shipping Mplay program and resource-set selection.
pub(crate) enum Variant {
    /// The popcorn machine in SUB4.
    Popcorn,
    /// The Strudel machine in SUB5.
    Strudel,
    /// The generator machine in SUB6.
    Generator,
    /// The Jenny miniature machine in SUB8.
    MiniJenny,
    /// The Frank miniature machine in SUB8.
    MiniFrank,
}

impl Variant {
    pub(crate) const fn directory(self) -> &'static str {
        match self {
            Self::Popcorn => "SUB4",
            Self::Strudel => "SUB5",
            Self::Generator => "SUB6",
            Self::MiniJenny | Self::MiniFrank => "SUB8",
        }
    }

    pub(crate) const fn basename(self) -> &'static str {
        match self {
            Self::Popcorn => "POPCORN",
            Self::Strudel => "STRUDEL",
            Self::Generator => "GENERATO",
            Self::MiniJenny => "MINI",
            Self::MiniFrank => "MINIF",
        }
    }
}

pub(super) struct Assets {
    pub(super) program: Program,
    pub(super) layout: Layout,
    pub(super) sprites: Vec<Sprite>,
    pub(super) general_count: i32,
    pub(super) palette: [u8; 768],
    pub(super) belt_offsets: [[i32; 2]; 17],
    pub(super) toolbar: [i32; 3],
}

impl Assets {
    pub(super) fn load(root: &Path, variant: Variant) -> Result<Self> {
        let directory = root.join(variant.directory());
        let image = load_le(&directory.join("MPLAY.EXE"))?;
        verify_executable(&image)?;
        let read = |name: &str| {
            let path = directory.join(name);
            fs::read(&path).map_err(|error| Error::io(path, error))
        };
        let program = Program::parse(&read(&format!("{}.TOK", variant.basename()))?)?;
        let layout = Layout::parse(
            &read(&format!("{}.LAY", variant.basename()))?,
            program.components.len(),
        )?;
        let resource = read("BITMAPS.RSC")?;
        let mut sprites = Vec::new();
        let general_offsets = read_bms(&directory.join("GENERAL.BMS"))?;
        let general_count = i32::try_from(general_offsets.len())
            .map_err(|_| Error::format("MPLAY general bitmap count overflow"))?;
        for offset in general_offsets {
            sprites.push(Sprite::at(&resource, offset)?);
        }
        sprites.push(Sprite {
            header: ImageHeader {
                width: 0,
                height: 0,
            },
            pixels: Vec::new(),
        });
        for offset in read_bms(&directory.join(format!("{}.BMS", variant.basename())))? {
            sprites.push(Sprite::at(&resource, offset)?);
        }
        let length = program
            .configuration
            .palette_name
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| Error::format("unterminated MPLAY palette filename"))?;
        let name = std::str::from_utf8(&program.configuration.palette_name[..length])
            .map_err(|_| Error::format("non-ASCII MPLAY palette filename"))?
            .to_ascii_uppercase();
        let palette = read(&name)?
            .try_into()
            .map_err(|_| Error::format("MPLAY palette must contain 768 bytes"))?;
        let Tables {
            belt_offsets,
            toolbar,
        } = Tables::read(&image)?;
        Ok(Self {
            program,
            layout,
            sprites,
            general_count,
            palette,
            belt_offsets,
            toolbar,
        })
    }
}

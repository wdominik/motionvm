//! Shipping resource loading, archive search order, and missing-file policy.

pub(crate) mod archive;
pub(crate) mod bitmap;
pub(crate) mod font;
pub(crate) mod le;
pub(crate) mod responses;
mod text;

use self::archive::load_catalog;
use self::bitmap::read_bms;
use self::le::load_le;
use crate::error::{Error, Result};
use motionvm_adgames_formats::archive::{Catalog, rsc_payload};
use motionvm_adgames_formats::font::Font;
use motionvm_adgames_formats::le::LeImage;
use motionvm_adgames_formats::sound_ini::SoundIni;
use std::fs;
use std::path::{Path, PathBuf};

/// All archives and the EXE image needed to run the game.
#[derive(Debug)]
pub struct GameData {
    pub(crate) root: PathBuf,
    pub(crate) exe: LeImage,
    texts: std::collections::BTreeMap<u32, String>,
    pub(crate) content: motionvm_adgames_formats::executable::content::Content,
    pub(crate) files: Catalog,
    pub(crate) files_rsc: Vec<u8>,
    pub(crate) dialogue: Catalog,
    pub(crate) dialogue_rsc: Vec<u8>,
    pub(crate) speech: Catalog,
    pub(crate) speech_rsc: Vec<u8>,
    pub(crate) circus_bms: Vec<u32>,
    pub(crate) bitmaps_rsc: Vec<u8>,
    pub(crate) fonts: [Font; 4],
    pub(crate) responses: responses::DefaultResponses,
    pub(crate) sound_ini: SoundIni,
}

impl GameData {
    /// Load shipping archives, executable tables, fonts, and optional sound configuration.
    pub fn load(root: &Path) -> Result<Self> {
        let exe_path = root.join("CRAZY.EXE");
        let exe = load_le(&exe_path)?;
        let texts = text::load(&exe)?;
        let content = motionvm_adgames_formats::executable::content::Content::read(&exe)
            .map_err(|error| Error::in_file(&exe_path, error))?;
        let responses = responses::DefaultResponses::load(&exe)
            .map_err(|error| Error::in_file(&exe_path, error))?;
        let files = load_catalog(&root.join("FILES.NDX"), &root.join("FILES.TOC"))?;
        let files_rsc =
            fs::read(root.join("FILES.RSC")).map_err(|e| Error::io(root.join("FILES.RSC"), e))?;
        let dialogue = load_catalog(&root.join("DIALOG.NDX"), &root.join("DIALOG.TOC"))?;
        let dialogue_rsc =
            fs::read(root.join("DIALOG.RSC")).map_err(|e| Error::io(root.join("DIALOG.RSC"), e))?;
        let speech = load_catalog(&root.join("SPEECH.NDX"), &root.join("SPEECH.TOC"))?;
        let speech_rsc =
            fs::read(root.join("SPEECH.RSC")).map_err(|e| Error::io(root.join("SPEECH.RSC"), e))?;
        let circus_bms = read_bms(&root.join("CIRCUS.BMS"))?;
        let bitmaps_rsc = fs::read(root.join("BITMAPS.RSC"))
            .map_err(|e| Error::io(root.join("BITMAPS.RSC"), e))?;
        let load_font = |name: &str| -> Result<Font> {
            let path = root.join(name);
            let bytes = fs::read(&path).map_err(|error| Error::io(&path, error))?;
            Font::parse(&bytes).map_err(|error| Error::in_file(&path, error))
        };
        let fonts = [
            load_font("CRAZY1.FNT")?,
            load_font("CRAZY2.FNT")?,
            load_font("CRAZY3.FNT")?,
            load_font("CRAZY4.FNT")?,
        ];
        let sound_ini = fs::read(root.join("SOUND.INI"))
            .ok()
            .and_then(|bytes| SoundIni::parse(&bytes).ok())
            .unwrap_or_default();
        Ok(Self {
            root: root.to_path_buf(),
            exe,
            texts,
            content,
            files,
            files_rsc,
            dialogue,
            dialogue_rsc,
            speech,
            speech_rsc,
            circus_bms,
            bitmaps_rsc,
            fonts,
            responses,
            sound_ini,
        })
    }

    /// Runtime text validated at load, selected by its callsite address.
    pub(crate) fn text(&self, address: u32) -> String {
        self.texts[&address].clone()
    }

    /// Payload from `FILES.RSC` by 8.3 name.
    pub(crate) fn files_bytes(&self, name: &str) -> Result<&[u8]> {
        let rec = self.files.find(name).ok_or_else(|| Error::missing(name))?;
        Ok(rsc_payload(&self.files_rsc, rec.offset)?)
    }

    /// VOC from DIALOGUE, else SPEECH, else FILES.
    pub(crate) fn voc_bytes(&self, name: &str) -> Result<&[u8]> {
        if let Some(rec) = self.dialogue.find(name) {
            return Ok(rsc_payload(&self.dialogue_rsc, rec.offset)?);
        }
        if let Some(rec) = self.speech.find(name) {
            return Ok(rsc_payload(&self.speech_rsc, rec.offset)?);
        }
        self.files_bytes(name)
    }

    pub(crate) fn circus_image(
        &self,
        index: usize,
    ) -> Result<motionvm_adgames_formats::bitmap::ImageRef<'_>> {
        let off = *self
            .circus_bms
            .get(index)
            .ok_or_else(|| Error::format(format!("CIRCUS.BMS index {index}")))?;
        Ok(motionvm_adgames_formats::bitmap::image_at(
            &self.bitmaps_rsc,
            off,
        )?)
    }
}

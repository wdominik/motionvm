//! SOUND.INI key parsing and default values from `0x40544`.

use crate::error::{Error, Result};

/// The two switches of `SOUND.INI` the game starts with, as `0x40544` reads
/// them. The driver sections, `[Midi]` and `[Digi]`, are not read here.
#[derive(Debug, Clone, Copy)]
pub struct SoundIni {
    /// `[Noise] Sound=`, the sound mode at `[0x68ED2]`: music plays at 2 and
    /// above, sound effects at anything but 0.
    pub sound: u32,
    /// `Speech=`, the speech mode at `[0x68ED6]`: 0 shows a line as text
    /// only, 1 speaks and shows it, 2 only speaks it.
    pub speech: u32,
}

impl Default for SoundIni {
    fn default() -> Self {
        // SETUP writes Sound=2 Speech=2; `0x1273C` plays music only at 2.
        Self {
            sound: 2,
            speech: 2,
        }
    }
}

impl SoundIni {
    /// Parses UTF-8 INI bytes with the key defaults and section policy.
    /// Invalid UTF-8 is an error; the engine owns the missing/unreadable-file fallback.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let text = std::str::from_utf8(bytes).map_err(|error| Error::format(error.to_string()))?;
        Ok(Self::parse_text(text))
    }

    fn parse_text(text: &str) -> Self {
        let mut out = Self::default();
        let mut section = "";
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if let Some(s) = line.strip_prefix('[') {
                if let Some(name) = s.split(']').next() {
                    section = name;
                }
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            if k.eq_ignore_ascii_case("Speech") {
                out.speech = v.parse().unwrap_or(1);
            }
            if section.eq_ignore_ascii_case("Noise") && k.eq_ignore_ascii_case("Sound") {
                // Stored as the INI integer. `0x1273C` plays XMI only if >= 2.
                out.sound = v.parse().unwrap_or(2);
            }
        }
        out
    }
}

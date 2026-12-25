//! Mix VOC samples and scheduled FM music into clamped interleaved stereo.
//!
//! VOC entry points: `0x128E4` / `0x17ADC`; the game's call sites own sound
//! gating.

use motionvm_adgames_formats::gtl::{FmTables, Gtl};
use motionvm_adgames_formats::voc::VocSample;
use motionvm_adgames_formats::xmi::XmiSong;
use std::sync::{Arc, Mutex};

use super::xmi_player::PlayingXmi;

struct PlayingVoc {
    pcm: Vec<u8>,
    rate: u32,
    pos: f64,
}

/// The one digital channel and the FM music, mixed at one rate. The game
/// starts and stops what plays, and the front door renders it; gating on
/// `[0x68ED2]`/`[0x68ED6]` happens at the program's call sites, so the mixer
/// plays what it is given.
pub struct Mixer {
    pub(crate) sample_rate: u32,
    voc: Option<PlayingVoc>,
    music: Option<PlayingXmi>,
    pub(crate) music_enabled: bool,
    pub(crate) speech_enabled: bool,
    /// `sample.ad` GTL + driver tables; `None` until loaded.
    pub(crate) fm_setup: Option<(Gtl, FmTables)>,
    /// Why the FM driver could not be set up, when it could not.
    pub(crate) music_off: Option<String>,
    /// Whether the music and the samples reach the output. Both run on
    /// either way: the game waits for a voice to end.
    heard: (bool, bool),
}

impl Mixer {
    /// A silent mixer rendering interleaved stereo at `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            voc: None,
            music: None,
            music_enabled: true,
            speech_enabled: true,
            fm_setup: None,
            music_off: None,
            heard: (true, true),
        }
    }

    /// Why the game plays without music, when the FM driver's files are
    /// missing or do not read; the sounds and voices play regardless.
    pub fn music_off(&self) -> Option<&str> {
        self.music_off.as_deref()
    }

    /// Says whether the music is heard, and whether the sounds and voices
    /// are. What is not heard still plays, and ends when it would.
    pub fn set_heard(&mut self, music: bool, voc: bool) {
        self.heard = (music, voc);
    }

    pub(crate) fn play_voc(&mut self, sample: VocSample) {
        self.voc = Some(PlayingVoc {
            rate: sample.rate,
            pcm: sample.pcm,
            pos: 0.0,
        });
    }

    pub(crate) fn stop_voc(&mut self) {
        self.voc = None;
    }

    pub(crate) fn voc_playing(&self) -> bool {
        self.voc
            .as_ref()
            .map(|v| (super::num::sample_index(v.pos)) < v.pcm.len())
            .unwrap_or(false)
    }

    pub(crate) fn play_xmi(&mut self, song: XmiSong) {
        if !self.music_enabled {
            self.stop_xmi();
            return;
        }
        if let Some(music) = self.music.as_mut() {
            music.replace_song(song);
            return;
        }
        let Some((bank, tables)) = self.fm_setup.clone() else {
            return;
        };
        self.music = Some(PlayingXmi::new(song, bank, tables));
    }

    pub(crate) fn stop_xmi(&mut self) {
        if let Some(music) = self.music.as_mut() {
            music.stop();
        }
    }

    #[cfg(test)]
    pub(crate) fn music_playing(&self) -> bool {
        self.music.as_ref().is_some_and(PlayingXmi::is_playing)
    }

    /// Test hooks: register logging on the running track's FM model.
    #[cfg(test)]
    pub(crate) fn enable_fm_log(&mut self) {
        if let Some(m) = self.music.as_mut() {
            m.fm.log = Some(Vec::new());
        }
    }

    #[cfg(test)]
    pub(crate) fn take_fm_log(&mut self) -> Vec<(u16, u8)> {
        self.music
            .as_mut()
            .and_then(|m| m.fm.log.replace(Vec::new()))
            .unwrap_or_default()
    }

    /// Consume source audio into clamped interleaved stereo samples.
    pub fn fill(&mut self, out: &mut [f32]) {
        let sr = f64::from(self.sample_rate);
        for frame in out.chunks_mut(2) {
            let mut s = 0.0f32;
            if let Some(v) = self.voc.as_mut() {
                let i = super::num::sample_index(v.pos);
                if i < v.pcm.len() {
                    if self.heard.1 {
                        s += (f32::from(v.pcm[i]) - 128.0) / 128.0;
                    }
                    v.pos += f64::from(v.rate) / sr;
                } else {
                    self.voc = None;
                }
            }
            if let Some(m) = self.music.as_mut() {
                let mut unheard = 0.0;
                let out = if self.heard.0 { &mut s } else { &mut unheard };
                m.mix_sample(sr, out);
            }
            let s = s.clamp(-1.0, 1.0);
            if frame.len() == 2 {
                frame[0] = s;
                frame[1] = s;
            }
        }
    }
}

/// The mixer, shared between the game and the front door that renders it.
pub type SharedMixer = Arc<Mutex<Mixer>>;

#[cfg(test)]
#[path = "mixer_tests.rs"]
mod mixer_tests;

impl std::fmt::Debug for Mixer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Mixer")
            .field("sample_rate", &self.sample_rate)
            .field("voc_playing", &self.voc_playing())
            .field("music_loaded", &self.music.is_some())
            .field("music_enabled", &self.music_enabled)
            .field("speech_enabled", &self.speech_enabled)
            .field("fm_configured", &self.fm_setup.is_some())
            .finish_non_exhaustive()
    }
}

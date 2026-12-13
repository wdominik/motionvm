//! Intro progression, subtitles, and speech helpers.

use super::{Continuation, Game};
use crate::error::Result;
use crate::flags;
use crate::intro;
use crate::timing::signed_tick_before;
use motionvm_adgames_formats::voc::VocSample;

impl Game {
    /// `0x3E0DB` (Esc) / skip click / end: hide objects `0x1E..=0x41`.
    pub(super) fn hide_intro_sprites(&mut self) {
        for id in 0x1E..=0x41 {
            self.scene.hide_object(id);
        }
    }

    /// Wait tail `0x3DE16`, run once per tick during the intro.
    pub(super) fn intro_wait_done(&mut self) -> bool {
        // Speech shortcut: queued line done in speech-only mode → 10 ticks.
        if self.boot.intro.pending_line
            && self.flags[flags::SPEECH_MODE] == 2
            && intro::speech_shortcut_case(self.boot.intro.case)
        {
            let voc = self.mixer.lock().map(|m| m.voc_playing()).unwrap_or(false);
            if !voc {
                self.boot.intro.pending_line = false;
                self.boot.intro.deadline = self.clock.ticks.wrapping_add(0x0A);
            }
        }
        match self.boot.intro.wait_kind {
            0x63 => signed_tick_before(self.boot.intro.deadline, self.clock.ticks),
            0x6F => {
                // `0x3DEA7..0x3DEAD` returns before the auxiliary branch
                // when the primary wait has already expired.
                if signed_tick_before(self.boot.intro.deadline, self.clock.ticks) {
                    return true;
                }
                // Easter-egg aux timer: hide obj 0x24 + `BOIN17A.VOC`.
                if self.boot.intro.easter_egg_deadline != 0
                    && signed_tick_before(self.boot.intro.easter_egg_deadline, self.clock.ticks)
                {
                    self.boot.intro.easter_egg_deadline = 0;
                    self.scene.hide_object(0x24);
                    self.play_sample("boin17a.voc");
                }
                false
            }
            threshold => {
                let id = usize::try_from(self.boot.intro.wait_sprite).ok();
                let fr = i32::from(
                    id.and_then(|id| self.scene.frame.get(id))
                        .copied()
                        .unwrap_or(0),
                );
                fr >= threshold
            }
        }
    }

    pub(super) fn intro_advance(&mut self) -> Result<()> {
        if self.boot.intro.case + 1 >= intro::N_CASES {
            return self.intro_finish();
        }
        let case = self.boot.intro.case + 1;
        intro::run_case(self, case)?;
        Ok(())
    }

    /// `esi >= 0x38` epilogue: clear line channels, hide sprites, fade out.
    fn intro_finish(&mut self) -> Result<()> {
        self.play_line("", "");
        for ch in 0..3 {
            self.subtitles.channel_clear(ch);
        }
        self.hide_intro_sprites();
        self.fade_out_then(Continuation::IntroFinished);
        Ok(())
    }

    /// Intro click (`0x3DF5F`): slot 2 skips the case, slots 0/1 are the
    /// bomb-scene easter eggs (only enabled during case 12).
    pub(super) fn intro_click(&mut self) -> Result<()> {
        match self.hit_test() {
            2 => {
                self.hide_intro_sprites();
                for ch in 0..3 {
                    self.subtitles.channel_clear(ch);
                }
                self.intro_advance()?;
            }
            0 => {
                self.boot.intro.deadline = self.clock.ticks.wrapping_add(0x12C);
                self.boot.intro.easter_egg_deadline = self.clock.ticks.wrapping_add(0x64);
                self.scene.show_object(0x24);
                self.subtitles
                    .intro_egg_text(&self.data.text(0xA358C), 0x5A, 0x64, 0xDC);
                self.play_sfx(1);
            }
            1 => {
                self.boot.intro.deadline = self.clock.ticks.wrapping_add(0x12C);
                self.boot.intro.easter_egg_deadline = self.clock.ticks.wrapping_add(0x64);
                self.scene.show_object(0x24);
                self.subtitles
                    .intro_egg_text(&self.data.text(0xA35AC), 0x64, 0x5F, 0xD2);
                self.play_sfx(1);
            }
            _ => {}
        }
        Ok(())
    }

    /// `0x127D0(voc)`: speech-gated playback and shared voice/deadline writes.
    pub(crate) fn play_dialogue_sample(&mut self, voc: &str) {
        if let Ok(mut m) = self.mixer.lock() {
            m.stop_voc();
        }
        if flags::dword(&self.flags, flags::SPEECH_MODE) == 0 {
            return; // The disabled branch preserves status/deadlines.
        }
        let sample = self
            .data
            .voc_bytes(voc)
            .ok()
            .and_then(|bytes| VocSample::parse(bytes).ok());
        self.dialogue.voc_started = u32::from(if let Some(sample) = sample {
            self.mixer
                .lock()
                .map(|mut mixer| {
                    mixer.play_voc(sample);
                    true
                })
                .unwrap_or(false)
        } else {
            false
        });
        if self.dialogue.voc_started == 0 {
            self.dialogue.line_deadline = self.clock.ticks.wrapping_add(0x19);
            self.dialogue.mouth_deadline = 0x19; // Literal at `0x1282E`.
        }
    }

    /// `0x12840`: shared sample-only playback for narration and room sequences.
    pub(crate) fn play_narration_sample(&self, voc: &str) {
        self.play_enabled_sample(voc);
    }
}

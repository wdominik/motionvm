//! Audio loading, default responses, and scheduled scene setup.

use super::Game;
use crate::dialogue;
use crate::error::{Error, Result};
use crate::flags;
use motionvm_adgames_formats::voc::VocSample;
use motionvm_adgames_formats::xmi::XmiSong;

impl Game {
    pub(super) fn play_voc_named(&self, name: &str) {
        let Ok(bytes) = self.data.voc_bytes(name) else {
            return;
        };
        let Ok(sample) = VocSample::parse(bytes) else {
            return;
        };
        if let Ok(mut m) = self.mixer.lock() {
            m.stop_voc();
            m.play_voc(sample);
        }
    }

    pub(crate) fn play_xmi_named(&self, name: &str) {
        // `0x12745..0x1277F`: release the previous sequence before checking
        // the sound mode or loading the replacement. Voice playback survives.
        if let Ok(mut mixer) = self.mixer.lock() {
            mixer.stop_xmi();
        }
        if flags::signed(&self.flags, flags::SOUND_MODE) < 2 {
            return;
        }
        let Ok(bytes) = self.data.files_bytes(name) else {
            return;
        };
        let Ok(song) = XmiSong::parse(bytes) else {
            return;
        };
        if let Ok(mut m) = self.mixer.lock() {
            m.play_xmi(song);
        }
    }

    /// `0x17A60`: room handlers own the exact position of this call.
    pub(crate) fn play_location_music(&self) {
        if let Some(name) = self.data.content.music.get(self.scene.location_index()) {
            self.play_xmi_named(name);
        }
    }

    pub(crate) fn default_talk(&mut self) {
        // `0x193D4..0x193ED`: DOS time byte 3, zero-extended and divided by ten.
        let time = self.clock.dos_clock.read(self.clock.elapsed_units);
        let response = self.data.responses.talk[usize::from(time.centisecond / 10)].clone();
        self.play_line(&response.voice, &response.text);
    }

    pub(crate) fn default_use(&mut self) {
        // `0x1942C..0x19445` performs its own DOS time read.
        let time = self.clock.dos_clock.read(self.clock.elapsed_units);
        let response = self.data.responses.use_failure[usize::from(time.centisecond / 10)].clone();
        self.play_line(&response.voice, &response.text);
    }

    /// `0x13E78(id)`: an item's scene, scenes 7 and 8 with their own scripts
    /// and setup.
    pub(crate) fn use_item(&mut self, item: i32) {
        self.start_item(crate::num::unsigned_dword(item));
    }

    /// Shared DWORD `D[0x68F84]`; raw room writes and this accessor must agree.
    pub(crate) fn scheduled_scene(&self) -> u32 {
        flags::dword(&self.flags, flags::SCHEDULED_SCENE)
    }

    pub(crate) fn set_scheduled_scene(&mut self, scene: u32) {
        flags::set_dword(&mut self.flags, flags::SCHEDULED_SCENE, scene);
    }

    /// `0x170E8`: restore the room's default actor and start the scheduled
    /// helper scene. Room frames own the deadline and later helper cleanup.
    pub(crate) fn start_scheduled_helper_scene(&mut self) -> Result<()> {
        if dialogue::item_setup(self.scheduled_scene()).is_none()
            || dialogue::dialogue_def(self.scheduled_scene(), self.actors.player_object_base)
                .is_none()
        {
            return Err(Error::missing(format!(
                "scheduled helper scene {:#x} at 0x170E8",
                self.scheduled_scene()
            )));
        }
        let room = self.scene.location_index();
        if let Some(walk) = self.actors.walk.get(room).copied() {
            self.scene.hide_object(walk.cur_actor);
            self.actors.walk[room].cur_actor = walk.actor;
            self.scene.show_object(walk.actor);
        }
        self.flags[flags::HELPER_CLEANUP] = 1;
        self.flags[flags::NARROW_DIALOGUE] = 1;
        self.play_sfx(0x0C);
        self.start_item(self.scheduled_scene());
        Ok(())
    }
}

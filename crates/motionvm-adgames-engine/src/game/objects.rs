//! Flags, objects, hotspots, palette, and channel helpers.

use super::Game;
use crate::flags;
use crate::subtitles;
use motionvm_adgames_formats::palette::VGA_BYTES;

/// Room tables: hotspots `0x550F0`, sprite types `0x55EB8`, objects `0x7D29C`.
/// Overlay resources: polygons `0x50322`, cursors `0x826D4`, palettes `0x50010`.
/// `0x11DD0`/`0x18590` consume these layouts from `crate::overlay`.
pub(crate) struct SceneObjects {
    pub(crate) overlay: crate::overlay::Overlay,
    /// `[0x6971C]`: current location number.
    pub(crate) location: u32,
    pub(crate) hotspots: Vec<[crate::overlay::Hotspot; crate::overlay::SLOTS]>,
    pub(crate) types: Vec<crate::overlay::SpriteType>,
    pub(crate) objects: Vec<[crate::overlay::LocObject; crate::overlay::OBJ_PER_LOC]>,
    pub(crate) frame: [u16; 110],
    /// `[0x6972C]` last tick that ran `0x18590` (even-masked compare).
    pub(crate) last_animation_tick: u32,
}

impl Game {
    pub(crate) fn flag(&self, off: usize) -> bool {
        self.flags.get(off).copied().unwrap_or(0) != 0
    }

    pub(crate) fn flag_set(&mut self, off: usize, v: bool) {
        if let Some(b) = self.flags.get_mut(off) {
            *b = u8::from(v);
        }
    }

    /// `0x42AF4`: 12-byte FILES name → 768-byte VGA palette at the DAC.
    pub(crate) fn apply_palette_file(&mut self, name: &str) {
        let Ok(bytes) = self.data.files_bytes(name) else {
            return;
        };
        if bytes.len() < VGA_BYTES {
            return;
        }
        for (d, s) in self
            .presentation
            .palette
            .iter_mut()
            .zip(bytes.iter().take(VGA_BYTES))
        {
            *d = s & 0x3F;
        }
    }

    /// `PlayLine` `0x128E4(eax=text, edx=voc_name)`.
    ///
    /// `[0x68ED6] < 2`: subtitle into channel 0 — seed 0x55, box x 10 / y 0x19 /
    /// wrap 0x12B (register carry-over into `0x40EF0`), centered.
    /// Nonempty voc → `0x12840`: stop the running sample, play if
    /// `[0x68ED6] != 0`.
    pub(crate) fn play_line(&mut self, voc: &str, text: &str) {
        let mode = flags::signed(&self.flags, flags::SPEECH_MODE);
        if mode < 2 {
            let c = &mut self.subtitles.channels[subtitles::NARRATION];
            c.seed = 0x55;
            c.x = 10;
            c.y = 0x19;
            c.wrap = 0x12B;
            c.centered = 1;
            self.subtitles.channel_text(subtitles::NARRATION, text);
        }
        if !voc.is_empty() {
            if let Ok(mut m) = self.mixer.lock() {
                m.stop_voc();
            }
            if mode != 0 {
                self.play_voc_named(voc);
            }
        }
    }

    /// `0x12888` / inline intro pattern: stop the sample, play if `[0x68ED2]`.
    pub(crate) fn play_sample(&self, voc: &str) {
        if let Ok(mut m) = self.mixer.lock() {
            m.stop_voc();
        }
        if flags::dword(&self.flags, flags::SOUND_MODE) != 0 {
            self.play_voc_named(voc);
        }
    }

    /// `0x195F4` / `0x19760` pattern: skip when a sample is still playing
    /// (`0x43F96(handle) == 2`), so footsteps never cut speech.
    pub(crate) fn play_sample_if_free(&self, voc: &str) {
        let busy = self.mixer.lock().map(|m| m.voc_playing()).unwrap_or(false);
        if busy {
            return;
        }
        self.play_sample(voc);
    }

    pub(crate) fn play_sfx(&self, index: u32) {
        // `0x17ADC`: `[0x68ED2]`-gated, skipped while a sample is playing.
        if let Some(name) = self.data.content.sounds.get(crate::num::wide(index)) {
            let name = name.to_string();
            self.play_sample_if_free(&name);
        }
    }
}

impl SceneObjects {
    pub(super) fn new(
        overlay: crate::overlay::Overlay,
        hotspots: Vec<[crate::overlay::Hotspot; crate::overlay::SLOTS]>,
        types: Vec<crate::overlay::SpriteType>,
        objects: Vec<[crate::overlay::LocObject; crate::overlay::OBJ_PER_LOC]>,
    ) -> Self {
        Self {
            overlay,
            location: 0,
            hotspots,
            types,
            objects,
            frame: [0; 110],
            last_animation_tick: 0,
        }
    }

    /// Index the room tables with the location DWORD at `[0x6971C]`.
    pub(crate) fn location_index(&self) -> usize {
        crate::num::wide(self.location)
    }

    pub(crate) fn hide_object(&mut self, id: i32) {
        let loc = self.location_index();
        if let Some(row) = self.objects.get_mut(loc)
            && let Some(o) = usize::try_from(id)
                .ok()
                .and_then(|index| row.get_mut(index))
        {
            o.drawn = 0;
        }
    }

    pub(crate) fn show_object(&mut self, id: i32) {
        // `0x13320`: `type <= 0` returns without setting drawn. Type is never
        // replaced with the object id (loc 48 object 29 is type 818).
        let Ok(id) = usize::try_from(id) else {
            return;
        };
        let loc = self.location_index();
        let typ = self
            .objects
            .get(loc)
            .and_then(|r| r.get(id))
            .map(|o| o.typ)
            .unwrap_or(-1);
        if typ <= 0 {
            return;
        }
        if let Some(row) = self.objects.get_mut(loc)
            && let Some(o) = row.get_mut(id)
        {
            // `0x13355`: already-drawn objects keep their animation frame.
            if o.drawn == 0
                && let Some(f) = self.frame.get_mut(id)
            {
                *f = 0;
            }
            o.drawn = 1;
        }
    }

    pub(crate) fn object_drawn(&self, id: i32) -> bool {
        let loc = self.location_index();
        self.objects
            .get(loc)
            .and_then(|r| usize::try_from(id).ok().and_then(|index| r.get(index)))
            .map(|o| o.drawn == 1 && o.typ > 0)
            .unwrap_or(false)
    }

    pub(crate) fn drawn_ids(&self) -> Vec<i32> {
        (0..110).filter(|&id| self.object_drawn(id)).collect()
    }

    /// `0x17B60(id, x, y)`: write (x,y) into the object's **type** slots until
    /// slot x == -1. Does **not** set drawn.
    pub(crate) fn place_xy(&mut self, id: i32, x: i32, y: i32) {
        let loc = self.location_index();
        let typ = self
            .objects
            .get(loc)
            .and_then(|r| usize::try_from(id).ok().and_then(|index| r.get(index)))
            .map(|o| o.typ)
            .unwrap_or(-1);
        if typ < 0 {
            return;
        }
        if let Some(ty) = usize::try_from(typ)
            .ok()
            .and_then(|index| self.types.get_mut(index))
        {
            for slot in &mut ty.slots {
                if slot.1 == -1 {
                    break;
                }
                slot.1 = crate::num::wrap_i16(x);
                slot.2 = crate::num::wrap_i16(y);
            }
        }
    }

    pub(crate) fn enable_slot(&mut self, slot: usize) {
        let loc = self.location_index();
        if let Some(row) = self.hotspots.get_mut(loc)
            && let Some(h) = row.get_mut(slot)
        {
            h.enabled = 1;
        }
    }

    pub(crate) fn disable_slot(&mut self, slot: usize) {
        let loc = self.location_index();
        if let Some(row) = self.hotspots.get_mut(loc)
            && let Some(h) = row.get_mut(slot)
        {
            h.enabled = 0;
        }
    }

    /// Raw drawn write (`0x16DD0` writes the field directly, bypassing the
    /// `0x13320` type check).
    pub(super) fn set_object_drawn(&mut self, id: i32, v: i16) {
        let loc = self.location_index();
        if let Some(row) = self.objects.get_mut(loc)
            && let Some(o) = usize::try_from(id)
                .ok()
                .and_then(|index| row.get_mut(index))
        {
            o.drawn = v;
        }
    }
}

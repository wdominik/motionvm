//! Chapter transitions, room entry, and walking.

use super::state::Pending as _;
use super::{BlockStage, BlockingCall, CallerStage, ChapterCall, Continuation, Game, LoopOwner};
use crate::error::{Error, Result};
use crate::flags;
use crate::items;
use crate::locations;
use crate::timing::{FadeRamp, signed_tick_at_or_before};

/// Walking records at `0x82960` (stride `0x1A`), protagonists, and deadlines.
/// Room entry `0x11FA0`, arrival `0x1953C`, and actor swap `0x17C48` keep
/// the original zero-sentinel and signed comparison rules for absolute ticks.
pub(crate) struct Actors {
    /// `D[69102]`: selected protagonist object base (Frank 0, Jenny 0x24).
    pub(crate) player_object_base: i32,
    /// `D[69106]`: object base of the unselected protagonist.
    pub(crate) other_player_object_base: i32,
    pub(crate) walk: Vec<crate::overlay::WalkRec>,
    /// `[0x69772]` walk destination while `[0x697C2]` runs.
    pub(crate) walk_destination: Option<u32>,
    /// `[0x697C2]` room-change tick.
    pub(crate) walk_deadline: u32,
    /// `[0x697BE]` arrive-pose tick (`0x1953C`).
    pub(crate) arrival_deadline: u32,
    /// `[0x697AE]` actor-swap tick (`0x17C48`).
    pub(crate) actor_swap_deadline: u32,
    /// `[0x68EEE]` actor for the swap timer.
    pub(crate) swap_actor: i32,
    /// `[0x697B6]` idle-cycle tick.
    pub(crate) idle_deadline: u32,
    /// `[0x6976C]` idle-cycle index 0..4.
    pub(crate) idle_step: u8,
    /// `[0x69776]` companion placed by the next walk-in.
    pub(crate) companion: i32,
    /// `D[0x697AA]`: companion departure; cleared by room loader `0x11FA9`.
    pub(crate) companion_departure_deadline: u32,
    /// `D[0x697BA]`: street companion deadline. No known code in the program reads it.
    pub(crate) companion_idle_deadline: u32,
}

impl Game {
    /// `0x3E2C0(chapter, destination)`: movement animation, chapter card,
    /// and return to the suspended room caller after the destination fade.
    pub(crate) fn start_chapter_transition(
        &mut self,
        chapter: u32,
        destination: u32,
    ) -> Result<()> {
        if self.modals.chapter.is_some() {
            return Err(Error::missing("nested chapter transition"));
        }
        self.modals.chapter = Some(ChapterCall {
            animation: crate::chapter::State::new(chapter, self.clock.ticks),
            card: None,
            return_location: destination,
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
        });
        self.subtitles.channel_ticks = self.clock.ticks;
        self.flags[flags::CHAPTER] = crate::num::low_byte(crate::num::signed_dword(chapter));
        self.items.cursors[items::SEQUENCE_CURSOR] = 1;
        self.input.cursor = 0x54;
        self.play_xmi_named("ZOFF11.XMI");
        self.enter_location_then(48, Continuation::ChapterPalette)
    }

    pub(super) fn start_chapter_card(&mut self) -> Result<()> {
        let state = crate::chapter_card::State::begin(self);
        self.modals.chapter.as_mut().pending("chapter caller")?.card = Some(state);
        self.compose_intro()?;
        self.caller.stage = CallerStage::Publish(LoopOwner::ChapterCardPrelude);
        Ok(())
    }

    /// `0x11FA0(dest)`: zero walk-state timers, clear subtitle channels 0..2,
    /// dispatch the handler with cursor −1, zero frames, load the plate
    /// (`0x11920` tail reads `CIRCUS.BMS[palette_id]` into `[0x69728]`),
    /// then apply the location palette (`0x42AF4`).
    pub(crate) fn enter_location(&mut self, loc: u32) -> Result<()> {
        self.enter_location_then(loc, Continuation::None)
    }

    pub(crate) fn enter_location_then(
        &mut self,
        loc: u32,
        continuation: Continuation,
    ) -> Result<()> {
        if !self.caller.running_cpu {
            // Public/debug calls replace an outstanding ordinary wait.
            self.caller.stage = CallerStage::LoopHead;
        }
        self.room.rental.blink_deadline = 0; // [0x697DA], cleared by 0x11FB3
        self.actors.idle_deadline = 0; // in the `0x11FA0` zero block ([0x697B6])
        self.room.scene_deadline = 0; // [0x697E6], distinct from persistent scheduled_scene_deadline
        self.room.room_transition_deadline = 0; // [0x697E2]
        self.room.viktor_deadline = 0; // [0x697DE], `0x11FC7`
        self.actors.companion_departure_deadline = 0; // [0x697AA], `0x11FA9`
        self.actors.companion_idle_deadline = 0; // [0x697BA], `0x12035`
        self.room.deadlines = [0; 9]; // `[0x6977A]..[0x6979A]`
        self.scene.location = loc;
        self.flags[flags::ROOM_ENTRY_ACTIVE] = 1; // `0x12055`: room loading bypasses player inventory hits.
        for ch in 0..3 {
            self.subtitles.channel_clear(ch);
        }
        locations::dispatch(self, -1, -1)?;
        self.scene.frame.fill(0); // `0x11920` zeros `[0x6962C]`
        let old_palette = self.presentation.palette;
        let location = crate::num::wide(loc);
        if let Some((pal_id, pal_name)) = self.scene.overlay.palettes.get(location).cloned() {
            let bms = usize::from(pal_id.saturating_sub(1));
            if let Ok(img) = self.data.circus_image(bms) {
                let n = img.pixels.len().min(self.presentation.background.len());
                self.presentation.background[..n].copy_from_slice(&img.pixels[..n]);
            }
            if self.flags[flags::CHAPTER_TRANSITION_ACTIVE] == 0 {
                self.apply_palette_file(&pal_name);
            }
        }
        // `0x120EC..0x1211D`: any nonzero D[68FA0] overrides the room's
        // palette with D[49960] before `0x42AF4` and fade-in `0x11528`.
        if self.flags[flags::CHAPTER_TRANSITION_ACTIVE] != 0 {
            let name = self.data.exe.data_disp_string(0x49960)?;
            self.apply_palette_file(&name);
        }
        let new_palette = self.presentation.palette;
        self.presentation.palette = old_palette;
        self.presentation.fade_target = 0;
        self.caller.blocking = Some(BlockingCall {
            stage: BlockStage::RoomOut,
            ramp: FadeRamp::new(false),
            palette: Some(Box::new(new_palette)),
            continuation,
        });
        Ok(())
    }

    /// `0x19458` walk-in, called from a handler's enter path.
    pub(crate) fn walk_in(&mut self) {
        let loc = self.scene.location_index();
        if loc >= self.actors.walk.len() {
            return;
        }
        let w = self.actors.walk[loc];
        self.scene.hide_object(w.cur_actor);
        let actor = if self.actors.companion != 0 {
            let a = self.actors.companion;
            self.actors.companion = 0;
            self.actors.walk_deadline = 0; // `0x194A4`: `[0x697C2] = 0`.
            self.actors.walk_destination = None;
            a
        } else {
            w.actor
        };
        self.scene.place_xy(actor, w.x, w.y);
        if let Some(rec) = self.actors.walk.get_mut(loc) {
            rec.cur_actor = actor;
            rec.cur_x = w.x;
            rec.cur_y = w.y;
        }
        self.place_player_parts(w.x, w.y); // `0x19B1C`
        self.scene.show_object(actor); // `0x13320`
        self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x96);
    }

    /// `0x19B1C(x, y)`: place the nine player-part objects via `0x17B60`.
    pub(crate) fn place_player_parts(&mut self, x: i32, y: i32) {
        for off in [0xB, 2, 6, 0x17, 0x18, 1, 5, 0x15, 0x16] {
            self.scene
                .place_xy(self.actors.player_object_base + off, x, y);
        }
    }

    /// `0x195F4(eax=dest_location, edx=side)`.
    pub(crate) fn walk_to(&mut self, dest: u32, side: i32) {
        let loc = self.scene.location_index();
        let Some(w) = self.actors.walk.get(loc).copied() else {
            return;
        };
        // Facing: `cur_x + 0x32 >= mouse_x` → `+0x11`, else `+0x12`.
        let facing = self.actors.player_object_base
            + if w.cur_x + 0x32 >= self.input.mouse_x {
                0x11
            } else {
                0x12
            };
        self.scene.place_xy(facing, w.cur_x, w.cur_y);
        self.scene.hide_object(w.cur_actor);
        if let Some(rec) = self.actors.walk.get_mut(loc) {
            rec.cur_actor = facing;
        }
        if let Some(f) = usize::try_from(facing)
            .ok()
            .and_then(|index| self.scene.frame.get_mut(index))
        {
            *f = 0;
        }
        self.scene.show_object(facing);
        // Walk VOC via the `[0x68ED2]`-gated sample path (`0x41E4C`).
        let voc = if self.actors.player_object_base == 0 {
            "frank.voc"
        } else {
            "jenny.voc"
        };
        self.play_sample_if_free(voc);
        if side == 2 {
            self.actors.companion = self.actors.player_object_base + 0x14;
        } else if side == 1 {
            self.actors.companion = self.actors.player_object_base + 0x13;
        }
        self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x82);
        self.actors.walk_destination = Some(dest);
        self.actors.walk_deadline = self.clock.ticks.wrapping_add(0x23);
    }

    /// `0x19760` walk timers; `0x18590` calls it unless location is 45/47/48.
    pub(super) fn walk_timers(&mut self) -> Result<()> {
        // `[0x697C2]` room change.
        if let Some(dest) = self.actors.walk_destination
            && self.actors.walk_deadline != 0
            && signed_tick_at_or_before(self.actors.walk_deadline, self.clock.ticks)
        {
            self.actors.walk_deadline = 0; // `0x197AE`, before hiding the actor or loading a room.
            self.actors.walk_destination = None;
            let loc = self.scene.location_index();
            if let Some(w) = self.actors.walk.get(loc).copied() {
                self.scene.hide_object(w.cur_actor);
            }
            self.enter_location_then(dest, Continuation::Walk)?;
            return Ok(());
        }
        self.walk_timers_after_entry()
    }

    pub(super) fn walk_timers_after_entry(&mut self) -> Result<()> {
        // `[0x697BE]` arrive pose (`0x1953C` armed).
        if self.actors.arrival_deadline != 0
            && signed_tick_at_or_before(self.actors.arrival_deadline, self.clock.ticks)
        {
            let loc = self.scene.location_index();
            if let Some(w) = self.actors.walk.get(loc).copied() {
                self.scene
                    .place_xy(self.actors.player_object_base + 0x13, w.cur_x, w.cur_y);
                self.scene.hide_object(w.cur_actor);
                self.place_player_parts(w.cur_x, w.cur_y);
                let id = self.actors.player_object_base + 0x13;
                if let Some(f) = usize::try_from(id)
                    .ok()
                    .and_then(|index| self.scene.frame.get_mut(index))
                {
                    *f = 0;
                }
                self.scene.show_object(id);
                if let Some(rec) = self.actors.walk.get_mut(loc) {
                    rec.cur_actor = id;
                }
            }
            self.actors.arrival_deadline = 0;
        }
        // `[0x697AE]` swap to `[0x68EEE]` (armed by `0x17C48`).
        if self.actors.actor_swap_deadline != 0
            && signed_tick_at_or_before(self.actors.actor_swap_deadline, self.clock.ticks)
        {
            let loc = self.scene.location_index();
            if let Some(w) = self.actors.walk.get(loc).copied() {
                self.scene.hide_object(w.cur_actor);
            }
            let id = self.actors.swap_actor;
            if let Some(f) = usize::try_from(id)
                .ok()
                .and_then(|index| self.scene.frame.get_mut(index))
            {
                *f = 0;
            }
            self.scene.show_object(id);
            if let Some(rec) = self.actors.walk.get_mut(loc) {
                rec.cur_actor = id;
            }
            self.actors.actor_swap_deadline = 0;
            self.actors.swap_actor = 0;
            self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x1E);
        }
        // `[0x697B6]` idle cycle every 0x96 ticks.
        if self.actors.idle_deadline != 0
            && signed_tick_at_or_before(self.actors.idle_deadline, self.clock.ticks)
        {
            self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x96);
            let loc = self.scene.location_index();
            if let Some(w) = self.actors.walk.get(loc).copied() {
                self.scene.hide_object(w.cur_actor);
                let table = if w.selector == 2 {
                    &self.data.content.idle_a
                } else {
                    &self.data.content.idle_b
                };
                let step = table[usize::from(self.actors.idle_step) % 5];
                if self.actors.idle_step == 2 {
                    self.play_sample_if_free("updown2.voc");
                }
                self.actors.idle_step = (self.actors.idle_step + 1) % 5;
                let id = self.actors.player_object_base + step;
                if let Some(f) = usize::try_from(id)
                    .ok()
                    .and_then(|index| self.scene.frame.get_mut(index))
                {
                    *f = 0;
                }
                self.scene.show_object(id);
                if let Some(rec) = self.actors.walk.get_mut(loc) {
                    rec.cur_actor = id;
                }
            }
        }
        // Location-0 scenery cycle `[0x697B2]` (no zero check).
        if self.scene.location == 0
            && signed_tick_at_or_before(self.room.bank_scenery_deadline, self.clock.ticks)
        {
            for id in 0x56..=0x5B {
                self.scene.hide_object(id);
            }
            let id =
                0x50 + self.data.content.bank_scenery[usize::from(self.room.bank_scenery_step) % 6];
            self.room.bank_scenery_step = (self.room.bank_scenery_step + 1) % 6;
            self.room.bank_scenery_deadline = self.clock.ticks.wrapping_add(0x50);
            self.scene.show_object(id);
        }
        Ok(())
    }
}

impl Actors {
    pub(super) fn new(walk: Vec<crate::overlay::WalkRec>) -> Self {
        Self {
            player_object_base: 0,
            other_player_object_base: 0x24,
            walk,
            walk_destination: None,
            walk_deadline: 0,
            arrival_deadline: 0,
            actor_swap_deadline: 0,
            swap_actor: 0,
            idle_deadline: 0,
            idle_step: 0,
            companion: 0,
            companion_departure_deadline: 0,
            companion_idle_deadline: 0,
        }
    }

    /// Index a protagonist-relative object using the signed base at `D[69102]`.
    pub(crate) fn player_object_index(&self, offset: i32) -> usize {
        crate::num::index(self.player_object_base + offset)
    }

    /// `0x17BC8` busy: any of `[0x697BE]`, `[0x697C2]`, `[0x697AE]` armed.
    pub(crate) fn busy(&self) -> bool {
        self.walk_deadline != 0 || self.arrival_deadline != 0 || self.actor_swap_deadline != 0
    }
}

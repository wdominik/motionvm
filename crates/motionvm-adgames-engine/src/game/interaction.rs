//! Hit testing, cursor pickup, inventory, endings, and modal flows.

use super::state::Pending as _;
use super::{
    CallerStage, Continuation, EndingCall, FinalBoardCall, Game, LoopOwner, ModalPageCall, Phase,
};
use crate::error::{Error, Result};
use crate::flags;
use crate::locations;
use crate::overlay::hit_polygon;
use crate::subtitles;

/// Suspended page `0x17409`, chapter `0x3EADC`, final-board `0x3B060`, and
/// ending `0x233E4`/`0x3F770`/`0x39998` callers. Each call retains its original
/// return stage and channel tick.
#[derive(Default)]
pub(super) struct ModalCalls {
    pub(super) page: Option<ModalPageCall>,
    pub(super) chapter: Option<super::state::ChapterCall>,
    pub(super) final_board: Option<FinalBoardCall>,
    pub(super) ending: Option<EndingCall>,
}

/// Saved cursor/item bytes at `[0x697EC]` and modal inventory `0x12E64`.
/// The frozen scene and return stage belong to the same inventory caller.
pub(crate) struct InventoryState {
    /// `[0x697EC + id]` all 107 saved cursor/item bytes; `0x123B8`
    /// scans only IDs below99 when rebuilding the list. Values are not normalized.
    pub(crate) cursors: [u8; crate::save::ITEM_COUNT],
    /// `0x12E64`: modal inventory, with a frozen scene snapshot.
    pub(crate) modal: Option<crate::inventory::Inventory>,
    pub(super) return_state: Option<(CallerStage, u32)>,
}

impl Default for InventoryState {
    fn default() -> Self {
        Self {
            cursors: [0; crate::save::ITEM_COUNT],
            modal: None,
            return_state: None,
        }
    }
}

impl Game {
    /// Even-odd `0x122BC`.
    pub(crate) fn hit_test(&self) -> i32 {
        let loc = self.scene.location_index();
        let Some(row) = self.scene.hotspots.get(loc) else {
            return -1;
        };
        for (slot, h) in row.iter().enumerate() {
            if h.enabled == 0 || h.polygon < 0 {
                continue;
            }
            if let Some(p) = usize::try_from(h.polygon)
                .ok()
                .and_then(|index| self.scene.overlay.polygons.get(index))
                && hit_polygon(p, self.input.mouse_x, self.input.mouse_y)
            {
                return crate::num::count(slot);
            }
        }
        -1
    }

    /// `0x1854C` hover snap; `0x18590` calls it for locations ≤ 43, 45, 47.
    pub(crate) fn hover_adjust(&mut self) {
        let hit = self.hit_test() >= 0;
        if hit && (0..4).contains(&self.input.cursor) {
            self.input.cursor += 4;
        } else if !hit && self.input.cursor >= 4 && self.input.cursor < 8 {
            self.input.cursor -= 4;
        }
    }

    /// `0x4002F`: cursors < 8 cycle `(c+1) % 8`; an item cursor (≥ 8)
    /// drops back to walk (0). Items are re-selected via F4.
    pub(crate) fn right_click(&mut self) {
        if let Some(inventory) = &mut self.items.modal {
            inventory.right_click(&mut self.input.cursor);
            return;
        }
        if self.input.cursor < 8 {
            self.input.cursor = (self.input.cursor + 1) % 8;
        } else {
            self.input.cursor = 0;
        }
    }

    /// `0x17C48(new_cursor, dir, side, x, y)`: reach animation at the
    /// current walk spot, then the swap timer restores the still pose;
    /// enables the granted item cursor in `[0x697EC]`.
    pub(crate) fn grab_item(&mut self, new_cursor: i32, dir: i32, side: i32) {
        if let Some(walk) = self.actors.walk.get(self.scene.location_index()) {
            self.grab_item_at(new_cursor, dir, side, walk.cur_x, walk.cur_y);
        }
    }

    /// `0x17C48` places both reach and arrival poses at the explicit caller
    /// coordinates. It conditionally grants the item, then selects cursor 2.
    pub(crate) fn grab_item_at(&mut self, new_cursor: i32, dir: i32, side: i32, x: i32, y: i32) {
        self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x96);
        let loc = self.scene.location_index();
        let Some(w) = self.actors.walk.get(loc).copied() else {
            return;
        };
        self.scene.hide_object(w.cur_actor);
        let (pose, still) = if dir == 2 {
            (
                self.actors.player_object_base + if side != 0 { 0x0E } else { 0x0F },
                self.actors.player_object_base + 0x19,
            )
        } else {
            (
                self.actors.player_object_base + if side != 0 { 0x0C } else { 0x0D },
                self.actors.player_object_base + 0x1A,
            )
        };
        self.scene.place_xy(still, x, y);
        self.actors.swap_actor = still;
        self.scene.place_xy(pose, x, y);
        if let Some(f) = usize::try_from(pose)
            .ok()
            .and_then(|index| self.scene.frame.get_mut(index))
        {
            *f = 0;
        }
        self.scene.show_object(pose);
        if let Some(rec) = self.actors.walk.get_mut(loc) {
            rec.cur_actor = pose;
        }
        self.actors.actor_swap_deadline = self.clock.ticks.wrapping_add(10);
        if new_cursor >= i32::from(crate::inventory::FIRST_ITEM)
            && let Some(c) = usize::try_from(new_cursor)
                .ok()
                .and_then(|index| self.items.cursors.get_mut(index))
            && *c == 0
        {
            *c = 1; // 17D23..17D3B: preserve an already nonzero raw byte.
        }
        // 17D4B skips item2 because it is below FIRST_ITEM10.
        self.input.cursor = 2;
    }

    /// `0x1953C`: start an in-room walk, keeping the sprite at the old
    /// position while storing the destination for the arrival deadline.
    pub(crate) fn walk_within(&mut self, x: i32, y: i32) {
        let location = self.scene.location_index();
        let Some(walk) = self.actors.walk.get(location).copied() else {
            return;
        };
        let actor = self.actors.player_object_base + if x <= walk.cur_x { 0x11 } else { 0x12 };
        self.scene.place_xy(actor, walk.cur_x, walk.cur_y);
        self.scene.hide_object(walk.cur_actor);
        self.scene.frame[crate::num::index(actor)] = 0;
        self.scene.show_object(actor);
        self.actors.walk[location].cur_actor = actor;
        self.actors.walk[location].cur_x = x;
        self.actors.walk[location].cur_y = y;
        self.actors.arrival_deadline = self.clock.ticks.wrapping_add(30);
        self.actors.idle_deadline = self.clock.ticks.wrapping_add(150);
    }

    /// F4 (`0x17FBA`) opens the original inventory after clearing `PlayLine`.
    pub(crate) fn open_inventory(&mut self) -> Result<()> {
        if self.boot.phase != Phase::Play
            || self.boot.opening != 0
            || self.flags[flags::DIALOGUE_ACTIVE] != 0
            || self.items.modal.is_some()
        {
            return Ok(());
        }
        self.play_line("", "");
        self.compose_scene();
        self.compose_channels();
        self.items.modal = Some(crate::inventory::Inventory::open(
            &self.data,
            &self.presentation.framebuffer,
            &self.items.cursors,
            &mut self.input.cursor,
        )?);
        self.items.return_state = Some((
            if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            self.subtitles.channel_ticks,
        ));
        // The inventory has its own subtitle catch-up local at `0x12E79`.
        self.subtitles.channel_ticks = self.clock.ticks;
        self.caller.stage = CallerStage::LoopHead;
        Ok(())
    }

    /// Original blocking animation helpers. The saved clock and caller are
    /// restored only after the helper's own return-room transition.
    pub(crate) fn start_ending(
        &mut self,
        kind: crate::ending::Kind,
        continuation: Continuation,
    ) -> Result<()> {
        if self.modals.ending.is_some() {
            return Err(Error::format("ending helpers cannot be nested"));
        }
        let animation = crate::ending::State::new(kind, self)?;
        self.modals.ending = Some(EndingCall {
            animation,
            continuation,
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
        });
        self.subtitles.channel_ticks = self.clock.ticks;
        match kind {
            crate::ending::Kind::Room44 => {
                self.enter_location_then(44, Continuation::EndingEntered)
            }
            crate::ending::Kind::Finale => {
                self.enter_location_then(48, Continuation::EndingEntered)
            }
            crate::ending::Kind::BoardSuccess => {
                self.resume_continuation(Continuation::EndingStart)
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn ending_kind(&self) -> Option<crate::ending::Kind> {
        self.modals.ending_kind()
    }

    pub(super) fn apply_ending_action(&mut self, action: crate::ending::Action) -> Result<()> {
        match action {
            crate::ending::Action::Frame => {
                let kind = self
                    .modals
                    .ending
                    .as_ref()
                    .pending("ending action")?
                    .animation
                    .kind;
                self.caller.stage = if kind == crate::ending::Kind::BoardSuccess {
                    CallerStage::Keyboard(LoopOwner::Ending)
                } else {
                    CallerStage::Frame(LoopOwner::Ending)
                };
            }
            crate::ending::Action::FadeIn => {
                self.compose_intro()?;
                self.fade_in_then(Continuation::EndingLoop);
            }
            crate::ending::Action::Finished => {
                let call = self.modals.ending.take().pending("ending return")?;
                self.caller.stage = call.return_stage;
                self.subtitles.channel_ticks = call.channel_ticks;
                let location = if call.animation.kind == crate::ending::Kind::Room44 {
                    19
                } else {
                    13
                };
                self.enter_location_then(location, call.continuation)?;
            }
        }
        Ok(())
    }

    /// `0x3B060`: retain the original caller until the board and its return
    /// room have completed. The local subtitle clock starts before entry.
    pub(crate) fn start_final_board(&mut self) -> Result<()> {
        if self.modals.final_board.is_some() {
            return Err(Error::format("final board cannot be nested"));
        }
        let state = crate::final_board::State::new(self)?;
        self.modals.final_board = Some(FinalBoardCall {
            state: Some(state),
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
        });
        self.subtitles.channel_ticks = self.clock.ticks;
        self.flags[flags::FINAL_BOARD_ACTIVE] = 1;
        self.enter_location_then(47, Continuation::FinalBoardEntered)
    }

    #[cfg(test)]
    pub(crate) fn final_board_active(&self) -> bool {
        self.modals.final_board_active()
    }

    pub(crate) fn left_release(&mut self) -> Result<()> {
        if let Some(inventory) = &mut self.items.modal {
            let action = inventory.release(&mut self.input.cursor);
            self.inventory_action(action)?;
        }
        Ok(())
    }

    pub(super) fn inventory_action(&mut self, action: crate::inventory::Action) -> Result<()> {
        use crate::inventory::Action;
        match action {
            Action::None => {}
            Action::Close => {
                if let Some(inventory) = self.items.modal.take() {
                    inventory.close(&mut self.input.cursor);
                }
                if !self.caller.running_cpu {
                    self.return_from_inventory();
                }
            }
            Action::Look(item) => {
                let (voc, text) = crate::inventory::look_line(&self.data, item)?;
                self.subtitles.channels[subtitles::NARRATION].color = 0xE0;
                self.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
                self.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
                self.play_line(&voc, &text);
            }
            Action::OpenMenu => self.start_save_menu()?,
        }
        Ok(())
    }

    pub(super) fn return_from_inventory(&mut self) {
        if let Some((stage, channel_ticks)) = self.items.return_state.take() {
            self.caller.stage = stage;
            self.subtitles.channel_ticks = channel_ticks;
        } else {
            self.caller.stage = CallerStage::LoopHead;
        }
    }

    /// `0x17164`: suspend this caller while the original page loop runs.
    pub(crate) fn start_modal_page_then(
        &mut self,
        index: u32,
        continuation: Continuation,
    ) -> Result<()> {
        if self.modals.page.is_some()
            || (self.items.modal.is_some() && self.persistence.menu.is_none())
        {
            return Err(Error::format("modal pages cannot be nested"));
        }
        let mut page = crate::modal_page::Page::load(&self.data.exe, index, self.clock.ticks)?;
        page.saved_object = flags::signed(&self.flags, flags::MODAL_PAGE_SAVED_OBJECT);
        page.saved_drawn =
            self.scene.objects[self.scene.location_index()]
                .get(usize::try_from(page.saved_object).map_err(|_| {
                    Error::format("modal page companion object is outside the room")
                })?)
                .ok_or_else(|| Error::format("modal page companion object is outside the room"))?
                .drawn;
        self.input.cursor = 2; // Below the first-item index 10; no list rebuild.
        self.scene.hide_object(page.saved_object);
        self.scene
            .hide_object(self.actors.walk[self.scene.location_index()].cur_actor);
        self.scene.show_object(0x4F);
        if self.flags[flags::SPEECH_MODE] != 0
            && let Ok(mut mixer) = self.mixer.lock()
        {
            // `0x17223..0x17266`: release sequence and its allocation.
            // The separate digital sample handle is not touched here.
            mixer.stop_xmi();
        }
        self.modals.page = Some(ModalPageCall {
            page,
            continuation,
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
        });
        self.subtitles.channel_ticks = 0; // Local `[ebp-8]`, not current ticks.
        self.caller.stage = CallerStage::LoopHead;
        Ok(())
    }

    pub(crate) fn modal_page_index(&self) -> Option<u32> {
        self.modals.modal_page_index()
    }

    pub(super) fn finish_modal_page(&mut self) -> Result<()> {
        let Some(call) = self.modals.page.take() else {
            return Ok(());
        };
        self.scene.hide_object(0x4F);
        if call.page.saved_drawn != 0 {
            self.scene.show_object(call.page.saved_object);
        }
        self.scene
            .show_object(self.actors.walk[self.scene.location_index()].cur_actor);
        self.subtitles.channel_clear(subtitles::NARRATION);
        if self.flags[flags::SPEECH_MODE] != 0 {
            self.play_location_music();
        }
        self.caller.stage = call.return_stage;
        self.subtitles.channel_ticks = call.channel_ticks;
        self.resume_continuation(call.continuation)
    }

    pub(crate) fn left_click(&mut self) -> Result<()> {
        if let Some(inventory) = &mut self.items.modal {
            inventory.press(self.input.mouse_x, self.input.mouse_y);
            return Ok(());
        }
        if self.flags[flags::DIALOGUE_ACTIVE] != 0 {
            return Ok(());
        }
        match self.boot.phase {
            Phase::Intro => {
                // `0x3DF5F`: skip area / easter eggs via the loc-48 hotspots.
                self.intro_click()?;
            }
            Phase::CursorSelect => self.select_click()?,
            Phase::Play => {
                if self.boot.opening != 0 {
                    self.opening_click();
                    return Ok(());
                }
                // `0x3FA37..0x3FA72` precedes the location jump table. The
                // player rectangle and eligible actor pose take priority
                // over any overlapping room hotspot, regardless of cursor.
                if self.player_inventory_hit() {
                    self.open_inventory()?;
                    return Ok(());
                }
                let slot = self.hit_test();
                locations::dispatch(self, self.input.cursor, slot)?;
            }
        }
        Ok(())
    }

    /// `0x183EC` inclusive rectangle plus `0x18450`'s twelve actor IDs.
    /// The four offsets are initialized at `0x18907..0x18925` and never
    /// changed elsewhere in the shipping executable.
    fn player_inventory_hit(&self) -> bool {
        if self.flags[flags::CHAPTER_TRANSITION_ACTIVE..=flags::ROOM_ENTRY_ACTIVE]
            .iter()
            .any(|&flag| flag != 0)
        {
            return false;
        }
        let Some(walk) = self.actors.walk.get(self.scene.location_index()) else {
            return false;
        };
        let offset = walk.cur_actor.wrapping_sub(self.actors.player_object_base);
        if !matches!(offset, 1 | 2 | 5 | 6 | 8 | 9 | 0x13..=0x18) {
            return false;
        }
        self.input.mouse_x >= walk.cur_x.wrapping_add(0x23)
            && self.input.mouse_x <= walk.cur_x.wrapping_add(0x42)
            && self.input.mouse_y >= walk.cur_y.wrapping_add(0x1D)
            && self.input.mouse_y <= walk.cur_y.wrapping_add(0x3C)
    }
}

impl InventoryState {
    /// `D[69839]` is modal byte `D[697EC + 0x4D]`, read by bank
    /// entry `0x1C822` and cleared by deposit `0x1CF2A`.
    pub(crate) fn carrying_foreign_money(&self) -> bool {
        self.cursors[crate::items::CASH] == 1
    }
}

impl ModalCalls {
    #[cfg(test)]
    pub(super) fn ending_kind(&self) -> Option<crate::ending::Kind> {
        self.ending.as_ref().map(|call| call.animation.kind)
    }

    #[cfg(test)]
    pub(super) fn final_board_active(&self) -> bool {
        self.final_board.is_some()
    }

    pub(super) fn modal_page_index(&self) -> Option<u32> {
        self.page.as_ref().map(|call| call.page.index)
    }
}

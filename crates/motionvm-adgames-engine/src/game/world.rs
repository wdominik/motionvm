//! World updates and framebuffer composition.

use super::{Game, Phase};
use crate::error::Result;
use crate::flags;
use crate::locations;

/// Room-handler state consumed by the per-room frame dispatch `0x3FDB4`.
/// Room loading at `0x11FA0` resets only its original subset; blink and
/// warden deadlines survive. The bank scenery comparison has no zero guard.
pub(crate) struct RoomState {
    /// `D[0x365F4]`: room 11's saved actor during a local object action.
    pub(crate) room11_action_actor: i32,
    /// `D[0x366E4]`: room 29's local guitar-sample latch.
    pub(crate) room29_speech_latch: u32,
    /// Nine room-local deadlines at `D[6977A..6979A]`, with DWORD stride;
    /// zeroed by `0x11FA0`,
    /// armed by handlers, fired in the per-room frame routine (`0x3FDB4`).
    pub(crate) deadlines: [u32; 9],
    /// Original shared deadlines consumed by the location-3 frame routine.
    pub(crate) rental: locations::loc03::RentalState,
    /// Unsaved board globals; saved clue tables remain in `flags`.
    pub(crate) board: crate::board::State,
    /// `[0x697D6]`: blink deadline; survives room changes.
    pub(crate) blink_deadline: u32,
    /// `[0x6976D]`: shared blink/room animation phase byte.
    pub(crate) blink_phase: u8,
    /// `[0x697B2]` location-0 scenery tick (no zero check in `0x19760`).
    pub(crate) bank_scenery_deadline: u32,
    /// `[0x6976F]` location-0 scenery index 0..5.
    pub(crate) bank_scenery_step: u8,
    /// `[0x68F7E]` deadline + `[0x68F84]` scene id for the
    /// scheduled street scene (armed by boot, consumed by loc-1 enter).
    pub(crate) scheduled_scene_deadline: u32,
    /// `[0x697E6]` room-local delay after the pending scene is consumed.
    pub(crate) scene_deadline: u32,
    /// `[0x697E2]`: delayed room transition, reset by `0x11FA0`.
    pub(crate) room_transition_deadline: u32,
    /// `[0x697DE]`: Viktor's delayed action, cleared by `0x11FC7`.
    pub(crate) viktor_deadline: u32,
    /// `[0x697D2]` street NPC idle timer; survives room changes.
    pub(crate) warden_deadline: u32,
}

impl RoomState {
    pub(super) fn new(room11_action_actor: i32, board: crate::board::State) -> Self {
        Self {
            room11_action_actor,
            room29_speech_latch: 0,
            deadlines: [0; 9],
            rental: Default::default(),
            board,
            blink_deadline: 0,
            blink_phase: 0,
            bank_scenery_deadline: 0,
            bank_scenery_step: 0,
            scheduled_scene_deadline: 0,
            scene_deadline: 0,
            room_transition_deadline: 0,
            viktor_deadline: 0,
            warden_deadline: 0,
        }
    }
}

/// Back buffer `0x591D0`, background copy `0x11DD0`, source palette
/// `[0x68BD0]`, and DAC fade state from `0x11528`/`0x11580`. Published pixels
/// represent the VGA output after `0x10010`; all full-screen buffers live on the heap.
pub(crate) struct Presentation {
    pub(crate) framebuffer: Box<crate::video::Framebuffer>,
    /// Published VGA pixels after the retrace wait at `0x10010`.
    /// Offscreen composition does not modify this.
    pub(crate) displayed_framebuffer: Box<crate::video::Framebuffer>,
    pub(crate) background: Box<[u8; crate::video::PIXELS]>,
    pub(crate) palette: [u8; motionvm_adgames_formats::palette::VGA_BYTES],
    /// Actual DAC contents, separate from the source palette at `[0x68BD0]`.
    pub(crate) display_palette: [u8; motionvm_adgames_formats::palette::VGA_BYTES],
    /// Palette fade level 0..=16 (`0x11528` fade-in steps); 16 = full.
    pub(crate) fade_level: u8,
    pub(crate) fade_target: u8,
}

impl Default for Presentation {
    fn default() -> Self {
        Self {
            framebuffer: Box::default(),
            displayed_framebuffer: Box::default(),
            background: Box::new([0; crate::video::PIXELS]),
            palette: [0; motionvm_adgames_formats::palette::VGA_BYTES],
            display_palette: [0; motionvm_adgames_formats::palette::VGA_BYTES],
            fade_level: 16,
            fade_target: 16,
        }
    }
}

impl Game {
    /// One invocation of 0x18590. Only animation is gated by even PIT ticks.
    pub(crate) fn frame_step(&mut self) -> Result<()> {
        self.advance_frames();
        let loc = self.scene.location;
        if loc <= 0x2B || loc == 0x2D || loc == 0x2F || self.boot.phase == Phase::CursorSelect {
            self.hover_adjust();
        }
        if self.flags[flags::DIALOGUE_ACTIVE] != 0 {
            self.advance_dialogue();
        } else {
            if loc != 0x2D && loc != 0x2F && loc != 0x30 {
                self.walk_timers()?;
            }
            // A room-entry call has not returned until both ramps finish.
            self.frame_after_walk()?;
        }
        Ok(())
    }

    /// `0x186B8..0x186C1`, also reached after a suspended walk call returns.
    pub(super) fn frame_after_walk(&mut self) -> Result<()> {
        if !self.is_blocked() && self.actors.walk_deadline == 0 {
            locations::frame(self)?;
        }
        Ok(())
    }

    /// `0x18590`: even-tick frame step for **drawn** objects only.
    /// Next slot bms==0 and (x<0 or y<0) wraps to 0; bms==0 with x,y ≥ 0 holds.
    fn advance_frames(&mut self) {
        let t = self.clock.ticks & !1;
        let s = self.scene.last_animation_tick & !1;
        if t == s {
            return;
        }
        self.scene.last_animation_tick = self.clock.ticks;
        let loc = self.scene.location_index();
        let Some(row) = self.scene.objects.get(loc) else {
            return;
        };
        for id in 0..110 {
            let Some(obj) = row.get(id) else {
                continue;
            };
            if obj.typ < 0 || obj.drawn != 1 {
                continue;
            }
            let Some(ty) = usize::try_from(obj.typ)
                .ok()
                .and_then(|index| self.scene.types.get(index))
            else {
                continue;
            };
            let cur = self.scene.frame.get(id).copied().unwrap_or(0);
            let next = if i32::from(cur) + 1 >= 30 {
                29
            } else {
                cur + 1
            };
            let (bms, x, y) = ty.slots[usize::from(next)];
            if bms == 0 && (x < 0 || y < 0) {
                self.scene.frame[id] = 0;
            } else if bms != 0 {
                self.scene.frame[id] = next;
            }
        }
    }

    /// `0x11DD0`: background memcpy, then objects `0x6D` down to 0 through the
    /// one sprite blit (`0x4015B`, color 0 transparent). Only `bms == 0` skips.
    pub(crate) fn compose(&mut self) -> Result<()> {
        if let Some(inventory) = &self.items.modal
            && self.modals.page.is_none()
            && self.persistence.menu.is_none()
            && self.exit.quit_call.is_none()
        {
            inventory.draw_items(
                &self.data,
                &self.scene.overlay,
                &mut self.presentation.framebuffer,
            )?;
            self.compose_channels();
            if let Some(inventory) = &self.items.modal {
                inventory.draw_pressed(&mut self.presentation.framebuffer);
            }
            self.compose_cursor();
        } else {
            self.compose_scene();
            // 0x11F62 renders subtitles before the caller's 0x11D04 cursor.
            self.compose_channels();
            if self.flags[flags::BOARD_ITEM_VISIBLE] != 0 {
                crate::board::draw_item(self, crate::board::get(self, 0x68F90))?;
            }
            self.compose_cursor();
        }
        Ok(())
    }

    /// Intro compositor 0x3C1CC: offscreen scene and subtitles, no cursor.
    pub(crate) fn compose_intro(&mut self) -> Result<()> {
        self.compose_scene();
        self.compose_channels();
        Ok(())
    }

    pub(super) fn compose_scene(&mut self) {
        self.presentation
            .framebuffer
            .pixels
            .copy_from_slice(&*self.presentation.background);
        let loc = self.scene.location_index();
        if loc < self.scene.objects.len() {
            for id in (0..=0x6D).rev() {
                let Some(obj) = self.scene.objects[loc].get(id) else {
                    continue;
                };
                if obj.drawn != 1 || obj.typ < 0 {
                    continue;
                }
                let Some(ty) = usize::try_from(obj.typ)
                    .ok()
                    .and_then(|index| self.scene.types.get(index))
                else {
                    continue;
                };
                let fr = usize::from(self.scene.frame.get(id).copied().unwrap_or(0));
                let (bms, x, y) = ty.slots[fr.min(29)];
                if bms <= 0 {
                    continue;
                }
                // Type-table bms are runtime ids: `0x11608` stores
                // `CIRCUS.BMS[i]` at runtime index i+1.
                if let Ok(img) = self
                    .data
                    .circus_image(crate::num::index(i32::from(bms)) - 1)
                {
                    self.presentation
                        .framebuffer
                        .blit_sprite(img, i32::from(x), i32::from(y));
                }
            }
        }
    }

    pub(super) fn compose_cursor(&mut self) {
        // `0x11D04` cursor. The intro's own loop draws it only during the
        // interactive `0x6F` wait (`0x3E15F`); indices ≥ 8 (0x54/0x55) are
        // valid rows of the 107-entry cursor table.
        let cursor_visible = self.boot.phase != Phase::Intro || self.boot.intro.wait_kind == 0x6F;
        if cursor_visible
            && let Ok(cursor) = usize::try_from(self.input.cursor)
            && cursor < self.scene.overlay.cursors.len()
        {
            let c = self.scene.overlay.cursors[cursor];
            if c.bms > 0 {
                // Cursor-table bms are runtime ids as well (file index + 1).
                if let Ok(img) = self
                    .data
                    .circus_image(crate::num::index(i32::from(c.bms)) - 1)
                    && img.header.width <= 32
                    && img.header.height <= 32
                {
                    self.presentation.framebuffer.blit_sprite(
                        img,
                        self.input.mouse_x - i32::from(c.hot_x),
                        self.input.mouse_y - i32::from(c.hot_y),
                    );
                }
            }
        }
    }

    pub(super) fn compose_channels(&mut self) {
        // `0x41004`: draw channels with a running countdown.
        for i in 0..4 {
            let ch = self.subtitles.channels[i].clone();
            if ch.countdown == 0 || ch.text.is_empty() {
                continue;
            }
            let Some(font) = self.subtitles.fonts.get(crate::num::wide(ch.font_slot)) else {
                continue;
            };
            self.presentation.framebuffer.draw_wrapped(
                &font.font,
                ch.x,
                ch.y,
                &ch.text,
                crate::num::low_byte(crate::num::signed_dword(ch.color)),
                ch.cardinal_outline,
                ch.diagonal_outline,
                ch.wrap,
                ch.centered != 0,
            );
        }
    }
}

impl Presentation {
    /// Borrow the published indexed pixels and their actual six-bit VGA DAC.
    /// Offscreen composition and source palettes are outside this view.
    pub(super) fn displayed_frame(&self) -> crate::video::DisplayedFrame<'_> {
        crate::video::DisplayedFrame {
            pixels: &self.displayed_framebuffer.pixels,
            palette: &self.display_palette,
        }
    }
}

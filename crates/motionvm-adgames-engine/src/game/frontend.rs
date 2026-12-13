//! Frontend access to published output, initialization, and replay observations.

use super::Game;
use crate::audio::SharedMixer;
use crate::dos_clock::DosClock;
use crate::flags;
use crate::inspection::Inspection;
use crate::video::DisplayedFrame;

impl Game {
    /// Borrow the published indexed pixels and their actual six-bit VGA DAC.
    /// Offscreen composition and source palettes are outside this view.
    pub fn displayed_frame(&self) -> DisplayedFrame<'_> {
        self.presentation.displayed_frame()
    }

    /// Observe the current replay boundary without exposing mutable state.
    pub fn inspect(&self) -> Inspection<'_> {
        let voc_playing = self
            .mixer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .voc_playing();
        Inspection {
            game_ticks: self.clock.ticks,
            last_animation_tick: self.scene.last_animation_tick,
            elapsed_time_units: self.elapsed_time_units(),
            location: self.scene.location,
            intro_case: self.boot.intro.case,
            intro_deadline: self.boot.intro.deadline,
            fade: self.presentation.fade_level,
            blocked: self.is_blocked(),
            dialogue_id: self.dialogue.item,
            dialogue_line: self.dialogue.line_cursor,
            dialogue_lock: self.flags[flags::DIALOGUE_ACTIVE],
            cursor: self.input.cursor,
            opening: self.boot.opening,
            name_bytes: self.account.name.as_bytes(),
            actor_base: self.actors.player_object_base,
            mouse: [self.input.mouse_x, self.input.mouse_y],
            money: self.account.money,
            atm_phase: self.flags[flags::ATM_PHASE],
            atm_submissions: self.flags[flags::ATM_SUBMISSIONS],
            scene_fire: self.room.scene_deadline,
            walk_fire: self.actors.walk_deadline,
            arrive_fire: self.actors.arrival_deadline,
            swap_fire: self.actors.actor_swap_deadline,
            hotspot: self.hit_test(),
            inventory_open: self.items.modal.is_some(),
            modal_page: self.modal_page_index(),
            voc_playing,
            quit: self.exit.quit,
            exit_complete: self.has_exited(),
            bios_ticks: self.bios_ticks(),
            child: self.active_child().map(u8::from),
            child_seed: self.child_seed(),
            child_ticks: self.child_ticks(),
            child_result: self.last_child_result(),
            flags: &self.flags,
            inventory: &self.items.cursors,
            frames: &self.scene.frame,
            drawn: self.scene.drawn_ids(),
        }
    }

    /// Set boot inputs before calling [`Self::boot`]. The BIOS epoch is explicit
    /// because its startup phase is independent of the civil-time source.
    pub fn configure_boot(&mut self, skip_manual_check: bool, clock: DosClock, bios_ticks: u32) {
        self.boot.skip_manual_check = skip_manual_check;
        self.clock.dos_clock = clock;
        self.set_bios_ticks(bios_ticks);
    }

    /// The game's mixer, which the front door renders each stretch's sound
    /// from.
    pub fn mixer(&self) -> &SharedMixer {
        &self.mixer
    }
}

impl std::fmt::Debug for Game {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Game")
            .field("ticks", &self.clock.ticks)
            .field("location", &self.scene.location)
            .field("phase", &self.boot.phase)
            .field("cursor", &self.input.cursor)
            .field("mouse", &(self.input.mouse_x, self.input.mouse_y))
            .finish_non_exhaustive()
    }
}

//! Ladder frame control flow, publication, and waits (`0x1194C..0x126CE`).

use super::{Input, Ladder, Phase, elapsed};
use crate::children::Child;

impl Ladder {
    /// One retrace boundary. `timer_ticks` is the wrapping SUB1 IRQ0 count,
    /// independently advanced even while a fade or result wait blocks main.
    /// Returns the original main result: 0 for all five levels, 2 for cancel.
    /// Keeps the main branches in order (`0x1194C..0x126CE`).
    /// Mirrors the VLADDER main loop at `0x1194C`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors VLADDER main loop at 0x1194C, branch for branch"
    )]
    pub(crate) fn frame(&mut self, timer_ticks: u32, input: Input) -> Option<u8> {
        self.permanent_keys.include(input.pressed);
        match self.phase {
            Phase::Finished(result) => return Some(result),
            Phase::InvalidMemoryAccess => return None,
            Phase::FadeIn { level, waits } => {
                if waits > 1 {
                    self.phase = Phase::FadeIn {
                        level,
                        waits: waits - 1,
                    };
                } else {
                    self.publish_palette(level);
                    if level == 16 {
                        self.fade_first = false;
                        self.old_time = timer_ticks; // 0x126A2..0x126AE
                        self.phase = Phase::Running;
                    } else {
                        self.phase = Phase::FadeIn {
                            level: level + 1,
                            waits: 4,
                        };
                    }
                }
                return None;
            }
            Phase::FadeOut {
                level,
                waits,
                result,
            } => {
                if waits > 1 {
                    self.phase = Phase::FadeOut {
                        level,
                        waits: waits - 1,
                        result,
                    };
                } else {
                    self.publish_palette(level);
                    if level == 0 {
                        self.phase = Phase::Finished(result);
                        return Some(result);
                    }
                    self.phase = Phase::FadeOut {
                        level: level - 1,
                        waits: 4,
                        result,
                    };
                }
                return None;
            }
            Phase::WinDelay { started } => {
                if elapsed(timer_ticks, started) >= 216 {
                    self.phase = Phase::FadeOut {
                        level: 15,
                        waits: 4,
                        result: 0,
                    };
                }
                return None;
            }
            Phase::ExhaustedDelay { started } => {
                if elapsed(timer_ticks, started) < 216 && !input.held.restart {
                    return None;
                }
                self.permanent_keys = input.held;
                if !self.permanent_keys.restart && self.level_elapsed > 360 {
                    self.initialize_board(timer_ticks);
                }
                self.phase = Phase::Running;
                self.finish_iteration(timer_ticks);
                return None;
            }
            Phase::Running => {}
        }
        // 0x11B3E..0x11B5B: previous snapshot plus IRQ-latched make events,
        // checked for Escape and Alt+X before the held-state copy at 0x11B61.
        if self.permanent_keys.cancel() {
            self.phase = Phase::FadeOut {
                level: 15,
                waits: 4,
                result: 2,
            };
            return None;
        }
        self.permanent_keys = input.held;
        self.mouse_x = input.mouse_x;
        self.mouse_y = input.mouse_y;
        self.framebuffer
            .blit_fullscreen(self.assets.sprites[22].image());
        self.accept_insertion(timer_ticks, input.buttons);
        self.advance_scroll(timer_ticks);
        if self.fault().is_some() {
            return None;
        }
        // This guard uses the PREVIOUS iteration's lTime2, before 0x120EB.
        if self.path_found && self.level_elapsed > 360 {
            self.level += 1;
            self.initialize_board(timer_ticks);
            self.steps = self.assets.steps[self.level];
            self.old_level_time = timer_ticks;
        }
        self.previous_buttons = input.buttons;
        self.paint_board();
        self.rotate_cursor(input.buttons);
        self.elapsed = elapsed(timer_ticks, self.old_time);
        self.frames = self.frames.wrapping_add(1);
        let blink = self.elapsed < 146
            && (crate::num::signed_dword(self.frames) % 15) < 8
            && (self.begin || self.path_found);
        let mut start_bitmap = if blink { 15 } else { 17 };
        let end_bitmap = if blink { 19 } else { 18 };
        if !blink && self.elapsed > 292 {
            self.begin = false;
        }
        if self.path_found {
            start_bitmap = 17;
        }
        let animation_elapsed = elapsed(timer_ticks, self.old_animation_time);
        self.level_elapsed = elapsed(timer_ticks, self.old_level_time);
        self.paint_actor(timer_ticks, animation_elapsed);
        // Pixel endpoints are computed once in main before InitLab. Keep that
        // ordering even though this shipping image uses equal endpoints.
        self.draw(
            start_bitmap,
            171 + self.assets.start_x[0] * 12,
            34 + self.assets.start_y[0] * 12,
        );
        self.draw(
            end_bitmap,
            171 + self.assets.end_x[0] * 12,
            34 + self.assets.end_y[0] * 12,
        );
        if self.begin {
            self.paint_mouth_and_steps();
        }
        if self.elapsed < 292 && self.mouth && !self.exit_pending {
            self.paint_mouth_and_steps();
        } else if self.elapsed > 146 {
            self.mouth = false;
        }
        if self.path_found {
            self.draw(21, 192, 170);
        }
        self.random_seed = self
            .random_seed
            .wrapping_mul(0x41c6_4e6d)
            .wrapping_add(0x3039);
        if ((self.random_seed >> 16) & 0x7fff) & 0x7f == 0 {
            self.eyes = !self.eyes;
        }
        if self.eyes {
            self.draw(16, 183, 116);
        }
        self.draw(usize::from(self.cursor), self.mouse_x, self.mouse_y);
        // Publication precedes both result waits, restart, and initial fade.
        if self.exit_pending && self.level_elapsed > 360 {
            self.old_time = timer_ticks;
            self.phase = Phase::WinDelay {
                started: timer_ticks,
            };
        } else if self.steps == 0 && self.scroll == 0 && !self.exit_pending {
            self.old_time = timer_ticks;
            self.phase = Phase::ExhaustedDelay {
                started: timer_ticks,
            };
        } else {
            self.finish_iteration(timer_ticks);
        }
        None
    }
}

//! Memory frame control flow, publication, and waits (`0x124B4..0x12D4E`).

use super::{Input, Memory, Phase, elapsed};
use crate::children::Child;

impl Memory {
    /// Original raw results: 1 for nine correct answers, 0 for three wrong
    /// answers/timeouts, and 2 for Escape/Alt+X. Loading errors stay errors.
    /// Keeps the main branches in order (`0x124B4..0x12D4E`).
    /// Mirrors the MEMORY main loop at `0x124B4`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors MEMORY main loop at 0x124B4, branch for branch"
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
                        self.old_time = timer_ticks; // 0x12C7D..0x12C89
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
            Phase::ResultDelay { started, result } => {
                if elapsed(timer_ticks, started) >= 216 {
                    self.phase = Phase::FadeOut {
                        level: 15,
                        waits: 4,
                        result,
                    };
                }
                return None;
            }
            Phase::Running => {}
        }
        // 0x126B2 precedes the 127-byte held-state copy at 0x126D5.
        if self.permanent_keys.cancel() {
            self.phase = Phase::FadeOut {
                level: 15,
                waits: 4,
                result: 2,
            };
            return None;
        }
        self.permanent_keys = input.held;
        self.framebuffer
            .blit_fullscreen(self.assets.sprites[106].image());
        self.paint_and_update(timer_ticks);
        if self.fault().is_some() {
            return None;
        }
        self.accept_answer(timer_ticks, input);
        self.previous_buttons = input.buttons;
        if !self.begin {
            self.draw(107, input.mouse_x, input.mouse_y);
        }
        if self.fault().is_some() {
            return None;
        }
        if self.fade_first {
            self.phase = Phase::FadeIn { level: 0, waits: 4 };
        } else if self.selected_door == 0 && self.question_counter == 0 {
            if self.remaining_questions == 0 {
                self.phase = Phase::ResultDelay {
                    started: timer_ticks,
                    result: 1,
                };
            } else if self.wrong_answers == 3 {
                self.phase = Phase::ResultDelay {
                    started: timer_ticks,
                    result: 0,
                };
            }
        }
        None
    }
}

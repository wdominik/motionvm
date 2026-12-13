//! SUB7/MMIND.EXE, main `0x115AC` and helpers `0x10E20..0x11CA9`.
//!
//! Frame calls represent VGA retraces; the independently advancing timer uses
//! PIT divisor 0x4000. Result codes are the original main's DOS exit values.

mod assets;

use super::{Child, Input, KeyState};
use crate::Result;
use crate::video::Framebuffer;
use assets::Assets;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Observable phases of the child polling and return loops.
pub(crate) enum MastermindPhase {
    /// The interactive loop owns execution.
    Running,
    /// The entry palette fade owns execution.
    FadeIn,
    /// The result delay owns execution before the return fade.
    ResultDelay(u8),
    /// The exit palette fade owns execution.
    FadeOut(u8),
    /// The child returns the contained exit code.
    Finished(u8),
}

#[derive(Clone, Copy)]
enum Phase {
    Running,
    FadeIn { level: u8, waits: u8 },
    Delay { started: u32, result: u8 },
    FadeOut { level: u8, waits: u8, result: u8 },
    Finished(u8),
}

/// Source state for diagnostics and exact control-flow tests, not a game UI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct MastermindState {
    /// Four current guess values in the original order.
    pub guess: [i32; 4],
    pub(crate) secret: [i32; 4],
    /// Four guessed digits followed by four feedback bitmap IDs per row.
    pub(crate) history: [[i32; 8]; 16],
    /// Current guess-history row.
    pub row: usize,
    /// Current stage of the result mechanism animation.
    pub mechanism_stage: i32,
    pub(crate) hover: [bool; 5],
    pub(crate) submit_held: bool,
    pub(crate) previous_buttons: u8,
    pub(crate) timer_origin: u32,
    pub(crate) elapsed: i32,
    pub(crate) solved: bool,
    /// Current polling, animation, or return phase.
    pub phase: MastermindPhase,
}

/// Mastermind runtime with its original input, frame, and return boundaries.
pub(crate) struct Mastermind {
    assets: Assets,
    framebuffer: Framebuffer,
    work: Framebuffer,
    background: Framebuffer,
    palette: [u8; 768],
    phase: Phase,
    permanent_keys: KeyState,
    guess: [i32; 4],
    secret: [i32; 4],
    history: [[i32; 8]; 16],
    row: usize,
    stage: i32,
    hover: [bool; 5],
    submit_held: bool,
    previous_buttons: u8,
    timer_origin: u32,
    elapsed: i32,
    solved: bool,
    first_fade: bool,
}

impl Mastermind {
    /// `root` contains SUB7. The program's missing-mouse/resource exits 10/11/12 are
    /// initialization failures, represented as errors rather than puzzle results.
    /// `bios_tick_low` is the low byte of BIOS ticks read at linear 0x46C.
    pub(crate) fn load(root: &Path, bios_tick_low: u8) -> Result<Self> {
        let assets = Assets::load(root)?;
        let guess = assets.guess;
        let secret = secret(assets.pool, u32::from(bios_tick_low));
        let mut background = Framebuffer::new();
        background.blit_fullscreen(assets.sprites[60].image());
        Ok(Self {
            assets,
            framebuffer: Framebuffer::new(),
            work: Framebuffer::new(),
            background,
            palette: [0; 768],
            phase: Phase::Running,
            permanent_keys: KeyState::default(),
            guess,
            secret,
            history: [[0; 8]; 16],
            row: 0,
            stage: 0,
            hover: [false; 5],
            submit_held: false,
            previous_buttons: 0,
            timer_origin: 0,
            elapsed: 0,
            solved: false,
            first_fade: true,
        })
    }

    /// A copy of the state its `Debug` output shows.
    pub(crate) fn state(&self) -> MastermindState {
        MastermindState {
            guess: self.guess,
            secret: self.secret,
            history: self.history,
            row: self.row,
            mechanism_stage: self.stage,
            hover: self.hover,
            submit_held: self.submit_held,
            previous_buttons: self.previous_buttons,
            timer_origin: self.timer_origin,
            elapsed: self.elapsed,
            solved: self.solved,
            phase: match self.phase {
                Phase::Running => MastermindPhase::Running,
                Phase::FadeIn { .. } => MastermindPhase::FadeIn,
                Phase::Delay { result, .. } => MastermindPhase::ResultDelay(result),
                Phase::FadeOut { result, .. } => MastermindPhase::FadeOut(result),
                Phase::Finished(result) => MastermindPhase::Finished(result),
            },
        }
    }

    /// One VGA retrace. Return 1 solved, 2 timeout, 3 sixteen wrong guesses,
    /// or 4 Escape/Alt+X, only after the original result wait/fade completes.
    /// Keeps the main branches and publication order (`0x115AC`).
    /// Mirrors the MMIND main loop at `0x115AC`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors MMIND main loop at 0x115AC, branch for branch"
    )]
    pub(crate) fn frame(&mut self, ticks: u32, input: Input) -> Option<u8> {
        self.permanent_keys.include(input.pressed);
        match self.phase {
            Phase::Finished(result) => return Some(result),
            Phase::FadeIn { level, waits } => {
                if waits > 1 {
                    self.phase = Phase::FadeIn {
                        level,
                        waits: waits - 1,
                    };
                } else {
                    self.publish_palette(level);
                    if level == 16 {
                        self.first_fade = false;
                        self.timer_origin = ticks;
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
            Phase::Delay { started, result } => {
                self.elapsed = crate::num::signed_dword(ticks.wrapping_sub(started));
                if self.elapsed >= 216 {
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
        // 0x1175D checks IRQ-latched state before copying the held snapshot.
        if self.permanent_keys.cancel() {
            self.phase = Phase::FadeOut {
                level: 15,
                waits: 4,
                result: 4,
            };
            return None;
        }
        self.permanent_keys = input.held;
        self.work = self.background.clone();
        // Timeout is checked before click handling and publication.
        if self.stage == 32 {
            self.begin_delay(ticks, 2);
            return None;
        }
        if input.buttons == 1 && self.previous_buttons == 0 {
            for index in 0..4 {
                if self.hover[index] {
                    self.guess[index] += 1;
                    if self.guess[index] == 10 {
                        self.guess[index] = 0;
                    }
                }
            }
            if self.hover[4] {
                self.submit_held = true;
                self.history[self.row][..4].copy_from_slice(&self.guess);
                self.evaluate();
                self.work = self.background.clone();
                self.paint_row();
                self.draw(20 + crate::num::index(self.stage), 123, 118);
                self.background = self.work.clone();
                if self.solved {
                    self.paint_digits_and_time(ticks);
                    self.paint_cursor(input);
                    self.publish();
                    self.begin_delay(ticks, 1);
                    return None;
                }
                self.row += 1;
                if self.row == 16 {
                    // 0x11BDD blocks before publishing this last guess.
                    self.begin_delay(ticks, 3);
                    return None;
                }
            }
        }
        if input.buttons == 0 {
            self.submit_held = false;
        }
        // The original keeps only BX's low byte.
        self.previous_buttons = crate::num::low_byte(i32::from(input.buttons));
        self.paint_digits_and_time(ticks);
        self.paint_cursor(input);
        self.publish();
        if self.first_fade {
            self.phase = Phase::FadeIn { level: 0, waits: 4 };
        }
        None
    }

    fn begin_delay(&mut self, ticks: u32, result: u8) {
        self.timer_origin = ticks;
        self.phase = Phase::Delay {
            started: ticks,
            result,
        };
    }

    fn publish(&mut self) {
        self.framebuffer = self.work.clone();
    }

    fn publish_palette(&mut self, level: u8) {
        for (out, &value) in self.palette.iter_mut().zip(&self.assets.palette) {
            *out = crate::timing::faded(value, level);
        }
    }

    fn draw(&mut self, sprite: usize, x: i32, y: i32) {
        self.work
            .blit_sprite(self.assets.sprites[sprite].image(), x, y);
    }

    /// 0x11170 keeps unique guess values in encounter order; the secret is
    /// sampled without replacement. Feedback is then sorted exact-first.
    fn evaluate(&mut self) {
        let mut unique = [0; 4];
        unique[0] = self.guess[0];
        let mut count = 1;
        for &digit in &self.guess[1..] {
            if !unique[..count].contains(&digit) {
                unique[count] = digit;
                count += 1;
            }
        }
        let feedback = &mut self.history[self.row][4..];
        for (index, &digit) in unique[..count].iter().enumerate() {
            for position in 0..4 {
                if digit == self.secret[position] {
                    feedback[index] = if self.secret[position] == self.guess[position] {
                        53
                    } else {
                        54
                    };
                }
            }
        }
        let exact = feedback[..count]
            .iter()
            .filter(|&&value| value == 53)
            .count();
        let misplaced = feedback[..count]
            .iter()
            .filter(|&&value| value == 54)
            .count();
        feedback[..exact].fill(53);
        feedback[exact..exact + misplaced].fill(54);
        feedback[exact + misplaced..].fill(0);
        self.solved = feedback.iter().all(|&value| value == 53);
    }

    fn paint_row(&mut self) {
        let y = 47 + crate::num::count(self.row) * 8;
        for column in 0u16..4 {
            let digit = self.history[self.row][usize::from(column)];
            self.draw(
                10 + crate::num::index(digit),
                227 + i32::from(column) * 7,
                y,
            );
        }
        for column in 0u16..4 {
            let feedback = self.history[self.row][usize::from(column) + 4];
            if matches!(feedback, 53 | 54) {
                self.draw(crate::num::index(feedback), 262 + i32::from(column) * 7, y);
            }
        }
    }

    fn paint_digits_and_time(&mut self, ticks: u32) {
        for (column, x) in [48, 90, 133, 176].into_iter().enumerate() {
            self.draw(crate::num::index(self.guess[column]), x, 45);
        }
        if self.submit_held {
            self.draw(59, 62, 127);
        }
        self.elapsed = crate::num::signed_dword(ticks.wrapping_sub(self.timer_origin));
        self.draw(20 + crate::num::index(self.stage), 123, 118);
        // 0x11588: strict signed >254, one increment, after drawing.
        if self.elapsed > 254 {
            self.stage += 1;
            self.timer_origin = ticks;
        }
    }

    /// 0x10F2C updates hover flags after all click decisions. The modified
    /// cursor origin participates in subsequent hit checks in source order.
    fn paint_cursor(&mut self, input: Input) {
        let mut x = input.mouse_x;
        let mut y = input.mouse_y;
        let mut bitmap = 55;
        for (index, (left, right, top, bottom, draw_x, draw_y)) in [
            (33, 67, 65, 94, 30, 45),
            (76, 111, 69, 101, 74, 50),
            (120, 152, 64, 94, 115, 43),
            (162, 194, 70, 98, 158, 50),
        ]
        .into_iter()
        .enumerate()
        {
            self.hover[index] = x > left && x < right && y > top && y < bottom;
            if self.hover[index] {
                x = draw_x;
                y = draw_y;
                bitmap = 56 + usize::from(input.buttons == 1);
            }
        }
        self.hover[4] = x > 62 && x < 80 && y > 127 && y < 145;
        if self.hover[4] {
            x = 48;
            y = 108;
            bitmap = 58;
        }
        self.draw(bitmap, x, y);
    }
}

/// 0x110FC calls the Watcom generator four times, reducing the pool each time.
fn secret(mut pool: [i32; 10], mut seed: u32) -> [i32; 4] {
    std::array::from_fn(|index| {
        seed = seed.wrapping_mul(0x41C6_4E6D).wrapping_add(0x3039);
        let selected = crate::num::wide((seed >> 16) & 0x7FFF) % (10 - index);
        let value = pool[selected];
        pool[selected] = pool[9 - index];
        value
    })
}

#[cfg(test)]
#[path = "mastermind_tests.rs"]
mod tests;

impl Child for Mastermind {
    fn retrace(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        Ok(self.frame(ticks, input))
    }

    fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    fn palette(&self) -> &[u8; 768] {
        &self.palette
    }
}

impl std::fmt::Debug for Mastermind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Mastermind")
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

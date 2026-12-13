//! `SUB2/PUZZLE.EXE`, main `0x112E8`, with the boards its executable ships.
//!
//! Each frame represents one VGA retrace. Timer ticks advance independently at
//! PIT divisor 0x4000. OLD.PUZ persistence is an explicit caller-owned event.

mod assets;

use super::{Child, Input, KeyState};
use crate::video::Framebuffer;
use crate::{Error, Result};
use assets::Assets;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Observable phases of the child polling and return loops.
pub(crate) enum PuzzlePhase {
    /// The interactive loop owns execution.
    Running,
    /// The entry palette fade owns execution.
    FadeIn,
    /// The result delay owns execution before the return fade.
    ResultDelay,
    /// The exit palette fade owns execution.
    FadeOut(u8),
    /// The child returns the contained exit code.
    Finished(u8),
}

#[derive(Clone, Copy)]
enum Phase {
    Running,
    FadeIn { level: u8, waits: u8 },
    Delay { started: u32 },
    FadeOut { level: u8, waits: u8, result: u8 },
    Finished(u8),
}

/// Source state for diagnostics and control-flow tests, not gameplay UI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PuzzleState {
    /// Sixteen tile IDs in board order.
    pub board: [u8; 16],
    /// Blank cell coordinates in the board.
    pub blank: [i32; 2],
    pub(crate) clicked: [i32; 2],
    pub(crate) delta: [i32; 2],
    /// Animated tile displacement in display pixels.
    pub offset: [i32; 2],
    pub(crate) animation: bool,
    pub(crate) solved: bool,
    pub(crate) selected_level: i32,
    pub(crate) previous_buttons: u8,
    pub(crate) timer_origin: u32,
    pub(crate) elapsed: i32,
    /// Current polling, animation, or return phase.
    pub phase: PuzzlePhase,
}

/// Puzzle runtime with its original input, frame, and return boundaries.
pub(crate) struct Puzzle {
    assets: Assets,
    framebuffer: Box<Framebuffer>,
    work: Box<Framebuffer>,
    background: Box<Framebuffer>,
    palette: [u8; 768],
    phase: Phase,
    permanent_keys: KeyState,
    board: [u8; 16],
    blank: [i32; 2],
    clicked: [i32; 2],
    delta: [i32; 2],
    offset: [i32; 2],
    animation: bool,
    solved: bool,
    selected_level: i32,
    previous_buttons: u8,
    timer_origin: u32,
    elapsed: i32,
    first_fade: bool,
    saved_board: Option<[u8; 16]>,
}

impl Puzzle {
    /// `root` contains SUB2. Resume corresponds to original argument 1; false
    /// corresponds to argument 0. None means OLD.PUZ could not be opened.
    /// Short files leave the unread BSS board bytes zero, as the original does.
    /// The program's missing-mouse/resource exits 10/11/12 are initialization errors.
    pub(crate) fn load(
        root: &Path,
        resume: bool,
        bios_tick_low: u8,
        old_board: Option<&[u8]>,
    ) -> Result<Self> {
        let assets = Assets::load(root)?;
        let mut board = [0; 16];
        let mut blank = [0; 2];
        let mut selected_level = 0;
        if let Some(bytes) = old_board.filter(|_| resume) {
            let count = bytes.len().min(board.len());
            board[..count].copy_from_slice(&bytes[..count]);
            // 0x11366: column outermost; duplicate blanks retain the last match.
            for x in 0u16..4 {
                for y in 0u16..4 {
                    if board[usize::from(y * 4 + x)] == 15 {
                        blank = [i32::from(x), i32::from(y)];
                    }
                }
            }
        } else {
            selected_level = initial_level(bios_tick_low);
            board = assets.boards[crate::num::index(selected_level)];
            // 0x10FB7: initialization scans row first, then column.
            for (index, &tile) in (0u16..).zip(&board) {
                if tile == 15 {
                    blank = [i32::from(index % 4), i32::from(index / 4)];
                }
            }
        }
        if board
            .iter()
            .any(|&tile| usize::from(tile) >= assets.sprites.len())
        {
            return Err(Error::format(
                "PUZZLE board references an unloaded original sprite; original memory behavior is unsupported",
            ));
        }
        let mut background = Box::new(Framebuffer::new());
        background.blit_fullscreen(assets.sprites[17].image());
        Ok(Self {
            assets,
            framebuffer: Box::new(Framebuffer::new()),
            work: Box::new(Framebuffer::new()),
            background,
            palette: [0; 768],
            phase: Phase::Running,
            permanent_keys: KeyState::default(),
            board,
            blank,
            clicked: [0; 2],
            delta: [0; 2],
            offset: [0; 2],
            animation: false,
            solved: false,
            selected_level,
            previous_buttons: 0,
            timer_origin: 0,
            elapsed: 0,
            first_fade: true,
            saved_board: None,
        })
    }

    /// A copy of the state its `Debug` output shows.
    pub(crate) fn state(&self) -> PuzzleState {
        PuzzleState {
            board: self.board,
            blank: self.blank,
            clicked: self.clicked,
            delta: self.delta,
            offset: self.offset,
            animation: self.animation,
            solved: self.solved,
            selected_level: self.selected_level,
            previous_buttons: self.previous_buttons,
            timer_origin: self.timer_origin,
            elapsed: self.elapsed,
            phase: match self.phase {
                Phase::Running => PuzzlePhase::Running,
                Phase::FadeIn { .. } => PuzzlePhase::FadeIn,
                Phase::Delay { .. } => PuzzlePhase::ResultDelay,
                Phase::FadeOut { result, .. } => PuzzlePhase::FadeOut(result),
                Phase::Finished(result) => PuzzlePhase::Finished(result),
            },
        }
    }

    /// Return the original result 1 (solved) or 2 (canceled) after its fade.
    /// Keeps the main branches and click/publication order (`0x112E8`).
    /// Mirrors the PUZZLE main loop at `0x112E8`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors PUZZLE main loop at 0x112E8, branch for branch"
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
            Phase::Delay { started } => {
                self.elapsed = crate::num::signed_dword(ticks.wrapping_sub(started));
                if self.elapsed >= 216 {
                    self.phase = Phase::FadeOut {
                        level: 15,
                        waits: 4,
                        result: 1,
                    };
                }
                return None;
            }
            Phase::Running => {}
        }
        // 0x11543 checks the IRQ latch before the held-key copy and pending move.
        if self.permanent_keys.cancel() {
            self.saved_board = Some(self.board);
            self.phase = Phase::FadeOut {
                level: 15,
                waits: 4,
                result: 2,
            };
            return None;
        }
        self.permanent_keys = input.held;
        self.work = self.background.clone();
        self.paint_board();
        if input.buttons == 1 && self.previous_buttons == 0 && !self.animation {
            self.clicked = [
                input.mouse_x.wrapping_sub(38) / 40,
                input.mouse_y.wrapping_sub(19) / 40,
            ];
            self.delta = [
                self.blank[0] - self.clicked[0],
                self.blank[1] - self.clicked[1],
            ];
            if self.clicked.iter().all(|value| (0..4).contains(value))
                && ((self.delta[0].abs() == 1 && self.delta[1] == 0)
                    || (self.delta[0] == 0 && self.delta[1].abs() == 1))
            {
                self.animation = true;
                self.offset = [0; 2];
            }
        }
        // The original keeps only BX's low byte.
        self.previous_buttons = crate::num::low_byte(i32::from(input.buttons));
        // 0x116A0 advances offsets even when the previous click was rejected.
        for (offset, delta) in self.offset.iter_mut().zip(self.delta) {
            if delta > 0 && *offset < 40 {
                *offset += 5;
            }
            if delta < 0 && *offset > -40 {
                *offset -= 5;
            }
            if delta == 0 {
                *offset = 0;
            }
        }
        if self.solved {
            self.paint_board();
            self.publish(input);
            self.timer_origin = ticks;
            self.elapsed = 0;
            self.phase = Phase::Delay { started: ticks };
        } else {
            self.publish(input);
            if self.first_fade {
                self.phase = Phase::FadeIn { level: 0, waits: 4 };
            }
        }
        None
    }

    fn publish_palette(&mut self, level: u8) {
        for (output, source) in self.palette.iter_mut().zip(self.assets.palette) {
            *output = crate::timing::faded(source, level);
        }
    }

    fn publish(&mut self, input: Input) {
        self.work.blit_sprite(
            self.assets.sprites[16].image(),
            input.mouse_x,
            input.mouse_y,
        );
        self.framebuffer = self.work.clone();
    }

    fn paint_board(&mut self) {
        for y in 0u16..4 {
            for x in 0u16..4 {
                let tile = usize::from(self.board[usize::from(y * 4 + x)]);
                let moving = self.animation && self.clicked == [i32::from(x), i32::from(y)];
                let dx = 38 + i32::from(x) * 40 + if moving { self.offset[0] } else { 0 };
                let dy = 19 + i32::from(y) * 40 + if moving { self.offset[1] } else { 0 };
                self.work
                    .blit_sprite(self.assets.sprites[tile].image(), dx, dy);
            }
        }
        // 0x11220 commits only after rendering every tile at its current offset.
        if self.animation && self.offset.iter().any(|&value| matches!(value, -40 | 40)) {
            let source = crate::num::index(self.clicked[1] * 4 + self.clicked[0]);
            let blank = crate::num::index(self.blank[1] * 4 + self.blank[0]);
            self.board[blank] = self.board[source];
            self.board[source] = 15;
            self.blank = self.clicked;
            self.animation = false;
            self.solved = self
                .board
                .iter()
                .enumerate()
                .all(|(index, &tile)| usize::from(tile) == index);
        }
    }
}

fn initial_level(bios_tick_low: u8) -> i32 {
    let seed = u32::from(bios_tick_low)
        .wrapping_mul(0x41C6_4E6D)
        .wrapping_add(0x3039);
    crate::num::signed_dword(((seed >> 16) & 0x7FFF) % 5)
}

#[cfg(test)]
#[path = "puzzle_tests.rs"]
mod tests;

impl Child for Puzzle {
    fn retrace(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        Ok(self.frame(ticks, input))
    }

    fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    fn palette(&self) -> &[u8; 768] {
        &self.palette
    }

    /// The original's `Save_` runs before the cancellation fade; the game
    /// writes these bytes to `OLD.PUZ` as soon as they are handed over.
    fn take_saved_board(&mut self) -> Option<[u8; 16]> {
        self.saved_board.take()
    }
}

impl std::fmt::Debug for Puzzle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Puzzle")
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

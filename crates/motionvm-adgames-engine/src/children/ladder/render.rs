//! VLADDER bitmap composition and actor animation.

use super::Ladder;
use super::assets::{COLUMNS, ROWS};

impl Ladder {
    pub(super) fn draw(&mut self, bitmap: usize, x: i32, y: i32) {
        self.framebuffer
            .blit_sprite(self.assets.sprites[bitmap].image(), x, y);
    }

    pub(super) fn paint_board(&mut self) {
        if self.horizontal_offset != 0 {
            for (y, row) in (0i32..).zip(0..ROWS) {
                for (x, column) in (0i32..).zip(0..COLUMNS) {
                    let shift = if y == self.selected_y {
                        self.horizontal_offset
                    } else {
                        0
                    };
                    self.draw(
                        usize::from(self.board[row * COLUMNS + column]),
                        171 + x * 12 + shift,
                        34 + y * 12,
                    );
                }
            }
        } else {
            for (x, column) in (0i32..).zip(0..COLUMNS) {
                for (y, row) in (0i32..).zip(0..ROWS) {
                    let shift = if x == self.selected_x {
                        self.vertical_offset
                    } else {
                        0
                    };
                    self.draw(
                        usize::from(self.board[row * COLUMNS + column]),
                        171 + x * 12,
                        34 + y * 12 + shift,
                    );
                }
            }
        }
    }

    pub(super) fn paint_actor(&mut self, ticks: u32, animation_elapsed: i32) {
        let bitmap = if !self.left_animation || self.fade_first {
            33
        } else {
            if animation_elapsed >= 10 {
                self.animation_frame = if self.animation_frame < 3 {
                    self.animation_frame + 1
                } else {
                    0
                };
                self.old_animation_time = ticks;
            }
            self.assets.animations[self.animation - 1][self.animation_frame]
        };
        self.draw(bitmap, 43, 29);
    }

    pub(super) fn paint_mouth_and_steps(&mut self) {
        self.draw(20, 207, 177);
        let steps = self.steps_made % 100;
        self.draw(23 + crate::num::sign_extended_index(steps / 10), 219, 184);
        self.draw(23 + crate::num::sign_extended_index(steps % 10), 227, 184);
    }
}

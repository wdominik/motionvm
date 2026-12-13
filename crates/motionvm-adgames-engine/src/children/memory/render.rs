//! MEMORY `Put_Bms_` drawing, counter updates, and transfer animation at `0x1110C`.

use super::{Memory, Phase, elapsed};

impl Memory {
    pub(super) fn draw(&mut self, bitmap: i32, x: i32, y: i32) {
        self.draw_clipped(bitmap, x, y, x, y);
    }

    fn draw_clipped(&mut self, bitmap: i32, x: i32, y: i32, clip_x: i32, clip_y: i32) {
        let Some(sprite) = usize::try_from(bitmap)
            .ok()
            .and_then(|i| self.assets.sprites.get(i))
        else {
            self.phase = Phase::InvalidMemoryAccess;
            return;
        };
        let image = sprite.image();
        let width = i32::from(image.header.width).min(320 - clip_x);
        let height = i32::from(image.header.height).min(200 - clip_y);
        for column in (0..image.header.width).take_while(|&column| i32::from(column) < width) {
            for row in (0..image.header.height).take_while(|&row| i32::from(row) < height) {
                let color = image.pixel(column, row);
                if color != 0 {
                    self.framebuffer
                        .put(x + i32::from(column), y + i32::from(row), color);
                }
            }
        }
    }

    fn character(&mut self, bitmap: i32) {
        self.draw(bitmap, 233, 101);
    }
    fn question_image(&mut self) {
        self.draw(
            48 + crate::num::count(self.questions[self.question_index]),
            54,
            14,
        );
    }

    pub(super) fn publish_palette(&mut self, level: u8) {
        for (dest, source) in self.palette.iter_mut().zip(self.assets.palette) {
            *dest = crate::timing::faded(source, level);
        }
    }

    /// Keeps counter updates and drawing ordered as `Put_Bms_` at `0x1110C..0x124B4`.
    /// Mirrors the MEMORY `Put_Bms_` at `0x1110C`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors MEMORY `Put_Bms_` at 0x1110C, branch for branch"
    )]
    pub(super) fn paint_and_update(&mut self, now: u32) {
        // Digits are captured BEFORE the counters are updated (0x11117).
        let learning_digits = [self.learning_time / 10, self.learning_time % 10];
        let question_digits = [self.question_time / 10, self.question_time % 10];
        let time = elapsed(now, self.old_time);
        if self.begin {
            if time > 32 && self.visible_objects < 9 {
                self.visible_objects += 1;
                self.old_time = now;
            } else if self.visible_objects == 9 {
                self.old_door_time = now;
            }
        } else if elapsed(now, self.old_door_time) > 10 && self.doors_closed < 9 {
            self.door_states[self.doors_closed] = 1;
            self.doors_closed += 1;
            self.old_door_time = now;
        }
        if time < 1080 && self.learning_counter.wrapping_add(1).wrapping_mul(72) < time {
            self.learning_counter = self.learning_counter.wrapping_add(1);
            self.learning_time = self.learning_time.wrapping_sub(1);
        }
        if time > 1080 {
            self.begin = false;
            self.learning_time = 0;
        }
        if self.old_question_time != 0 {
            self.question_elapsed = elapsed(now, self.old_question_time);
        }
        if self.question_elapsed < 576
            && self.question_counter.wrapping_add(1).wrapping_mul(72) < self.question_elapsed
        {
            self.question_counter = self.question_counter.wrapping_add(1);
            self.question_time = self.question_time.wrapping_sub(1);
        }
        if self.question_elapsed > 576 {
            self.question_time = 0;
            self.answer = 2;
            self.wrong_answers = self.wrong_answers.wrapping_add(1);
            self.old_question_time = now;
            if self.remaining_questions != 0 {
                self.question_index = self.random_index() % self.remaining_questions;
            }
        }
        for index in 0..self.visible_objects {
            let object = self.objects[index];
            self.draw(39 + crate::num::count(object.identity), object.x, object.y);
        }
        for door in 0..9 {
            if door == self.selected_door {
                continue;
            }
            let bitmap = door + if self.door_states[door] != 0 { 0 } else { 9 };
            let [x, y] = self.assets.doors[door];
            self.draw(crate::num::count(bitmap), x, y);
        }
        let selected_open = (self.answer == 1
            || self.doors_closed == 0
            || self.answer == 2
            || self.door_states[self.selected_door] == 0)
            && self.question_time > 0;
        let [x, y] = self.assets.doors[self.selected_door];
        self.draw(
            crate::num::count(self.selected_door + if selected_open { 9 } else { 0 }),
            x,
            y,
        );
        if self.doors_closed == 9 {
            if time < 1210 {
                self.old_animation_time = now;
                self.character(34);
            } else if time > 1280 {
                self.question_active = true;
            } else if !self.question_active {
                self.character(28);
                self.question_image();
                if self.old_question_time == 0 {
                    self.old_question_time = now;
                }
            }
        } else {
            self.character(38);
        }
        if self.answer == 0 {
            let digits = if self.old_question_time != 0 && !self.begin {
                question_digits
            } else {
                learning_digits
            };
            self.draw(18 + digits[0], 27, 152);
            self.draw(18 + digits[1], 36, 152);
        }
        if self.question_active && self.answer == 0 {
            if elapsed(now, self.old_animation_time) < 10 {
                self.draw_transfer();
            } else {
                self.mouth = self.mouth.abs_diff(1);
                self.old_animation_time = now;
                self.advance_transfer();
            }
            self.character(32 + crate::num::count(self.mouth));
            self.question_image();
            if self.old_question_time == 0 {
                self.old_question_time = now;
            }
        }
        self.paint_answer(now);
    }

    pub(super) fn draw_transfer(&mut self) {
        let transfer = self.transfers[self.selected_transfer];
        let base = self.assets.swap_frames[transfer.first];
        let record =
            if self.swap_forward && self.swap_frame < 4 && self.swap_segment < transfer.count {
                Some((transfer.first + self.swap_segment, self.swap_frame))
            } else if self.swap_backward {
                // 0x11AAC uses segment-1 and frame-1. Reachable reverse states
                // have segment/frame >=1; zero would be an original invalid read.
                if self.swap_segment == 0 || self.swap_frame == 0 {
                    self.phase = Phase::InvalidMemoryAccess;
                    return;
                }
                Some((transfer.first + self.swap_segment - 1, self.swap_frame - 1))
            } else {
                None
            };
        let Some((index, frame)) = record else {
            return;
        };
        let Some(record) = self.assets.swap_frames.get(index) else {
            self.phase = Phase::InvalidMemoryAccess;
            return;
        };
        let Some(&bitmap) = record.bitmaps.get(frame) else {
            self.phase = Phase::InvalidMemoryAccess;
            return;
        };
        if bitmap != 0 {
            self.draw_clipped(
                crate::num::count(bitmap),
                record.x,
                record.y,
                base.x,
                base.y,
            );
        }
    }

    pub(super) fn advance_transfer(&mut self) {
        let transfer = self.transfers[self.selected_transfer];
        if self.swap_forward && self.swap_frame < 4 && self.swap_segment < transfer.count {
            if self.swap_frame < 3 {
                self.swap_frame += 1;
            } else if self.swap_segment < transfer.count - 1 {
                self.swap_frame = 0;
                self.swap_segment += 1;
            } else {
                self.swap_frame = 4;
                self.swap_forward = false;
                self.swap_backward = true;
                self.swap_segment = transfer.count;
            }
        } else if self.swap_backward && self.swap_frame > 0 {
            if self.swap_frame > 1 {
                self.swap_frame -= 1;
            } else if self.swap_segment > 1 {
                self.swap_frame = 4;
                self.swap_segment -= 1;
            } else {
                self.swap_segment = 0;
                self.swap_frame = 0;
                self.swap_backward = false;
            }
        }
    }

    fn paint_answer(&mut self, now: u32) {
        if self.answer != 1 && self.answer != 2 {
            return;
        }
        let time = elapsed(now, self.old_animation_time);
        let correct = self.answer == 1;
        self.draw(if correct { 58 } else { 57 }, 54, 14);
        let sequence = if correct {
            [35, 36, 37, 36, 35]
        } else {
            [29, 30, 31, 30, 30]
        };
        if time < 75 {
            // The source's first branch also accepts negative signed deltas.
            let index = if time < 15 {
                0
            } else {
                crate::num::index(time / 15)
            };
            self.character(sequence[index]);
            return;
        }
        self.character(29);
        self.question_active = true;
        self.answer = 0;
        self.selected_door = 0;
        self.question_time = 8;
        self.question_counter = 0;
        self.old_question_time = now;
        if !self.hard {
            return;
        }
        if correct {
            self.eliminate_transfers();
        }
        if self.eligible_transfers == 0 {
            return;
        }
        self.swap_forward = true;
        self.selected_transfer = self.random_index() % self.eligible_transfers;
        let transfer = self.transfers[self.selected_transfer];
        let a = self
            .objects
            .iter()
            .position(|object| object.door == transfer.doors[0]);
        let b = self
            .objects
            .iter()
            .position(|object| object.door == transfer.doors[1]);
        let (Some(a), Some(b)) = (a, b) else {
            self.phase = Phase::InvalidMemoryAccess;
            return;
        };
        let identity = self.objects[a].identity;
        self.objects[a].identity = self.objects[b].identity;
        self.objects[b].identity = identity;
    }

    pub(super) fn eliminate_transfers(&mut self) {
        // 0x1108C stable in-place compaction; removed doors never participate.
        let mut count = 0;
        for index in 0..self.eligible_transfers {
            let transfer = self.transfers[index];
            if self.door_states[transfer.doors[0]] != 0 && self.door_states[transfer.doors[1]] != 0
            {
                self.transfers[count] = transfer;
                count += 1;
            }
        }
        self.eligible_transfers = count;
    }
}

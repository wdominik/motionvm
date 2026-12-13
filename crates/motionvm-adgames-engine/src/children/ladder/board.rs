//! Board insertion, scrolling, and path search from VLADDER.

use super::assets::{self, COLUMNS, ROWS};
use super::{Ladder, Phase};

impl Ladder {
    /// `InitLab` `0x11744`; intentionally does not reset `iAnim` or `bLeftAnim` at 0.
    pub(super) fn initialize_board(&mut self, ticks: u32) {
        self.board = self.assets.boards[self.level];
        self.frames = 0;
        self.steps_made = 0;
        self.can_rotate = true;
        self.scroll = 0;
        self.exit_pending = false;
        self.begin = true;
        self.mouth = false;
        self.eyes = false;
        self.path_found = false;
        self.cursor = self.assets.cursors[self.level];
        self.vertical_offset = 0;
        self.horizontal_offset = 0;
        self.old_time = ticks;
        self.steps = self.assets.steps[self.level];
        self.animation_frame = 0;
        if self.level != 0 {
            self.left_animation = true;
            self.old_animation_time = ticks;
        }
        self.old_level_time = ticks;
    }

    /// A click inserts only when BX is exactly 1, the left button alone.
    pub(super) fn accept_insertion(&mut self, ticks: u32, buttons: u16) {
        if buttons != 1
            || self.previous_buttons != 0
            || self.mouse_x <= 152
            || self.mouse_y <= 16
            || self.begin
            || self.exit_pending
            || self.path_found
        {
            return;
        }
        self.selected_x = (self.mouse_x - 164) / 12;
        self.selected_y = (self.mouse_y - 28) / 12;
        let x = self.selected_x;
        let y = self.selected_y;
        let odd_row = y % 2 != 0 && y < 5 && y != 0;
        let odd_column = x % 2 != 0 && x < 9 && x != 0;
        let direction = if x == 0 && odd_row && self.mouse_x < 164 {
            8
        } else if x == 9 && odd_row {
            2
        } else if y == 0 && odd_column && self.mouse_y < 28 {
            4
        } else if y == 5 && odd_column {
            1
        } else {
            return;
        };
        self.scroll = direction;
        self.mouth = true;
        self.steps = self.steps.wrapping_sub(1);
        self.steps_made = self.steps_made.wrapping_add(1);
        self.old_time = ticks;
    }

    /// Jump table 0x11928, dispatch at 0x11D71. Offset reaches +/-12 for one
    /// published frame before the next iteration exchanges the edge tile.
    pub(super) fn advance_scroll(&mut self, ticks: u32) {
        let complete = match self.scroll {
            1 => self.vertical_offset == -12,
            2 => self.horizontal_offset == -12,
            4 => self.vertical_offset == 12,
            8 => self.horizontal_offset == 12,
            _ => return,
        };
        if complete {
            let direction = self.scroll;
            self.vertical_offset = 0;
            self.horizontal_offset = 0;
            self.scroll = 0;
            if !self.shift(direction) {
                self.phase = Phase::InvalidMemoryAccess;
                return;
            }
            if self.search_path() {
                self.old_level_time = ticks;
                self.level_elapsed = 0;
                self.animation += 1;
                if self.level > assets::LEVELS - 2 {
                    self.exit_pending = true;
                } else {
                    self.path_found = true;
                    self.left_animation = true;
                }
            }
            return;
        }
        match self.scroll {
            1 => {
                self.mouse_x = self.selected_x * 12 + 171;
                self.mouse_y = self.vertical_offset + 90;
                self.vertical_offset -= 4;
            }
            2 => {
                self.mouse_y = self.selected_y * 12 + 34;
                self.mouse_x = self.horizontal_offset + 275;
                self.horizontal_offset -= 4;
            }
            4 => {
                self.vertical_offset += 4;
                self.mouse_x = self.selected_x * 12 + 171;
                self.mouse_y = (self.selected_y - 1) * 12 + 34 + self.vertical_offset;
            }
            8 => {
                self.horizontal_offset += 4;
                self.mouse_x = (self.selected_x - 1) * 12 + 171 + self.horizontal_offset;
                self.mouse_y = self.selected_y * 12 + 34;
            }
            _ => unreachable!("validated ladder scroll direction"),
        }
    }

    /// 0x11454 / 0x114A0 / 0x114EC / 0x11548, including the spare-tile exchange.
    fn shift(&mut self, direction: u8) -> bool {
        if (matches!(direction, 8 | 2) && !(0..5).contains(&self.selected_y))
            || (matches!(direction, 1 | 4) && !(0..9).contains(&self.selected_x))
        {
            return false;
        }
        match direction {
            8 | 2 => {
                let row = crate::num::index(self.selected_y) * COLUMNS;
                if direction == 8 {
                    let removed = self.board[row + 8];
                    self.board.copy_within(row..row + 8, row + 1);
                    self.board[row] = self.cursor;
                    self.cursor = removed;
                } else {
                    let removed = self.board[row];
                    self.board.copy_within(row + 1..row + 9, row);
                    self.board[row + 8] = self.cursor;
                    self.cursor = removed;
                }
            }
            1 | 4 => {
                let column = crate::num::index(self.selected_x);
                if direction == 1 {
                    let removed = self.board[column];
                    for row in 0..4 {
                        self.board[row * 9 + column] = self.board[(row + 1) * 9 + column];
                    }
                    self.board[36 + column] = self.cursor;
                    self.cursor = removed;
                } else {
                    let removed = self.board[36 + column];
                    for row in (1..5).rev() {
                        self.board[row * 9 + column] = self.board[(row - 1) * 9 + column];
                    }
                    self.board[column] = self.cursor;
                    self.cursor = removed;
                }
            }
            _ => unreachable!("validated ladder shift direction"),
        }
        true
    }

    /// BX exactly 2, the right button alone, turns the piece, as Space does.
    pub(super) fn rotate_cursor(&mut self, buttons: u16) {
        if (buttons == 2 || self.permanent_keys.space)
            && self.horizontal_offset == 0
            && self.vertical_offset == 0
        {
            if self.can_rotate {
                self.cursor = self.assets.rotations[usize::from(self.cursor)];
            }
            self.can_rotate = false;
        } else {
            self.can_rotate = true;
        }
    }

    /// `SearchPath` `0x115A4` constructs mutual connections before `BACK_TRACK`.
    pub(super) fn search_path(&mut self) -> bool {
        self.work.fill(0);
        for y in 1..ROWS {
            for x in 0..COLUMNS {
                let p = y * 9 + x;
                if self.board[p] & 1 != 0 && self.board[p - 9] & 4 != 0 {
                    self.work[p] |= 1;
                }
            }
        }
        for y in 0..ROWS {
            for x in 1..COLUMNS {
                let p = y * 9 + x;
                if self.board[p] & 2 != 0 && self.board[p - 1] & 8 != 0 {
                    self.work[p] |= 2;
                }
            }
        }
        for y in 0..ROWS - 1 {
            for x in 0..COLUMNS {
                let p = y * 9 + x;
                if self.board[p] & 4 != 0 && self.board[p + 9] & 1 != 0 {
                    self.work[p] |= 4;
                }
            }
        }
        for y in 0..ROWS {
            for x in 0..COLUMNS - 1 {
                let p = y * 9 + x;
                if self.board[p] & 8 != 0 && self.board[p + 1] & 2 != 0 {
                    self.work[p] |= 8;
                }
            }
        }
        self.back_track(
            0,
            self.assets.start_x[self.level],
            self.assets.start_y[self.level],
        )
    }

    /// 0x10E20: negated masks mark visited cells; successful unwind replaces
    /// the backtrack masks with `aiDir_Sel` entries in original direction order.
    fn back_track(&mut self, depth: usize, x: i32, y: i32) -> bool {
        let position = crate::num::index(y * crate::num::count(COLUMNS) + x);
        let mask = self.work[position];
        if mask < 0 {
            return false;
        }
        self.backtrack[depth] = mask;
        self.work[position] = -mask;
        if x == self.assets.end_x[self.level] && y == self.assets.end_y[self.level] {
            self.total_backtrack = crate::num::count(depth) - 1;
            return true;
        }
        for order in 0..4 {
            let direction = self.backtrack[depth] & self.assets.direction_order[order];
            if direction == 0 {
                continue;
            }
            let index =
                crate::num::index(self.assets.direction_index[crate::num::index(direction)]);
            if self.back_track(
                depth + 1,
                x + self.assets.delta_x[index],
                y + self.assets.delta_y[index],
            ) {
                self.backtrack[depth] =
                    self.assets.direction_select[crate::num::index(self.backtrack[depth])];
                return true;
            }
            self.backtrack[depth] &= !direction;
            if self.backtrack[depth] == 0 {
                return false;
            }
        }
        false
    }
}

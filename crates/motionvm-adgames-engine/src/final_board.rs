//! Final evidence arrangement, `0x3B060..0x3BB5C`.
//!
//! The game loop retains the blocking caller and drives this modal loop. Card
//! geometry, cursor identities, weights, and text pointers are original data.

use crate::Result;
use crate::board::Card;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6978E]`: Evaluation deadline slot.
const EVALUATION_TIMER: usize = 5;

/// `D[68F98]`: Final-board evaluation latch.
const FINAL_BOARD_EVALUATED: usize = 0xC8;

pub(crate) struct State {
    pub(crate) active: bool,
    pub(crate) solved: bool,
    hover_text: [String; 12],
}

impl State {
    pub(crate) fn new(game: &Game) -> Result<Self> {
        let pointers = game.data.exe.va_slice(0x114C4, 48)?;
        let mut hover_text = std::array::from_fn(|_| String::new());
        for (text, bytes) in hover_text.iter_mut().zip(pointers.as_chunks::<4>().0) {
            *text = original_text(game, u32::from_le_bytes(*bytes))?;
        }
        Ok(Self {
            active: true,
            solved: false,
            hover_text,
        })
    }

    /// `0x3B0A6`: only after the room loader and both ramps return.
    pub(crate) fn start(game: &mut Game) {
        game.flags[flags::FINAL_BOARD_ACTIVE] = 0;
        for index in 0..12 {
            let card = game.room.board.cards[index];
            game.scene
                .place_xy(card.object, card.bounds[0], card.bounds[1]);
            game.scene
                .enable_slot(crate::num::sign_extended_index(card.slot));
            game.scene.show_object(card.object);
            game.room.board.cards[index].available = 1;
        }
    }

    /// `0x3B114..0x3B42C`: input precedes the ordinary frame callback.
    pub(crate) fn poll(&mut self, game: &mut Game, buttons: u8, previous: u8) -> Result<()> {
        for index in 0..12 {
            let card = game.room.board.cards[index];
            if !contains(card, game.input.mouse_x, game.input.mouse_y) {
                continue;
            }
            if game.input.cursor == 2 && card.available == 1 {
                select_cursor(game, 6);
                game.flags[FINAL_BOARD_EVALUATED] = 1;
            } else if game.input.cursor == 6 && card.available == 0 {
                select_cursor(game, 2);
                game.flags[FINAL_BOARD_EVALUATED] = 0;
            }
            if game.room.deadlines[EVALUATION_TIMER] == 0 {
                if card.available == 1 {
                    colors(game, 0xE0);
                    line(game, &self.hover_text[index], "");
                    game.flags[FINAL_BOARD_EVALUATED] = 1;
                    break;
                } else if card.available == 0 {
                    line(game, "", "");
                    break;
                }
            }
        }
        if game.flags[FINAL_BOARD_EVALUATED] == 1 && (31..=290).contains(&game.input.mouse_x) {
            if game.input.cursor == 6 {
                select_cursor(game, 2);
            }
            game.flags[FINAL_BOARD_EVALUATED] = 0;
            if game.room.deadlines[EVALUATION_TIMER] == 0 {
                line(game, "", "");
            }
        }
        if game.room.deadlines[EVALUATION_TIMER] != 0 {
            if !signed_tick_before(game.clock.ticks, game.room.deadlines[EVALUATION_TIMER]) {
                match game.actors.player_object_base {
                    0 => game.scene.hide_object(0x39),
                    0x24 => game.scene.hide_object(0x37),
                    _ => {}
                }
                game.room.deadlines[EVALUATION_TIMER] = 0;
            } else if !signed_tick_before(
                game.clock.ticks,
                game.room.deadlines[EVALUATION_TIMER].wrapping_sub(50),
            ) {
                match game.actors.player_object_base {
                    0 => {
                        game.scene.hide_object(0x3A);
                        game.scene.show_object(0x39);
                    }
                    0x24 => {
                        game.scene.hide_object(0x38);
                        game.scene.show_object(0x37);
                    }
                    _ => {}
                }
            }
        }
        if buttons != 0 && previous == 0 && buttons & 1 != 0 {
            for object in 0x37..=0x3A {
                game.scene.hide_object(object);
            }
            game.room.deadlines[EVALUATION_TIMER] = 0;
            line(game, "", "");
            let result = click(game, game.input.cursor, game.hit_test())?;
            self.active = result != 0 && result != 99;
            if result == 99 {
                self.solved = true;
            }
        }
        Ok(())
    }

    pub(crate) fn escape(&mut self, game: &mut Game) {
        game.flags[FINAL_BOARD_EVALUATED] = 0;
        self.active = false;
    }

    /// `0x3B4D4..0x3B51C`: the stored success byte survives later visits.
    pub(crate) fn finish(self, game: &mut Game) -> bool {
        line(game, "", "");
        select_cursor(game, 2);
        if self.solved {
            game.flags[flags::FINAL_READY] = 1;
        }
        game.flags[flags::FINAL_READY] != 0
    }
}

fn contains(card: Card, x: i32, y: i32) -> bool {
    (card.bounds[0]..=card.bounds[2]).contains(&x) && (card.bounds[1]..=card.bounds[3]).contains(&y)
}

fn select_cursor(game: &mut Game, cursor: i32) {
    if cursor >= 10 {
        game.items.cursors[crate::num::index(cursor)] = 1;
    }
    game.input.cursor = cursor;
}

fn colors(game: &mut Game, color: u32) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = color;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
}

fn original_text(game: &Game, address: u32) -> Result<String> {
    Ok(game.data.exe.data_disp_cp437(address, 256)?)
}

/// `0x3BB00`: unlike `PlayLine`, preserve the channel seed and use x=35.
fn line(game: &mut Game, text: &str, voice: &str) {
    if flags::signed(&game.flags, flags::SPEECH_MODE) < 2 {
        let channel = &mut game.subtitles.channels[subtitles::NARRATION];
        channel.x = 35;
        channel.y = 25;
        channel.wrap = 285;
        channel.centered = 1;
        channel.set_text(text);
    }
    if !voice.is_empty() {
        game.play_narration_sample(voice);
    }
}

fn original_line(game: &mut Game, text: u32, voice: u32) -> Result<()> {
    let text = original_text(game, text)?;
    let voice = game.data.exe.data_disp_string(voice)?;
    line(game, &text, &voice);
    Ok(())
}

/// `0x3B5B0`: slot-specific jump targets, including the two shared
/// destination slots whose exclusion checks have different entry points.
pub(crate) fn click(game: &mut Game, cursor: i32, slot: i32) -> Result<i32> {
    match slot {
        -1 => select_card(game, cursor),
        6 => {
            if evaluate(game)? {
                return Ok(99);
            }
        }
        7 => return Ok(0),
        8..=17 => {
            if slot == 8 && excludes(game, cursor, 1, 5) {
                colors(game, 0xA7);
                let (voice, text) = if game.actors.player_object_base > 0 {
                    (0x52910, 0x5291C)
                } else {
                    (0x52950, 0x5295C)
                };
                original_line(game, text, voice)?;
                return Ok(1);
            }
            if matches!(slot, 8 | 14) && excludes(game, cursor, 2, 6) {
                colors(game, 0xA7);
                let (voice, text) = if game.actors.player_object_base > 0 {
                    (0x52990, 0x5299C)
                } else {
                    (0x529CC, 0x529D8)
                };
                original_line(game, text, voice)?;
                return Ok(1);
            }
            for index in 0..12 {
                let card = game.room.board.cards[index];
                if card.slot != slot {
                    continue;
                }
                if cursor == 6 {
                    if card.available == 0 {
                        remove(game, index);
                    }
                } else if cursor == card.cursor {
                    place(game, index);
                }
            }
        }
        _ => {}
    }
    Ok(1)
}

fn excludes(game: &Game, cursor: i32, first: usize, second: usize) -> bool {
    let a = game.room.board.cards[first];
    let b = game.room.board.cards[second];
    [a.cursor, b.cursor].contains(&cursor) && a.available == 0 && b.available == 0
}

fn place(game: &mut Game, index: usize) {
    let card = game.room.board.cards[index];
    game.scene
        .place_xy(card.object, card.target[0], card.target[1]);
    game.scene.show_object(card.object);
    select_cursor(game, 2);
    game.room.board.score = game.room.board.score.wrapping_add(card.weight);
}

fn restore(game: &mut Game, index: usize) {
    let card = game.room.board.cards[index];
    game.scene
        .place_xy(card.object, card.bounds[0], card.bounds[1]);
    game.scene.show_object(card.object);
    game.room.board.cards[index].available = 1;
}

fn remove(game: &mut Game, index: usize) {
    restore(game, index);
    game.room.board.score = game
        .room
        .board
        .score
        .wrapping_sub(game.room.board.cards[index].weight);
}

fn select_card(game: &mut Game, cursor: i32) {
    for index in 0..12 {
        let card = game.room.board.cards[index];
        if !contains(card, game.input.mouse_x, game.input.mouse_y) {
            continue;
        }
        if cursor == card.cursor {
            restore(game, index);
            select_cursor(game, 2);
        } else {
            for previous in 0..12 {
                if game.room.board.cards[previous].cursor == cursor {
                    restore(game, previous);
                }
            }
            if game.room.board.cards[index].available != 0 {
                game.room.board.cards[index].available = 0;
                game.scene.hide_object(card.object);
                select_cursor(game, card.cursor);
            } else {
                select_cursor(game, 2);
            }
        }
    }
}

fn evaluate(game: &mut Game) -> Result<bool> {
    let available = game
        .room
        .board
        .cards
        .iter()
        .filter(|card| card.available == 1)
        .count();
    let score = game.room.board.score;
    if available == 7 && score == 5 {
        game.play_sfx(4);
        return Ok(true);
    }
    game.room.deadlines[EVALUATION_TIMER] = game.clock.ticks.wrapping_add(100);
    match game.actors.player_object_base {
        0 => {
            colors(game, 0xD7);
            game.scene.show_object(0x3A);
        }
        0x24 => {
            colors(game, 0xA7);
            game.scene.show_object(0x38);
        }
        _ => {}
    }
    if available == 7 {
        if score == 0 {
            original_line(
                game,
                0x52A14,
                if game.actors.player_object_base > 0 {
                    0x52A08
                } else {
                    0x52A30
                },
            )?;
        } else {
            let format = original_text(game, 0x52A3C)?;
            let text = format.replace("%d", &score.to_string());
            let channel = &mut game.subtitles.channels[subtitles::NARRATION];
            channel.x = 35;
            channel.y = 25;
            channel.wrap = 285;
            channel.centered = 1;
            channel.seed = 100;
            channel.set_text(&text);
        }
    } else {
        let (voice, text) = match (available <= 6, game.actors.player_object_base > 0) {
            (true, true) => (0x52A70, 0x52A7C),
            (true, false) => (0x52AC8, 0x52AD4),
            (false, true) => (0x52B20, 0x52B2C),
            (false, false) => (0x52B68, 0x52B74),
        };
        original_line(game, text, voice)?;
    }
    Ok(false)
}

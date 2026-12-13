//! Location 45: the bank ATM. Click/entry handler `0x38F38`, keypad
//! state machine `0x391D0`, and frame handler `0x397D4`.
//!
//! The original counts every complete PIN submission, including a correct
//! one.

use crate::Result;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;

/// `D[6977E]`: Key release deadline slot.
const KEY_RELEASE_TIMER: usize = 1;
/// `D[69782]`: Welcome deadline slot.
const WELCOME_TIMER: usize = 2;

/// The format string at data displacement `0x52474` contains these two
/// literal bytes. Digits start at input-buffer offset 2 (`0x6929A`).
const INPUT_PREFIX: &str = "/0";

/// Global keyboard dispatch `0x17FFE..0x1814B` uses the same keypad handler
/// as mouse clicks, regardless of the currently selected cursor.
pub(crate) fn key_slot(key: char) -> Option<i32> {
    match key {
        '0'..='9' => key.to_digit(10).map(crate::num::signed_dword),
        '\r' => Some(10),
        '\u{1b}' => Some(11),
        _ => None,
    }
}

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // This handler has no 0x17BC8 busy check. A non-hand cursor does nothing.
    if cursor != 6 || !(0..=11).contains(&slot) {
        return Ok(());
    }
    game.scene.show_object(0x50 + slot);
    // Slot zero reaches this call via the jump at 0x38FE6 as well.
    game.room.deadlines[KEY_RELEASE_TIMER] = game.clock.ticks.wrapping_add(5);
    match game.flags[flags::ATM_PHASE] {
        0 => enter_pin(game, slot)?,
        1 => select_operation(game, slot)?,
        2 => {
            if slot == 11 {
                game.flags[flags::ATM_PHASE] = 1;
                game.scene.show_object(0x62);
                game.scene.hide_object(0x64);
                game.subtitles.channels[subtitles::DIALOGUE].seed = 0x48;
                // 0x40E7C rearms the countdown even for an empty string.
                game.subtitles.channel_clear(subtitles::DIALOGUE);
            } else {
                game.play_sfx(7);
            }
        }
        3 => select_withdrawal(game, slot),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    for object in 0x50..=0x5B {
        game.scene.hide_object(object);
    }
    game.scene.show_object(0x60);
    game.room.deadlines[WELCOME_TIMER] = game.clock.ticks.wrapping_add(0x64);
    reset_input(game);
    game.flags[flags::ATM_SUBMISSIONS] = 0;
    game.flags[flags::ATM_PHASE] = 0;
    // `0x38FA8`: cursor 6 is below the shipping item threshold 10 (`0x3FFE4`).
    game.input.cursor = 6;
}

fn reset_input(game: &mut Game) {
    game.account.atm_input.clear();
    game.account.atm_input.push_str(INPUT_PREFIX);
}

fn enter_pin(game: &mut Game, slot: i32) -> Result<()> {
    match slot {
        10 => {
            // 0x39589 rejects incomplete entries without counting an attempt.
            if game.account.atm_input.len() != 6 {
                game.play_sfx(7);
                return Ok(());
            }
            game.scene.hide_object(0x60);
            game.scene.hide_object(0x61);
            if game.account.atm_input.as_bytes()[2..6] == game.account.pin {
                game.flags[flags::ATM_PHASE] = 1;
                for object in 0x5C..=0x5F {
                    game.scene.hide_object(object);
                }
                game.scene.show_object(0x62);
            } else {
                game.play_sfx(5);
                game.scene.show_object(0x66);
            }
            // Both branches join at 0x3967D; success is counted, too.
            reset_input(game);
            game.flags[flags::ATM_SUBMISSIONS] = game.flags[flags::ATM_SUBMISSIONS].wrapping_add(1);
            if game.flags[flags::ATM_SUBMISSIONS] == 3 {
                leave(game)?;
            }
        }
        11 => leave(game)?,
        0..=9 if game.account.atm_input.len() < 6 => {
            game.scene.hide_object(0x60);
            game.scene.hide_object(0x61);
            for object in 0x5C..=0x5F {
                game.scene.hide_object(object);
            }
            // The table at 0x39198 selects a complete masked-PIN sprite,
            // rather than accumulating one separately drawn star per digit.
            let position = game.account.atm_input.len() - INPUT_PREFIX.len();
            game.scene.show_object(0x5C + crate::num::count(position));
            if let Some(digit) = char::from_digit(crate::num::unsigned_dword(slot), 10) {
                game.account.atm_input.push(digit);
            }
        }
        _ => {}
    }
    Ok(())
}

fn select_operation(game: &mut Game, slot: i32) -> Result<()> {
    // Jump table at code VA 0x3916C, indexed by slot - 1.
    match slot {
        1 => {
            game.flags[flags::ATM_PHASE] = 2;
            game.scene.hide_object(0x62);
            game.scene.show_object(0x64);
            let channel = &mut game.subtitles.channels[subtitles::DIALOGUE];
            channel.color = 0xA7;
            channel.cardinal_outline = 0x99;
            channel.diagonal_outline = 0x80;
            channel.centered = 0;
            channel.x = 0x73;
            channel.y = 0x54;
            channel.wrap = 0x13F;
            channel.seed = 0x4650;
            channel.set_text(&game.account.money.to_string());
        }
        2 => {
            game.flags[flags::ATM_PHASE] = 3;
            game.scene.hide_object(0x62);
            game.scene.show_object(0x63);
        }
        3 | 11 => leave(game)?,
        _ => game.play_sfx(7),
    }
    Ok(())
}

fn select_withdrawal(game: &mut Game, slot: i32) {
    // Jump table at code VA 0x39140, indexed by slot - 1.
    let amount = match slot {
        1 => 50,
        2 => 100,
        3 => 200,
        11 => {
            return_to_menu(game);
            return;
        }
        _ => {
            game.play_sfx(7);
            return;
        }
    };
    if game.account.money >= amount {
        game.account.money -= amount;
        game.account.money_pending = game.account.money_pending.wrapping_add(amount);
        game.items.cursors[items::CASH] = 1;
        game.input.cursor = 0x4D;
    } else {
        game.play_sfx(5);
    }
    // Insufficient funds still returns to the menu and records the chapter.
    game.flags[flags::WITHDRAWAL_CHAPTER] = game.flags[flags::CHAPTER];
    return_to_menu(game);
}

fn return_to_menu(game: &mut Game) {
    game.flags[flags::ATM_PHASE] = 1;
    game.scene.show_object(0x62);
    game.scene.hide_object(0x63);
}

fn leave(game: &mut Game) -> Result<()> {
    // 0x40342 refreshes mouse state; the game's input already owns that state.
    game.enter_location(0)
}

/// Both original frame deadlines use a strict comparison with the game tick.
pub(crate) fn frame(game: &mut Game) {
    if game.room.deadlines[WELCOME_TIMER] != 0
        && game.room.deadlines[WELCOME_TIMER] < game.clock.ticks
    {
        game.room.deadlines[WELCOME_TIMER] = 0;
        game.scene.hide_object(0x60);
        game.scene.show_object(0x61);
    }
    if game.room.deadlines[KEY_RELEASE_TIMER] != 0
        && game.room.deadlines[KEY_RELEASE_TIMER] < game.clock.ticks
    {
        game.room.deadlines[KEY_RELEASE_TIMER] = 0;
        for object in 0x50..=0x5B {
            game.scene.hide_object(object);
        }
    }
}

#[cfg(test)]
#[path = "loc45_tests.rs"]
mod tests;

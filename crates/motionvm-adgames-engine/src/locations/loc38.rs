//! Inventor's workshop: entry/click `0x36B2C`, frame `0x36F94`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Powder transaction deadline slot.
const POWDER_TRANSACTION_TIMER: usize = 1;

/// `D[68F59]`: Workshop door state toggled by Use and cleared by the entry timer.
const DOOR_OPEN: usize = 0x89;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
        game.scene.show_object(0x58);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(38) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0, 5) => talk(game),
        (2..=7, 5) => game.default_talk(),
        (2..=4 | 6 | 7, 6) => game.default_use(),
        (0, 7) => play_line(game, 0x51704, 0x516F8),
        (0, 6) => play_line(game, 0x5173C, 0x51730),
        (0, 0x13) => play_line(game, 0x51774, 0x51768),
        (0, 0x12) => play_line(game, 0x517A0, 0x51794),
        (0, 0x3A) => play_line(game, 0x517F0, 0x517E4),
        (2, 7) => play_line(game, 0x4F2A4, 0x51810),
        (3, 7) => play_line(game, 0x4F2C0, 0x5181C),
        (4, 7) => play_line(game, 0x51834, 0x51828),
        (5, 7) => play_line(game, 0x4A434, 0x51898),
        (6, 7) => play_line(game, 0x51850, 0x51844),
        (7, 7) => play_line(game, 0x51870, 0x51864),
        (5, 4) if game.flag(DOOR_OPEN) => game.walk_to(37, 1),
        (5, 6) if game.flag(DOOR_OPEN) => {
            game.play_sfx(2);
            game.flags[DOOR_OPEN] = 0;
            game.scene.hide_object(0x58);
        }
        (5, 6) => {
            game.play_sfx(3);
            game.scene.show_object(0x58);
            game.flags[DOOR_OPEN] = 1;
        }
        _ => {}
    }
    Ok(())
}

fn talk(game: &mut Game) {
    match game.flags[flags::INVENTOR_STAGE] {
        0 => {
            game.start_item(0x7A);
            game.flags[flags::INVENTOR_STAGE] = 1;
            game.room.deadlines[POWDER_TRANSACTION_TIMER] = game.clock.ticks.wrapping_add(20);
        }
        1 if game.account.money_pending >= 75 => {
            game.account.money_pending = game.account.money_pending.wrapping_sub(75);
            grant_if_absent(game, items::ANTI_PEPPER_POWDER);
            game.input.cursor = 0x4F;
            game.start_item(0x7C);
            game.flags[flags::INVENTOR_STAGE] = 2;
        }
        1 => play_line(game, 0x51550, 0x51518),
        2 => {
            game.start_item(0x7D);
            game.flags[flags::INVENTOR_STAGE] = 3;
        }
        3 if game.items.cursors[items::SIGNED_PHOTO] == 1 => {
            game.start_item(0x7E);
            game.flags[flags::INVENTOR_STAGE] = 4;
            game.flags[flags::THIRD_CHAPTER_STAGE] = 5;
        }
        3 if game.items.cursors[items::UNSIGNED_PHOTO] == 1 => {
            play_line(game, 0x51588, 0x5157C);
        }
        3 => play_line(game, 0x515E0, 0x515D4),
        4 if game.items.cursors[items::REPLACEMENT_AUTOGRAPH] == 1 => {
            game.input.cursor = 0;
            game.items.cursors[items::REPLACEMENT_AUTOGRAPH] = 0;
            game.flags[flags::THIRD_CHAPTER_STAGE] = 7;
            game.start_item(0x7F);
            game.flags[flags::INVENTOR_STAGE] = 5;
            grant_if_absent(game, items::LIGHT_GAS);
            game.input.cursor = 0x14;
        }
        4 => play_line(game, 0x51638, 0x5162C),
        _ => play_line(game, 0x516A4, 0x51698),
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0;
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x58);
        game.flags[DOOR_OPEN] = 0;
    }
    if game.room.deadlines[POWDER_TRANSACTION_TIMER] != 0
        && signed_tick_before(
            game.room.deadlines[POWDER_TRANSACTION_TIMER],
            game.clock.ticks,
        )
    {
        game.room.deadlines[POWDER_TRANSACTION_TIMER] = 0;
        if game.flags[flags::WITHDRAWAL_CHAPTER] != game.flags[flags::CHAPTER] {
            game.start_item(0x7B);
            game.flags[flags::INVENTOR_STAGE] = 1;
        } else if game.account.money_pending < 75 {
            play_line(game, 0x518A4, 0x51518);
        } else {
            game.account.money_pending = game.account.money_pending.wrapping_sub(75);
            game.start_item(0x7C);
            grant_if_absent(game, items::ANTI_PEPPER_POWDER);
            game.input.cursor = 0x4F;
            game.play_sfx(1);
            game.flags[flags::INVENTOR_STAGE] = 2;
        }
    }
    Ok(())
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

/// `0x36BF8`, `0x36CF5`, and `0x37024` retain any nonzero inventory byte.
fn grant_if_absent(game: &mut Game, item: usize) {
    if game.items.cursors[item] == 0 {
        game.items.cursors[item] = 1;
    }
}

#[cfg(test)]
#[path = "loc38_tests.rs"]
mod tests;

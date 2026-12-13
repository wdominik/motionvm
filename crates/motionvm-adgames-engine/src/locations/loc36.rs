//! Chinese shop: entry/click `0x363D8`, frame `0x36638`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Transaction reply deadline slot.
const TRANSACTION_REPLY_TIMER: usize = 1;

/// `D[68F56]`: Bank-room door state toggled by room-36 Use and tested by Walk.
const DOOR_OPEN: usize = 0x86;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
        game.scene.show_object(0x54);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(36) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0, 5) => match game.flags[flags::SECOND_CHAPTER_STAGE] {
            0..6 => game.start_item(0x72),
            6 => {
                game.start_item(0x73);
                game.room.deadlines[TRANSACTION_REPLY_TIMER] = game.clock.ticks.wrapping_add(30);
            }
            _ => play_line(game, 0x51148, 0x5113C),
        },
        (1..=5, 5) => game.default_talk(),
        (0..=4, 6) => game.default_use(),
        (0, 7) => play_line(game, 0x51168, 0x5115C),
        (1, 7) => play_line(game, 0x51184, 0x51178),
        (2, 7) => play_line(game, 0x511BC, 0x511B0),
        (3, 7) => play_line(game, 0x511E8, 0x511DC),
        (4, 7) => play_line(game, 0x5123C, 0x51230),
        (5, 7) => play_line(game, 0x4A434, 0x51254),
        (5, 4) if game.flag(DOOR_OPEN) => game.walk_to(35, 1),
        (5, 6) if game.flag(DOOR_OPEN) => {
            game.play_sfx(2);
            game.flags[DOOR_OPEN] = 0;
            game.scene.hide_object(0x54);
        }
        (5, 6) => {
            game.play_sfx(3);
            game.scene.show_object(0x54);
            game.flags[DOOR_OPEN] = 1;
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0;
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x54);
        game.flags[DOOR_OPEN] = 0;
    }
    if game.room.deadlines[TRANSACTION_REPLY_TIMER] != 0
        && signed_tick_before(
            game.room.deadlines[TRANSACTION_REPLY_TIMER],
            game.clock.ticks,
        )
    {
        game.room.deadlines[TRANSACTION_REPLY_TIMER] = 0;
        if game.flags[flags::WITHDRAWAL_CHAPTER] == 2 {
            game.flags[flags::SECOND_CHAPTER_STAGE] = 7;
            // DWORD subtraction has no funds guard.
            game.account.money_pending = game.account.money_pending.wrapping_sub(50);
            game.start_item(0x75);
        } else {
            game.start_item(0x74);
        }
    }
    Ok(())
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

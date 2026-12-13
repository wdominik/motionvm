//! Harbor: entry/click `0x3707C`, frame `0x37390`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Newspaper transaction deadline slot.
const NEWSPAPER_TRANSACTION_TIMER: usize = 1;

/// `D[69782]`: Hat reply deadline slot.
const HAT_REPLY_TIMER: usize = 2;

/// `D[69786]`: Hat return deadline slot.
const HAT_RETURN_TIMER: usize = 3;

/// `D[68F5B]`: Hat-shop door state toggled by Use and cleared on entry.
const DOOR_OPEN: usize = 0x8B;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.flags[DOOR_OPEN] = 0;
        game.scene.hide_object(0x51);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(39) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=5 | 7 | 8, 5) => game.default_talk(),
        (0..=4 | 6..=8, 6) => game.default_use(),
        (1, 7) => play_line(game, 0x518DC, 0x518D0),
        (2, 7) => play_line(game, 0x51908, 0x518FC),
        (3, 7) => play_line(game, 0x5192C, 0x51920),
        (4, 7) => play_line(game, 0x51950, 0x51944),
        (5, 7) => play_line(game, 0x51A40, 0x51A34),
        (6, 7) => play_line(game, 0x519A8, 0x519A0),
        (7, 7) => play_line(game, 0x519D8, 0x519CC),
        (8, 7) => play_line(game, 0x51A10, 0x51A04),
        (3, 4) => game.walk_to(40, 1),
        (8, 4) => game.walk_to(7, 1),
        (6, 5) if game.items.cursors[items::NEWSPAPER] == 0 => {
            game.start_item(0x80);
            game.room.deadlines[NEWSPAPER_TRANSACTION_TIMER] = game.clock.ticks.wrapping_add(20);
        }
        (6, 5) => play_line(game, 0x51974, 0x51968),
        (5, 4) if game.flag(DOOR_OPEN) => game.walk_to(0, 1),
        (5, 6) if game.flag(DOOR_OPEN) => {
            game.play_sfx(2);
            game.flags[DOOR_OPEN] = 0;
            game.scene.hide_object(0x51);
        }
        (5, 6) => {
            game.play_sfx(3);
            game.scene.show_object(0x51);
            game.flags[DOOR_OPEN] = 1;
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[NEWSPAPER_TRANSACTION_TIMER],
        game.clock.ticks,
    ) {
        if game.flags[flags::WITHDRAWAL_CHAPTER] == game.flags[flags::CHAPTER] {
            game.start_item(0x81);
            // `0x373E6`: a pending grant does not normalize an owned item.
            if game.items.cursors[items::NEWSPAPER] == 0 {
                game.items.cursors[items::NEWSPAPER] = 1;
            }
            game.input.cursor = 0x41;
            game.scene.show_object(0x50);
            game.room.deadlines[HAT_REPLY_TIMER] = game.clock.ticks.wrapping_add(20);
        } else {
            game.start_item(0x82);
        }
    }
    if take_due(&mut game.room.deadlines[HAT_REPLY_TIMER], game.clock.ticks) {
        let room = game.scene.location_index();
        game.scene.hide_object(game.actors.walk[room].cur_actor);
        game.actors.walk[room].cur_actor = game.actors.walk[room].actor;
        game.scene.show_object(game.actors.walk[room].cur_actor);
        game.start_item(0x83);
        game.room.deadlines[HAT_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(&mut game.room.deadlines[HAT_RETURN_TIMER], game.clock.ticks) {
        game.scene.hide_object(0x50);
    }
    Ok(())
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && signed_tick_before(*deadline, ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

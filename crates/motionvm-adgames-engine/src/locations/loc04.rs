//! Locations 4–8: shared circus-entrance handler `0x1ED0C` and frame
//! routine `0x1F4E4`.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `0x1ED0C`: entrance idle object slot `0x55`.
const ENTRANCE_IDLE_OBJECT: usize = 0x55;

/// `D[68F09]`: Door state used by loc04.
const DOOR: usize = 0x39;

/// `D[68F62]`: Greeted state used by loc04.
const GREETED: usize = 0x92;

/// `D[68F64]`: Departed state used by loc04.
const DEPARTED: usize = 0x94;

/// `D[68F7B]`: Pig taken state used by loc04.
const PIG_TAKEN: usize = 0xAB;

/// `D[6977E]`: Greeting deadline slot.
const GREETING_TIMER: usize = 1;
/// `D[6978A]`: Departure deadline slot.
const DEPARTURE_TIMER: usize = 4;
/// `D[6978E]`: Show call deadline slot.
const SHOW_CALL_TIMER: usize = 5;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(4) {
        return Ok(());
    }
    // `0x1EF91`: this write follows the busy check.
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;

    match (slot, cursor) {
        (0 | 1 | 2 | 3 | 5 | 6 | 9, 5) => game.default_talk(),
        (0 | 2 | 3 | 5 | 6, 6) => game.default_use(),
        (0, 7) => game.play_line("SP168.VOC", &game.data.text(0x9AE98)),
        (1, 4) if game.flag(DOOR) => game.walk_to(18, 1),
        (1, 6) => toggle_door(game),
        (1, 7) => game.play_line("SP169.VOC", &game.data.text(0x9AEB0)),
        (2, 4) => game.walk_to(11, 1),
        (2, 7) => game.play_line("SP171.VOC", &game.data.text(0x9AF68)),
        (3, 4) => game.walk_to(12, 2),
        (3, 7) => game.play_line("SP172.VOC", &game.data.text(0x9AF8C)),
        (4, 6) => collect_pig(game)?,
        (4, 7) => game.play_line("SP195.VOC", &game.data.text(0x9B088)),
        (5, 4) => leave_for_city(game)?,
        (5, 7) => game.play_line("SP173.VOC", &game.data.text(0x9AFB8)),
        (6, 4) => game.walk_to(9, 2),
        (6, 7) => game.play_line("SP174.VOC", &game.data.text(0x9AFDC)),
        (9, 6) => collect_license(game),
        (9, 7) => game.play_line("SP179.VOC", &game.data.text(0x9AF44)),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.flag_set(DOOR, false);
    for object in [0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x57] {
        game.scene.hide_object(object);
    }
    game.scene.disable_slot(9);
    match game.flags[flags::CHAPTER] {
        1 => enter_first_chapter(game),
        4 | 5
            if game.flag(flags::HELPER_VARIANT)
                && game.items.cursors[items::DRIVERS_LICENSE] == 0 =>
        {
            game.scene.show_object(0x57);
            game.scene.enable_slot(9);
        }
        _ => {}
    }
    if !game.flag(GREETED) {
        game.room.deadlines[GREETING_TIMER] = game.clock.ticks.wrapping_add(50);
        game.scene.show_object(0x54);
        game.scene.show_object(0x52);
    }
    if game.flags[flags::PIG_STAGE] == 6 && !game.flag(PIG_TAKEN) {
        game.scene.show_object(0x56);
        game.scene.enable_slot(4);
    }
    game.play_location_music(); // `0x1EF69`.
    game.walk_in();
}

fn enter_first_chapter(game: &mut Game) {
    if !game.flag(flags::COMPANION_STAGE) {
        if game.flags[flags::RING_VISIT_STAGE] < 2 {
            game.flags[flags::RING_VISIT_STAGE] = 1;
            let companion = if game.actors.player_object_base == 0 {
                0x26
            } else {
                2
            };
            game.scene.place_xy(companion, 108, 78);
            game.scene.show_object(companion);
        } else {
            game.scene.hide_object(2);
            game.scene.hide_object(0x26);
        }
    } else if !game.flag(flags::BATTERY_BILL_TAKEN) {
        game.scene
            .hide_object(if game.actors.player_object_base == 0 {
                0x26
            } else {
                2
            });
    } else if game.flags[flags::SHOPKEEPER_STAGE] == 3
        && game.flags[flags::PIG_CONFIRMED] == 1
        && game.items.cursors[items::HELMET] == 1
        && game.items.cursors[items::SWEETS] == 1
    {
        game.scene.show_object(0x54);
        game.scene.show_object(0x52);
        game.flags[flags::SHOPKEEPER_STAGE] = 4;
        game.flags[flags::FIRST_CHAPTER_STAGE] = 10;
        game.room.deadlines[SHOW_CALL_TIMER] = game.clock.ticks.wrapping_add(40);
    }
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.scene.hide_object(0x50);
        game.flag_set(DOOR, false);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x50);
        game.flag_set(DOOR, true);
    }
}

fn collect_license(game: &mut Game) {
    game.scene.hide_object(0x57);
    game.scene.disable_slot(9);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(0x50, 1, 1, walk.cur_x, walk.cur_y);
    game.play_sfx(1);
    game.play_line("SP178.VOC", &game.data.text(0x9AEE8));
}

fn collect_pig(game: &mut Game) -> Result<()> {
    game.play_sfx(1);
    game.flag_set(PIG_TAKEN, true);
    game.scene.hide_object(0x56);
    game.scene.disable_slot(4);
    // `0x1F42E`: cursor 9 is below the initialized first-item threshold 10,
    // so selecting it does not enable an inventory item.
    game.input.cursor = 9;
    game.flags[flags::PIG_COUNT] = game.flags[flags::PIG_COUNT].wrapping_add(1);
    match game.flags[flags::PIG_COUNT] {
        1 => game.play_line("SP175.VOC", &game.data.text(0x9AFFC)),
        2 => game.play_line("SP176.VOC", &game.data.text(0x9B020)),
        3 => {
            game.flags[flags::PIG_STAGE] = 7;
            game.play_line("SP177.VOC", &game.data.text(0x9B044));
            game.enter_location(19)?;
        }
        _ => {}
    }
    Ok(())
}

fn leave_for_city(game: &mut Game) -> Result<()> {
    if game.flags[flags::SECOND_CHAPTER_STAGE] == 4
        && game.flags[flags::CHAPTER] == 2
        && game.flags[flags::MAGIC_TALKED] == 1
        && !game.flag(flags::PUZZLE_RESULT)
    {
        return game.start_child(ChildLaunch::Puzzle, ChildReturn::EntrancePuzzle);
    }
    // `0x1ECF8`: chapter 1–5 jump table, all exits use side 1.
    if let Some(&room) =
        [1, 35, 37, 39, 41].get(usize::from(game.flags[flags::CHAPTER].wrapping_sub(1)))
    {
        game.walk_to(room, 1);
    }
    Ok(())
}

/// Resume `0x1F249` after the launcher restores this room and fades it in.
/// The source polls current physical mouse state before directly loading room 35.
pub(crate) fn complete_puzzle(game: &mut Game, result: i32) -> Result<()> {
    if result == 1 {
        game.play_sfx(4);
        game.flags[flags::SECOND_CHAPTER_STAGE] = 5;
        game.flags[flags::PUZZLE_RESULT] = 1;
    } else {
        game.play_sample("LACHER.VOC");
        game.flags[flags::PUZZLE_RESULT] = 0;
    }
    game.enter_location(35)
}

/// `0x1F4E4`: the first deadline changes rooms before the remaining checks.
pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.room_transition_deadline, game.clock.ticks) {
        return game.enter_location_then(13, Continuation::EntranceFrameAfterRoomChange);
    }
    frame_after_transition(game)
}

/// Resume `0x1F526` only after the blocking `0x11FA0(13)` call returns.
/// This tail also runs directly when the first deadline was not due.
pub(crate) fn frame_after_transition(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.deadlines[SHOW_CALL_TIMER], game.clock.ticks) {
        game.room.room_transition_deadline = game.clock.ticks.wrapping_add(20);
        game.start_item(16);
    }
    if take_due(&mut game.room.deadlines[DEPARTURE_TIMER], game.clock.ticks) {
        game.flag_set(GREETED, true);
    }
    if take_due(&mut game.room.deadlines[GREETING_TIMER], game.clock.ticks) && !game.flag(GREETED) {
        let room = game.scene.location_index();
        let walk = game.actors.walk[room];
        game.scene.hide_object(walk.cur_actor);
        game.actors.walk[room].cur_actor = walk.actor;
        game.scene.show_object(walk.actor);
        game.start_item(15);
        game.room.deadlines[DEPARTURE_TIMER] = game.clock.ticks.wrapping_add(50);
    }
    if !game.flag(DEPARTED) {
        if game.flag(GREETED) {
            game.scene.disable_slot(7);
            for object in 0x51..=0x54 {
                game.scene.hide_object(object);
            }
            game.scene.show_object(0x55);
        }
        // `0x1F6A2..0x1F6AA` compares the signed frame WORD.
        if (crate::num::signed_word(game.scene.frame[ENTRANCE_IDLE_OBJECT])) >= 13 {
            game.scene.frame[ENTRANCE_IDLE_OBJECT] = 0;
            game.flag_set(DEPARTED, true);
            game.scene.hide_object(0x55);
        }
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

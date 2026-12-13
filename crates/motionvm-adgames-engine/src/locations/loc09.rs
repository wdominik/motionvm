//! Location 9: the circus wagons, handler `0x1F704` and frame `0x201A4`.
//! `D[...]` comments identify unrelocated object-2 operands, not runtime VAs.

use crate::Result;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;

/// `D[6977A]`: Trap fall deadline slot.
const TRAP_FALL_TIMER: usize = 0;

/// `D[6977E]`: Kitchen entry deadline slot.
const KITCHEN_ENTRY_TIMER: usize = 1;

/// `D[69782]`: Corridor photograph deadline slot.
const CORRIDOR_PHOTOGRAPH_TIMER: usize = 2;

/// `D[69786]`: Story transition deadline slot.
const STORY_TRANSITION_TIMER: usize = 3;

/// `D[6978A]`: Photograph return deadline slot.
const PHOTOGRAPH_RETURN_TIMER: usize = 4;

/// `D[6978E]`: Fall return deadline slot.
const FALL_RETURN_TIMER: usize = 5;

/// `D[68F0A]`: Kitchen door state used by loc09.
const KITCHEN_DOOR: usize = 0x3A;

/// `D[68F0B]`: Trap door state used by loc09.
const TRAP_DOOR: usize = 0x3B;

/// `D[68F0C]`: Office door state used by loc09.
const OFFICE_DOOR: usize = 0x3C;

/// `D[68F7C]`: Pig taken state used by loc09.
const PIG_TAKEN: usize = 0xAC;

/// `D[68F99]`: Viktor greeted state used by loc09.
const VIKTOR_GREETED: usize = 0xC9;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // `0x1F9F6..0x1FA0C`: D[365D8] supplies two actor-relative poses
    // followed by two absolute objects to `0x17BC8`. Its drawn-word gate
    // accepts exactly 1, after the movement timers and before line colors.
    if game.room_busy(9) {
        return Ok(());
    }
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    match (slot, cursor) {
        (2, 5) => game.start_item(0x11),
        (3, 5) => game.play_line("SP183.VOC", &game.data.text(0x9B0E4)),
        (0 | 4..=14, 5) => game.default_talk(),
        (0 | 2..=5 | 7 | 9 | 11..=14, 6) | (7, 4) => game.default_use(),
        (5, 4) if game.flag(KITCHEN_DOOR) => game.walk_to(20, 1),
        (6, 4) if game.flag(KITCHEN_DOOR) => game.walk_to(20, 2),
        (6, 6) => toggle_door(game, KITCHEN_DOOR, 0x50),
        (8, 4) if game.flag(TRAP_DOOR) => {
            if game.flags[flags::CHAPTER] == 1 {
                start_fall(game);
            } else {
                game.walk_to(26, 2);
            }
        }
        (8, 6) => toggle_door(game, TRAP_DOOR, 0x60),
        (10, 4) if game.flag(OFFICE_DOOR) => game.walk_to(19, 2),
        (10, 6) => toggle_door(game, OFFICE_DOOR, 0x61),
        (12, 4) => chapter_exit(game, [1, 35, 37, 39, 41]),
        (13, 4) => game.walk_to(10, 1),
        (14, 4) => chapter_exit(game, [4, 5, 6, 7, 8]),
        (15, 6) => collect_pig(game)?,
        (0, 7) => game.play_line("SP180.VOC", &game.data.text(0x9B0A4)),
        (2, 7) => game.play_line("SP182.VOC", &game.data.text(0x9B0C8)),
        (3, 7) => game.play_line("SP184.VOC", &game.data.text(0x9B11C)),
        (4, 7) => game.play_line("SP185.VOC", &game.data.text(0x9B13C)),
        (5, 7) => game.play_line("SP186.VOC", &game.data.text(0x9B160)),
        (6, 7) => game.play_line("SP187.VOC", &game.data.text(0x9B17C)),
        (7, 7) => game.play_line("SP188.VOC", &game.data.text(0x9B198)),
        (8, 7) => game.play_line("SP189.VOC", &game.data.text(0x9B1C0)),
        (9, 7) => game.play_line("SP190.VOC", &game.data.text(0x9B1F0)),
        (10, 7) => game.play_line("SP191.VOC", &game.data.text(0x9B228)),
        (11, 7) => game.play_line("SP192.VOC", &game.data.text(0x9B25C)),
        (12, 7) => game.play_line("SP193.VOC", &game.data.text(0x9B290)),
        (13, 7) => game.play_line("SP194.VOC", &game.data.text(0x9B2B4)),
        (14, 7) => game.play_line("SP196.VOC", &game.data.text(0x9B310)),
        (15, 7) => game.play_line("SP195.VOC", &game.data.text(0x9B088)),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    for object in [0x11, 0x35, 0x12, 0x36] {
        game.scene.hide_object(object);
    }
    // 0x1F781 increments before a store through drawn-base minus four.
    for object in 0x50..=0x5D {
        game.scene.hide_object(object);
    }
    for slot in 1..=3 {
        game.scene.disable_slot(slot);
    }
    for object in [game.actors.player_object_base + 0x22, 0x5D, 0x60, 0x61] {
        game.scene.hide_object(object);
    }
    for flag in [KITCHEN_DOOR, TRAP_DOOR, OFFICE_DOOR] {
        game.flag_set(flag, false);
    }
    match game.flags[flags::CHAPTER] {
        1 => {
            if game.flags[flags::KITCHEN_STAGE] == 2 {
                if game.items.cursors[items::HELMET] == 1 {
                    game.room.deadlines[STORY_TRANSITION_TIMER] = game.clock.ticks.wrapping_add(20);
                }
            } else {
                game.flags[flags::KITCHEN_STAGE] = 0;
            }
            if game.flags[flags::FIRST_CHAPTER_STAGE] < 10 {
                game.scene.enable_slot(3);
                game.scene.show_object(0x51);
            } else {
                game.scene.disable_slot(3);
                game.scene.hide_object(0x51);
            }
            if !game.flag(flags::CORRIDOR_PHOTOGRAPHED) {
                game.room.deadlines[CORRIDOR_PHOTOGRAPH_TIMER] = game.clock.ticks.wrapping_add(50);
            }
        }
        2 if (5..9).contains(&game.flags[flags::SECOND_CHAPTER_STAGE]) => {
            game.scene.enable_slot(2);
            game.scene.show_object(0x54);
            game.scene.show_object(0x56);
        }
        5 => {
            let location = game.scene.location_index();
            let walk = &mut game.actors.walk[location];
            walk.x = 161;
            walk.y = 89;
            walk.cur_x = 161;
            walk.cur_y = 89;
            if game.flag(flags::VLADIMIR_ITEM_ACCEPTED) {
                game.scene.hide_object(0x57);
                game.scene.hide_object(0x58);
            } else {
                game.scene.show_object(0x57);
                game.scene.show_object(0x58);
            }
            if !game.flag(VIKTOR_GREETED) {
                game.room.viktor_deadline = game.clock.ticks.wrapping_add(40);
            }
        }
        _ => {}
    }
    if game.flags[flags::PIG_STAGE] == 6 && !game.flag(PIG_TAKEN) {
        game.scene.show_object(0x5F);
        game.scene.enable_slot(15);
    }
    game.play_location_music(); // `0x1F9E6`.
    game.walk_in();
}

fn toggle_door(game: &mut Game, flag: usize, object: i32) {
    if game.flag(flag) {
        game.play_sfx(2);
        game.scene.hide_object(object);
        game.flag_set(flag, false);
    } else {
        game.play_sfx(3);
        game.scene.show_object(object);
        game.flag_set(flag, true);
    }
}

fn chapter_exit(game: &mut Game, rooms: [u32; 5]) {
    if let Some(&room) = rooms.get(usize::from(game.flags[flags::CHAPTER].wrapping_sub(1))) {
        game.walk_to(room, 1);
    }
}

fn start_fall(game: &mut Game) {
    // 0x1FC8B..0x1FD2A: no room transition in chapter 1.
    game.room.deadlines[TRAP_FALL_TIMER] = game.clock.ticks.wrapping_add(30);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
    let location = game.scene.location_index();
    let walk = game.actors.walk[location];
    game.scene.hide_object(walk.cur_actor);
    game.actors.walk[location].cur_actor = game.actors.player_object_base + 1;
    let object = game.actors.player_object_base + 0x11;
    game.scene.place_xy(object, walk.cur_x, walk.cur_y);
    game.scene.frame[crate::num::index(object)] = 0;
    game.scene.show_object(object);
}

fn collect_pig(game: &mut Game) -> Result<()> {
    game.play_sfx(1);
    game.flag_set(PIG_TAKEN, true);
    game.scene.hide_object(0x5F);
    game.scene.disable_slot(15);
    // Cursor 9 is below the shipping first-item threshold 10.
    game.input.cursor = 9;
    game.flags[flags::PIG_COUNT] = game.flags[flags::PIG_COUNT].wrapping_add(1);
    match game.flags[flags::PIG_COUNT] {
        1 => game.play_line("SP175.VOC", &game.data.text(0x9AFFC)),
        2 => game.play_line("SP176.VOC", &game.data.text(0x9B020)),
        3 => {
            game.flags[flags::PIG_STAGE] = 7;
            game.play_line("SP177.VOC", &game.data.text(0x9B2CC));
            game.enter_location(19)?;
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.viktor_deadline, game.clock.ticks) {
        restore_actor(game);
        game.flag_set(VIKTOR_GREETED, true);
        game.start_item(0x12);
    }
    if take_due(
        &mut game.room.deadlines[KITCHEN_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        game.flag_set(flags::KITCHEN_ENTERED, true);
        return game.enter_location_then(20, Continuation::LocationNineAfterRoomChange);
    }
    frame_after_transition(game)
}

/// 0x2025F: continue this invocation after the blocking room-20 entry.
pub(crate) fn frame_after_transition(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[CORRIDOR_PHOTOGRAPH_TIMER],
        game.clock.ticks,
    ) {
        game.flag_set(flags::CORRIDOR_PHOTOGRAPHED, true);
        show_player_pose(game, 0x1D);
        // D[0x6979E] is the same persistent field used in location 3.
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(50);
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
        game.play_sfx(6);
    }
    if take_due(
        &mut game.room.deadlines[STORY_TRANSITION_TIMER],
        game.clock.ticks,
    ) {
        show_player_pose(game, 0x22);
        game.room.deadlines[KITCHEN_ENTRY_TIMER] = game.clock.ticks.wrapping_add(30);
    }
    if take_due(
        &mut game.room.deadlines[FALL_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x5B);
        game.scene.hide_object(0x5C);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x1D);
        let location = game.scene.location_index();
        let actor = game.actors.walk[location].actor;
        game.actors.walk[location].cur_actor = actor;
        game.scene.show_object(actor);
        game.scene.show_object(0x5D);
        game.room.deadlines[PHOTOGRAPH_RETURN_TIMER] = game.clock.ticks.wrapping_add(150);
    }
    if take_due(
        &mut game.room.deadlines[PHOTOGRAPH_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x5D);
    }
    if take_due(&mut game.room.deadlines[TRAP_FALL_TIMER], game.clock.ticks) {
        game.play_sample("ABSTURZ.VOC");
        game.room.deadlines[FALL_RETURN_TIMER] = game.clock.ticks.wrapping_add(50);
        let object = if game.actors.player_object_base == 0 {
            0x5C
        } else {
            0x5B
        };
        game.scene.frame[crate::num::index(object)] = 0;
        game.scene.show_object(object);
    }
    Ok(())
}

fn restore_actor(game: &mut Game) {
    let location = game.scene.location_index();
    let walk = game.actors.walk[location];
    game.scene.hide_object(walk.cur_actor);
    game.actors.walk[location].cur_actor = walk.actor;
    game.scene.show_object(walk.actor);
}

fn show_player_pose(game: &mut Game, offset: i32) {
    let walk = game.actors.walk[game.scene.location_index()];
    game.scene.hide_object(walk.cur_actor);
    let object = game.actors.player_object_base + offset;
    game.scene.place_xy(object, walk.cur_x, walk.cur_y);
    game.scene.show_object(object);
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    // Frame routines use signed JGE to reject deadline >= ticks.
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

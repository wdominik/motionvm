//! Spider and clock workshop: handler `0x31EC8`, frame `0x329B8`.

use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::signed_tick_before;
use crate::{Error, Result};

/// `D[6977E]`: Spider wake deadline slot.
const SPIDER_WAKE_TIMER: usize = 1;

/// `D[69782]`: Ingredient feeding deadline slot.
const INGREDIENT_FEEDING_TIMER: usize = 2;

/// `D[69786]`: Clock action deadline slot.
const CLOCK_ACTION_TIMER: usize = 3;

/// `D[6978A]`: Spider distraction deadline slot.
const SPIDER_DISTRACTION_TIMER: usize = 4;

/// `D[69792]`: Feeding return deadline slot.
const FEEDING_RETURN_TIMER: usize = 6;

/// `D[69796]`: Spider return deadline slot.
const SPIDER_RETURN_TIMER: usize = 7;

/// `0x31EC8`: spider object slot `0x53`.
const SPIDER_OBJECT: usize = 0x53;

/// `0x31EC8`: clock first pose object slot `0x5B`.
const CLOCK_FIRST_POSE_OBJECT: usize = 0x5B;

/// `0x31EC8`: clock second pose object slot `0x5C`.
const CLOCK_SECOND_POSE_OBJECT: usize = 0x5C;

/// `D[68F45]`: Ingredient count state used by loc30.
const INGREDIENT_COUNT: usize = 0x75;

/// `D[68F46]`: Spider distracted state used by loc30.
const SPIDER_DISTRACTED: usize = 0x76;

/// `D[68F47]`: Spider awake state used by loc30.
const SPIDER_AWAKE: usize = 0x77;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4FCAC, 0x4FCA0),
    (1, 0x4FE08, 0x4FDFC),
    (3, 0x4FF84, 0x4FF78),
    (4, 0x500B4, 0x500A8),
    (5, 0x4FFAC, 0x4FFA0),
    (6, 0x4FFF4, 0x4FFE8),
    (7, 0x5001C, 0x50010),
    (8, 0x50040, 0x50034),
    (9, 0x50088, 0x5007C),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        if !game.flag(SPIDER_DISTRACTED) {
            game.flags[SPIDER_AWAKE] = 0;
            game.scene.hide_object(0x54);
            game.scene.disable_slot(0);
            game.scene.frame[SPIDER_OBJECT] = 0;
            game.scene.hide_object(0x53);
            game.scene.show_object(0x52);
            game.scene.hide_object(0x57);
        }
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(30) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (2, 7) => {
            if drawn_one(game, 0x59) {
                play_line(game, 0x4FF28, 0x4FF1C);
            } else {
                play_line(game, 0x4FF48, 0x4FF3C);
            }
        }
        (_, 7) => {
            if let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|line| line.0 == slot) {
                play_line(game, text, voice);
            }
        }
        (0, 5) => play_line(game, 0x4FC94, 0x4FC88),
        (0, 6) => play_line(game, 0x4FCF0, 0x4FCE4),
        (0, 0x25) => {
            game.flags[SPIDER_DISTRACTED] = 1;
            game.scene.hide_object(0x54);
            game.scene.hide_object(0x53);
            game.scene.show_object(0x57);
            game.scene.show_object(0x55);
            remove_item(game, 0x25);
            game.play_sfx(15);
        }
        (0, 0x20 | 0x24 | 0x34) => feed_ingredient(game, crate::num::index(cursor)),
        (1..=9, 5) => game.default_talk(),
        (1, 0x0E) => play_line(game, 0x4FE2C, 0x4FE20),
        (1, 6) => use_clock(game),
        (2, 0x0E) => {
            remove_item(game, 0x0E);
            game.scene.show_object(0x59);
            game.play_sfx(1);
        }
        (3, 6) => {
            game.play_sfx(1);
            game.flags[flags::SECOND_CHAPTER_STAGE] = 8;
            game.scene.hide_object(0x50);
            game.scene.disable_slot(3);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x31, 2, 1, walk.cur_x + 50, walk.cur_y);
            game.room.deadlines[SPIDER_DISTRACTION_TIMER] = game.clock.ticks.wrapping_add(55);
        }
        (4, 6) => {
            game.play_sfx(0);
            play_line(game, 0x500D8, 0x500CC);
            game.scene.show_object(0x58);
            game.scene.disable_slot(4);
            game.scene.hide_object(0x5B);
            game.grab_item(0x48, 1, 1);
        }
        (5, 6) => {
            if !game.flag(SPIDER_DISTRACTED) && !game.flag(SPIDER_AWAKE) {
                wake_spider(game);
            }
        }
        (6 | 9, 4) => attempt_stairs(game, slot),
        (6..=9, 6) => game.default_use(),
        (8, 4) => game.walk_to(11, 1),
        _ => {}
    }
    Ok(())
}

fn feed_ingredient(game: &mut Game, item: usize) {
    remove_item(game, item);
    game.play_sfx(12);
    game.flags[INGREDIENT_COUNT] = game.flags[INGREDIENT_COUNT].wrapping_add(1);
    match game.flags[INGREDIENT_COUNT] {
        1 => {
            let text = match item {
                0x20 => 0x4FD0C,
                0x24 => 0x4FD8C,
                _ => 0x4FDC4,
            };
            play_line(game, text, 0x4FD00);
        }
        2 => play_line(game, 0x4FD50, 0x4FD44),
        _ => {
            play_line(game, 0x4FD70, 0x4FD64);
            game.room.deadlines[INGREDIENT_FEEDING_TIMER] = game.clock.ticks.wrapping_add(25);
        }
    }
}

fn use_clock(game: &mut Game) {
    if drawn_one(game, 0x58) {
        play_line(game, 0x4FE68, 0x4FC6C);
        return;
    }
    if game.scene.objects[game.scene.location_index()][CLOCK_FIRST_POSE_OBJECT].drawn != 0 {
        play_line(game, 0x4FF04, 0x4FEF8);
        return;
    }
    let room = game.scene.location_index();
    game.scene.hide_object(game.actors.walk[room].cur_actor);
    game.actors.walk[room].cur_actor = game.actors.player_object_base + 2;
    // 0x32263 shows base+1 despite storing base+2 as the current actor.
    game.scene.show_object(game.actors.player_object_base + 1);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(50);
    let has_container = drawn_one(game, 0x59);
    if has_container {
        game.scene.hide_object(0x5A);
        game.scene.hide_object(0x5C);
        game.scene.frame[CLOCK_FIRST_POSE_OBJECT] = 0;
        game.scene.show_object(0x5B);
        game.scene.disable_slot(2);
        game.scene.hide_object(0x59);
    } else {
        game.scene.hide_object(0x5A);
        game.scene.hide_object(0x5B);
        game.scene.frame[CLOCK_SECOND_POSE_OBJECT] = 0;
        game.scene.show_object(0x5C);
    }
    game.play_sample("CRASH4.VOC");
    game.room.deadlines[CLOCK_ACTION_TIMER] = game.clock.ticks.wrapping_add(20);
    if has_container {
        play_line(game, 0x4FE94, 0x4FE88);
    } else {
        play_line(game, 0x4FEBC, 0x4FEB0);
    }
}

fn wake_spider(game: &mut Game) {
    game.flags[SPIDER_AWAKE] = 1;
    game.scene.enable_slot(0);
    game.scene.hide_object(0x52);
    game.scene.frame[SPIDER_OBJECT] = 0;
    game.scene.show_object(0x51);
    game.room.deadlines[SPIDER_WAKE_TIMER] = game.clock.ticks.wrapping_add(30);
}

fn attempt_stairs(game: &mut Game, slot: i32) {
    if !game.flag(SPIDER_DISTRACTED) && !game.flag(SPIDER_AWAKE) {
        wake_spider(game);
    } else if game.flag(SPIDER_DISTRACTED) {
        game.walk_to(31, 2);
    } else {
        play_line(game, if slot == 6 { 0x4FFC8 } else { 0x5005C }, 0x4FFBC);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[SPIDER_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x53);
        game.scene.show_object(0x54);
        game.scene.show_object(0x57);
        play_line(game, 0x50100, 0x500F4);
    }
    if take_due(
        &mut game.room.deadlines[SPIDER_WAKE_TIMER],
        game.clock.ticks,
    ) {
        game.room.deadlines[SPIDER_RETURN_TIMER] = game.clock.ticks.wrapping_add(35);
        game.scene.hide_object(0x51);
        game.scene.show_object(0x53);
        game.play_sample("MONSCRTH.VOC");
    }
    if take_due(
        &mut game.room.deadlines[SPIDER_DISTRACTION_TIMER],
        game.clock.ticks,
    ) {
        start_scene(game, 0x65)?;
    }
    if take_due(
        &mut game.room.deadlines[FEEDING_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x56);
        game.scene.show_object(0x55);
        game.scene.show_object(0x50);
        game.scene.enable_slot(3);
    }
    if take_due(
        &mut game.room.deadlines[INGREDIENT_FEEDING_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x55);
        game.scene.show_object(0x56);
        game.play_sfx(1);
        game.room.deadlines[FEEDING_RETURN_TIMER] = game.clock.ticks.wrapping_add(25);
    }
    if take_due(
        &mut game.room.deadlines[CLOCK_ACTION_TIMER],
        game.clock.ticks,
    ) {
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.hide_object(game.actors.player_object_base + 1);
        if drawn_one(game, 0x5B) {
            game.scene.enable_slot(4);
        } else {
            game.scene.hide_object(0x5C);
            game.scene.show_object(0x5A);
        }
    }
    Ok(())
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "room-30 scene {scene:#x} at 0x13E78"
        )));
    }
    game.start_item(scene);
    Ok(())
}

fn remove_item(game: &mut Game, item: usize) {
    game.input.cursor = 0;
    game.items.cursors[item] = 0;
}

fn drawn_one(game: &Game, object: usize) -> bool {
    game.scene.objects[game.scene.location_index()][object].drawn == 1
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

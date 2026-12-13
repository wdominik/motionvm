//! Location 20: kitchen, handler `0x29A80` and frame `0x2A6F8`.
//! `D[...]` refers to unrelocated object-2 operands. Original lines and
//! dialogue records remain in the executable.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;

/// `0x29A80`: cook first pose object slot `0x53`.
const COOK_FIRST_POSE_OBJECT: usize = 0x53;

/// `0x29A80`: cook second pose object slot `0x54`.
const COOK_SECOND_POSE_OBJECT: usize = 0x54;

/// `0x29A80`: cook throw object slot `0x57`.
const COOK_THROW_OBJECT: usize = 0x57;

/// `0x29A80`: cabinet object slot `0x5E`.
const CABINET_OBJECT: usize = 0x5E;

/// `0x29A80`: funnel cabinet object slot `0x5F`.
const FUNNEL_CABINET_OBJECT: usize = 0x5F;

/// `0x29A80`: glove cabinet object slot `0x61`.
const GLOVE_CABINET_OBJECT: usize = 0x61;

/// `D[68F2A]`: Sugar taken state used by loc20.
const SUGAR_TAKEN: usize = 0x5A;

/// `D[68F2B]`: Meal stage state used by loc20.
const MEAL_STAGE: usize = 0x5B;

/// `D[68F2C]`: Funnel taken state used by loc20.
const FUNNEL_TAKEN: usize = 0x5C;

/// `D[68F2D]`: Gloves taken state used by loc20.
const GLOVES_TAKEN: usize = 0x5D;

/// `D[68F2E]`: Exit open state used by loc20.
const EXIT_OPEN: usize = 0x5E;

/// `D[6911D]`: Strudel child result byte written by the kitchen.
const STRUDEL_RESULT: usize = 0x24D;

/// `D[6977E]`: Pan deadline slot.
const PAN_TIMER: usize = 1;
/// `D[69782]`: Greeting deadline slot.
const GREETING_TIMER: usize = 2;
/// `D[69786]`: Throw deadline slot.
const THROW_TIMER: usize = 3;
/// `D[6978A]`: Departure deadline slot.
const DEPARTURE_TIMER: usize = 4;
/// `D[6978E]`: Puzzle return deadline slot.
const PUZZLE_RETURN_TIMER: usize = 5;

// (slot, text displacement, voice-name displacement), copied from the program's
// click branches. Text is decoded from the original CP437 bytes at runtime.
const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4DB94, 0x4DB88),
    (1, 0x4DBB0, 0x4DBA4),
    (2, 0x4DBE0, 0x4DBD4),
    (3, 0x4DC10, 0x4DC04),
    (4, 0x4DC78, 0x4DC6C),
    (5, 0x4DD38, 0x4DD2C),
    (6, 0x4DD68, 0x4DD5C),
    (7, 0x4DD9C, 0x4DD90),
    (8, 0x4DF04, 0x4DEF8),
    (9, 0x4DEC4, 0x4DEB8),
    (10, 0x4DD1C, 0x4DD10),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(20) {
        return Ok(());
    }
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    match (slot, cursor) {
        (_, 7) => {
            if let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|line| line.0 == slot) {
                play_line(game, text, voice);
            }
        }
        (0, 5) => game.start_item(0x3B),
        (1, 5) => talk_to_cook(game),
        (2..=8 | 10, 5) => game.default_talk(),
        (0 | 1, 6) => game.default_use(),
        (2, 6) => {
            game.play_sfx(1);
            game.flag_set(FUNNEL_TAKEN, true);
            game.scene.hide_object(0x5C);
            game.scene.disable_slot(2);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x36, 2, 1, walk.cur_x.wrapping_add(90), walk.cur_y);
        }
        (3, 6) => {
            game.play_sfx(1);
            game.flag_set(GLOVES_TAKEN, true);
            game.scene.hide_object(0x5D);
            game.scene.disable_slot(3);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x38, 2, 1, walk.cur_x.wrapping_add(30), walk.cur_y);
        }
        (4, 6) => take_meal(game),
        (5, 6) => toggle_cabinet(game),
        (6, 6) => toggle_glove_cabinet(game),
        (7, 6) => toggle_funnel_cabinet(game),
        (8, 4) if game.flag(EXIT_OPEN) => game.walk_to(9, 2),
        (8, 6) => toggle_exit(game),
        (9, 0x31) => use_mixture(game)?,
        (9, 6) if game.items.cursors[items::ANTI_CASTOR_OIL_PILL] == 1 => {
            play_line(game, 0x4DE78, 0x4DE6C);
        }
        (10, 6) if !game.flag(EXIT_OPEN) => {
            game.play_sfx(1);
            game.flag_set(SUGAR_TAKEN, true);
            game.scene.hide_object(0x65);
            game.scene.disable_slot(10);
            game.grab_item(0x30, 2, 0);
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    for object in 0x48..=0x4E {
        game.scene.hide_object(object);
    }
    // 0x29ADF increments before storing through drawn-base minus four.
    // Objects 0x5C/0x5D and their slots 2/3 are deliberately not reset here.
    for object in 0x51..=0x5B {
        game.scene.hide_object(object);
    }
    for object in [
        0x61,
        0x5E,
        0x5F,
        0x60,
        0x65,
        game.actors.player_object_base + 0x1D,
        game.actors.player_object_base + 0x1E,
    ] {
        game.scene.hide_object(object);
    }
    for slot in [10, 4, 0] {
        game.scene.disable_slot(slot);
    }
    game.scene.show_object(0x64);
    game.flag_set(EXIT_OPEN, true);
    if !game.flag(SUGAR_TAKEN) {
        game.scene.show_object(0x65);
        game.scene.enable_slot(10);
    }
    match game.flags[flags::CHAPTER] {
        1 => {
            if game.flags[flags::KITCHEN_STAGE] == 5 {
                game.play_location_music();
                return; // 0x29C48 skips walk-in entirely, then plays room music.
            }
            game.scene.show_object(0x51);
            game.scene.show_object(0x58);
            if !game.flag(flags::KITCHEN_ENTERED) {
                game.flags[flags::KITCHEN_STAGE] = 1;
                game.room.deadlines[GREETING_TIMER] = game.clock.ticks.wrapping_add(40);
                game.walk_in();
            } else {
                game.flags[flags::KITCHEN_STAGE] = 4;
                // 0x29C62..0x29CC9 places the default actor but neither hides
                // the prior actor nor shows the new one through walk_in.
                let location = game.scene.location_index();
                let walk = game.actors.walk[location];
                game.scene.place_xy(walk.actor, walk.x, walk.y);
                game.actors.walk[location].cur_actor = walk.actor;
                game.actors.walk[location].cur_x = walk.x;
                game.actors.walk[location].cur_y = walk.y;
                game.place_player_parts(walk.x, walk.y);
                game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
            }
        }
        2 => {
            if game.flags[flags::SECOND_CHAPTER_STAGE] == 0 {
                game.scene.show_object(0x51);
                game.scene.show_object(0x58);
                game.scene.enable_slot(1);
            }
            game.walk_in();
        }
        3 => {
            if game.flags[flags::THIRD_CHAPTER_STAGE] == 15 {
                game.flags[flags::THIRD_CHAPTER_STAGE] = 16;
                game.flags[flags::SHOW_STORY_STAGE] = 2;
                game.scene.enable_slot(0);
                restore_actor(game);
                game.start_item(0x3B);
            }
            game.walk_in();
        }
        5 => {
            if game.flags[MEAL_STAGE] == 0 {
                game.scene.show_object(0x62);
                game.scene.enable_slot(4);
                game.scene.show_object(0x51);
                game.scene.show_object(0x58);
                game.scene.enable_slot(1);
            }
            game.walk_in();
        }
        _ => {
            game.walk_in();
            game.scene.show_object(0x64);
            game.flag_set(EXIT_OPEN, true);
        }
    }
    game.play_location_music(); // `0x29CCE` / `0x29D1C` / `0x29D93` / `0x29E0C` / `0x29E2D`.
}

fn talk_to_cook(game: &mut Game) {
    match game.flags[flags::CHAPTER] {
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] == 0 => {
            game.flags[flags::SECOND_CHAPTER_STAGE] = 1;
            game.start_item(0x3A);
            game.room.deadlines[DEPARTURE_TIMER] = game.clock.ticks.wrapping_add(20);
        }
        5 if game.flags[MEAL_STAGE] == 0 => {
            game.room.deadlines[DEPARTURE_TIMER] = game.clock.ticks.wrapping_add(20);
            game.flags[MEAL_STAGE] = 1;
            game.start_item(0x3E);
        }
        _ => {}
    }
}

fn take_meal(game: &mut Game) {
    if !game.flag(MEAL_STAGE) {
        play_line(game, 0x4DCB0, 0x4DCA4);
        return;
    }
    game.play_sfx(1);
    game.grab_item(0x44, 1, 0);
    game.flags[MEAL_STAGE] = 2;
    game.scene.hide_object(0x62);
    game.scene.disable_slot(4);
    play_line(game, 0x4DCD8, 0x4DCCC);
}

fn toggle_cabinet(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][CABINET_OBJECT].drawn == 1 {
        game.play_sfx(2);
        game.scene.hide_object(0x5E);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x5E);
    }
}

fn toggle_glove_cabinet(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][GLOVE_CABINET_OBJECT].drawn == 1 {
        game.play_sfx(2);
        game.scene.hide_object(0x61);
        game.scene.hide_object(0x5D);
        game.scene.disable_slot(3);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x61);
        if !game.flag(GLOVES_TAKEN) {
            game.scene.show_object(0x5D);
            game.scene.enable_slot(3);
        }
    }
}

fn toggle_funnel_cabinet(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][FUNNEL_CABINET_OBJECT].drawn == 1 {
        game.play_sfx(2);
        for object in [0x5F, 0x60, 0x5C] {
            game.scene.hide_object(object);
        }
        game.scene.disable_slot(2);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x5F);
        game.scene.show_object(0x60);
        if !game.flag(FUNNEL_TAKEN) {
            game.scene.show_object(0x5C);
            game.scene.enable_slot(2);
        }
    }
}

fn toggle_exit(game: &mut Game) {
    if game.flag(EXIT_OPEN) {
        game.play_sfx(2);
        game.flag_set(EXIT_OPEN, false);
        game.scene.hide_object(0x64);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x64);
        game.flag_set(EXIT_OPEN, true);
    }
}

fn use_mixture(game: &mut Game) -> Result<()> {
    if !game.flag(flags::BRUSH_CONVERTED) {
        play_line(game, 0x4DE2C, 0x4DE20);
    } else if game.items.cursors[items::SCISSORS] != 1 {
        play_line(game, 0x4DDE4, 0x4DDD8);
    } else {
        return game.start_child(ChildLaunch::Strudel, ChildReturn::Strudel);
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    match game.flags[flags::SHOW_STORY_STAGE] {
        2 => {
            game.flags[flags::SHOW_STORY_STAGE] = 3;
            game.start_item(if game.flag(flags::HELPER_VARIANT) {
                0x3D
            } else {
                0x3C
            });
        }
        3 => {
            game.play_sfx(0);
            game.flags[flags::SHOW_STORY_STAGE] = 5;
            if game.flags[flags::MASK_STAGE] == 4 {
                // 0x2A754 returns to 0x2A759, with the destination's reset
                // timers and mutable object row. It does not rerun this head.
                return game
                    .enter_location_then(13, Continuation::LocationTwentyAfterStoryTransition);
            }
        }
        _ => {}
    }
    frame_after_story_transition(game)
}

pub(crate) fn frame_after_story_transition(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.deadlines[GREETING_TIMER], game.clock.ticks) {
        game.room.deadlines[THROW_TIMER] = game.clock.ticks.wrapping_add(30);
        restore_actor(game);
        game.start_item(0x38);
    }
    if game.flags[flags::KITCHEN_STAGE] == 1 {
        if take_due(&mut game.room.deadlines[THROW_TIMER], game.clock.ticks) {
            hide_cook_and_actor(game);
            let object = if game.actors.player_object_base == 0 {
                0x55
            } else {
                0x56
            };
            game.scene.frame[crate::num::index(object)] = 0;
            game.scene.show_object(object);
            game.room.deadlines[PAN_TIMER] = game.clock.ticks.wrapping_add(30);
        }
    } else if game.flags[flags::KITCHEN_STAGE] == 4 {
        let objects = &game.scene.objects[game.scene.location_index()];
        if objects[COOK_FIRST_POSE_OBJECT].drawn == 0 && objects[COOK_SECOND_POSE_OBJECT].drawn == 0
        {
            hide_cook_and_actor(game);
            let location = game.scene.location_index();
            game.actors.walk[location].cur_actor = game.actors.player_object_base + 2;
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x53
                } else {
                    0x54
                });
            game.room.deadlines[PAN_TIMER] = game.clock.ticks.wrapping_add(30);
        }
    }
    if take_due(&mut game.room.deadlines[PAN_TIMER], game.clock.ticks) {
        game.play_sample("PFANNE2.VOC");
        if game.flags[flags::KITCHEN_STAGE] == 1 {
            game.flags[flags::KITCHEN_STAGE] = 2;
            return game.enter_location(9); // 0x2A9A4 has an immediate return.
        }
        if game.flags[flags::KITCHEN_STAGE] != 5 {
            for object in [0x55, 0x56, 0x53, 0x54] {
                game.scene.hide_object(object);
            }
            game.flags[flags::KITCHEN_STAGE] = 5;
            game.start_item(0x39);
            game.scene
                .hide_object(game.actors.player_object_base + 0x22);
            game.scene
                .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
            game.room.deadlines[DEPARTURE_TIMER] = game.clock.ticks.wrapping_add(20);
        }
    }
    if take_due(&mut game.room.deadlines[DEPARTURE_TIMER], game.clock.ticks) {
        for object in 0x51..=0x58 {
            game.scene.hide_object(object);
        }
        game.scene.show_object(0x57);
        game.scene.disable_slot(1);
    }
    if take_due(
        &mut game.room.deadlines[PUZZLE_RETURN_TIMER],
        game.clock.ticks,
    ) {
        return game.enter_location(13); // 0x2AAFB also returns immediately.
    }
    if game.scene.objects[game.scene.location_index()][COOK_THROW_OBJECT].drawn == 1
        && (crate::num::signed_word(game.scene.frame[COOK_THROW_OBJECT])) >= 22
    {
        game.scene.hide_object(0x57);
        game.scene.show_object(0x64);
        game.flag_set(EXIT_OPEN, true);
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

fn hide_cook_and_actor(game: &mut Game) {
    game.scene.hide_object(0x58);
    game.scene.hide_object(0x51);
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
}

fn play_line(game: &mut Game, text_displacement: u32, voice_displacement: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text_displacement + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice_displacement + 0x50000);
    game.play_line(&voice, &text);
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

/// `0x2A56A..0x2A5B9`: only result11 consumes the mixture and opens page1.
pub(crate) fn complete_strudel(game: &mut Game, result: i32) -> Result<()> {
    if result == 11 {
        game.flags[STRUDEL_RESULT] = 2;
        game.flags[flags::SECOND_CHAPTER_STAGE] = 9;
        game.items.cursors[items::ANTI_CASTOR_OIL_PILL] = 0;
        game.input.cursor = 0;
        game.play_sfx(0);
        game.set_scheduled_scene(1);
        let voice = dialogue::read_cstr(&game.data.exe, 0x9DDCC);
        game.play_narration_sample(&voice);
        return game.start_modal_page_then(1, Continuation::StrudelPageReturned);
    }
    Ok(())
}

/// `0x2A5BE`: the delay begins after the blocking page has returned.
pub(crate) fn after_strudel_page(game: &mut Game) {
    game.room.deadlines[PUZZLE_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
}

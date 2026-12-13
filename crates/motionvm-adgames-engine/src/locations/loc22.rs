//! Location 22: Serge's room. Handler `0x2B6F8`, frame `0x2BFD8`.
//! `D[...]` denotes an unrelocated object-2 operand.

use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::{Error, Result};

/// `D[6977E]`: Serge reply deadline slot.
const SERGE_REPLY_TIMER: usize = 1;

/// `D[69782]`: Mask change start deadline slot.
const MASK_CHANGE_START_TIMER: usize = 2;

/// `D[69786]`: Mask change pose deadline slot.
const MASK_CHANGE_POSE_TIMER: usize = 3;

/// `D[6978A]`: Photograph return deadline slot.
const PHOTOGRAPH_RETURN_TIMER: usize = 4;

/// `D[6978E]`: Serge return deadline slot.
const SERGE_RETURN_TIMER: usize = 5;

/// `0x2B6F8`: serge floating object slot `0x52`.
const SERGE_FLOATING_OBJECT: usize = 0x52;

/// `0x2B6F8`: mask change start object slot `0x60`.
const LETTER_DRAWER_OBJECT: usize = 0x60;

/// `D[68F32]`: Hat taken state used by loc22.
const HAT_TAKEN: usize = 0x62;

const ITEM_MASK: u8 = 0x15;
const ITEM_HAT: u8 = 0x2E;
const ITEM_LETTER: u8 = 0x33;
const ITEM_FIRST_PHOTO: u8 = 0x42;
const ITEM_SECOND_PHOTO: u8 = 0x43;
const ITEM_JOINED_PHOTO: u8 = 0x4A;

// (slot, text displacement, voice-name displacement); original CP437 strings.
const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4E458, 0x4E44C),
    (1, 0x4E430, 0x4E424),
    (2, 0x4E408, 0x4E3FC),
    (3, 0x4E3C0, 0x4E3B4),
    (4, 0x4E39C, 0x4E390),
    (5, 0x4E378, 0x4E36C),
    (6, 0x4E358, 0x4E34C),
    (7, 0x4E2E4, 0x4E2D8),
    (8, 0x4E2C0, 0x4E2B4),
    (9, 0x4E484, 0x4E478),
    (10, 0x4E26C, 0x4E260),
    (11, 0x4E248, 0x4E23C),
    (12, 0x4E220, 0x4E214),
    (13, 0x4E29C, 0x4E290),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Runtime list for handler 22; helper 0x17BC8.
    if game.room_busy(22) {
        return Ok(());
    }
    set_text_color(game);
    match (slot, cursor) {
        (_, 7) => {
            if let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|line| line.0 == slot) {
                play_line(game, text, voice);
            }
        }
        (0..=9 | 13, 5) => game.default_talk(),
        (0..=5 | 10..=13, 6) | (12, 4) => game.default_use(),
        (0, 4) => game.walk_to(21, 2),
        (6, 6) => toggle_drawer(game, 0x5F),
        (7, 6) => {
            if game.scene.objects[game.scene.location_index()][LETTER_DRAWER_OBJECT].drawn == 1 {
                game.play_sfx(2);
                game.scene.hide_object(0x60);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x60);
                if game.items.cursors[usize::from(ITEM_LETTER)] == 0 {
                    select_item(game, ITEM_LETTER);
                    play_line(game, 0x4E31C, 0x4E310);
                }
            }
        }
        (8, 6) => toggle_drawer(game, 0x5E),
        (9, 6) => collect_hat(game),
        (10, 5) => {
            game.flags[flags::SECOND_CHAPTER_STAGE] =
                game.flags[flags::SECOND_CHAPTER_STAGE].max(6);
            start_scene(game, 0x4E)?;
        }
        (11, 5) if game.flags[flags::CHAPTER] == 4 => {
            game.flags[flags::FOURTH_CHAPTER_STAGE] = 2;
            start_scene(game, 0x4F)?;
            game.room.deadlines[MASK_CHANGE_START_TIMER] = game.clock.ticks.wrapping_add(10);
        }
        (12, 5) => talk_to_serge(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    // 0x2B71B increments before storing through drawn-base minus four.
    for id in 0x52..=0x60 {
        game.scene.hide_object(id);
    }
    game.scene.disable_slot(10);
    game.scene.disable_slot(3);
    match game.flags[flags::CHAPTER] {
        4 => {
            if game.items.cursors[usize::from(ITEM_MASK)] == 0 {
                game.scene.enable_slot(11);
                game.scene.show_object(0x56);
            } else if game.flags[flags::FOURTH_CHAPTER_STAGE] == 10
                && game.flags[flags::FOURTH_SHOW_STAGE] == 3
            {
                game.scene.disable_slot(12);
                game.scene.hide_object(0x52);
            } else {
                game.scene.enable_slot(12);
                game.scene.show_object(0x52);
            }
        }
        5 => {
            game.scene.enable_slot(12);
            game.scene.show_object(0x52);
        }
        _ if (5..9).contains(&game.flags[flags::SECOND_CHAPTER_STAGE]) => {
            game.scene.hide_object(0x52);
            game.scene.disable_slot(12);
            game.scene.show_object(0x57);
            game.scene.enable_slot(10);
        }
        _ => {
            game.scene.enable_slot(12);
            game.scene.show_object(0x52);
            if !game.flag(HAT_TAKEN) {
                game.scene.show_object(0x5D);
                game.scene.enable_slot(9);
            }
        }
    }
    game.play_location_music(); // 0x2B7EC / 0x2B8CA, before walk-in.
    game.walk_in();
}

fn toggle_drawer(game: &mut Game, object: usize) {
    let object_id = crate::num::count(object);
    if game.scene.objects[game.scene.location_index()][object].drawn == 1 {
        game.play_sfx(2);
        game.scene.hide_object(object_id);
    } else {
        game.play_sfx(3);
        game.scene.show_object(object_id);
    }
}

fn collect_hat(game: &mut Game) {
    // 0x2BF41 tests floating Serge (0x52), not hat sprite 0x5D.
    if game.scene.objects[game.scene.location_index()][SERGE_FLOATING_OBJECT].drawn != 1 {
        return;
    }
    game.play_sfx(0);
    play_line(game, 0x4E4A8, 0x4E49C);
    game.scene.hide_object(0x5D);
    game.scene.disable_slot(9);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(
        i32::from(ITEM_HAT),
        2,
        0,
        walk.cur_x.wrapping_add(30),
        walk.cur_y.wrapping_sub(15),
    );
    game.flag_set(HAT_TAKEN, true);
}

fn talk_to_serge(game: &mut Game) {
    if game.flags[flags::CHAPTER] == 5 {
        if game.items.cursors[usize::from(ITEM_FIRST_PHOTO)] != 0 {
            play_line(game, 0x4E1CC, 0x4E1C0);
            return;
        }
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(48);
    } else if game.flags[flags::PIG_STAGE] == 2 || game.flags[flags::COMPANION_STAGE] == 0 {
        game.room.deadlines[SERGE_REPLY_TIMER] = game.clock.ticks.wrapping_add(48);
    } else {
        play_line(game, 0x4E1F0, 0x4E1C0);
        return;
    }
    game.scene.disable_slot(12);
    game.scene.hide_object(0x52);
    game.scene.show_object(0x53);
    game.play_sample("ABSTURZ.VOC");
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flags[flags::COMPANION_STAGE] == 1 {
        game.flags[flags::COMPANION_STAGE] = 0x40;
        // 0x2BFEE samples current mouse state; 0x2BFF8 loads the room directly.
        return game.enter_location(21);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene.hide_object(0x53);
        start_scene(game, 0x48)?;
        game.room.deadlines[PHOTOGRAPH_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[PHOTOGRAPH_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.play_sfx(1);
        select_item(game, ITEM_FIRST_PHOTO);
        restore_floating_serge(game);
        if game.items.cursors[usize::from(ITEM_SECOND_PHOTO)] != 0 {
            game.flag_set(flags::PHOTO_COMPLETE, true);
            game.items.cursors[usize::from(ITEM_FIRST_PHOTO)] = 0;
            game.input.cursor = 0;
            game.items.cursors[usize::from(ITEM_SECOND_PHOTO)] = 0;
            game.input.cursor = 0;
            select_item(game, ITEM_JOINED_PHOTO);
            select_item(game, 2);
            set_text_color(game);
            play_line(game, 0x4E4CC, 0x4C590);
        }
    }
    if take_due(
        &mut game.room.deadlines[MASK_CHANGE_START_TIMER],
        game.clock.ticks,
    ) {
        game.scene.disable_slot(11);
        game.scene.hide_object(0x56);
        game.scene.show_object(0x5A);
        game.room.deadlines[MASK_CHANGE_POSE_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[MASK_CHANGE_POSE_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x5A);
        game.scene.show_object(0x59);
        game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.actors.companion_departure_deadline,
        game.clock.ticks,
    ) {
        game.room.viktor_deadline = game.clock.ticks.wrapping_add(20);
        game.scene.hide_object(0x59);
        game.scene.show_object(0x55);
        start_scene(game, 0x50)?;
    }
    // 0x2C306 retains an overdue deadline while companion stage equals 2.
    if game.room.viktor_deadline != 0
        && (crate::num::signed_dword(game.room.viktor_deadline))
            < crate::num::signed_dword(game.clock.ticks)
        && game.flags[flags::COMPANION_STAGE] != 2
    {
        for object in [0x59, 0x54, 0x55] {
            game.scene.hide_object(object);
        }
        game.scene.disable_slot(11);
        game.scene.enable_slot(12);
        game.scene.show_object(0x52);
        // `0x2C3AC`: granting the mask retains an existing nonzero byte.
        if game.items.cursors[usize::from(ITEM_MASK)] == 0 {
            game.items.cursors[usize::from(ITEM_MASK)] = 1;
        }
        game.room.viktor_deadline = 0;
        game.input.cursor = i32::from(ITEM_MASK);
        game.play_sfx(0);
    }
    if take_due(
        &mut game.room.deadlines[SERGE_REPLY_TIMER],
        game.clock.ticks,
    ) {
        if game.flags[flags::CHAPTER] == 1 {
            game.scene.hide_object(0x53);
            game.scene.show_object(0x55);
            if game.flags[flags::PIG_STAGE] == 2 {
                game.flag_set(flags::PIG_CONFIRMED, true);
                game.flags[flags::PIG_STAGE] = 3;
                start_scene(game, 0x4C)?;
                game.room.deadlines[SERGE_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
            } else if game.flags[flags::COMPANION_STAGE] == 0 {
                start_scene(game, 0x4B)?;
                game.flags[flags::COMPANION_STAGE] = 1;
            }
        } else {
            start_scene(game, 0x4D)?;
        }
    }
    if take_due(
        &mut game.room.deadlines[SERGE_RETURN_TIMER],
        game.clock.ticks,
    ) {
        restore_floating_serge(game);
    }
    Ok(())
}

fn restore_floating_serge(game: &mut Game) {
    game.scene.enable_slot(12);
    game.scene.show_object(0x52);
    game.scene.hide_object(0x54);
    game.scene.hide_object(0x55);
}

fn select_item(game: &mut Game, cursor: u8) {
    // 0x3FFE4 initializes D[69710]=10. List rebuilding is deferred until
    // inventory opening here; selection itself always writes 32F8C.
    if cursor >= 10 {
        game.items.cursors[usize::from(cursor)] = 1;
    }
    game.input.cursor = i32::from(cursor);
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "room-22 scene {scene:#x} (0x13E78)"
        )));
    }
    game.start_item(scene);
    Ok(())
}

fn set_text_color(game: &mut Game) {
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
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

//! Location 25: Bluff's wagon, handler `0x2E624` and frame `0x2F0D4`.
//! `D[...]` names original object-2 operands.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Offer response deadline slot.
const OFFER_RESPONSE_TIMER: usize = 1;

/// `D[69782]`: Bluff idle deadline slot.
const BLUFF_IDLE_TIMER: usize = 2;

/// `D[69786]`: Entry greeting deadline slot.
const ENTRY_GREETING_TIMER: usize = 3;

/// `D[6978A]`: Offer return deadline slot.
const OFFER_RETURN_TIMER: usize = 4;

/// `0x2E624`: bag open object slot `0x53`.
const BAG_OPEN_OBJECT: usize = 0x53;

/// `0x2E624`: Bluff idle first object slot `0x56`.
const BLUFF_IDLE_FIRST_OBJECT: usize = 0x56;

/// `0x2E624`: Bluff idle second object slot `0x58`.
const BLUFF_IDLE_SECOND_OBJECT: usize = 0x58;

/// `0x2E624`: curtain open object slot `0x5E`.
const CURTAIN_OPEN_OBJECT: usize = 0x5E;

/// `D[68F3A]`: Door state used by loc25.
const DOOR: usize = 0x6A;

/// `D[68F3B]`: Pendulum taken state used by loc25.
const PENDULUM_TAKEN: usize = 0x6B;

/// `D[68F97]`: Greeted state used by loc25.
const GREETED: usize = 0xC7;

// Slot, original text displacement, original voice-name displacement.
const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4EF30, 0x4EF24),
    (1, 0x4F1C4, 0x4F1B8),
    (2, 0x4EF50, 0x4EF44),
    (3, 0x4F010, 0x4F004),
    (4, 0x4F15C, 0x4F150),
    (5, 0x4F094, 0x4F088),
    (6, 0x4F0B4, 0x4F0A8),
    (7, 0x4F0D8, 0x4F0CC),
    (8, 0x4F0FC, 0x4F0F0),
    (9, 0x4A434, 0x4F144),
    (10, 0x4F120, 0x4F114),
    (11, 0x4EF70, 0x4EF64),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Runtime list for handler 25; helper 0x17BC8.
    if game.room_busy(25) {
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
        (3, 5) => talk_to_bluff(game),
        (0..=2 | 4..=11, 5) => game.default_talk(),
        (3 | 11, 4) | (0 | 3 | 5..=8 | 10, 6) => game.default_use(),
        (1, 6) => take_pendulum(game),
        (2, 6) => toggle_bag(game),
        (3, 0x10) => offer_item(game),
        (4, 6) => take_potion(game),
        (9, 4) if game.flag(DOOR) => game.walk_to(10, 2),
        (9, 6) => toggle_door(game),
        (11, 6) => toggle_curtain(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x5D);
    game.scene.show_object(0x5E);
    for object in [0x54, 0x53] {
        game.scene.hide_object(object);
    }
    game.scene.disable_slot(2);
    for object in [0x51, 0x5A, 0x56, 0x58] {
        game.scene.hide_object(object);
    }
    game.scene.frame[BLUFF_IDLE_SECOND_OBJECT] = 0;
    game.scene.disable_slot(3);
    game.scene.hide_object(0x5C);
    game.scene.disable_slot(4);
    match game.flags[flags::CHAPTER] {
        1 => show_bluff(game),
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] > 4 => {
            game.scene.enable_slot(3);
            game.scene.show_object(0x5A);
        }
        3 if game.flags[flags::THIRD_SHOW_STAGE] != 5 => show_bluff(game),
        4 if game.flags[flags::FOURTH_CHAPTER_STAGE] >= 4
            && game.items.cursors[items::HAMMER] == 1
            && game.items.cursors[items::NEWSPAPER] == 1 =>
        {
            show_bluff(game);
            if game.flags[flags::FOURTH_CHAPTER_STAGE] < 5 {
                game.scene.show_object(0x5C);
                game.scene.enable_slot(4);
            }
        }
        _ => {}
    }
    game.play_location_music(); // 0x2E8F7 precedes walk-in.
    game.walk_in();
    if game.flags[flags::SECOND_CHAPTER_STAGE] == 5 {
        game.room.deadlines[ENTRY_GREETING_TIMER] = game.clock.ticks.wrapping_add(40);
    }
}

fn show_bluff(game: &mut Game) {
    game.room.deadlines[BLUFF_IDLE_TIMER] = game.clock.ticks.wrapping_add(65);
    game.scene.enable_slot(3);
    game.scene.show_object(0x58);
}

fn talk_to_bluff(game: &mut Game) {
    game.scene.hide_object(0x56);
    game.scene.show_object(0x58);
    let scene = match game.flags[flags::CHAPTER] {
        2 => 0x5A,
        3 => 0x5B,
        _ if game.flag(GREETED) => 0x59,
        _ => {
            game.flag_set(GREETED, true);
            0x58
        }
    };
    game.start_item(scene);
}

fn toggle_bag(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][BAG_OPEN_OBJECT].drawn == 0 {
        game.scene.show_object(0x53);
        if game.items.cursors[items::PENDULUM] == 0 {
            game.scene.show_object(0x52);
            game.scene.enable_slot(1);
        }
    } else {
        game.scene.hide_object(0x53);
        game.scene.hide_object(0x52);
        game.scene.disable_slot(1);
    }
}

fn toggle_curtain(game: &mut Game) {
    if game.flags[flags::CHAPTER] == 1 {
        play_line(game, 0x4EFD0, 0x4EFC4);
    } else if game.scene.objects[game.scene.location_index()][CURTAIN_OPEN_OBJECT].drawn == 1 {
        game.scene.show_object(0x54);
        game.scene.hide_object(0x5E);
        game.scene.enable_slot(2);
    } else if game.scene.objects[game.scene.location_index()][BAG_OPEN_OBJECT].drawn == 1 {
        play_line(game, 0x4EF94, 0x4EF88);
    } else {
        game.scene.hide_object(0x54);
        game.scene.show_object(0x5E);
        game.scene.disable_slot(2);
    }
}

fn offer_item(game: &mut Game) {
    if game.flags[flags::CHAPTER] != 4 {
        play_line(game, 0x4F068, 0x4F05C);
        return;
    }
    game.room.deadlines[BLUFF_IDLE_TIMER] = 0;
    play_line(game, 0x4F03C, 0x4F030);
    game.play_sfx(1);
    game.input.cursor = 0;
    // The game derives the cycle list from these enable bytes.
    game.items.cursors[items::SIGNET_RING] = 0;
    game.scene.hide_object(0x56);
    game.scene.hide_object(0x58);
    game.scene.show_object(0x55);
    game.room.deadlines[OFFER_RESPONSE_TIMER] = game.clock.ticks.wrapping_add(30);
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flag_set(DOOR, false);
        game.scene.hide_object(0x5D);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x5D);
        game.flag_set(DOOR, true);
    }
}

fn take_potion(game: &mut Game) {
    game.flags[flags::FOURTH_CHAPTER_STAGE] = 5;
    game.play_sfx(1);
    play_line(game, 0x4F194, 0x4F188);
    game.scene.hide_object(0x5C);
    game.scene.disable_slot(4);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(
        0x3E,
        1,
        0,
        walk.cur_x.wrapping_sub(30),
        walk.cur_y.wrapping_sub(15),
    );
}

fn take_pendulum(game: &mut Game) {
    game.play_sfx(0);
    play_line(game, 0x4F1DC, 0x4F1D0);
    game.scene.disable_slot(1);
    game.scene.hide_object(0x52);
    game.grab_item(0x1C, 1, 1);
    game.flag_set(PENDULUM_TAKEN, true);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    // Unlike the later timers, 0x2F0ED uses JG: equality closes the door.
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && (crate::num::signed_dword(game.room.deadlines[ENTRY_DOOR_TIMER]))
            <= crate::num::signed_dword(game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0; // 0x17953, inside the automatic-door helper.
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x5D);
        game.flag_set(DOOR, false);
    }
    if take_due(
        &mut game.room.deadlines[OFFER_RESPONSE_TIMER],
        game.clock.ticks,
    ) {
        let walk = game.actors.walk[game.scene.location_index()];
        game.scene.hide_object(walk.cur_actor);
        game.scene.place_xy(
            game.actors.player_object_base + 0x1D,
            walk.cur_x,
            walk.cur_y,
        );
        game.scene
            .show_object(game.actors.player_object_base + 0x1D);
        game.flag_set(flags::PENDULUM_STATEMENT, true);
        game.room.deadlines[OFFER_RETURN_TIMER] = game.clock.ticks.wrapping_add(40);
    }
    if take_due(
        &mut game.room.deadlines[OFFER_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(100);
        game.room.deadlines[BLUFF_IDLE_TIMER] = game.clock.ticks.wrapping_add(65);
        game.scene
            .hide_object(game.actors.player_object_base + 0x1D);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.show_object(0x50);
        game.scene.show_object(0x5A);
        game.scene.hide_object(0x55);
        game.start_item(0x5C);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene.hide_object(0x50);
    }
    if take_due(&mut game.room.deadlines[BLUFF_IDLE_TIMER], game.clock.ticks) {
        game.room.deadlines[BLUFF_IDLE_TIMER] = game.clock.ticks.wrapping_add(65);
        if game.scene.objects[game.scene.location_index()][BLUFF_IDLE_SECOND_OBJECT].drawn == 1 {
            game.scene.hide_object(0x58);
            game.scene.frame[BLUFF_IDLE_FIRST_OBJECT] = 0;
            game.scene.show_object(0x56);
        } else {
            game.scene.hide_object(0x56);
            game.scene.frame[BLUFF_IDLE_SECOND_OBJECT] = 0;
            game.scene.show_object(0x58);
        }
    }
    if take_due(
        &mut game.room.deadlines[ENTRY_GREETING_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x56);
        game.scene.show_object(0x58);
        game.start_item(0x5A);
    }
    Ok(())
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

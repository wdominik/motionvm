//! Upper hall: entry/click `0x32C98`, frame `0x33358`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[69782]`: Funnel install deadline slot.
const FUNNEL_INSTALL_TIMER: usize = 2;

/// `D[69786]`: Liquid pour deadline slot.
const LIQUID_POUR_TIMER: usize = 3;

/// `0x32C98`: liquid target object slot `0x56`.
const LIQUID_TARGET_OBJECT: usize = 0x56;

/// `0x32C98`: liquid animation object slot `0x58`.
const LIQUID_ANIMATION_OBJECT: usize = 0x58;

/// `D[68F48]`: Vanessa door state used by loc31.
const VANESSA_DOOR: usize = 0x78;

/// `D[68F49]`: Vladimir door state used by loc31.
const VLADIMIR_DOOR: usize = 0x79;

/// `D[68F4A]`: Viktor door state used by loc31.
const VIKTOR_DOOR: usize = 0x7A;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        for (flag, object) in [
            (VANESSA_DOOR, 0x5B),
            (VIKTOR_DOOR, 0x50),
            (VLADIMIR_DOOR, 0x5C),
        ] {
            game.flags[flag] = 0;
            game.scene.hide_object(object);
        }
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(31) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=6, 5) => game.default_talk(),
        (0..=3, 6) => game.default_use(),
        (0, 4) => game.walk_to(30, 1),
        (0, 7) => play_line(game, 0x50148, 0x5013C),
        (1, 7)
            if game.scene.objects[game.scene.location_index()][LIQUID_TARGET_OBJECT].drawn == 1 =>
        {
            play_line(game, 0x50174, 0x50168);
        }
        (1, 7) => play_line(game, 0x501A8, 0x5019C),
        (1, 0x2D) => pour_liquid(game),
        (1, 0x36) => install_funnel(game),
        (2, 7) => play_line(game, 0x50260, 0x50254),
        (3, 7) => play_line(game, 0x5028C, 0x50280),
        (4, 4) if game.flag(VANESSA_DOOR) => game.walk_to(34, 1),
        (4, 6) => {
            if !game.flag(VANESSA_DOOR)
                && game.flags[flags::CHAPTER] == 3
                && game.flags[flags::THIRD_CHAPTER_STAGE] < 12
            {
                play_line(game, 0x502C8, 0x502BC);
            } else {
                toggle_door(game, VANESSA_DOOR, 0x5B);
            }
        }
        (4, 7) => play_line(game, 0x50304, 0x502F8),
        (5, 4) if game.flags[flags::CHAPTER] < 3 => knock(game),
        (5, 4) if game.flag(VIKTOR_DOOR) => game.walk_to(32, 1),
        (5, 6) => use_viktor_door(game),
        (5, 7) => play_line(game, 0x50354, 0x50348),
        (6, 4) if game.flag(VLADIMIR_DOOR) => game.walk_to(33, 1),
        (6, 6) => toggle_door(game, VLADIMIR_DOOR, 0x5C),
        (6, 7) => play_line(game, 0x50374, 0x50368),
        _ => {}
    }
    Ok(())
}

fn use_viktor_door(game: &mut Game) {
    // Five DWORD targets at0x32C84; chapter4 alone tests the separate A3 byte.
    match game.flags[flags::CHAPTER] {
        1 | 2 => knock(game),
        4 if game.flags[flags::FOURTH_CHAPTER_STAGE] < 6 => play_line(game, 0x50330, 0x50324),
        3..=5 => toggle_door(game, VIKTOR_DOOR, 0x50),
        _ => {}
    }
}

fn knock(game: &mut Game) {
    game.play_sfx(15);
    game.start_item(0x66);
}

fn toggle_door(game: &mut Game, flag: usize, object: i32) {
    if game.flag(flag) {
        game.play_sfx(2);
        game.flags[flag] = 0;
        game.scene.hide_object(object);
    } else {
        game.play_sfx(3);
        game.scene.show_object(object);
        game.flags[flag] = 1;
    }
}

fn prepare_action(game: &mut Game, frank: i32, jenny: i32) {
    let room = game.scene.location_index();
    game.scene.hide_object(game.actors.walk[room].cur_actor);
    game.actors.walk[room].cur_actor = game.actors.walk[room].actor;
    game.scene
        .show_object(if game.actors.player_object_base == 0 {
            frank
        } else {
            jenny
        });
}

fn pour_liquid(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][LIQUID_TARGET_OBJECT].drawn != 1 {
        play_line(game, 0x5020C, 0x50200);
        return;
    }
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(300);
    game.flags[flags::MANURE_PLACED] = 1;
    prepare_action(game, 0x51, 0x52);
    game.scene.hide_object(0x56);
    game.scene.show_object(0x58);
    game.room.deadlines[LIQUID_POUR_TIMER] = game.clock.ticks.wrapping_add(16);
    play_line(game, 0x501D8, 0x501CC);
    game.items.cursors[items::CASTOR_OIL] = 0;
    game.input.cursor = 0;
    // Inline sample playback follows PlayLine and replaces its voice.
    game.play_sample("GLUCGLUC.VOC");
}

fn install_funnel(game: &mut Game) {
    prepare_action(game, 0x53, 0x54);
    game.scene.hide_object(0x55);
    game.scene.show_object(0x56);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
    game.room.deadlines[FUNNEL_INSTALL_TIMER] = game.clock.ticks.wrapping_add(6);
    game.items.cursors[items::FUNNEL] = 0;
    game.input.cursor = 0;
    play_line(game, 0x5024C, 0x50240);
    game.play_sfx(13);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.scene.objects[game.scene.location_index()][LIQUID_ANIMATION_OBJECT].drawn == 1
        && (crate::num::signed_word(game.scene.frame[LIQUID_ANIMATION_OBJECT])) >= 28
    {
        game.scene.hide_object(0x58);
        game.scene.show_object(0x55);
        // `0x333A3..0x333AC` retains any nonzero raw funnel byte.
        if game.items.cursors[items::FUNNEL] == 0 {
            game.items.cursors[items::FUNNEL] = 1;
        }
        game.input.cursor = 2;
    }
    if take_due(
        &mut game.room.deadlines[FUNNEL_INSTALL_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x53);
        game.scene.hide_object(0x54);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
    }
    if take_due(
        &mut game.room.deadlines[LIQUID_POUR_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x51);
        game.scene.hide_object(0x52);
        game.play_sfx(19);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
    }
    Ok(())
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && signed_tick_before(*deadline, ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

#[cfg(test)]
#[path = "loc31_tests.rs"]
mod tests;

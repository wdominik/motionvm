//! Lion room: entry/click `0x250EC`, frame `0x2590C`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Backstage return deadline slot.
const BACKSTAGE_RETURN_TIMER: usize = 1;

/// `D[69782]`: Lion greeting deadline slot.
const LION_GREETING_TIMER: usize = 2;

/// `D[69786]`: Lion response deadline slot.
const LION_RESPONSE_TIMER: usize = 3;

/// `0x250EC`: Frank lion action object slot `0x51`.
const FRANK_LION_ACTION_OBJECT: usize = 0x51;

/// `0x250EC`: Jenny lion action object slot `0x52`.
const JENNY_LION_ACTION_OBJECT: usize = 0x52;

/// `D[68F1E]`: Door state used by loc15.
const DOOR: usize = 0x4E;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4C65C, 0x4C650),
    (1, 0x4C67C, 0x4C670),
    (2, 0x4C6A0, 0x4C694),
    (3, 0x4C6C4, 0x4C6B8),
    (4, 0x4C740, 0x4C734),
    (5, 0x4C764, 0x4C758),
    (6, 0x4C79C, 0x4C790),
    (7, 0x4C7BC, 0x4C7B0),
    (8, 0x4C7D8, 0x4C7CC),
    (9, 0x4C808, 0x4C7FC),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(15) {
        return Ok(());
    }
    set_colors(game);
    if cursor == 7
        && let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|&&(id, _, _)| id == slot)
    {
        // Both pictures share a byte counter, incremented only at values0/1.
        if matches!(slot, 6 | 7) && game.flags[flags::PICTURE_LOOK_STAGE] < 2 {
            game.flags[flags::PICTURE_LOOK_STAGE] += 1;
        }
        play_line(game, text, voice);
        return Ok(());
    }
    match (slot, cursor) {
        (0..=10, 5) => game.default_talk(),
        (0..=2 | 5..=9, 6) => game.default_use(),
        (3, 6) => {
            game.flags[flags::LION_ITEM_TAKEN] = 1;
            play_line(game, 0x4C6FC, 0x4C6F0);
            game.play_sfx(1);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x10, 1, 1, walk.cur_x, walk.cur_y);
            game.scene.hide_object(0x50);
            game.scene.disable_slot(3);
        }
        (4, 4) if game.flag(DOOR) => game.walk_to(14, 2),
        (4, 6) => {
            if game.flag(DOOR) {
                game.play_sfx(2);
                game.flags[DOOR] = 0;
                game.scene.hide_object(0x5C);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x5C);
                game.flags[DOOR] = 1;
            }
        }
        (10, 4) => play_line(game, 0x4C834, 0x4C828),
        (10, 7) => {
            if matches!(game.flags[flags::THIRD_CHAPTER_STAGE], 1 | 2) {
                play_line(game, 0x4C854, 0x4C848);
            } else {
                play_line(game, 0x4C89C, 0x4C890);
            }
        }
        (10, 6) => play_line(game, 0x4C8C8, 0x4C8BC),
        (10, 0x4F) => {
            game.items.cursors[items::ANTI_PEPPER_POWDER] = 0;
            game.input.cursor = 0;
            game.play_sfx(0);
            play_line(game, 0x4C8F8, 0x4C8EC);
            game.flags[flags::THIRD_CHAPTER_STAGE] = 3;
            show_animals(game);
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.frame[FRANK_LION_ACTION_OBJECT] = 0;
    game.scene.frame[JENNY_LION_ACTION_OBJECT] = 0;
    // `0x25123`: increment precedes [esi*4 + 2D29A], hence objects51..5B.
    for object in 0x51..=0x5B {
        game.scene.hide_object(object);
    }
    for slot in 0..=2 {
        game.scene.disable_slot(slot);
    }
    game.scene.show_object(0x5C);
    game.flags[DOOR] = 1;
    game.scene.show_object(0x5D);
    match game.flags[flags::CHAPTER] {
        1 => {
            if game.flags[flags::PIG_STAGE] != 6 {
                show_animals(game);
                game.room.deadlines[LION_GREETING_TIMER] = game.clock.ticks.wrapping_add(50);
            }
        }
        3 => {
            if game.items.cursors[items::SIGNET_RING] == 0 {
                game.scene.show_object(0x50);
                game.scene.enable_slot(3);
            }
            if matches!(game.flags[flags::THIRD_CHAPTER_STAGE], 1 | 2) {
                set_colors(game);
                play_line(game, 0x4C620, 0x4C614);
            } else {
                show_animals(game);
            }
        }
        _ => show_animals(game),
    }
    game.play_location_music();
    game.walk_in();
}

fn show_animals(game: &mut Game) {
    for (object, slot) in [(0x54, 1), (0x53, 0), (0x58, 2)] {
        game.scene.show_object(object);
        game.scene.enable_slot(slot);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flags[flags::CHAPTER] == 1
        && take_due(
            &mut game.room.deadlines[LION_RESPONSE_TIMER],
            game.clock.ticks,
        )
    {
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
        game.scene.hide_object(0x54);
        game.scene.hide_object(0x5D);
        game.scene
            .show_object(if game.actors.player_object_base == 0 {
                0x51
            } else {
                0x52
            });
        game.room.deadlines[BACKSTAGE_RETURN_TIMER] = game.clock.ticks.wrapping_add(50);
    }
    if take_due(
        &mut game.room.deadlines[LION_GREETING_TIMER],
        game.clock.ticks,
    ) {
        game.room.deadlines[LION_RESPONSE_TIMER] = game.clock.ticks.wrapping_add(30);
        let location = game.scene.location_index();
        game.scene.hide_object(game.actors.walk[location].cur_actor);
        let actor = game.actors.walk[location].actor;
        game.actors.walk[location].cur_actor = actor;
        game.scene.show_object(actor);
        game.start_item(0x2B);
    }
    if game.room.deadlines[BACKSTAGE_RETURN_TIMER] != 0 {
        // `0x25A2B`: signed WORD comparisons precede the DWORD deadline check.
        if (crate::num::signed_word(game.scene.frame[FRANK_LION_ACTION_OBJECT])) >= 15
            || (crate::num::signed_word(game.scene.frame[JENNY_LION_ACTION_OBJECT])) >= 15
        {
            game.scene
                .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
        }
        if signed_tick_before(
            game.room.deadlines[BACKSTAGE_RETURN_TIMER],
            game.clock.ticks,
        ) {
            game.room.deadlines[BACKSTAGE_RETURN_TIMER] = 0;
            // `0x40342` samples the mouse, then11FA0 blocks; only the epilogue follows.
            game.enter_location(14)?;
        }
    }
    Ok(())
}

fn set_colors(game: &mut Game) {
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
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

//! Location27: entry/click `0x30070`, frame `0x305B4`.
//! The shared inspection timer survives room entry.

use crate::Result;
use crate::dialogue;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977E]`: Race completion deadline slot.
const RACE_COMPLETION_TIMER: usize = 1;

/// `D[6978E]`: Lower room entry deadline slot.
const LOWER_ROOM_ENTRY_TIMER: usize = 5;

/// `0x30070`: race action object slot `0x52`.
const RACE_ACTION_OBJECT: usize = 0x52;

/// `D[68F3F]`: Race started state used by loc27.
const RACE_STARTED: usize = 0x6F;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4F400, 0x4F3F4),
    (1, 0x4F4D8, 0x4F468),
    (2, 0x4F374, 0x4F618),
    (3, 0x4F448, 0x4F43C),
    (4, 0x4F5C0, 0x4F5B4),
    (5, 0x4F548, 0x4F53C),
    (6, 0x4F56C, 0x4F560),
    (7, 0x4F5A0, 0x4F594),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.input.cursor = 2; // Below the first-item threshold. Do not grant item 2.
        game.scene.hide_object(0x52);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(27) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    if cursor == 7
        && let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|&&(id, _, _)| id == slot)
    {
        play_line(game, text, voice);
        return Ok(());
    }
    match (slot, cursor) {
        (0..=2 | 4..=7, 5) => game.default_talk(),
        (0 | 1 | 4 | 5 | 7, 6) => game.default_use(),
        (0, 0x49) => {
            play_line(game, 0x4F420, 0x4F414);
            game.items.cursors[items::TOY_CAR] = 0;
            game.input.cursor = 0;
            game.room.deadlines[RACE_COMPLETION_TIMER] = game.clock.ticks.wrapping_add(5);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
            game.input.cursor = 2;
            game.scene.show_object(0x52);
            game.flags[RACE_STARTED] = 1;
        }
        (3, 6) => {
            game.play_sfx(1);
            game.room.rental.inspection_deadline = game.clock.ticks.wrapping_add(72);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
            game.scene.hide_object(0x53);
            game.scene.disable_slot(3);
            let walk = game.actors.walk[game.scene.location_index()];
            game.scene.hide_object(walk.cur_actor);
            let actor = game.actors.player_object_base + 0x20;
            game.scene.place_xy(actor, walk.cur_x, walk.cur_y);
            game.scene.show_object(actor);
            game.scene.show_object(0x50);
            play_line(game, 0x4F474, 0x4F468);
            game.items.cursors[items::TOASTER] = 1;
            game.input.cursor = 0x22;
            game.scene.hide_object(0x54);
        }
        (2, 4 | 6) | (6, 6) => {
            game.play_sample("SLIDDOWN.VOC");
            game.scene
                .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x55
                } else {
                    0x56
                });
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
            game.room.deadlines[LOWER_ROOM_ENTRY_TIMER] = game.clock.ticks.wrapping_add(18);
        }
        (4, 0x4C) => play_line(game, 0x4F5F8, 0x4F5EC),
        _ => {}
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    // `0x305CE` is JG: equality is due, unlike the later JGE timers.
    // Failed flag/frame gates retain the deadline until all conditions hold.
    if game.room.deadlines[RACE_COMPLETION_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[RACE_COMPLETION_TIMER], game.clock.ticks)
        && game.flag(RACE_STARTED)
        && (crate::num::signed_word(game.scene.frame[RACE_ACTION_OBJECT])) >= 17
    {
        game.room.deadlines[RACE_COMPLETION_TIMER] = 0;
        game.play_sfx(0x0F);
        game.scene.show_object(0x54);
        game.scene.enable_slot(3);
        game.scene.show_object(0x53);
    }
    if take_due(
        &mut game.room.deadlines[LOWER_ROOM_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x55);
        game.scene.hide_object(0x56);
        // `0x40342` samples hardware only; the caller resumes after11FA0.
        return game.enter_location_then(26, Continuation::LocationTwentySevenAfterRoomChange);
    }
    frame_after_transition(game)
}

/// `0x30691`: the surviving shared timer acts on the destination room row.
pub(crate) fn frame_after_transition(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.rental.inspection_deadline, game.clock.ticks) {
        game.scene.hide_object(0x50);
        game.scene
            .hide_object(game.actors.player_object_base + 0x20);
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

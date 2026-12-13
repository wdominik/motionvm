//! Backstage passage: entry/click `0x248F8`, frame `0x25008`.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Memory launch deadline slot.
const MEMORY_LAUNCH_TIMER: usize = 1;

/// `D[69782]`: Story entry deadline slot.
const STORY_ENTRY_TIMER: usize = 2;

/// `D[69792]`: Photograph return deadline slot.
const PHOTOGRAPH_RETURN_TIMER: usize = 6;

/// `0x248F8`: curtain object slot `0x54`.
const CURTAIN_OBJECT: usize = 0x54;

/// `D[68F1B]`: Lion door state used by loc14.
const LION_DOOR: usize = 0x4B;

/// `D[68F1D]`: Dressing door state used by loc14.
const DRESSING_DOOR: usize = 0x4D;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // `0x17BC8`: sentinel -1, count1; no object list or show-lock check.
    if game.room_busy(14) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=5 | 7, 7) => {
            let (text, voice) = match slot {
                0 => (0x4C4A4, 0x4C498),
                1 => (0x4C4C8, 0x4C4BC),
                2 => (0x4C500, 0x4C4F4),
                3 => (0x4C524, 0x4C518),
                4 => (0x4A434, 0x4C540),
                5 => (0x4C558, 0x4C54C),
                _ => (0x4C57C, 0x4C570),
            };
            play_line(game, text, voice);
        }
        (0, 5) => match game.flags[flags::CHAPTER] {
            2 => {
                game.room.deadlines[MEMORY_LAUNCH_TIMER] = game.clock.ticks.wrapping_add(20);
                game.flags[flags::MAGIC_TALKED] = 1;
                game.start_item(0x29);
            }
            3 if game.flags[flags::THIRD_SHOW_STAGE] == 5 => {
                game.flags[flags::SHOW_LOCK] = 1;
                game.start_item(0x1BC);
                game.room.deadlines[STORY_ENTRY_TIMER] = game.clock.ticks.wrapping_add(30);
            }
            _ => {}
        },
        (1..=5, 5) => game.default_talk(),
        (0 | 1 | 4, 6) => game.default_use(),
        (2, 4) if game.flag(LION_DOOR) => game.walk_to(15, 2),
        (3, 4) if game.flag(DRESSING_DOOR) => game.walk_to(16, 1),
        (2, 6) => toggle_door(game, LION_DOOR, 0x56),
        (3, 6) => toggle_door(game, DRESSING_DOOR, 0x57),
        (4, 4) => game.walk_to(10, 1),
        (5, 4) => {
            if curtain_open(game) {
                game.walk_to(13, 1);
            } else {
                play_line(game, 0x4C0D8, 0x4C0CC);
            }
        }
        (5, 6) => {
            game.play_sfx(0x11);
            if curtain_open(game) {
                game.scene.hide_object(0x54);
            } else {
                game.scene.show_object(0x54);
            }
        }
        (7, 6) => take_photograph(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.hide_object(0x50);
    game.flags[LION_DOOR] = 0;
    game.scene.hide_object(0x56);
    game.flags[DRESSING_DOOR] = 0;
    game.scene.hide_object(0x57);
    game.scene.hide_object(0x54);
    game.scene.disable_slot(0);
    game.scene.hide_object(0x51);
    match game.flags[flags::CHAPTER] {
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] < 5 => {
            game.scene.enable_slot(0);
            game.scene.show_object(0x51);
        }
        3 if game.flags[flags::THIRD_SHOW_STAGE] == 3 => {
            game.flags[flags::THIRD_SHOW_STAGE] = 4;
            game.scene.show_object(0x51);
            let location = game.scene.location_index();
            game.actors.walk[location].cur_actor = game.actors.player_object_base + 2;
            game.start_item(0x2A);
        }
        3 if game.flags[flags::THIRD_SHOW_STAGE] == 5 => {
            game.scene.enable_slot(0);
            game.scene.show_object(0x51);
        }
        5 if !game.flag(flags::PHOTO_COMPLETE) => {
            game.scene.show_object(0x55);
            game.scene.enable_slot(7);
        }
        _ => {}
    }
    // Every entry branch calls music before walk-in, including the scene2A branch.
    game.play_location_music();
    game.walk_in();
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

fn curtain_open(game: &Game) -> bool {
    game.scene.objects[game.scene.location_index()][CURTAIN_OBJECT].drawn == 1
}

fn take_photograph(game: &mut Game) {
    game.scene.hide_object(0x55);
    game.scene.disable_slot(7);
    game.play_sfx(1);
    // `0x24F2F`: selecting the half preserves an existing nonzero byte.
    if game.items.cursors[items::SECOND_PHOTO_HALF] == 0 {
        game.items.cursors[items::SECOND_PHOTO_HALF] = 1;
    }
    game.input.cursor = 0x43;
    if game.items.cursors[items::FIRST_PHOTO_HALF] == 0 {
        return;
    }
    game.flags[flags::PHOTO_COMPLETE] = 1;
    // `0x123B8` rebuilds from the item bytes; Rust derives the list on demand.
    game.items.cursors[items::FIRST_PHOTO_HALF] = 0;
    game.input.cursor = 0;
    game.items.cursors[items::SECOND_PHOTO_HALF] = 0;
    game.input.cursor = 0;
    // `0x24F97` applies the same zero-only grant to the combined photo.
    if game.items.cursors[items::VANESSA_PHOTO] == 0 {
        game.items.cursors[items::VANESSA_PHOTO] = 1;
    }
    game.input.cursor = 0x4A;
    game.input.cursor = 2; // `0x24FD9`: below the first-item threshold, do not grant it.
    play_line(game, 0x4C59C, 0x4C590);
    game.scene.show_object(0x50);
    game.room.deadlines[PHOTOGRAPH_RETURN_TIMER] = game.clock.ticks.wrapping_add(150);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[PHOTOGRAPH_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x50);
    }
    if take_due(
        &mut game.room.deadlines[STORY_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        // `0x40342` samples the existing hardware mouse state; it dispatches no click.
        return game.enter_location_then(13, Continuation::LocationFourteenAfterTimerEntry);
    }
    frame_after_timer_entry(game)
}

/// Resume `0x2508F` after the first room entry, without repeating the timer head.
pub(crate) fn frame_after_timer_entry(game: &mut Game) -> Result<()> {
    if game.flags[flags::THIRD_SHOW_STAGE] == 4 {
        game.flags[flags::THIRD_SHOW_STAGE] = 5;
        // The second mouse sample and room entry remain distinct from the first.
        return game.enter_location_then(13, Continuation::LocationFourteenAfterStoryEntry);
    }
    frame_after_story_entry(game)
}

/// Resume `0x250AE` after the story entry; the external result is discarded.
pub(crate) fn frame_after_story_entry(game: &mut Game) -> Result<()> {
    if game.room.deadlines[MEMORY_LAUNCH_TIMER] != 0
        && signed_tick_before(game.room.deadlines[MEMORY_LAUNCH_TIMER], game.clock.ticks)
    {
        game.room.deadlines[MEMORY_LAUNCH_TIMER] = 0;
        return game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice);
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
#[path = "loc14_tests.rs"]
mod tests;

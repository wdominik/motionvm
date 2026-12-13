//! Dressing room: entry/click `0x25A9C`, frame `0x264C0`.

use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;
use crate::{Error, Result};

/// `D[6977E]`: Radio completion deadline slot.
const RADIO_COMPLETION_TIMER: usize = 1;

/// `D[69782]`: Backstage entry deadline slot.
const BACKSTAGE_ENTRY_TIMER: usize = 2;

/// `D[69786]`: Sweeper departure deadline slot.
const SWEEPER_DEPARTURE_TIMER: usize = 3;

/// `D[6978A]`: Radio pose return deadline slot.
const RADIO_POSE_RETURN_TIMER: usize = 4;

/// `0x25A9C`: lamp object slot `0x5E`.
const LAMP_OBJECT: usize = 0x5E;

/// `D[68F20]`: Backstage door state used by loc16.
const BACKSTAGE_DOOR: usize = 0x50;

/// `D[68F21]`: Prop door state used by loc16.
const PROP_DOOR: usize = 0x51;

/// `D[68F22]`: Castor oil taken state used by loc16.
const CASTOR_OIL_TAKEN: usize = 0x52;

/// `D[68FA4]`: Radio taken state used by loc16.
const RADIO_TAKEN: usize = 0xD4;

/// `D[68FA8]`: Helper visit state used by loc16.
const HELPER_VISIT: usize = 0xD8;

// Original text and voice-name displacements, indexed by hotspot slot 0..11.
const LOOK_LINES: [(u32, u32); 12] = [
    (0x4C95C, 0x4C950),
    (0x4C988, 0x4C97C),
    (0x4C9A4, 0x4C998),
    (0x4CA34, 0x4CA28),
    (0x4CA9C, 0x4CA90),
    (0x4CAD0, 0x4CAC4),
    (0x4CAF8, 0x4CAEC),
    (0x4CB30, 0x4CB24),
    (0x4CB64, 0x4CB58),
    (0x4CB9C, 0x4CB90),
    (0x4CBBC, 0x4CBB0),
    (0x4CCD8, 0x4CCCC),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // D[36624] = {-1}, count 1: only the shared movement deadlines apply.
    if game.room_busy(16) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=11, 7) => {
            let (text, voice) = LOOK_LINES[crate::num::index(slot)];
            play_line(game, text, voice);
        }
        (0, 5) => play_line(game, 0x4C928, 0x4C91C),
        (1..=11, 5) => game.default_talk(),
        (0 | 1 | 9, 4) | (0 | 7 | 8 | 10 | 11, 6) => game.default_use(),
        (1, 6) => {
            game.play_sfx(1);
            game.scene.disable_slot(1);
            grab_at_offset(game, 0x12, 0);
            game.scene.hide_object(0x50);
        }
        (2, 6) => {
            game.flags[flags::CASTOR_OIL_COLLECTED] = 1;
            play_line(game, 0x4C9F8, 0x4C9EC);
            game.play_sfx(1);
            game.flags[CASTOR_OIL_TAKEN] = 1;
            game.scene.hide_object(0x5A);
            game.scene.disable_slot(2);
            grab_at_offset(game, 0x2D, -10);
        }
        (3, 6) => {
            game.play_sfx(1);
            play_line(game, 0x4CA78, 0x4CA6C);
            game.scene.hide_object(0x5B);
            game.scene.disable_slot(3);
            grab_at_offset(game, 0x1F, -10);
        }
        (4, 4) if game.flag(BACKSTAGE_DOOR) => game.walk_to(14, 1),
        (4, 6) => toggle_door(game, BACKSTAGE_DOOR, 0x51),
        (5, 6) => toggle_lamp(game),
        (6, 4) if game.flag(PROP_DOOR) => game.walk_to(17, 2),
        (6, 6) => toggle_door(game, PROP_DOOR, 0x5F),
        (9, 6) => {
            game.scene
                .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
            let pose: u16 = if game.actors.player_object_base == 0 {
                0x58
            } else {
                0x59
            };
            game.scene.frame[usize::from(pose)] = 0;
            game.scene.show_object(i32::from(pose));
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
            game.room.deadlines[RADIO_COMPLETION_TIMER] = game.clock.ticks.wrapping_add(40);
        }
        (12, 5) => play_line(game, 0x4CBE4, 0x4CBD8),
        (12, 6) => play_line(game, 0x4CC84, 0x4CC78),
        (12, 7) => {
            let (text, voice) = if game.flags[flags::MASK_STAGE] == 4 {
                (0x4CC04, 0x4CBF8)
            } else {
                (0x4CC44, 0x4CC38)
            };
            play_line(game, text, voice);
        }
        (12, 0x16) => {
            select_item(game, 6);
            game.play_sfx(0);
            game.flags[flags::MASK_STAGE] = 4;
            if game.flags[flags::SHOW_STORY_STAGE] == 5 {
                // 0x2646C samples the mouse; 0x26476 then loads room 13.
                // The hardware mouse state is already current here.
                game.enter_location(13)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.flags[BACKSTAGE_DOOR] = 0;
    game.scene.hide_object(0x51);
    game.scene.hide_object(0x5F);
    game.flags[PROP_DOOR] = 0;
    match game.flags[flags::CHAPTER] {
        1 => {
            if game.items.cursors[items::UNSIGNED_PHOTO] == 0 {
                game.scene.show_object(0x50);
            }
            if game.flags[flags::COMPANION_STAGE] == 0 {
                game.scene.show_object(0x52);
                game.scene.enable_slot(0);
                game.room.deadlines[SWEEPER_DEPARTURE_TIMER] = game.clock.ticks.wrapping_add(50);
            } else {
                game.scene.hide_object(0x52);
                game.scene.disable_slot(0);
            }
            if game.items.cursors[items::POPCORN] == 1 && game.flags[RADIO_TAKEN] == 0 {
                if game.flags[HELPER_VISIT] == 0 {
                    game.flags[HELPER_VISIT] = 1;
                } else {
                    schedule_helper(game, 0x96, 50);
                }
            }
        }
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] >= 5 && game.flags[CASTOR_OIL_TAKEN] == 0 => {
            game.scene.enable_slot(2);
            game.scene.show_object(0x5A);
        }
        3 => {
            if game.flags[flags::HELPER_VARIANT] != 2
                && game.items.cursors[items::VLADIMIR_GLOVE] == 0
            {
                game.scene.show_object(0x5B);
                game.scene.enable_slot(3);
            }
            if game.flags[flags::MASK_STAGE] >= 2 {
                game.scene.show_object(0x5C);
                game.scene.enable_slot(12);
                if game.flags[flags::MASK_STAGE] != 4 {
                    schedule_helper(game, 0x9A, 60);
                }
            }
        }
        4 => {
            game.scene.hide_object(0x5C);
            game.scene.disable_slot(12);
        }
        _ => {}
    }
    game.play_location_music();
    game.walk_in();
}

fn schedule_helper(game: &mut Game, scene: u32, delay: u32) {
    game.set_scheduled_scene(scene);
    flags::set_dword(&mut game.flags, flags::FLAG_68F88, 16_u32); // D[68F88]
    game.room.scene_deadline = game.clock.ticks.wrapping_add(delay);
}

fn grab_at_offset(game: &mut Game, item: i32, y_offset: i32) {
    let walk = game.actors.walk[game.scene.location_index()];
    // `0x25E55`, `0x25F27..0x25F31`, and `0x25FE1..0x25FEB` use DWORD arithmetic.
    game.grab_item_at(
        item,
        1,
        0,
        walk.cur_x.wrapping_sub(50),
        walk.cur_y.wrapping_add(y_offset),
    );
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

fn toggle_lamp(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][LAMP_OBJECT].drawn == 1 {
        game.scene.hide_object(0x5E);
        game.scene.hide_object(0x5D);
        game.scene.disable_slot(9);
    } else {
        game.scene.show_object(0x5E);
        if game.flags[RADIO_TAKEN] == 0 {
            game.scene.show_object(0x5D);
            game.scene.enable_slot(9);
        }
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flag(flags::HELPER_CLEANUP) {
        for object in 0x48..=0x4E {
            game.scene.hide_object(object);
        }
        game.flags[flags::HELPER_CLEANUP] = 0;
    }
    if take_due(&mut game.room.scene_deadline, game.clock.ticks) {
        game.start_scheduled_helper_scene()?;
    }
    if take_due(
        &mut game.room.deadlines[SWEEPER_DEPARTURE_TIMER],
        game.clock.ticks,
    ) {
        game.room.deadlines[BACKSTAGE_ENTRY_TIMER] = game.clock.ticks.wrapping_add(20);
        start_scene(game, 0x2D)?;
    }
    if take_due(
        &mut game.room.deadlines[BACKSTAGE_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        // 0x265BF polls; the only blocking call is room load at 0x265C9.
        game.enter_location_then(14, Continuation::LocationSixteenAfterBackstageEntry)?;
        return Ok(());
    }
    frame_after_backstage_entry(game)
}

/// Frame tail `0x265CE`, also reached after the blocking room-14 call.
pub(crate) fn frame_after_backstage_entry(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[RADIO_COMPLETION_TIMER],
        game.clock.ticks,
    ) {
        let location = game.scene.location_index();
        game.actors.walk[location].cur_actor = game.actors.walk[location].actor;
        game.scene.show_object(game.actors.walk[location].cur_actor);
        game.flags[RADIO_TAKEN] = 1;
        game.scene.hide_object(0x58);
        game.scene.hide_object(0x59);
        game.play_sfx(1);
        if game.flags[flags::PIG_STAGE] != 0 {
            game.items.cursors[items::RADIO] = 0;
            game.input.cursor = 0;
            select_item(game, 0x4E);
            game.flags[flags::PIG_STAGE] = 2;
        } else {
            select_item(game, 0x2A);
            game.flags[flags::PIG_STAGE] = 1;
        }
        game.scene.disable_slot(9);
        game.scene.hide_object(0x5D);
        game.scene
            .show_object(if game.actors.player_object_base == 0 {
                0x56
            } else {
                0x57
            });
        select_item(game, 2);
        start_scene(game, 0x89)?;
        game.room.deadlines[RADIO_POSE_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[RADIO_POSE_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x56);
        game.scene.hide_object(0x57);
        select_item(game, 2);
    }
    Ok(())
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "location 16 has no scene {scene:#X}"
        )));
    }
    game.start_item(scene);
    Ok(())
}

fn select_item(game: &mut Game, cursor: u8) {
    // `0x2667E/0x266A9` preserve nonzero bytes; cursor 2/6 is below `D[69710]=10`.
    if cursor >= crate::inventory::FIRST_ITEM && game.items.cursors[usize::from(cursor)] == 0 {
        game.items.cursors[usize::from(cursor)] = 1;
    }
    game.input.cursor = i32::from(cursor);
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
#[path = "loc16_tests.rs"]
mod tests;

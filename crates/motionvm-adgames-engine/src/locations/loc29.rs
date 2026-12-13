//! Alfred's tent: entry/click `0x30EF0`, sequence `0x31804`, frame `0x31B6C`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Plant idle start deadline slot.
const PLANT_IDLE_START_TIMER: usize = 1;

/// `D[69782]`: Plant idle exit deadline slot.
const PLANT_IDLE_EXIT_TIMER: usize = 2;

/// `D[69786]`: Guitar inspection deadline slot.
const GUITAR_INSPECTION_TIMER: usize = 3;

/// `D[6978A]`: Inspection return deadline slot.
const INSPECTION_RETURN_TIMER: usize = 4;

/// `0x30EF0`: plant second pose object slot `0x55`.
const PLANT_SECOND_POSE_OBJECT: usize = 0x55;

/// `0x30EF0`: plant final pose object slot `0x56`.
const PLANT_FINAL_POSE_OBJECT: usize = 0x56;

/// `0x30EF0`: plant first pose object slot `0x57`.
const PLANT_FIRST_POSE_OBJECT: usize = 0x57;

/// `0x30EF0`: Alfred idle object slot `0x58`.
const ALFRED_IDLE_OBJECT: usize = 0x58;

/// `0x30EF0`: helper idle object slot `0x5A`.
const HELPER_IDLE_OBJECT: usize = 0x5A;

/// `0x30EF0`: plant gate object slot `0x5B`.
const PLANT_GATE_OBJECT: usize = 0x5B;

/// `0x30EF0`: guitar sequence first object slot `0x5E`.
const GUITAR_SEQUENCE_FIRST_OBJECT: usize = 0x5E;

/// `0x30EF0`: guitar sequence second object slot `0x5F`.
const GUITAR_SEQUENCE_SECOND_OBJECT: usize = 0x5F;

/// `0x30EF0`: guitar sequence voice object slot `0x60`.
const GUITAR_SEQUENCE_VOICE_OBJECT: usize = 0x60;

/// `0x30EF0`: guitar sequence repeat object slot `0x61`.
const GUITAR_SEQUENCE_REPEAT_OBJECT: usize = 0x61;

/// `0x30EF0`: guitar sequence late object slot `0x62`.
const GUITAR_SEQUENCE_LATE_OBJECT: usize = 0x62;

/// `0x30EF0`: guitar sequence exit object slot `0x63`.
const GUITAR_SEQUENCE_EXIT_OBJECT: usize = 0x63;

/// `D[68F41]`: Door state used by loc29.
const DOOR: usize = 0x71;

/// `D[68F42]`: Candle taken state used by loc29.
const CANDLE_TAKEN: usize = 0x72;

/// `D[68F43]`: Plant stage state used by loc29.
const PLANT_STAGE: usize = 0x73;

/// `D[68F44]`: Sequence state used by loc29.
const SEQUENCE: usize = 0x74;

/// `D[68FA3]`: Cable taken state used by loc29.
const CABLE_TAKEN: usize = 0xD3;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4F8E8, 0x4F8DC),
    (1, 0x4F914, 0x4F908),
    (2, 0x4F9B4, 0x4F9A8),
    (3, 0x4F9E8, 0x4F9DC),
    (4, 0x4FB64, 0x4FB58),
    (5, 0x4FA04, 0x4F9F8),
    (6, 0x4FA40, 0x4FA34),
    (7, 0x4FA88, 0x4FA7C),
    (8, 0x4FAD4, 0x4FAC8),
    (9, 0x4A434, 0x4C274),
    (10, 0x4FB40, 0x4FB34),
    (11, 0x4FBC8, 0x4FBBC),
    (12, 0x4FB08, 0x4FAFC),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(29) {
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
        (0, 5) => {
            restore_actor(game);
            let room = game.scene.location_index();
            if game.scene.objects[room][HELPER_IDLE_OBJECT].drawn == 1 {
                game.start_item(0x63);
            }
            // These are independent tests, not an exclusive selection.
            if game.scene.objects[room][ALFRED_IDLE_OBJECT].drawn == 1 {
                game.start_item(0x62);
            } else {
                game.default_talk();
            }
        }
        (1..=12, 5) => game.default_talk(),
        (0..=3 | 5..=8 | 10 | 12, 6) => game.default_use(),
        (1, 0x1E) => feed_plant(game),
        (4, 6) => {
            game.play_sfx(0);
            play_line(game, 0x4FB90, 0x4FB84);
            game.scene.hide_object(0x65);
            game.scene.disable_slot(4);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x11, 1, 0, walk.cur_x, walk.cur_y);
            game.flags[CABLE_TAKEN] = 1;
        }
        (9, 4) if game.flag(DOOR) => game.walk_to(11, 1),
        (9, 4) => play_line(game, 0x4C0D8, 0x4C0CC),
        (9, 6) => {
            game.play_sfx(17);
            if game.flag(DOOR) {
                game.flags[DOOR] = 0;
                game.scene.hide_object(0x67);
            } else {
                game.scene.show_object(0x67);
                game.flags[DOOR] = 1;
            }
        }
        (11, 6) if !game.flag(CANDLE_TAKEN) => {
            game.play_sfx(0);
            play_line(game, 0x4FBE0, 0x4FBD4);
            game.scene.hide_object(0x51);
            game.scene.disable_slot(11);
            let walk = game.actors.walk[game.scene.location_index()];
            // `0x317AF/0x317B2` add before the reach helper narrows coordinates.
            game.grab_item_at(
                11,
                2,
                1,
                walk.cur_x.wrapping_add(15),
                walk.cur_y.wrapping_add(35),
            );
            game.flags[CANDLE_TAKEN] = 1;
        }
        (11, 6) => game.default_use(),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.room.room29_speech_latch = 0;
    game.scene.show_object(0x66);
    for object in [0x55, 0x56, 0x58] {
        game.scene.hide_object(object);
    }
    game.scene.disable_slot(4);
    game.scene.disable_slot(12);
    if game.flags[flags::PIG_STAGE] == 5 {
        if game.scene.objects[game.scene.location_index()][PLANT_GATE_OBJECT].drawn == 0 {
            game.scene.show_object(0x58);
        }
        game.scene
            .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
        return;
    }
    if game.flags[flags::CHAPTER] == 1 {
        game.scene.enable_slot(12);
        game.scene.hide_object(0x5B);
        game.scene.frame[PLANT_FIRST_POSE_OBJECT] = 0;
        game.scene.show_object(0x57);
        game.play_sfx(7);
        game.flags[PLANT_STAGE] = 1;
    } else {
        if game.flags[flags::SECOND_CHAPTER_STAGE] >= 5 {
            game.scene.hide_object(0x52);
            game.scene.disable_slot(12);
        } else {
            game.scene.enable_slot(12);
        }
        game.scene.hide_object(0x5B);
        game.scene.show_object(0x66);
        if game.flags[flags::SECOND_CHAPTER_STAGE] == 6 {
            game.scene.show_object(0x5D);
            game.scene.show_object(0x64);
            game.scene.enable_slot(0);
            if game.flags[flags::HELPER_VARIANT] == 1 {
                game.scene.show_object(0x58);
            } else {
                if !game.flag(flags::GUITAR_INSPECTED) {
                    game.room.deadlines[GUITAR_INSPECTION_TIMER] =
                        game.clock.ticks.wrapping_add(40);
                }
                game.scene.show_object(0x5A);
            }
            game.scene.enable_slot(1);
        } else {
            if game.flags[flags::SECOND_CHAPTER_STAGE] > 6 {
                for object in [0x5A, 0x5D, 0x64] {
                    game.scene.hide_object(object);
                }
                game.scene.disable_slot(0);
            }
            if game.flags[flags::SECOND_CHAPTER_STAGE] < 6
                || game.scene.objects[game.scene.location_index()][PLANT_GATE_OBJECT].drawn == 0
            {
                game.scene.enable_slot(1);
                game.scene.show_object(0x57);
                game.play_sfx(7);
                game.room.deadlines[PLANT_IDLE_START_TIMER] = game.clock.ticks.wrapping_add(80);
            }
        }
    }
    game.play_location_music();
    game.walk_in();
}

fn restore_actor(game: &mut Game) {
    let room = game.scene.location_index();
    game.scene.hide_object(game.actors.walk[room].cur_actor);
    game.actors.walk[room].cur_actor = game.actors.walk[room].actor;
    game.scene.show_object(game.actors.walk[room].actor);
}

fn feed_plant(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][HELPER_IDLE_OBJECT].drawn != 0 {
        play_line(game, 0x4F97C, 0x4F970);
        return;
    }
    if !game.flag(CABLE_TAKEN) {
        game.scene.enable_slot(4);
    }
    play_line(game, 0x4F950, 0x4F944);
    game.scene.hide_object(0x57);
    game.scene.hide_object(0x58);
    game.scene.show_object(0x5B);
    game.input.cursor = 2;
    game.room.deadlines[PLANT_IDLE_EXIT_TIMER] = 0;
    game.room.deadlines[PLANT_IDLE_START_TIMER] = 0;
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flags[flags::PIG_STAGE] == 5 {
        // `0x31B87..0x31B90` grants only when the raw cursor byte is zero.
        if game.items.cursors[items::SEQUENCE_CURSOR] == 0 {
            game.items.cursors[items::SEQUENCE_CURSOR] = 1;
        }
        game.input.cursor = 0x54;
        return sequence(game);
    }
    if take_due(
        &mut game.room.deadlines[GUITAR_INSPECTION_TIMER],
        game.clock.ticks,
    ) {
        game.play_sfx(6);
        let room = game.scene.location_index();
        let walk = game.actors.walk[room];
        game.scene.hide_object(walk.cur_actor);
        game.actors.walk[room].cur_actor = walk.actor;
        game.scene.place_xy(
            game.actors.player_object_base + 0x1D,
            walk.cur_x,
            walk.cur_y,
        );
        game.scene
            .show_object(game.actors.player_object_base + 0x1D);
        game.flags[flags::GUITAR_INSPECTED] = 1;
        game.room.deadlines[INSPECTION_RETURN_TIMER] = game.clock.ticks.wrapping_add(40);
    }
    if take_due(
        &mut game.room.deadlines[INSPECTION_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(150);
        game.scene
            .hide_object(game.actors.player_object_base + 0x1D);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.show_object(0x50);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene.hide_object(0x50);
    }
    if take_due(
        &mut game.room.deadlines[PLANT_IDLE_START_TIMER],
        game.clock.ticks,
    ) {
        game.play_sfx(7);
        game.scene.frame[PLANT_FIRST_POSE_OBJECT] = 0;
        game.room.deadlines[PLANT_IDLE_EXIT_TIMER] = game.clock.ticks.wrapping_add(80);
    }
    if take_due(
        &mut game.room.deadlines[PLANT_IDLE_EXIT_TIMER],
        game.clock.ticks,
    ) {
        game.play_sfx(7);
        game.scene.frame[PLANT_FIRST_POSE_OBJECT] = 0;
        play_line(game, 0x4FC34, 0x4FC28);
        game.walk_to(11, 1);
    }
    plant_frame(game);
    Ok(())
}

fn plant_frame(game: &mut Game) {
    match game.flags[PLANT_STAGE] {
        1 if (crate::num::signed_word(game.scene.frame[PLANT_FIRST_POSE_OBJECT])) >= 17 => {
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
            game.scene.frame[PLANT_FIRST_POSE_OBJECT] = 0;
            game.play_sfx(7);
            game.flags[PLANT_STAGE] = 2;
        }
        2 if (crate::num::signed_word(game.scene.frame[PLANT_FIRST_POSE_OBJECT])) >= 17 => {
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
            game.scene.hide_object(0x57);
            game.scene.frame[PLANT_SECOND_POSE_OBJECT] = 0;
            game.scene.show_object(0x55);
            play_line(game, 0x4FC60, 0x4FC54);
            game.walk_to(11, 1);
            game.flags[PLANT_STAGE] = 3;
        }
        3 if (crate::num::signed_word(game.scene.frame[PLANT_SECOND_POSE_OBJECT])) >= 11 => {
            game.scene.hide_object(0x55);
            game.scene.frame[PLANT_FINAL_POSE_OBJECT] = 0;
            game.scene.show_object(0x56);
            play_line(game, 0x4FC78, 0x4FC6C);
            game.flags[PLANT_STAGE] = 0;
        }
        _ => {}
    }
}

fn sequence(game: &mut Game) -> Result<()> {
    let next_idle = game.clock.ticks.wrapping_add(200);
    match game.flags[SEQUENCE] {
        0 => {
            game.play_xmi_named("");
            play_line(game, 0x4FC04, 0x4FBF8);
            // `0x13320` may reset this pre-show write if the object was hidden.
            game.scene.frame[GUITAR_SEQUENCE_FIRST_OBJECT] = 22;
            game.scene.show_object(0x5E);
            game.flags[SEQUENCE] = 1;
        }
        1 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_FIRST_OBJECT])) >= 22 => {
            game.flags[SEQUENCE] = 2;
            game.actors.idle_deadline = next_idle;
            game.scene.hide_object(0x5E);
            game.scene.frame[GUITAR_SEQUENCE_FIRST_OBJECT] = 10; // `0x318BE` writes the old object, not5F.
            game.scene.show_object(0x5F);
        }
        2 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_SECOND_OBJECT])) >= 20 => {
            game.flags[SEQUENCE] = 3;
            game.actors.idle_deadline = next_idle;
            game.scene.hide_object(0x66);
            replace_animation(game, 0x5F, 0x60);
        }
        3 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_VOICE_OBJECT])) >= 6
            && game.room.room29_speech_latch == 0 =>
        {
            game.room.room29_speech_latch = 1;
            game.play_narration_sample("GUITAR.VOC");
        }
        3 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_VOICE_OBJECT])) >= 19 => {
            game.flags[SEQUENCE] = 4;
            game.actors.idle_deadline = next_idle;
            replace_animation(game, 0x60, 0x61);
        }
        4 | 6
            if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_REPEAT_OBJECT])) >= 13 =>
        {
            game.flags[SEQUENCE] += 1;
            game.actors.idle_deadline = next_idle;
            replace_animation(game, 0x61, 0x62);
        }
        5 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_LATE_OBJECT])) >= 24 => {
            game.flags[SEQUENCE] = 6;
            game.actors.idle_deadline = next_idle;
            replace_animation(game, 0x62, 0x61);
        }
        7 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_LATE_OBJECT])) >= 24 => {
            game.flags[SEQUENCE] = 8;
            game.actors.idle_deadline = next_idle;
            game.scene.frame[GUITAR_SEQUENCE_LATE_OBJECT] = 0;
        }
        8 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_LATE_OBJECT])) >= 24 => {
            game.flags[SEQUENCE] = 9;
            game.actors.idle_deadline = next_idle;
            replace_animation(game, 0x62, 0x63);
            game.play_sample("GLUCGLUC.VOC");
        }
        9 if (crate::num::signed_word(game.scene.frame[GUITAR_SEQUENCE_EXIT_OBJECT])) >= 20 => {
            game.flags[SEQUENCE] = 10;
            game.scene.hide_object(0x63);
            game.items.cursors[items::SEQUENCE_CURSOR] = 0;
            game.input.cursor = 0;
            // `0x40342` only samples the mouse; only epilogues follow11FA0.
            game.enter_location(1)?;
        }
        _ => {}
    }
    Ok(())
}

fn replace_animation(game: &mut Game, old: i32, new: i32) {
    game.scene.hide_object(old);
    game.scene.frame[crate::num::index(new)] = 0;
    game.scene.show_object(new);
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
#[path = "loc29_tests.rs"]
mod tests;

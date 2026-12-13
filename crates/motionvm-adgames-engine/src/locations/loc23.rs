//! Location 23: handler `0x2C524` and frame routine `0x2CFCC`.
//! `D[...]` denotes original object-2 operands.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Hypnosis deadline slot.
const HYPNOSIS_TIMER: usize = 1;

/// `0x2C524`: parrot gate object slot `0x56`.
const PARROT_GATE_OBJECT: usize = 0x56;

/// `0x2C524`: hidden evidence object slot `0x63`.
const HIDDEN_EVIDENCE_OBJECT: usize = 0x63;

/// `D[68F33]`: Door state used by loc23.
const DOOR: usize = 0x63;

// Slot, original text displacement, original voice-name displacement.
const LOOK_LINES: &[(i32, u32, u32)] = &[
    (2, 0x4E904, 0x4E8F8),
    (3, 0x4E894, 0x4E888),
    (4, 0x4E5C8, 0x4E5BC),
    (5, 0x4E658, 0x4E64C),
    (8, 0x4E7FC, 0x4E7F0),
    (9, 0x4E82C, 0x4E820),
    (10, 0x4E84C, 0x4E840),
    (11, 0x4E878, 0x4E86C),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Runtime list for handler 23; helper 0x17BC8.
    if game.room_busy(23) {
        return Ok(());
    }
    set_channel_color(game, 0xE0);
    match (slot, cursor) {
        (-1, 0x15) => use_item_in_room(game),
        (2..=5 | 8..=11, 7) => {
            if let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|line| line.0 == slot) {
                play_line(game, text, voice);
            }
        }
        (4, 5) => match game.flags[flags::CHAPTER] {
            2 => game.start_item(0x52),
            4 => play_line(game, 0x4E598, 0x4E58C),
            _ => {}
        },
        (4, 0x1C) if game.flags[flags::CHAPTER] == 4 => start_hypnosis(game),
        (5, 5) => talk_to_parrot(game),
        (6, 6 | 7) => {
            game.flag_set(flags::HYPNOTIST_SUSPECT, true);
            play_line(game, if cursor == 7 { 0x4E67C } else { 0x4E6DC }, 0x4E670);
        }
        (7, 7) => {
            if game.scene.objects[game.scene.location_index()][PARROT_GATE_OBJECT].drawn == 0 {
                play_line(game, 0x4E748, 0x4E73C);
            } else {
                play_line(game, 0x4E770, 0x4E764);
            }
        }
        (7, 0x29) => offer_item_to_pig(game),
        (2 | 3 | 6..=11, 5) => game.default_talk(),
        (2 | 3 | 5 | 7, 4) | (4 | 5 | 7..=9, 6) => game.default_use(),
        (2, 6) => take_item(game, 2, 0x53, 0x19, 0x4E92C, 0x4E920),
        (3, 6) => take_item(game, 3, 0x52, 0x4E, 0x4E8D8, 0x4E8CC),
        (10, 6) => toggle_hidden_evidence(game),
        (11, 4) if game.flag(DOOR) => game.walk_to(21, 1),
        (11, 6) => toggle_door(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x64);
    game.scene.hide_object(0x63);
    game.scene.hide_object(0x62);
    game.scene.disable_slot(6);
    for object in 0x54..=0x5F {
        game.scene.hide_object(object);
    }
    game.room.viktor_deadline = game.clock.ticks.wrapping_add(80);
    game.room.blink_phase = 0;
    match game.flags[flags::CHAPTER] {
        1 if game.items.cursors[items::RADIO] == 1 => play_line(game, 0x4E544, 0x4B330),
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] < 3 => {
            game.scene.show_object(0x5D);
            game.scene.enable_slot(4);
        }
        2 => {
            game.scene.hide_object(0x5D);
            game.scene.disable_slot(4);
        }
        4 => {
            if game.flags[flags::FOURTH_CHAPTER_STAGE] == 2 {
                game.set_scheduled_scene(0x99);
                flags::set_dword(&mut game.flags, flags::FLAG_68F88, 23_u32);
                game.room.scene_deadline = game.clock.ticks.wrapping_add(500);
            }
            game.scene.show_object(0x61);
            game.scene.show_object(0x5A);
            game.scene.enable_slot(4);
        }
        5 => {
            game.scene.hide_object(0x61);
            game.scene.hide_object(0x5A);
            game.scene.disable_slot(4);
        }
        _ => {}
    }
    game.scene.show_object(0x54);
    game.play_location_music(); // 0x2C70F precedes walk-in.
    game.walk_in();
}

fn use_item_in_room(game: &mut Game) {
    // The literal y upper bound is 270, not the display height.
    if !(80..=240).contains(&game.input.mouse_x) || !(30..=270).contains(&game.input.mouse_y) {
        return;
    }
    if game.flags[flags::FOURTH_CHAPTER_STAGE] >= 3 {
        play_line(game, 0x4E570, 0x4E564);
        return;
    }
    game.room.scene_deadline = 0;
    game.flags[flags::FOURTH_CHAPTER_STAGE] = 3;
    game.play_sfx(1);
    // Cursor 2 is below the shipping item threshold D[69710] = 10.
    game.input.cursor = 2;
    let location = game.scene.location_index();
    let walk = game.actors.walk[location];
    game.scene.hide_object(walk.cur_actor);
    game.actors.walk[location].cur_actor = walk.actor;
    game.scene.show_object(walk.actor);
    game.start_item(0x53);
}

fn start_hypnosis(game: &mut Game) {
    match game.flags[flags::FOURTH_CHAPTER_STAGE] {
        3 => {
            game.flags[flags::FOURTH_CHAPTER_STAGE] = 4;
            let location = game.scene.location_index();
            let walk = game.actors.walk[location];
            game.scene.hide_object(walk.cur_actor);
            // 0x2C914 changes the default actor without showing it.
            game.actors.walk[location].cur_actor = walk.actor;
            game.scene.place_xy(
                game.actors.player_object_base + 0x21,
                walk.cur_x + 20,
                walk.cur_y,
            );
            game.scene
                .show_object(game.actors.player_object_base + 0x21);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(250);
            game.flags[flags::HYPNOSIS_SEQUENCE] = 1;
            game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(25);
        }
        0..=2 => play_line(game, 0x4E5EC, 0x4E5E0),
        _ => play_line(game, 0x4E610, 0x4E604),
    }
}

fn talk_to_parrot(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][PARROT_GATE_OBJECT].drawn != 0 {
        play_line(game, 0x4E62C, 0x4E620);
    } else {
        game.start_item(if game.flags[flags::CHAPTER] == 1 {
            0x51
        } else {
            0xDE
        });
    }
}

fn offer_item_to_pig(game: &mut Game) {
    if !game.flag(flags::PIG_STAGE) {
        play_line(game, 0x4E7B0, 0x4E7A4);
        return;
    }
    play_line(game, 0x4E79C, 0x4E790);
    game.input.cursor = 0;
    game.items.cursors[items::POPCORN] = 0;
    for object in [0x57, 0x56, 0x52] {
        game.scene.show_object(object);
    }
    game.scene.enable_slot(3);
    game.scene.hide_object(0x54);
    game.scene.hide_object(0x55);
    game.play_sfx(1);
}

fn take_item(game: &mut Game, slot: usize, object: i32, item: i32, text: u32, voice: u32) {
    game.play_sfx(0);
    play_line(game, text, voice);
    game.scene.hide_object(object);
    game.scene.disable_slot(slot);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(item, 2, 0, walk.cur_x + 60, walk.cur_y);
    game.flags[flags::PIG_STAGE] = 2;
    game.input.cursor = 0;
    game.items.cursors[items::RADIO] = 0;
}

fn toggle_hidden_evidence(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][HIDDEN_EVIDENCE_OBJECT].drawn == 1 {
        game.scene.hide_object(0x63);
        game.scene.hide_object(0x62);
        game.scene.disable_slot(6);
    } else {
        game.scene.show_object(0x63);
        if game.flags[flags::CHAPTER] == 4 {
            game.scene.show_object(0x62);
            game.scene.enable_slot(6);
        }
    }
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flag_set(DOOR, false);
        game.scene.hide_object(0x64);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x64);
        game.flag_set(DOOR, true);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flag(flags::HELPER_CLEANUP) {
        for object in 0x48..=0x4E {
            game.scene.hide_object(object);
        }
        game.flag_set(flags::HELPER_CLEANUP, false);
    }
    if take_due(&mut game.room.scene_deadline, game.clock.ticks) {
        game.start_scheduled_helper_scene()?;
    }
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0; // 0x1794C clears the timer before forced sample playback.
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x64);
        game.flag_set(DOOR, false);
    }
    if take_due(&mut game.room.deadlines[HYPNOSIS_TIMER], game.clock.ticks) {
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(100);
        match game.flags[flags::HYPNOSIS_SEQUENCE] {
            1 => {
                game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(30);
                game.scene.hide_object(0x54);
                game.scene.show_object(0x55);
                set_channel_color(game, 0xEF);
                play_line(game, 0x4E970, 0x4E964);
                game.flags[flags::HYPNOSIS_SEQUENCE] += 1;
            }
            2 => hypnosis_second_state(game),
            3 => {
                game.scene.show_object(0x54);
                game.scene.hide_object(0x55);
                game.scene.show_object(0x50);
                game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(50);
                game.flags[flags::HYPNOSIS_SEQUENCE] += 1;
                play_line(game, 0x4995C, 0x4995C);
            }
            4 => {
                game.scene.hide_object(0x5E);
                game.scene.hide_object(0x50);
                game.scene.show_object(0x51);
                let object = game.actors.player_object_index(0x1E);
                game.scene.frame[object] = 0;
                game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(50);
                game.flags[flags::HYPNOSIS_SEQUENCE] += 1;
            }
            5 => {
                game.fade_out_then(Continuation::LocationTwentyThreeAfterFadeOut);
                return Ok(());
            }
            6 => {
                game.fade_in_then(Continuation::LocationTwentyThreeAfterFadeIn);
                return Ok(());
            }
            7 => {
                game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(10);
                game.flags[flags::HYPNOSIS_SEQUENCE] += 1;
                game.start_item(0x54);
            }
            8 => {
                game.room.deadlines[HYPNOSIS_TIMER] = 0;
                game.scene.hide_object(0x58);
                game.flags[flags::HYPNOSIS_SEQUENCE] = 0;
                game.play_sfx(0);
            }
            _ => {}
        }
    }
    blink_tail(game);
    Ok(())
}

fn hypnosis_second_state(game: &mut Game) {
    game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(60);
    game.flag_set(flags::HYPNOSIS_FIRST_STATEMENT, true);
    game.flag_set(flags::HYPNOSIS_SECOND_STATEMENT, true);
    game.scene.show_object(0x58);
    game.scene
        .hide_object(game.actors.player_object_base + 0x21);
    game.scene
        .show_object(game.actors.player_object_base + 0x1E);
    let walk = game.actors.walk[game.scene.location_index()];
    game.scene.place_xy(
        game.actors.player_object_base + 0x1E,
        walk.cur_x,
        walk.cur_y,
    );
    game.scene.show_object(0x5E);
    game.scene.hide_object(0x5A);
    game.scene.hide_object(0x61);
    set_channel_color(game, 0xE0);
    play_line(game, 0x4E99C, 0x4E990);
    game.flags[flags::HYPNOSIS_SEQUENCE] += 1;
}

/// Resume at `0x2D2BB`; neither the frame head nor the animation pass repeats.
pub(crate) fn frame_after_fade_out(game: &mut Game) -> Result<()> {
    game.scene
        .hide_object(game.actors.player_object_base + 0x1E);
    game.scene
        .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
    for object in [0x5A, 0x61, 0x53] {
        game.scene.show_object(object);
    }
    game.scene.enable_slot(2);
    game.scene.hide_object(0x51);
    game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(15);
    game.flags[flags::HYPNOSIS_SEQUENCE] = game.flags[flags::HYPNOSIS_SEQUENCE].wrapping_add(1);
    blink_tail(game);
    Ok(())
}

/// Resume at `0x2D357`, arming the next delay from the post-fade game tick.
pub(crate) fn frame_after_fade_in(game: &mut Game) -> Result<()> {
    game.room.deadlines[HYPNOSIS_TIMER] = game.clock.ticks.wrapping_add(15);
    game.flags[flags::HYPNOSIS_SEQUENCE] = game.flags[flags::HYPNOSIS_SEQUENCE].wrapping_add(1);
    blink_tail(game);
    Ok(())
}

fn blink_tail(game: &mut Game) {
    if !take_due(&mut game.room.viktor_deadline, game.clock.ticks)
        || game.scene.objects[game.scene.location_index()][PARROT_GATE_OBJECT].drawn != 0
    {
        return;
    }
    if game.room.blink_phase != 0 {
        game.room.viktor_deadline = game.clock.ticks.wrapping_add(50);
        game.room.blink_phase = 0;
        game.scene.show_object(0x54);
        game.scene.hide_object(0x55);
    } else {
        game.room.viktor_deadline = game.clock.ticks.wrapping_add(20);
        game.room.blink_phase = 1;
        game.scene.show_object(0x55);
        game.scene.hide_object(0x54);
    }
}

fn set_channel_color(game: &mut Game, color: u8) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = u32::from(color);
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
}

fn play_line(game: &mut Game, text_displacement: u32, voice_displacement: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text_displacement + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice_displacement + 0x50000);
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

//! Location 24: Don Castillo's room. Handler `0x2D47C`, frame `0x2E1A0`.
//! `D[...]` denotes unrelocated object-2 operands.

use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;
use crate::{Error, Result};

/// `D[6977E]`: Fish action deadline slot.
const FISH_ACTION_TIMER: usize = 1;

/// `D[69782]`: Autograph start deadline slot.
const AUTOGRAPH_START_TIMER: usize = 2;

/// `D[69786]`: Autograph reply deadline slot.
const AUTOGRAPH_REPLY_TIMER: usize = 3;

/// `D[6978A]`: Autograph return deadline slot.
const AUTOGRAPH_RETURN_TIMER: usize = 4;

/// `D[6978E]`: Chest action return deadline slot.
const CHEST_ACTION_RETURN_TIMER: usize = 5;

/// `0x2D47C`: drawer object slot `0x66`.
const DRAWER_OBJECT: usize = 0x66;

/// `D[68F37]`: Newspaper taken state used by loc24.
const NEWSPAPER_TAKEN: usize = 0x67;

/// `D[68F38]`: Fish stage state used by loc24.
const FISH_STAGE: usize = 0x68;

/// `D[68F39]`: Scissors taken state used by loc24.
const SCISSORS_TAKEN: usize = 0x69;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (1, 0x4EA44, 0x4EA38),
    (2, 0x4EDB8, 0x4EDAC),
    (4, 0x4A434, 0x4EDA0),
    (5, 0x4EB40, 0x4EB34),
    (6, 0x4EB74, 0x4EB68),
    (7, 0x4EB9C, 0x4EB90),
    (8, 0x4EBC8, 0x4EBBC),
    (9, 0x4EBF4, 0x4EBE8),
    (10, 0x4EC50, 0x4EC44),
    (11, 0x4EC90, 0x4EC84),
    (12, 0x4EC70, 0x4EC64),
    (13, 0x4ECB0, 0x4ECA4),
    (14, 0x4EE90, 0x4EE84),
    (15, 0x4ED20, 0x4ED14),
    (16, 0x4ED4C, 0x4ED40),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Runtime list for handler 24; helper 0x17BC8.
    if game.room_busy(24) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (3, 7) => {
            if game.flag(SCISSORS_TAKEN) {
                play_line(game, 0x4EE4C, 0x4EE40);
            } else {
                play_line(game, 0x4EE24, 0x4EE18);
            }
        }
        (_, 7) => {
            if let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|line| line.0 == slot) {
                play_line(game, text, voice);
            }
        }
        (1, 5) => talk_to_castillo(game),
        (2..=16, 5) => game.default_talk(),
        (1 | 7, 4) | (1 | 4..=6 | 8 | 10 | 15 | 16, 6) => game.default_use(),
        (1, 0x12) => request_autograph(game),
        (2, 6) => collect_newspaper(game),
        (3, 6) => collect_scissors(game),
        (4, 4) => game.walk_to(10, 2),
        (7, 6) => take_fish(game),
        (9, 6) => play_line(game, 0x4EC10, 0x4EC04),
        (9, 0x3D) => open_chest(game),
        (11 | 12, 6) => use_drawer(game, slot),
        (13, 4) => kick_object(game),
        (13, 6) => play_line(game, 0x4ECEC, 0x4ECE0),
        (14, 6) => {
            game.play_sfx(0);
            play_line(game, 0x4EED4, 0x4EEC8);
            game.scene.show_object(0x55);
            game.scene.disable_slot(14);
            game.grab_item(0x3F, 1, 1);
        }
        (16, 0x4B) => feed_pelican(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    // 0x2D49F increments before the drawn-base-minus-four store.
    for object in 0x5A..=0x5E {
        game.scene.hide_object(object);
    }
    game.scene.hide_object(0x68);
    match game.flags[flags::CHAPTER] {
        2 => {
            game.scene.show_object(0x68);
            game.scene.enable_slot(1);
            game.play_sfx(20);
            game.room.viktor_deadline = game.clock.ticks.wrapping_add(200);
        }
        3 => {
            game.scene.show_object(0x69);
            game.scene.show_object(0x5B);
            game.scene.enable_slot(1);
        }
        _ => {
            game.scene.disable_slot(1);
            game.scene.show_object(0x69);
        }
    }
    game.play_location_music(); // 0x2D551 / 0x2D58B, before walk-in.
    game.walk_in();
}

fn talk_to_castillo(game: &mut Game) {
    match game.flags[flags::CHAPTER] {
        2 => game.play_sfx(20),
        3 if game.flags[flags::THIRD_CHAPTER_STAGE] == 5 => {
            game.flags[flags::THIRD_CHAPTER_STAGE] = 6;
            play_line(game, 0x4E9C0, 0x4995C);
            game.play_dialogue_sample(if game.actors.player_object_base == 0 {
                "FR140B_1.VOC"
            } else {
                "JE140B_1.VOC"
            });
            let location = game.scene.location_index();
            let walk = game.actors.walk[location];
            game.scene.hide_object(walk.cur_actor);
            game.actors.walk[location].cur_actor = walk.actor;
            let pose = game.actors.player_object_base + 0x1D;
            game.scene.frame[crate::num::index(pose)] = 0;
            game.scene.place_xy(pose, walk.cur_x, walk.cur_y);
            game.scene.show_object(pose);
            game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(40);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(400);
        }
        3 => play_line(game, 0x4EA1C, 0x4EA10),
        _ => {}
    }
}

fn request_autograph(game: &mut Game) {
    if game.flags[flags::THIRD_CHAPTER_STAGE] != 3 {
        play_line(game, 0x4EADC, 0x4EAD0);
        return;
    }
    game.input.cursor = 0;
    game.items.cursors[items::UNSIGNED_PHOTO] = 0;
    game.flags[flags::THIRD_CHAPTER_STAGE] = 4;
    play_line(game, 0x4EA50, 0x4995C);
    game.play_dialogue_sample(if game.actors.player_object_base == 0 {
        "FR140B_2.VOC"
    } else {
        "JE140B_2.VOC"
    });
    let location = game.scene.location_index();
    game.scene.hide_object(game.actors.walk[location].cur_actor);
    let actor = game.actors.player_object_base + 1;
    game.actors.walk[location].cur_actor = actor;
    game.scene.show_object(actor);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
    game.room.deadlines[AUTOGRAPH_START_TIMER] = game.clock.ticks.wrapping_add(25);
}

fn take_fish(game: &mut Game) {
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
    game.room.deadlines[FISH_ACTION_TIMER] = game.clock.ticks.wrapping_add(40);
    game.flags[FISH_STAGE] = 1;
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    game.scene.disable_slot(7);
    game.scene.disable_slot(6);
    game.scene.hide_object(0x65);
    game.play_sample("FISHWALL.VOC");
    game.scene
        .show_object(if game.actors.player_object_base == 0 {
            0x63
        } else {
            0x64
        });
}

fn open_chest(game: &mut Game) {
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(400);
    let location = game.scene.location_index();
    game.scene.hide_object(game.actors.walk[location].cur_actor);
    game.actors.walk[location].cur_actor = game.actors.walk[location].actor;
    let pose = game.actors.player_object_base + 0x23;
    game.scene.place_xy(pose, 84, 53);
    game.scene.show_object(pose);
    game.room.deadlines[CHEST_ACTION_RETURN_TIMER] = game.clock.ticks.wrapping_add(45);
}

fn use_drawer(game: &mut Game, slot: i32) {
    // Both branches test object 0x66 (0x2DB31 and 0x2DBDD).
    // Slot 11 does not test its own object 0x67; preserve that asymmetry.
    let object = if slot == 12 { 0x66 } else { 0x67 };
    if game.scene.objects[game.scene.location_index()][DRAWER_OBJECT].drawn == 1 {
        game.play_sfx(2);
        game.scene.hide_object(object);
    } else {
        game.play_sfx(3);
        game.scene.hide_object(if slot == 12 { 0x67 } else { 0x66 });
        game.scene.show_object(object);
    }
}

fn kick_object(game: &mut Game) {
    game.play_sample("DAMAGE2.VOC");
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
    game.room.deadlines[FISH_ACTION_TIMER] = game.clock.ticks.wrapping_add(40);
    game.scene.hide_object(0x62);
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    game.scene.disable_slot(13);
    game.scene
        .show_object(if game.actors.player_object_base == 0 {
            0x60
        } else {
            0x61
        });
}

fn feed_pelican(game: &mut Game) {
    play_line(game, 0x4ED7C, 0x4ED70);
    game.flags[FISH_STAGE] = 3;
    game.play_sfx(15);
    game.scene.hide_object(0x57);
    game.scene.show_object(0x58);
    game.scene.show_object(0x5F);
    game.scene.enable_slot(2);
    game.input.cursor = 0;
    game.items.cursors[items::FISH] = 0;
}

fn collect_newspaper(game: &mut Game) {
    if game.flag(NEWSPAPER_TAKEN) {
        game.default_use();
        return;
    }
    game.play_sfx(0);
    play_line(game, 0x4EE00, 0x4EDF4);
    game.scene.hide_object(0x5F);
    game.scene.disable_slot(2);
    game.scene.hide_object(0x58);
    game.room.rental.inspection_deadline = game.clock.ticks.wrapping_add(72);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
    let walk = game.actors.walk[game.scene.location_index()];
    game.scene.hide_object(walk.cur_actor);
    let pose = game.actors.player_object_base + 0x20;
    game.scene.place_xy(pose, walk.cur_x, walk.cur_y);
    game.scene.show_object(pose);
    game.scene.show_object(0x52);
    game.scene.show_object(0x57);
    game.flag_set(NEWSPAPER_TAKEN, true);
}

fn collect_scissors(game: &mut Game) {
    if game.flag(SCISSORS_TAKEN) {
        game.default_use();
        return;
    }
    game.play_sfx(0);
    play_line(game, 0x4EE68, 0x4EE5C);
    game.scene.disable_slot(3);
    game.scene.hide_object(0x56);
    game.grab_item(0x2F, 1, 1);
    game.flag_set(SCISSORS_TAKEN, true);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.rental.inspection_deadline, game.clock.ticks) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x20);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.hide_object(0x52);
        select_item(game, 0x32);
        select_item(game, 2);
    }
    if take_due(
        &mut game.room.deadlines[FISH_ACTION_TIMER],
        game.clock.ticks,
    ) {
        if game.flags[FISH_STAGE] == 1 {
            game.flags[FISH_STAGE] = 2;
            game.scene.hide_object(0x63);
            game.scene.hide_object(0x64);
            select_item(game, 0x4B);
        } else {
            game.scene.show_object(0x56);
            game.scene.enable_slot(3);
            game.scene.show_object(0x62);
            game.scene.hide_object(0x60);
            game.scene.hide_object(0x61);
        }
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
    }
    if take_due(
        &mut game.room.deadlines[AUTOGRAPH_START_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x5B);
        game.scene.show_object(0x5D);
        game.room.deadlines[AUTOGRAPH_REPLY_TIMER] = game.clock.ticks.wrapping_add(70);
    }
    if take_due(
        &mut game.room.deadlines[AUTOGRAPH_REPLY_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x5D);
        game.scene.show_object(0x5B);
        game.play_sfx(1);
        select_item(game, 0x13);
        game.room.deadlines[AUTOGRAPH_RETURN_TIMER] = game.clock.ticks.wrapping_add(5);
    }
    if take_due(
        &mut game.room.deadlines[AUTOGRAPH_RETURN_TIMER],
        game.clock.ticks,
    ) {
        if dialogue::item_setup(0x57).is_none()
            || dialogue::dialogue_def(0x57, game.actors.player_object_base).is_none()
        {
            return Err(Error::missing("room-24 scene 0x57 at 0x16065 / 0x1C09D"));
        }
        game.start_item(0x57);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        play_line(game, 0x4EEF0, 0x4EEE4);
        game.scene
            .hide_object(game.actors.player_object_base + 0x1D);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        select_item(game, 0x3A);
        game.play_sfx(1);
    }
    if take_due(
        &mut game.room.deadlines[CHEST_ACTION_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.enable_slot(14);
        game.scene.disable_slot(9);
        game.scene
            .hide_object(game.actors.player_object_base + 0x23);
        game.scene.show_object(0x59);
    }
    if take_due(&mut game.room.viktor_deadline, game.clock.ticks) {
        game.play_sfx(20);
        game.room.viktor_deadline = game.clock.ticks.wrapping_add(200);
    }
    Ok(())
}

fn select_item(game: &mut Game, cursor: u8) {
    // `0x2E228/0x2E2E1/0x2E43C/0x2E512` preserve nonzero item bytes.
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
#[path = "loc24_tests.rs"]
mod tests;

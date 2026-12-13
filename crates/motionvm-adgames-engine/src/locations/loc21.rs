//! Location 21: the sitting room. Handler `0x2AB48`, frame `0x2B328`.
//! `D[...]` denotes an unrelocated object-2 operand.

use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::{Error, Result};

/// `D[69782]`: Pig reply deadline slot.
const PIG_REPLY_TIMER: usize = 2;

/// `D[69786]`: Companion greeting deadline slot.
const COMPANION_GREETING_TIMER: usize = 3;

/// `D[6978A]`: Bank return deadline slot.
const BANK_RETURN_TIMER: usize = 4;

/// `D[6978E]`: Final scene deadline slot.
const FINAL_SCENE_TIMER: usize = 5;

/// `D[69792]`: Final bank reply deadline slot.
const FINAL_BANK_REPLY_TIMER: usize = 6;

/// `D[68F31]`: Door state used by loc21.
const DOOR: usize = 0x61;

/// `D[68FA7]`: Rose taken state used by loc21.
const ROSE_TAKEN: usize = 0xD7;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        return enter(game);
    }
    // Runtime list for handler 21; helper 0x17BC8.
    if game.room_busy(21) {
        return Ok(());
    }
    set_text_color(game);
    match (slot, cursor) {
        (0..=11 | 13, 5) => game.default_talk(),
        (0..=10 | 13, 6) => game.default_use(),
        (0, 7) => game.play_line("SP426.VOC", &game.data.text(0x9DF48)),
        (1, 7) => game.play_line("SP427.VOC", &game.data.text(0x9DF68)),
        (2, 7) => game.play_line("SP430.VOC", &game.data.text(0x9E004)),
        (3, 7) => game.play_line("SP431.VOC", &game.data.text(0x9E028)),
        (4, 7) => game.play_line("SP432.VOC", &game.data.text(0x9E054)),
        (5, 7) => game.play_line("SP433.VOC", &game.data.text(0x9E084)),
        (6, 7) => game.play_line("SP434.VOC", &game.data.text(0x9E0A8)),
        (7, 7) => game.play_line("SP435.VOC", &game.data.text(0x9A040)),
        (8, 7) => game.play_line("SP436.VOC", &game.data.text(0x9E0C8)),
        (9, 7) => game.play_line("SP437.VOC", &game.data.text(0x9E0E4)),
        (10, 7) => game.play_line("SP438.VOC", &game.data.text(0x9E10C)),
        (11, 7) => game.play_line("SP440.VOC", &game.data.text(0x9A434)),
        (12, 7) => game.play_line("SP428.VOC", &game.data.text(0x9DF8C)),
        (13, 7) => game.play_line("SP439.VOC", &game.data.text(0x9E138)),
        (9, 4) => game.walk_to(22, 2),
        (10, 4) => game.walk_to(23, 2),
        (11, 4) if game.flag(DOOR) => game.walk_to(10, 1),
        (11, 6) => toggle_door(game),
        (12, 6) => collect_rose(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) -> Result<()> {
    // 0x2AB70 increments before a store through drawn-base minus four.
    for object in 0x50..=0x5E {
        game.scene.hide_object(object);
    }
    game.flag_set(DOOR, false);
    game.scene.hide_object(0x52);
    game.scene.hide_object(0x53);
    game.scene.show_object(0x54);
    if game.flags[flags::COMPANION_STAGE] == 0x40 {
        for object in [0x65, 0x50, 0x57, 0x56] {
            game.scene.show_object(object);
        }
        game.flags[flags::COMPANION_STAGE] = 0x48;
        show_companion(game);
        game.room.deadlines[COMPANION_GREETING_TIMER] = game.clock.ticks.wrapping_add(35);
    }
    if game.flags[flags::PIG_STAGE] == 3 {
        game.room.deadlines[PIG_REPLY_TIMER] = game.clock.ticks.wrapping_add(50);
        game.scene.show_object(0x57);
        game.scene.show_object(0x56);
    }
    let mut ordinary_entry = true;
    match game.flags[flags::CHAPTER] {
        1 => {
            if game.flags[flags::COMPANION_STAGE] == 0 {
                game.flags[flags::RING_VISIT_STAGE] = 3;
                show_companion(game);
            }
        }
        2 => {
            if !game.flag(ROSE_TAKEN) {
                game.scene.show_object(0x5D);
                game.scene.enable_slot(12);
            }
        }
        5 => {
            if game.flags[flags::FINAL_CHAPTER_STAGE] == 10 {
                enter_final_scene(game)?;
                ordinary_entry = false;
            }
        }
        _ => {
            game.scene.hide_object(0x5D);
            game.scene.disable_slot(12);
        }
    }
    if game.flags[flags::COMPANION_STAGE] == 0x48 {
        // This branch precedes the local entry flag, even in chapter 5.
        let actor = game.actors.player_object_base + 1;
        game.scene.place_xy(actor, 218, 48);
        let location = game.scene.location_index();
        game.actors.walk[location].cur_x = 218;
        game.actors.walk[location].cur_y = 48;
        game.scene.hide_object(actor);
        game.actors.walk[location].cur_actor = actor;
        game.play_location_music(); // 0x2AE94
    } else if ordinary_entry {
        game.play_location_music(); // 0x2AEA2, before walk-in
        game.walk_in();
    } else {
        game.play_xmi_named("ZOFF30.XMI"); // 0x2AEB7; no walk-in
    }
    Ok(())
}

fn enter_final_scene(game: &mut Game) -> Result<()> {
    // Both the hide and re-show occur: do not retain an old object-54 frame.
    game.scene.hide_object(0x54);
    game.scene.show_object(0x64);
    game.scene.show_object(0x54);
    game.scene
        .show_object(match game.flags[flags::HELPER_VARIANT] {
            0 => 0x61,
            1 => 0x5F,
            _ => 0x63,
        });
    for object in [0x65, 0x57, 0x50, 0x56] {
        game.scene.show_object(object);
    }
    show_companion(game);
    game.scene.show_object(0x5A);
    game.scene.show_object(0x5B);
    let location = game.scene.location_index();
    game.scene.hide_object(game.actors.walk[location].cur_actor);
    let actor = game.actors.player_object_base + 1;
    game.scene.place_xy(actor, 218, 48);
    game.actors.walk[location].cur_x = 218;
    game.actors.walk[location].cur_y = 48;
    game.actors.walk[location].cur_actor = actor;
    game.scene.show_object(actor);
    start_scene(game, 0x23)?;
    game.room.deadlines[FINAL_SCENE_TIMER] = 10; // 0x2ADF5 writes an absolute value, not ticks+10.
    Ok(())
}

fn show_companion(game: &mut Game) {
    game.scene
        .show_object(if game.actors.player_object_base == 0 {
            0x53
        } else {
            0x52
        });
}

fn collect_rose(game: &mut Game) {
    // Voice precedes the sound request; the busy sample suppresses sound 1.
    game.play_line("SP429.VOC", &game.data.text(0x9DFCC));
    game.play_sfx(1);
    game.flag_set(ROSE_TAKEN, true);
    game.scene.hide_object(0x5D);
    game.scene.disable_slot(12);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(0x34, 2, 0, walk.cur_x, walk.cur_y);
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flag_set(DOOR, false);
        game.scene.hide_object(0x5C);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x5C);
        game.flag_set(DOOR, true);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[BANK_RETURN_TIMER],
        game.clock.ticks,
    ) {
        // 0x2B35B samples current mouse state; 0x2B6EC directly loads room 0.
        return game.enter_location(0);
    }
    if take_due(
        &mut game.room.deadlines[FINAL_BANK_REPLY_TIMER],
        game.clock.ticks,
    ) {
        start_scene(game, 0x49)?;
        game.room.deadlines[BANK_RETURN_TIMER] = game.clock.ticks.wrapping_add(30);
    }
    if take_due(
        &mut game.actors.companion_departure_deadline,
        game.clock.ticks,
    ) {
        start_scene(game, 0x4A)?;
        game.room.deadlines[FINAL_BANK_REPLY_TIMER] = game.clock.ticks.wrapping_add(30);
    }
    if take_due(
        &mut game.room.deadlines[FINAL_SCENE_TIMER],
        game.clock.ticks,
    ) {
        start_scene(game, 0x25)?;
        game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(30);
    }
    advance_conversation(game)?;
    if take_due(
        &mut game.room.deadlines[COMPANION_GREETING_TIMER],
        game.clock.ticks,
    ) {
        game.flags[flags::COMPANION_STAGE] = 2;
        start_scene(game, 0x3F)?;
    }
    if take_due(&mut game.room.deadlines[PIG_REPLY_TIMER], game.clock.ticks) {
        let location = game.scene.location_index();
        game.flags[flags::PIG_STAGE] = 4;
        game.scene.hide_object(game.actors.walk[location].cur_actor);
        game.actors.walk[location].cur_actor = game.actors.walk[location].actor;
        // 0x2B62E restores the ID without showing the default actor here.
        start_scene(game, 0x47)?;
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x1D);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        for object in [0x65, 0x50, 0x57, 0x56] {
            game.scene.hide_object(object);
        }
        // 0x2B6E2 only samples the mouse; 0x11FA0 owns the transition.
        return game.enter_location(19);
    }
    Ok(())
}

fn advance_conversation(game: &mut Game) -> Result<()> {
    // 0x2B308 contains eight code pointers indexed by the old state minus two.
    match game.flags[flags::COMPANION_STAGE] {
        2 => {
            game.flags[flags::COMPANION_STAGE] = 3;
            start_scene(game, 0x40)?;
        }
        3 => {
            game.flags[flags::COMPANION_STAGE] = 4;
            start_scene(game, 0x41)?;
        }
        4 => {
            game.flags[flags::COMPANION_STAGE] = 5;
            if game.flags[flags::STREET_STATEMENT] == 1 {
                start_scene(game, 0x42)?;
            }
        }
        5 => {
            game.flags[flags::COMPANION_STAGE] = 6;
            start_scene(game, 0x43)?;
        }
        6 => {
            game.flags[flags::COMPANION_STAGE] = 7;
            start_scene(game, 0x44)?;
        }
        7 => {
            game.flags[flags::COMPANION_STAGE] = 8;
            start_scene(game, 0x45)?;
        }
        8 => {
            game.flags[flags::COMPANION_STAGE] = 9;
            start_scene(game, 0x46)?;
        }
        9 => take_photo(game),
        _ => {}
    }
    Ok(())
}

fn take_photo(game: &mut Game) {
    game.flags[flags::COMPANION_STAGE] = 0x3A;
    game.flags[flags::STREET_SUSPECT] = 1; // D[6912D]
    game.flags[flags::STREET_STATEMENT] = 1; // D[69121]
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    let actor = game.actors.player_object_base + 0x1D;
    game.scene.place_xy(actor, 218, 48);
    game.scene.show_object(actor);
    game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(50);
    set_text_color(game);
    let voice = if game.actors.player_object_base == 0 {
        "SPFR441.VOC"
    } else {
        "SPJE441.VOC"
    };
    game.play_line(
        voice,
        &game.data.text(
            if game.actors.player_object_base == 0 {
                0x9E16C
            } else {
                0x9E19C
            }, /* actor photo line */
        ),
    );
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "room-21 scene {scene:#x} (0x13E78)"
        )));
    }
    game.start_item(scene);
    Ok(())
}

fn set_text_color(game: &mut Game) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

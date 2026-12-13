//! Location 11: circus service yard and generator, `0x213E4` / `0x21CB8`.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;

/// `D[6977E]`: Balloon fall deadline slot.
const BALLOON_FALL_TIMER: usize = 1;

/// `D[69782]`: Earring reveal deadline slot.
const EARRING_REVEAL_TIMER: usize = 2;

/// `D[69786]`: Dart action deadline slot.
const DART_ACTION_TIMER: usize = 3;

/// `D[6978A]`: Kitchen entry deadline slot.
const KITCHEN_ENTRY_TIMER: usize = 4;

/// `D[6978E]`: Scenery blink deadline slot.
const SCENERY_BLINK_TIMER: usize = 5;

/// `0x213E4`: damage animation object slot `0x52`.
const DAMAGE_ANIMATION_OBJECT: usize = 0x52;

/// `0x213E4`: damaged scenery object slot `0x57`.
const DAMAGED_SCENERY_OBJECT: usize = 0x57;

/// `0x213E4`: balloon fall object slot `0x59`.
const BALLOON_FALL_OBJECT: usize = 0x59;

/// `0x213E4`: balloon landing object slot `0x5B`.
const BALLOON_LANDING_OBJECT: usize = 0x5B;

/// `0x213E4`: scenery blink object slot `0x62`.
const SCENERY_BLINK_OBJECT: usize = 0x62;

/// `D[68F19]`: Damage state used by loc11.
const DAMAGE: usize = 0x49;

/// `D[6911E]`: Generator result state used by loc11.
const GENERATOR_RESULT: usize = 0x24E;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Runtime list for handler 11; helper 0x17BC8.
    if game.room_busy(11) {
        return Ok(());
    }
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=15, 5) => game.default_talk(),
        (0, 0x21) => use_dart(game),
        (2, 6) => collect_earring(game),
        (3, 6) => collect_hair(game),
        (4, 6) => game.play_line("SP227.VOC", &game.data.text(0x9B8EC)),
        (4, 0x23) => scrape_manure(game),
        (7, 6 | 0x0F | 0x52 | 0x36) => use_generator(game)?,
        (7, 0x48) => game.play_line("SP234.VOC", &game.data.text(0x9BA6C)),
        (8, 6) if damaged_sprite_drawn(game) => {
            game.play_line("SP246.VOC", &game.data.text(0x9BACC));
        }
        (8, 6) => game.play_line("SP236.VOC", &game.data.text(0x9BAF4)),
        (0 | 1 | 5 | 6 | 9..=15, 6) => game.default_use(),
        (9, 4) if game.flags[flags::PIG_STAGE] == 5 => {
            game.play_line("SP247.VOC", &game.data.text(0x9BB3C));
        }
        (9, 4) => game.walk_to(29, 1),
        (10, 4) => game.walk_to(30, 2),
        (14, 4) => game.walk_to(10, 1),
        (15, 4) if (1..=5).contains(&game.flags[flags::CHAPTER]) => {
            game.walk_to(u32::from(game.flags[flags::CHAPTER]) + 3, 1);
        }
        (0..=15, 7) => look(game, slot),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.frame[SCENERY_BLINK_OBJECT] = 0;
    game.scene.show_object(0x62);
    // The increment-before-store loop uses the drawn-field base minus four.
    for object in (0x59..=0x5D).chain([0x58, 0x55, 0x56]) {
        game.scene.hide_object(object);
    }
    let walk_in = match game.flags[flags::CHAPTER] {
        2 => {
            if game.flags[flags::MANURE_PLACED] == 1 {
                game.scene.show_object(0x61);
                game.scene.enable_slot(4);
            }
            true
        }
        3 => {
            if game.flags[flags::THIRD_CHAPTER_STAGE] == 13 {
                game.scene.show_object(0x5A);
                game.scene.enable_slot(0);
            }
            true
        }
        4 if game.flags[DAMAGE] == 0 => {
            for object in (0..0x48).chain([0x53, 0x54]) {
                game.scene.hide_object(object);
            }
            game.scene.show_object(0x56);
            game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(20);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(300);
            game.flags[DAMAGE] = 1;
            false
        }
        4 => {
            if game.flags[GENERATOR_RESULT] != 2 {
                game.scene.show_object(0x57);
                game.scene.show_object(0x56);
            }
            true
        }
        1 | 5 => true,
        _ => false,
    };
    if walk_in {
        game.walk_in();
    }
    game.room.deadlines[SCENERY_BLINK_TIMER] = game.clock.ticks.wrapping_add(50);
    game.play_location_music();
}

fn damaged_sprite_drawn(game: &Game) -> bool {
    game.scene.objects[game.scene.location_index()][DAMAGED_SCENERY_OBJECT].drawn == 1
}

fn look(game: &mut Game, slot: i32) {
    let (voice, text) = match slot {
        0 => ("SP221.VOC", &game.data.text(0x9B790)),
        1 => ("SP222.VOC", &game.data.text(0x9B7C4)),
        2 => ("SP223.VOC", &game.data.text(0x9B7EC)),
        3 => ("SP224.VOC", &game.data.text(0x9B878)),
        4 => ("SP226.VOC", &game.data.text(0x944F4)),
        5 if damaged_sprite_drawn(game) => ("SP243.VOC", &game.data.text(0x9B938)),
        5 => ("SP230.VOC", &game.data.text(0x9B958)),
        6 if damaged_sprite_drawn(game) => ("SP244.VOC", &game.data.text(0x9B980)),
        6 => ("SP231.VOC", &game.data.text(0x9B99C)),
        7 if game.flags[flags::CHAPTER] == 4 && game.flags[GENERATOR_RESULT] == 2 => {
            ("SP245.VOC", &game.data.text(0x9B9F4))
        }
        7 if game.flags[flags::CHAPTER] == 4 => ("SP232.VOC", &game.data.text(0x9B9C0)),
        7 => ("SP233.VOC", &game.data.text(0x9BA20)),
        8 => ("SP235.VOC", &game.data.text(0x9BA94)),
        9 => ("SP237.VOC", &game.data.text(0x9BB64)),
        10 => ("SP239.VOC", &game.data.text(0x9BBD0)),
        11 => ("SP238.VOC", &game.data.text(0x9BB9C)),
        12 => ("SP240.VOC", &game.data.text(0x9BC04)),
        13 => ("SP241.VOC", &game.data.text(0x9BC40)),
        // Slot 15 deliberately shares slot 14's look branch at 0x21C0C.
        14 | 15 => ("SP242.VOC", &game.data.text(0x9BC88)),
        _ => return,
    };
    game.play_line(voice, text);
}

fn use_dart(game: &mut Game) {
    game.room.room11_action_actor = if game.actors.player_object_base == 0 {
        0x5C
    } else {
        0x5D
    };
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    game.scene.show_object(game.room.room11_action_actor);
    game.room.deadlines[DART_ACTION_TIMER] = game.clock.ticks.wrapping_add(15);
    game.items.cursors[items::DART] = 0;
    game.input.cursor = 0;
}

fn collect_earring(game: &mut Game) {
    game.flag_set(flags::OFFICE_EARRING_TAKEN, true);
    game.play_line("SP54.VOC", &game.data.text(0x98B40));
    let walk = game.actors.walk[game.scene.location_index()];
    game.flags[flags::THIRD_CHAPTER_STAGE] = 15;
    game.grab_item_at(0x27, 1, 1, walk.cur_x, walk.cur_y);
    game.room.deadlines[KITCHEN_ENTRY_TIMER] = game.clock.ticks.wrapping_add(40);
    game.scene.hide_object(0x5E);
    game.scene.disable_slot(2);
}

fn collect_hair(game: &mut Game) {
    game.flag_set(flags::OFFICE_HAIR_TAKEN, true);
    game.play_line("SP225.VOC", &game.data.text(0x9B8A0));
    game.play_sfx(1);
    game.scene.hide_object(0x60);
    game.scene.disable_slot(3);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(0x51, 1, 1, walk.cur_x, walk.cur_y);
}

fn scrape_manure(game: &mut Game) {
    game.flag_set(flags::MANURE_PLACED, false);
    game.scene.hide_object(0x61);
    game.scene.disable_slot(4);
    game.play_line("SP229.VOC", &game.data.text(0x9B918));
    game.play_sfx(1);
    // `0x218D6`: a nonzero inventory byte remains unchanged.
    if game.items.cursors[items::BAT_DROPPINGS] == 0 {
        game.items.cursors[items::BAT_DROPPINGS] = 1;
    }
    game.input.cursor = 0x20;
}

fn use_generator(game: &mut Game) -> Result<()> {
    if game.flags[flags::CHAPTER] != 4 {
        game.play_line("SP220.VOC", &game.data.text(0x9B768));
    } else if game.items.cursors[items::BATTERY] == 0 {
        game.play_line("SP218.VOC", &game.data.text(0x9B6FC));
    } else if game.items.cursors[items::LARGE_GEAR] == 0 {
        game.play_line("SP219.VOC", &game.data.text(0x9B738));
    } else {
        return game.start_child(ChildLaunch::Generator, ChildReturn::Generator);
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.actors.companion_departure_deadline,
        game.clock.ticks,
    ) {
        game.scene.show_object(0x52);
        game.scene.show_object(0x60);
        game.scene.enable_slot(3);
        game.play_sample("DAMAGE2.VOC");
    }
    if game.scene.objects[game.scene.location_index()][DAMAGE_ANIMATION_OBJECT].drawn == 1
        && game.scene.frame[DAMAGE_ANIMATION_OBJECT] == 20
    {
        game.scene.show_object(0x51);
        // This is rearmed on every matching frame, not only on first arrival.
        game.room.viktor_deadline = game.clock.ticks.wrapping_add(30);
    }
    if take_due(&mut game.room.viktor_deadline, game.clock.ticks) {
        game.scene.hide_object(0x52);
        game.scene.hide_object(0x51);
        game.flags[DAMAGE] = 2;
        return game.enter_location_then(19, Continuation::LocationElevenAfterOfficeEntry);
    }
    frame_after_office_entry(game)
}

/// Resume at 0x21E08, after the original blocking room-19 entry returns.
pub(crate) fn frame_after_office_entry(game: &mut Game) -> Result<()> {
    if frame_gate(game.room.deadlines[DART_ACTION_TIMER], game.clock.ticks)
        && crate::num::signed_word(
            game.scene.frame[crate::num::index(game.room.room11_action_actor)],
        ) >= 7
    {
        game.flags[flags::THIRD_CHAPTER_STAGE] = 14;
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.hide_object(game.room.room11_action_actor);
        game.scene.hide_object(0x5A);
        game.scene.disable_slot(0);
        game.scene.show_object(0x59);
        game.scene.show_object(0x58);
        game.play_sample("BALLON.VOC");
        game.room.deadlines[DART_ACTION_TIMER] = 0;
        game.room.deadlines[BALLOON_FALL_TIMER] = game.clock.ticks.wrapping_add(10);
    }
    if frame_gate(game.room.deadlines[BALLOON_FALL_TIMER], game.clock.ticks)
        && crate::num::signed_word(game.scene.frame[BALLOON_FALL_OBJECT]) >= 7
    {
        game.play_sample("ABSTURZ.VOC");
        game.scene.hide_object(0x59);
        game.scene.show_object(0x5B);
        game.room.deadlines[BALLOON_FALL_TIMER] = 0;
        game.room.deadlines[EARRING_REVEAL_TIMER] = game.clock.ticks.wrapping_add(10);
    }
    if frame_gate(game.room.deadlines[EARRING_REVEAL_TIMER], game.clock.ticks)
        && crate::num::signed_word(game.scene.frame[BALLOON_LANDING_OBJECT]) >= 7
    {
        game.scene.hide_object(0x58);
        game.scene.hide_object(0x5B);
        game.scene.show_object(0x5E);
        game.flags[flags::SHOW_STORY_STAGE] = 1;
        game.room.deadlines[EARRING_REVEAL_TIMER] = 0;
        game.scene.enable_slot(2);
    }
    if take_due(
        &mut game.room.deadlines[KITCHEN_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        return game.enter_location_then(20, Continuation::LocationElevenAfterKitchenEntry);
    }
    frame_after_kitchen_entry(game)
}

/// Resume at 0x2206F with the destination's shared timer and object state.
pub(crate) fn frame_after_kitchen_entry(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[SCENERY_BLINK_TIMER],
        game.clock.ticks,
    ) {
        if game.room.blink_phase == 1 {
            game.scene.hide_object(0x62);
            game.room.blink_phase = 0;
            game.room.deadlines[SCENERY_BLINK_TIMER] = game.clock.ticks.wrapping_add(5);
        } else {
            game.scene.frame[SCENERY_BLINK_OBJECT] = 0;
            game.scene.show_object(0x62);
            game.room.blink_phase = 1;
            game.room.deadlines[SCENERY_BLINK_TIMER] = game.clock.ticks.wrapping_add(50);
        }
    }
    Ok(())
}

fn frame_gate(deadline: u32, ticks: u32) -> bool {
    deadline != 0 && (crate::num::signed_dword(deadline)) <= crate::num::signed_dword(ticks)
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

/// `0x212EE..0x213A4`, after launcher room reload has returned.
pub(crate) fn complete_generator(game: &mut Game, result: i32) -> Result<()> {
    if result == 11 {
        game.flags[GENERATOR_RESULT] = 2;
        for item in [0x0F, 0x52, 0x36] {
            game.items.cursors[item] = 0;
            game.input.cursor = 0;
        }
        for object in [0x55, 0x56, 0x57] {
            game.scene.hide_object(object);
        }
        game.scene.show_object(0x53);
        game.scene.show_object(0x54);
        game.flags[flags::FOURTH_CHAPTER_STAGE] = 10;
        return game.enter_location(13);
    }
    Ok(())
}

#[cfg(test)]
#[path = "loc11_tests.rs"]
mod tests;

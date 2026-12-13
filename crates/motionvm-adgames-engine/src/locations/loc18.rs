//! Ticket office: entry/click `0x27F54`, frame `0x28848`.

use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};
use crate::{Error, Result};

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Story reply deadline slot.
const STORY_REPLY_TIMER: usize = 1;

/// `0x27F54`: cabinet object slot `0x59`.
const CABINET_OBJECT: usize = 0x59;

/// `0x27F54`: safe open object slot `0x60`.
const SAFE_OPEN_OBJECT: usize = 0x60;

/// `D[68F26]`: Brush taken state used by loc18.
const BRUSH_TAKEN: usize = 0x56;

/// `D[68F27]`: Door state used by loc18.
const DOOR: usize = 0x57;

// Original text and voice displacements, slots 0..13.
const LOOK_LINES: [(u32, u32); 14] = [
    (0x4D4E4, 0x4D4D8),
    (0x4D528, 0x4D4D8),
    (0x4D578, 0x4D56C),
    (0x4D598, 0x4D58C),
    (0x4D5D0, 0x4D5C4),
    (0x4D5F4, 0x4D5E8),
    (0x4D634, 0x4D628),
    (0x4D6C8, 0x4D6BC),
    (0x4D6F4, 0x4D6E8),
    (0x4D748, 0x4D73C),
    (0x4D768, 0x4D75C),
    (0x4D7A4, 0x4D798),
    (0x4D7F0, 0x4D7E4),
    (0x4D888, 0x4D87C),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // D[36634] is sentinel -1, count1: no object-specific busy predicates.
    if game.room_busy(18) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=13, 7) => {
            let (text, voice) = LOOK_LINES[crate::num::index(slot)];
            play_line(game, text, voice);
        }
        (0 | 1, 5) => start_scene(game, 0x2F)?,
        (2..=13, 5) => game.default_talk(),
        (0..=5 | 10 | 11, 6) | (7 | 8 | 13, 4) => game.default_use(),
        (6, 6) => play_line(game, 0x4D664, 0x4D658),
        (6, 0x47) => {
            play_line(game, 0x4D6A4, 0x4D698);
            game.play_sfx(1);
            game.flags[BRUSH_TAKEN] = 1;
            game.input.cursor = 0;
            game.items.cursors[items::SUGAR_HAND] = 0;
            game.scene.hide_object(0x58);
            game.scene.disable_slot(6);
            game.grab_item(0x18, 1, 0);
        }
        (7, 6) => {
            game.play_sfx(1);
            game.grab_item(0x46, 1, 0);
            game.scene.hide_object(0x5F);
            game.scene.disable_slot(7);
        }
        (8, 6) => {
            game.play_sfx(1);
            game.grab_item(0x40, 2, 0);
            game.scene.hide_object(0x51);
            game.scene.disable_slot(8);
            play_line(game, 0x4D718, 0x4D70C);
        }
        (9, 4) if game.flag(DOOR) => {
            if (1..=5).contains(&game.flags[flags::CHAPTER]) {
                // Five original chapter targets at code table0x27F40.
                game.walk_to(u32::from(game.flags[flags::CHAPTER]) + 3, 1);
            }
        }
        (9, 6) => toggle_door(game),
        (12, 6) => toggle_safe(game),
        (13, 6) => toggle_cabinet(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x50);
    game.scene.hide_object(0x5B);
    game.scene.hide_object(0x5D);
    if game.flag(flags::COMPANION_STAGE) {
        if game.actors.player_object_base == 0 {
            game.scene.show_object(0x53);
            game.scene.enable_slot(1);
        } else {
            game.scene.show_object(0x52);
            game.scene.enable_slot(0);
        }
    }
    match game.flags[flags::CHAPTER] {
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] == 3
            && game.flags[flags::MAGIC_TALKED] == 1 =>
        {
            game.scene.show_object(0x5B);
            game.flags[flags::SECOND_CHAPTER_STAGE] = 4;
            game.room.deadlines[STORY_REPLY_TIMER] = game.clock.ticks.wrapping_add(40);
        }
        5 => {
            game.scene.hide_object(0x53);
            game.scene.disable_slot(1);
            game.scene.hide_object(0x52);
            game.scene.disable_slot(0);
        }
        _ => {}
    }
    game.play_location_music();
    game.walk_in();
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flags[DOOR] = 0;
        game.scene.hide_object(0x50);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x50);
        game.flags[DOOR] = 1;
    }
}

fn toggle_safe(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][SAFE_OPEN_OBJECT].drawn == 1 {
        game.play_sfx(2);
        game.scene.hide_object(0x5F);
        game.scene.disable_slot(7);
        game.scene.hide_object(0x60);
    } else if game.flags[flags::PICTURE_LOOK_STAGE] == 2 {
        game.play_sfx(3);
        play_line(game, 0x4D810, 0x4D804);
        game.scene.show_object(0x60);
        if game.items.cursors[items::MEDALLION] == 0 {
            game.scene.show_object(0x5F);
            game.scene.enable_slot(7);
        }
    } else {
        play_line(game, 0x4D850, 0x4D844);
    }
}

fn toggle_cabinet(game: &mut Game) {
    // 0x28792 tests zero; unlike the safe, any nonzero drawn WORD closes it.
    if game.scene.objects[game.scene.location_index()][CABINET_OBJECT].drawn == 0 {
        game.play_sfx(3);
        if !game.flag(BRUSH_TAKEN) {
            game.scene.show_object(0x58);
            game.scene.enable_slot(6);
        }
        game.scene.show_object(0x59);
    } else {
        game.play_sfx(2);
        game.scene.hide_object(0x58);
        game.scene.disable_slot(6);
        game.scene.hide_object(0x59);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    // 0x28861 uses JG: the automatic door closes at equality.
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0; // 0x17953, before stopping/replacing the active sample.
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x50);
        game.flags[DOOR] = 0;
    }
    // 0x28888 uses JGE: the dialogue starts strictly after its deadline.
    if game.room.deadlines[STORY_REPLY_TIMER] != 0
        && signed_tick_before(game.room.deadlines[STORY_REPLY_TIMER], game.clock.ticks)
    {
        game.room.deadlines[STORY_REPLY_TIMER] = 0;
        let location = game.scene.location_index();
        game.scene.hide_object(game.actors.walk[location].cur_actor);
        game.actors.walk[location].cur_actor = game.actors.walk[location].actor;
        game.scene.show_object(game.actors.walk[location].cur_actor);
        start_scene(game, 0x30)?;
    }
    Ok(())
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "location 18 has no scene {scene:#X}"
        )));
    }
    game.start_item(scene);
    Ok(())
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

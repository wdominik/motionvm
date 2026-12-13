//! Clowns' middle room: handler `0x2F368`, frame `0x2FDD4`.

use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;
use crate::{Error, Result};

/// `D[69782]`: Chapter return deadline slot.
const CHAPTER_RETURN_TIMER: usize = 2;

/// `D[69786]`: Clown animation deadline slot.
const CLOWN_ANIMATION_TIMER: usize = 3;

/// `D[6978A]`: Clown entry deadline slot.
const CLOWN_ENTRY_TIMER: usize = 4;

/// `D[6978E]`: Lower room entry deadline slot.
const LOWER_ROOM_ENTRY_TIMER: usize = 5;

/// `0x2F368`: Frank climb object slot `0x5B`.
const FRANK_CLIMB_OBJECT: usize = 0x5B;

/// `0x2F368`: Frank upper arrival object slot `0x5C`.
const FRANK_UPPER_ARRIVAL_OBJECT: usize = 0x5C;

/// `0x2F368`: Jenny climb object slot `0x5E`.
const JENNY_CLIMB_OBJECT: usize = 0x5E;

/// `0x2F368`: Jenny upper arrival object slot `0x5F`.
const JENNY_UPPER_ARRIVAL_OBJECT: usize = 0x5F;

/// `D[68F3D]`: Door state used by loc26.
const DOOR: usize = 0x6D;

/// `D[68F9A]`: Car taken state used by loc26.
const CAR_TAKEN: usize = 0xCA;

const LOOK_LINES: [(u32, u32); 11] = [
    (0x4F20C, 0x4F200),
    (0x4F20C, 0x4F200),
    (0x4F3A4, 0x4F398),
    (0x4F350, 0x4F344),
    (0x4F374, 0x4F368),
    (0x4F230, 0x4F224),
    (0x4F268, 0x4F25C),
    (0x4F2A4, 0x4F298),
    (0x4F2C0, 0x4F2B4),
    (0x4F2E4, 0x4F2D8),
    (0x4A434, 0x4F38C),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(26) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=10, 7) => {
            let (text, voice) = LOOK_LINES[crate::num::index(slot)];
            play_line(game, text, voice);
        }
        (0 | 1, 4 | 6) | (3 | 6, 6) => game.default_use(),
        (0 | 1, 5) => talk_to_clown(game)?,
        (2..=10, 5) => game.default_talk(),
        (0 | 1, 0x22) if !game.flag(flags::BANK_DOOR_OPEN) => {
            game.flags[flags::BANK_DOOR_OPEN] = 1;
            start_scene(game, 0x8D)?;
            game.play_sfx(1);
            animate_clown(game);
        }
        (0 | 1, 0x17) => {
            return_tooth(game);
            animate_clown(game);
            start_scene(game, 0x60)?;
        }
        (2, 6) => {
            game.play_sfx(0);
            play_line(game, 0x4F3C4, 0x4F3B8);
            game.scene.disable_slot(2);
            game.scene.hide_object(0x63);
            game.grab_item(0x49, 1, 0);
            game.flags[CAR_TAKEN] = 1;
        }
        (3, 4) => play_line(game, 0x4F30C, 0x4F300),
        (4, 4 | 6) | (5, 6) => slide_down(game),
        (5, 0x38) => {
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
            game.scene
                .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x5B
                } else {
                    0x5E
                });
        }
        (7..=9, 6) => toggle_drawer(game, slot),
        (10, 4) if game.flag(DOOR) => game.walk_to(9, 1),
        (10, 6) => {
            if game.flag(DOOR) {
                game.play_sfx(2);
                game.flags[DOOR] = 0;
                game.scene.hide_object(0x62);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x62);
                game.flags[DOOR] = 1;
            }
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    // The inventory threshold is10: this ordinary selection does not grant2.
    game.input.cursor = 2;
    game.flags[DOOR] = 0;
    game.scene.hide_object(0x62);
    game.scene.enable_slot(4);
    // 0x2F3F3 increments before its drawn-base-minus-four store.
    for object in 0x51..=0x60 {
        game.scene.hide_object(object);
    }
    game.scene.disable_slot(0);
    game.scene.disable_slot(1);
    game.play_location_music();
    game.walk_in();
    let chapter = game.flags[flags::CHAPTER];
    if !(2..=4).contains(&chapter) {
        return;
    }
    game.scene.enable_slot(0);
    game.scene.enable_slot(1);
    if game.flags[flags::CLOWN_STAGE] == 1 && chapter == 2 {
        game.play_sfx(18);
        game.flags[flags::CLOWN_STAGE] = 2;
        game.room.deadlines[CLOWN_ENTRY_TIMER] = game.clock.ticks.wrapping_add(20);
    } else if (5..9).contains(&game.flags[flags::SECOND_CHAPTER_STAGE]) {
        game.scene.hide_object(0x51);
    } else {
        game.scene.show_object(0x51);
    }
}

fn talk_to_clown(game: &mut Game) -> Result<()> {
    if game.flags[flags::CLOWN_STAGE] == 2 && game.flags[flags::THIRD_CHAPTER_STAGE] < 11 {
        game.flags[flags::CLOWN_STAGE] = 3;
        start_scene(game, 0x5F)
    } else if game.flags[flags::THIRD_CHAPTER_STAGE] == 11 {
        return_tooth(game);
        start_scene(game, 0x60)
    } else {
        start_scene(game, 0x5D)
    }
}

fn return_tooth(game: &mut Game) {
    game.flags[flags::THIRD_CHAPTER_STAGE] = 12;
    game.play_sfx(0);
    game.items.cursors[items::GOLD_TOOTH] = 0;
    game.input.cursor = 0;
}

fn animate_clown(game: &mut Game) {
    game.scene.hide_object(0x51);
    game.scene.show_object(0x52);
    game.scene.show_object(0x5A);
    game.room.deadlines[CLOWN_ANIMATION_TIMER] = game.clock.ticks.wrapping_add(20);
}

fn slide_down(game: &mut Game) {
    // Inline 0x2F6E0 / 0x2FB8F forcibly replaces the sample, even when muted.
    game.play_sample("SLIDDOWN.VOC");
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    game.scene
        .show_object(if game.actors.player_object_base == 0 {
            0x5D
        } else {
            0x60
        });
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
    game.room.deadlines[LOWER_ROOM_ENTRY_TIMER] = game.clock.ticks.wrapping_add(18);
}

fn toggle_drawer(game: &mut Game, slot: i32) {
    let object = slot + 0x5D;
    if game.scene.objects[game.scene.location_index()][crate::num::index(object)].drawn == 1 {
        game.play_sfx(2);
        game.scene.hide_object(object);
        if slot == 9 {
            game.scene.hide_object(0x63);
            game.scene.disable_slot(2);
        }
        return;
    }
    game.play_sfx(3);
    if slot != 9 {
        game.scene.hide_object(0x63);
        game.scene.disable_slot(2);
    }
    let others = match slot {
        7 => [0x66, 0x65],
        8 => [0x66, 0x64],
        _ => [0x64, 0x65],
    };
    for other in others {
        game.scene.hide_object(other);
    }
    game.scene.show_object(object);
    if slot == 9 && !game.flag(CAR_TAKEN) {
        game.scene.show_object(0x63);
        game.scene.enable_slot(2);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    let room = game.scene.location_index();
    if game.scene.objects[room][FRANK_CLIMB_OBJECT].drawn == 1 {
        if (crate::num::signed_word(game.scene.frame[FRANK_CLIMB_OBJECT])) >= 22 {
            game.scene.hide_object(0x5B);
            game.scene.show_object(0x5C);
        }
    } else if game.scene.objects[room][JENNY_CLIMB_OBJECT].drawn == 1 {
        if (crate::num::signed_word(game.scene.frame[JENNY_CLIMB_OBJECT])) >= 26 {
            game.scene.hide_object(0x5E);
            game.scene.show_object(0x5F);
        }
    } else {
        let upper_finished = if game.scene.objects[room][FRANK_UPPER_ARRIVAL_OBJECT].drawn == 1 {
            ((crate::num::signed_word(game.scene.frame[FRANK_UPPER_ARRIVAL_OBJECT])) >= 15)
                .then_some(0x5C)
        } else if game.scene.objects[room][JENNY_UPPER_ARRIVAL_OBJECT].drawn == 1 {
            ((crate::num::signed_word(game.scene.frame[JENNY_UPPER_ARRIVAL_OBJECT])) >= 15)
                .then_some(0x5F)
        } else {
            None
        };
        if let Some(object) = upper_finished {
            game.scene.hide_object(object);
            // 0x40342 samples the mouse; only 0x11FA0 blocks at this site.
            game.enter_location_then(27, Continuation::LocationTwentySixAfterUpperEntry)?;
            return Ok(());
        }
    }
    frame_after_upper_entry(game)
}

/// Tail `0x2FEA0`, after the blocking room 27 load when present.
pub(crate) fn frame_after_upper_entry(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[LOWER_ROOM_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x5D);
        game.scene.hide_object(0x60);
        game.enter_location_then(28, Continuation::LocationTwentySixAfterLowerEntry)?;
        return Ok(());
    }
    frame_after_lower_entry(game)
}

/// Tail `0x2FF04`, after the blocking room 28 load when present.
pub(crate) fn frame_after_lower_entry(game: &mut Game) -> Result<()> {
    if take_due(
        &mut game.room.deadlines[CHAPTER_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.flags[flags::CLOWN_SUSPECT] = 1;
        return game.start_chapter_transition(3, 19);
    }
    if take_due(
        &mut game.room.deadlines[CLOWN_ANIMATION_TIMER],
        game.clock.ticks,
    ) {
        game.scene.show_object(0x51);
        for object in [0x53, 0x52, 0x56, 0x5A, 0x57, 0x59] {
            game.scene.hide_object(object);
        }
    }
    if take_due(
        &mut game.room.deadlines[CLOWN_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        let room = game.scene.location_index();
        game.actors.walk[room].cur_actor = game.actors.walk[room].actor;
        game.scene.hide_object(0x51);
        game.scene.show_object(0x52);
        game.scene.show_object(0x5A);
        start_scene(game, 0x5E)?;
        game.room.deadlines[CHAPTER_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    Ok(())
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "room-26 scene {scene:#x} at 0x13E78"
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

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && signed_tick_before(*deadline, ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

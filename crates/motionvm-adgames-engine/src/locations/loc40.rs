//! Machinery room: handler `0x374E8`, frame `0x37B68`.

use crate::Result;
use crate::dialogue;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `0x374E8`: local object-table row, index `40`.
const LOCATION: usize = 40;

/// `D[6977E]`: Button release deadline slot.
const BUTTON_RELEASE_TIMER: usize = 1;

/// `D[69782]`: Success sound deadline slot.
const SUCCESS_SOUND_TIMER: usize = 2;

/// `0x374E8`: cabinet open object slot `0x57`.
const CABINET_OPEN_OBJECT: usize = 0x57;

/// `D[68F5D]`: Sequence state used by loc40.
const SEQUENCE: usize = 0x8D;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(40) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0 | 1, 5) => game.play_sample("CARFX.VOC"),
        (2..=8, 5) => game.default_talk(),
        (0 | 1, 7) => line(game, 0x51A6C, 0x51A60),
        (2, 7) => line(game, 0x51B58, 0x51B4C),
        (3, 7) => line(game, 0x51B90, 0x51B84),
        (4, 7) => line(game, 0x51BBC, 0x51BB0),
        (6, 7) => line(game, 0x51CF0, 0x51CE4),
        (7, 7) => line(game, 0x51D24, 0x51D18),
        (8, 7) => line(game, 0x51D44, 0x51D38),
        (0 | 1, 6) => use_machine(game, slot),
        (2..=4, 6) => press_button(game, slot),
        (5, 7) => {
            if game.scene.objects[LOCATION][CABINET_OPEN_OBJECT].drawn == 1 {
                if game.items.cursors[items::SCISSORS] == 1 {
                    line(game, 0x51C04, 0x51BF8);
                } else {
                    line(game, 0x51C5C, 0x51C50);
                }
            } else {
                line(game, 0x51C8C, 0x51C80);
            }
        }
        (5, 6) => {
            if game.scene.objects[LOCATION][CABINET_OPEN_OBJECT].drawn == 1 {
                game.play_sfx(9);
                game.scene.hide_object(0x57);
            } else {
                game.play_sample("BUZSCREM.VOC");
                game.scene.show_object(0x57);
            }
        }
        (5, 0x2F) if game.scene.objects[LOCATION][CABINET_OPEN_OBJECT].drawn == 1 => {
            game.play_sample("PLOPCRAS.VOC");
            game.items.cursors[items::SCISSORS] = 0;
            game.input.cursor = 0;
            line(game, 0x51CC8, 0x51CBC);
        }
        (6..=8, 6) => game.default_use(),
        (7, 4) => game.walk_to(39, 1),
        _ => {}
    }
    Ok(())
}

fn use_machine(game: &mut Game, slot: i32) {
    if game.flags[SEQUENCE] < 3 {
        game.play_sample("SIRENEN.VOC");
        line(game, 0x51ABC, 0x51AB0);
    } else if slot == 0 {
        if game.items.cursors[items::BATTERY] == 0 {
            game.scene.hide_object(0x55);
            game.play_sample("PROPF.VOC");
            game.scene.disable_slot(0);
            game.grab_item(0x52, 2, 0);
        }
    } else {
        line(game, 0x51B24, 0x51B18);
    }
}

fn press_button(game: &mut Game, slot: i32) {
    game.play_sample(match slot {
        2 => "HUPE3.VOC",
        3 => "HUPE2.VOC",
        _ => "GYRO2.VOC",
    });
    game.scene.show_object(0x50 + slot - 2);
    game.room.deadlines[SUCCESS_SOUND_TIMER] = game.clock.ticks.wrapping_add(6);
    if game.flags[SEQUENCE] >= 3 {
        return;
    }
    match slot {
        2 => game.flags[SEQUENCE] = u8::from(game.flags[SEQUENCE] == 0),
        3 if game.flags[SEQUENCE] == 2 => {
            game.flags[SEQUENCE] = 3;
            game.room.deadlines[BUTTON_RELEASE_TIMER] = game.clock.ticks.wrapping_add(10);
        }
        4 if game.flags[SEQUENCE] == 1 => game.flags[SEQUENCE] = 2,
        _ => game.flags[SEQUENCE] = 0,
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if due(
        &mut game.room.deadlines[BUTTON_RELEASE_TIMER],
        game.clock.ticks,
    ) {
        game.play_sample("POLTER.VOC");
        game.scene.hide_object(0x53);
        game.scene.hide_object(0x54);
        game.scene.show_object(0x55);
        game.scene.show_object(0x56);
    }
    if due(
        &mut game.room.deadlines[SUCCESS_SOUND_TIMER],
        game.clock.ticks,
    ) {
        for id in 0x50..=0x52 {
            game.scene.hide_object(id);
        }
    }
    Ok(())
}

fn due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && signed_tick_before(*deadline, ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

fn line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

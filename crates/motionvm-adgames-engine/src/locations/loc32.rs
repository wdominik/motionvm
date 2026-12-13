//! Viktor's workshop: handler `0x334C0`, inline frame `0x3FE91`.

use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::signed_tick_at_or_before;
use crate::{Error, Result};

/// `0x334C0`: original cross-room hotspot write; no local slot substitution, index `36`.
const BANK_ROOM: usize = 36;

/// `0x334C0`: original cross-room hotspot write; no local slot substitution, index `8`.
const FOREIGN_HOTSPOT_SLOT: usize = 8;

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `0x334C0`: machine left object slot `0x50`.
const MACHINE_LEFT_OBJECT: usize = 0x50;

/// `0x334C0`: machine right object slot `0x51`.
const MACHINE_RIGHT_OBJECT: usize = 0x51;

/// `D[68F4C]`: Door state used by loc32.
const DOOR: usize = 0x7C;

// D[505A0]: original filename bytes, matching the catalog's byte-to-char keys.
// CP437 display spelling is MIIÖÖP.VOC; decoding that spelling changes the key.
const LEVER_CLOSE_SAMPLE: &str = "MII\u{99}\u{99}P.VOC";

const LOOK_LINES: [(u32, u32); 14] = [
    (0x503A0, 0x50394),
    (0x503C8, 0x503BC),
    (0x503EC, 0x503E0),
    (0x506A0, 0x50694),
    (0x5042C, 0x50420),
    (0x5044C, 0x50440),
    (0x50468, 0x5045C),
    (0x5048C, 0x50480),
    (0x50610, 0x50604),
    (0x504B4, 0x504A8),
    (0x50538, 0x5052C),
    (0x5058C, 0x50580),
    (0x505F0, 0x505E4),
    (0x4A434, 0x50688),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // D[36708] contains sentinel -1, count1: no object-specific busy predicates.
    if game.room_busy(32) {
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
        (0..=13, 5) => game.default_talk(),
        (0 | 1 | 4..=7 | 9, 6) => game.default_use(),
        (0, 0x1C) => {
            if game.flags[flags::MACHINE_STAGE] != 15 {
                game.flags[flags::MACHINE_STAGE] = 1;
            }
            game.scene.hide_object(0x5C);
            start_scene(game)?;
        }
        (2, 6) => {
            game.play_sfx(1);
            play_line(game, 0x5040C, 0x50400);
            game.scene.hide_object(0x51);
            game.scene.disable_slot(2);
            game.grab_item(0x11, 2, 1);
        }
        (3, 6) => {
            game.flags[flags::THIRD_CHAPTER_STAGE] = 11;
            game.play_sfx(1);
            play_line(game, 0x506D4, 0x506C8);
            game.scene.hide_object(0x52);
            game.scene.disable_slot(3);
            game.grab_item(0x17, 2, 0);
        }
        (4, 0x48) => install_part(game, 0x50, 1, 0x48),
        (8, 6) if game.flags[flags::CHAPTER] == 4 => {
            game.play_sfx(1);
            play_line(game, 0x5062C, 0x50620);
            game.scene.hide_object(0x61);
            game.scene.disable_slot(8);
            game.grab_item(0x0E, 1, 0);
        }
        (8, 6) => play_line(game, 0x5066C, 0x50660),
        (10, 4) => {
            if machine_complete(game) {
                play_line(game, 0x504DC, 0x504D0);
                game.scene.hide_object(0x50);
                game.flags[flags::MACHINE_STAGE] = 15;
                game.play_sfx(19);
            } else {
                play_line(game, 0x504F4, 0x504E8);
            }
        }
        (10, 6) => play_line(game, 0x50558, 0x5054C),
        (10, 0x11) => install_part(game, 0x51, 2, 0x11),
        (11 | 12, 6) => use_lever(game, slot),
        (13, 4) if game.flag(DOOR) => game.walk_to(31, 2),
        (13, 6) => {
            if game.flag(DOOR) {
                game.play_sfx(2);
                game.flags[DOOR] = 0;
                game.scene.hide_object(0x60);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x60);
                game.flags[DOOR] = 1;
            }
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x60);
    game.scene.enable_slot(13);
    // 0x3351E increments before the store through the drawn-field base minus4.
    for object in 0x5C..=0x5E {
        game.scene.hide_object(object);
    }
    match game.flags[flags::CHAPTER] {
        3 if game.flags[flags::THIRD_CHAPTER_STAGE] == 10 => {
            game.scene.show_object(0x52);
            game.flags[flags::INVENTOR_STAGE] = 99;
            game.scene.enable_slot(3);
        }
        4 => {
            game.scene.show_object(0x5C);
            game.scene.enable_slot(0);
            game.scene.disable_slot(9);
        }
        _ => {}
    }
    game.play_location_music();
    game.walk_in();
}

fn install_part(game: &mut Game, object: i32, slot: usize, item: usize) {
    game.scene.show_object(object);
    game.scene.enable_slot(slot);
    game.input.cursor = 0;
    game.items.cursors[item] = 0;
    if game.flags[flags::MACHINE_STAGE] != 15 {
        game.flags[flags::MACHINE_STAGE] = game.flags[flags::MACHINE_STAGE].wrapping_add(1);
    }
    game.play_sfx(1);
}

fn machine_complete(game: &Game) -> bool {
    let objects = &game.scene.objects[game.scene.location_index()];
    objects[MACHINE_RIGHT_OBJECT].drawn == 1 && objects[MACHINE_LEFT_OBJECT].drawn == 1
}

fn use_lever(game: &mut Game, slot: i32) {
    let object = if slot == 11 { 0x53 } else { 0x54 };
    if game.scene.objects[game.scene.location_index()][crate::num::index(object)].drawn == 1 {
        game.play_sample(LEVER_CLOSE_SAMPLE);
        game.scene.hide_object(object);
        return;
    }
    game.scene.show_object(object);
    if game.flags[flags::MACHINE_STAGE] != 10 {
        game.play_sample("UOHVOX.VOC");
        if game.flags[flags::MACHINE_STAGE] != 15 {
            game.flags[flags::MACHINE_STAGE] = 10;
        }
        return;
    }
    if !machine_complete(game) {
        play_line(game, 0x505C4, 0x505B8);
        return;
    }
    play_line(game, 0x504DC, 0x504D0);
    game.play_sample("MELOD.VOC");
    if slot == 11 {
        game.flags[flags::MACHINE_STAGE] = 15;
        game.scene.hide_object(0x50);
    } else {
        game.scene.hide_object(0x50);
        game.flags[flags::MACHINE_STAGE] = 15;
        // 0x33D8E/0x33D9B: row32 +0x140 bytes aliases row36 slot8.enabled.
        // Preserve the original cross-row write, even though its initial value is0.
        game.scene.hotspots[BANK_ROOM][FOREIGN_HOTSPOT_SLOT].enabled = 0;
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    // Actual dispatcher 0x3FEA9 uses signed JG: equality closes the door.
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0;
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x60);
        game.flags[DOOR] = 0;
    }
    Ok(())
}

fn start_scene(game: &mut Game) -> Result<()> {
    if dialogue::item_setup(0x67).is_none()
        || dialogue::dialogue_def(0x67, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing("room-32 scene 0x67 at 0x13E78"));
    }
    game.start_item(0x67);
    Ok(())
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

//! City street: entry/click `0x37C84..0x3803D`; no frame routine.
//! The frame dispatch selects the direct return `0x3FF2A`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;

/// `D[68F5E]`: Bank-door state in the chapter-five street.
const BANK_DOOR_OPEN: usize = 0x8E;

/// `D[68F5F]`: Video-shop door state in the chapter-five street.
const VIDEO_DOOR_OPEN: usize = 0x8F;

const LOOK: [(u32, u32); 9] = [
    (0x51D88, 0x51D7C),
    (0x51EEC, 0x51EE0),
    (0x51DB0, 0x51DA4),
    (0x51F24, 0x51F18),
    (0x51DCC, 0x51DC0),
    (0x51E44, 0x51E38),
    (0x51E64, 0x51E58),
    (0x51E84, 0x51E78),
    (0x51EC4, 0x51EB8),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.flags[BANK_DOOR_OPEN] = 0;
        game.scene.hide_object(0x50);
        game.flags[VIDEO_DOOR_OPEN] = 0;
        game.scene.hide_object(0x51);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(41) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=8, 5) => game.default_talk(),
        (0..=8, 7) => {
            let (text, voice) = LOOK[crate::num::index(slot)];
            line(game, text, voice);
        }
        (0 | 2 | 4..=8, 6) => game.default_use(),
        (1, 6) => door(game, BANK_DOOR_OPEN, 0x50),
        (3, 6) => door(game, VIDEO_DOOR_OPEN, 0x51),
        (1, 4) if game.flag(BANK_DOOR_OPEN) => game.walk_to(0, 1),
        (3, 4) if game.flag(VIDEO_DOOR_OPEN) => game.walk_to(43, 1),
        (5, 4) if game.flags[flags::FIFTH_CHAPTER_STAGE] >= 5 => game.walk_to(42, 1),
        (5, 4) => line(game, 0x51E18, 0x51E0C),
        (8, 4) => game.walk_to(8, 1),
        _ => {}
    }
    Ok(())
}

fn door(game: &mut Game, flag: usize, object: i32) {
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

fn line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

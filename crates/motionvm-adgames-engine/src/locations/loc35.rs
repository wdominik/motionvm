//! Chapter-two city street: entry/click `0x35F88..0x363CD`.
//! Frame dispatch returns directly at `0x3FF2A`; there is no local update.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;

/// `D[68F54]`: Bank door state used by loc35.
const BANK_DOOR: usize = 0x84;

/// `D[68F55]`: Shop door state used by loc35.
const SHOP_DOOR: usize = 0x85;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.flags[BANK_DOOR] = 0;
        game.scene.hide_object(0x51);
        game.flags[SHOP_DOOR] = 0;
        game.scene.hide_object(0x52);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    // Busy table D[0x36728] contains only -1; the three common timers remain.
    if game.room_busy(35) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=8, 5) => game.default_talk(),
        (0 | 2 | 4..=8, 6) => game.default_use(),
        (0, 7) => play_line(game, 0x50FF0, 0x50FE4),
        (1, 7) => play_line(game, 0x510F4, 0x510E8),
        (2, 7) => play_line(game, 0x51038, 0x5102C),
        (3, 7) => play_line(game, 0x5111C, 0x51110),
        (4, 7) => play_line(game, 0x51054, 0x51048),
        (5, 7) => play_line(game, 0x51078, 0x5106C),
        // D[0x51088] is literally "694.VOC", without the neighboring SP prefix.
        (6, 7) => play_line(game, 0x51090, 0x51088),
        (7, 7) => play_line(game, 0x510B8, 0x510AC),
        (8, 7) => play_line(game, 0x510D8, 0x510CC),
        (1, 6) => toggle_door(game, BANK_DOOR, 0x51),
        (3, 6) => toggle_door(game, SHOP_DOOR, 0x52),
        (1, 4) if game.flag(BANK_DOOR) => game.walk_to(0, 1),
        (3, 4) if game.flag(SHOP_DOOR) => game.walk_to(36, 1),
        (7, 4) => {
            if game.flags[flags::SECOND_CHAPTER_STAGE] == 4
                && game.flags[flags::CHAPTER] == 2
                && game.flags[flags::MAGIC_TALKED] == 1
                && game.flags[flags::PUZZLE_RESULT] == 0
            {
                return game.start_child(ChildLaunch::Puzzle, ChildReturn::CityPuzzle);
            }
            game.walk_to(5, 2);
        }
        _ => {}
    }
    Ok(())
}

/// Resume `0x36171` after launcher restoration. Every raw result other
/// than exactly 1 takes the failure sample branch and preserves chapter progress.
pub(crate) fn complete_puzzle(game: &mut Game, result: i32) -> Result<()> {
    if result == 1 {
        game.play_sfx(4);
        game.flags[flags::SECOND_CHAPTER_STAGE] = 5;
        game.flags[flags::PUZZLE_RESULT] = 1;
    } else {
        game.play_sample("LACHER.VOC");
        game.flags[flags::PUZZLE_RESULT] = 0;
    }
    game.enter_location(5)
}

fn toggle_door(game: &mut Game, flag: usize, object: i32) {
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

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

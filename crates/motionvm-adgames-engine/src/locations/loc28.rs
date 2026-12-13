//! Clowns' lower room: handler `0x30700`, frame `0x30D4C`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;

/// `0x30700`: lever position object slot `0x59`.
const LEVER_POSITION_OBJECT: usize = 0x59;

/// `D[68F40]`: Lever state used by loc28.
const LEVER: usize = 0x70;

const LOOK_LINES: [(u32, u32); 7] = [
    (0x4F86C, 0x4F860),
    (0x4F630, 0x4F624),
    (0x4F68C, 0x4F680),
    (0x4F6F4, 0x4F6E8),
    (0x4F350, 0x4F854),
    (0x4F70C, 0x4F700),
    (0x4F734, 0x4F728),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        // 0x30710 compares flagD6, but no branch uses the result.
        game.scene.enable_slot(7);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(28) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0..=6, 7) => {
            let (text, voice) = LOOK_LINES[crate::num::index(slot)];
            play_line(game, text, voice);
        }
        (0..=3 | 5, 5) => game.default_talk(),
        (4 | 5, 6) => game.default_use(),
        (0, 6) => {
            game.play_sfx(0);
            play_line(game, 0x4F8B0, 0x4F8A4);
            game.scene.disable_slot(0);
            game.scene.hide_object(0x5A);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x25, 1, 0, walk.cur_x - 15, walk.cur_y - 20);
        }
        (1, 6) => play_line(game, 0x4F664, 0x4F658),
        (1, 0x38) => {
            game.scene
                .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x51
                } else {
                    0x53
                });
        }
        (2, 6) => toggle_cabinet(game),
        (3, 6) => toggle_lever(game),
        (4, 4) => play_line(game, 0x4F830, 0x4F824),
        (6, 6) if drawn_one(game, 0x57) => {
            game.play_sfx(1);
            game.scene.hide_object(0x57);
            let walk = game.actors.walk[game.scene.location_index()];
            game.grab_item_at(0x4C, 1, 0, walk.cur_x - 60, walk.cur_y - 15);
            play_line(game, 0x4F760, 0x4F754);
        }
        (7, 6) if drawn_one(game, 0x58) => {
            game.scene.hide_object(0x58);
            game.grab_item(0x4C, 1, 1);
            play_line(game, 0x4F798, 0x4F78C);
        }
        (7, 7) => {
            if drawn_one(game, 0x58) {
                play_line(game, 0x4F7C8, 0x4F7BC);
            } else {
                play_line(game, 0x4F800, 0x4F7F4);
            }
        }
        (7, 4) if drawn_one(game, 0x58) => {
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
            game.scene
                .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
            // Inline 0x30BC0 replaces an existing sample even when muted.
            game.play_sample("BOING3.VOC");
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x55
                } else {
                    0x56
                });
        }
        (7, 0x4C) => {
            game.play_sfx(1);
            game.scene.show_object(0x58);
            game.input.cursor = 0;
            game.items.cursors[items::FROG] = 0;
        }
        _ => {}
    }
    Ok(())
}

fn toggle_cabinet(game: &mut Game) {
    if game.flags[LEVER] != 1 {
        play_line(game, 0x4F6C0, 0x4F6B4);
    } else if drawn_one(game, 0x5B) {
        game.play_sfx(2);
        game.scene.hide_object(0x5B);
        game.scene.disable_slot(0);
        game.scene.hide_object(0x5A);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x5B);
        if game.items.cursors[items::SUGAR_CUBE] == 0 {
            game.scene.enable_slot(0);
            game.scene.show_object(0x5A);
        }
    }
}

fn toggle_lever(game: &mut Game) {
    game.play_sfx(19);
    if game.scene.objects[game.scene.location_index()][LEVER_POSITION_OBJECT].drawn == 0 {
        game.scene.show_object(0x59);
        game.flags[LEVER] = 1;
    } else {
        game.flags[LEVER] = 0;
        game.scene.hide_object(0x59);
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flag(flags::HELPER_CLEANUP) {
        for object in 0x48..=0x4E {
            game.scene.hide_object(object);
        }
        game.flags[flags::HELPER_CLEANUP] = 0;
    }
    // The chain stops at the first drawn==1 predicate, including
    // when its signed frame is below the threshold. All loads return directly.
    for (object, threshold, next) in [
        (0x55, 16, None),
        (0x56, 16, None),
        (0x51, 16, Some(0x52)),
        (0x53, 14, Some(0x54)),
        (0x52, 17, None),
        (0x54, 19, None),
    ] {
        if drawn_one(game, object) {
            if (crate::num::signed_word(game.scene.frame[object])) >= threshold {
                game.scene.hide_object(crate::num::count(object));
                if let Some(next) = next {
                    game.scene.show_object(next);
                } else {
                    // 0x40342 polls the mouse; only the following11FA0 blocks.
                    game.enter_location(26)?;
                }
            }
            return Ok(());
        }
    }
    Ok(())
}

fn drawn_one(game: &Game, object: usize) -> bool {
    game.scene.objects[game.scene.location_index()][object].drawn == 1
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

//! Vladimir's room: entry/click `0x3407C`, frame `0x34988`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `0x3407C`: original local hotspot slot, index `1`.
const ENTRY_ITEM_SLOT: usize = 1;

/// `0x3407C`: original local hotspot slot, index `2`.
const VLADIMIR_SLOT: usize = 2;

/// `0x3407C`: original local hotspot slot, index `3`.
const HELPER_SLOT: usize = 3;

/// `0x3407C`: original local hotspot slot, index `5`.
const BOOK_SLOT: usize = 5;

/// `0x3407C`: original local hotspot slot, index `7`.
const PICKUP_SLOT: usize = 7;

/// `0x3407C`: original local hotspot slot, index `11`.
const HIDDEN_SLOT: usize = 11;

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Book exit deadline slot.
const BOOK_EXIT_TIMER: usize = 1;

/// `D[69782]`: Helper reply deadline slot.
const HELPER_REPLY_TIMER: usize = 2;

/// `D[6978A]`: Item response deadline slot.
const ITEM_RESPONSE_TIMER: usize = 4;

/// `0x3407C`: item pickup gate object slot `0x51`.
const ITEM_PICKUP_GATE_OBJECT: usize = 0x51;

/// `0x3407C`: item response object slot `0x62`.
const ITEM_RESPONSE_OBJECT: usize = 0x62;

/// `D[68F4D]`: Door state used by loc33.
const DOOR: usize = 0x7D;

/// `D[68F4E]`: Book state used by loc33.
const BOOK: usize = 0x7E;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Sentinel-only table at0x86710: no additional busy sprite guard.
    if game.room_busy(33) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (2, 5) if game.flags[flags::CHAPTER] == 4 => game.start_item(0x6A),
        (2, 5) => play_line(game, 0x50768, 0x5075C),
        (3, 5) => talk_to_helper(game),
        (0..=12, 5) => game.default_talk(),
        (0, 7) => play_line(game, 0x50700, 0x506F4),
        (1, 7) => play_line(game, 0x50734, 0x50728),
        (2, 7) => {
            if !game.flag(flags::VLADIMIR_ITEM_SEEN) && game.items.cursors[items::SUGAR_HAND] == 1 {
                play_line(game, 0x507A0, 0x50794);
                game.flags[flags::VLADIMIR_ITEM_SEEN] = 1;
            }
            // 0x3434C follows the first call, replacing its text/voice.
            play_line(game, 0x507F8, 0x507EC);
        }
        (2, 0x44) if game.flags[flags::CHAPTER] == 5 => {
            game.flags[flags::VLADIMIR_ITEM_ACCEPTED] = 1;
            game.input.cursor = 0;
            game.items.cursors[items::BRAIN] = 0;
            game.start_item(0x6B);
        }
        (2, 0x3F) if game.flag(flags::VLADIMIR_ITEM_ACCEPTED) => {
            // EDI holds slot 2 and selects cursor 2 without consuming 3F.
            game.input.cursor = 2;
            game.start_item(0x6C);
            game.room.deadlines[ITEM_RESPONSE_TIMER] = game.clock.ticks.wrapping_add(10);
        }
        (2, 0x3F) => play_line(game, 0x5082C, 0x50820),
        (3, 4) => game.default_use(),
        (3, 7) => play_line(game, 0x50894, 0x50888),
        (4, 4) if game.flag(DOOR) => {
            game.scene.hide_object(0x50);
            game.walk_to(31, 1);
        }
        (4, 6) => toggle_door(game),
        (4, 7) => play_line(game, 0x50A0C, 0x50A00),
        (5, 6) => take_book(game),
        (5, 7) => play_line(game, 0x50A3C, 0x50A30),
        (6, 7) => play_line(game, 0x508C4, 0x508B8),
        (7, 6) => take_item(game),
        (7, 7) => play_line(game, 0x50AA4, 0x50A98),
        (8, 7) => play_line(game, 0x508E8, 0x508DC),
        (9, 7) => play_line(game, 0x50920, 0x50914),
        (10, 6) => {
            play_line(game, 0x50978, 0x5096C);
            game.flags[BOOK] = 1;
            game.play_sfx(1);
            game.scene.hide_object(0x61);
            game.scene.frame[ITEM_RESPONSE_OBJECT] = 0;
            game.scene.show_object(0x62);
        }
        (10, 7) => play_line(game, 0x50944, 0x50938),
        (11, 7) => play_line(game, 0x5099C, 0x50990),
        (12, 7) => play_line(game, 0x509CC, 0x509C0),
        (0..=3 | 6 | 8 | 9 | 11 | 12, 6) => game.default_use(),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    let location = game.scene.location_index();
    if game.items.cursors[items::DART] == 0 {
        game.scene.hotspots[location][PICKUP_SLOT].enabled = 1;
    }
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x5F);
    game.scene.hide_object(0x62);
    game.scene.show_object(0x61);
    // 0x340FB increments before storing through the drawn-field base minus4.
    for object in 0x51..=0x5A {
        game.scene.hide_object(object);
    }
    game.scene.hide_object(0x57);
    match game.flags[flags::CHAPTER] {
        2 | 3 => {
            game.scene.show_object(0x51);

            game.scene.hotspots[location][ENTRY_ITEM_SLOT].enabled = 1;
            if game.flags[flags::CHAPTER] == 3 {
                game.scene.show_object(0x57);
                game.scene.show_object(0x5A);

                game.scene.hotspots[location][HELPER_SLOT].enabled = 1;
            }
        }
        4 | 5 => {
            game.scene.hotspots[location][HELPER_SLOT].enabled = 0;
            game.scene.show_object(0x55);

            game.scene.hotspots[location][ENTRY_ITEM_SLOT].enabled = 0;

            game.scene.hotspots[location][VLADIMIR_SLOT].enabled = 1;

            game.scene.hotspots[location][HIDDEN_SLOT].enabled = 0;
        }
        _ => {}
    }
    game.walk_in();
    game.play_location_music();
}

fn talk_to_helper(game: &mut Game) {
    if game.flags[flags::THIRD_CHAPTER_STAGE] < 9 {
        play_line(game, 0x50850, 0x50844);
        return;
    }
    game.start_item(if game.flags[flags::HELPER_VARIANT] == 2 {
        0xEA
    } else {
        0x69
    });
    game.room.deadlines[HELPER_REPLY_TIMER] = game.clock.ticks.wrapping_add(20);
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flags[DOOR] = 0;
        game.scene.hide_object(0x5F);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x5F);
        game.flags[DOOR] = 1;
    }
}

fn take_book(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][ITEM_PICKUP_GATE_OBJECT].drawn != 1 {
        return;
    }
    if !game.flag(BOOK) && game.flags[flags::CHAPTER] == 2 {
        game.play_sfx(19);
        game.scene.hide_object(0x51);
        game.room.deadlines[BOOK_EXIT_TIMER] = 1; // Absolute DWORD at 0x347AA, not ticks+1.
        game.start_item(0x68);
        return;
    }
    game.play_sfx(0);
    let offset = if game.flag(BOOK) {
        play_line(game, 0x50A7C, 0x50A70);
        0
    } else {
        play_line(game, 0x50A54, 0x50A48);
        80
    };
    game.scene.hide_object(0x5D);
    let location = game.scene.location_index();
    game.scene.hotspots[location][BOOK_SLOT].enabled = 0;
    let walk = game.actors.walk[location];
    game.grab_item_at(0x2C, 1, 0, walk.cur_x.wrapping_sub(offset), walk.cur_y);
}

fn take_item(game: &mut Game) {
    if game.scene.objects[game.scene.location_index()][ITEM_PICKUP_GATE_OBJECT].drawn != 1 {
        return;
    }
    game.play_sfx(1);
    play_line(game, 0x50AC4, 0x50AB8);
    game.scene.hide_object(0x60);
    let location = game.scene.location_index();
    game.scene.hotspots[location][PICKUP_SLOT].enabled = 0;
    let walk = game.actors.walk[location];
    game.grab_item_at(0x21, 1, 0, walk.cur_x.wrapping_sub(100), walk.cur_y);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    // 0x349A0 uses signed JG, unlike the three strict deadline tests below.
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0;
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x5F);
        game.flags[DOOR] = 0;
    }
    if take_due(&mut game.room.deadlines[BOOK_EXIT_TIMER], game.clock.ticks) {
        game.scene.hide_object(0x50);
        game.walk_to(31, 1);
    }
    if take_due(
        &mut game.room.deadlines[HELPER_REPLY_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x50);
    }
    if take_due(
        &mut game.room.deadlines[ITEM_RESPONSE_TIMER],
        game.clock.ticks,
    ) {
        game.play_sfx(0);
        game.flags[flags::FINAL_PROGRESS] = game.flags[flags::FINAL_PROGRESS].wrapping_add(1);
    }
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

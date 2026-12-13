//! Location 12: fore-tent, Alfred, and popcorn machine (`0x22110/0x23028`).

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;

/// `0x226AF..0x22766`: cross-room props cabinet hotspot alias, index `17`.
const PROPS_ROOM: usize = 17;

/// `0x226AF..0x22766`: cross-room props cabinet hotspot alias, index `1`.
const PROPS_CABINET_SLOT: usize = 1;

/// `D[6977E]`: Toaster deadline slot.
const TOASTER_TIMER: usize = 1;

/// `D[69786]`: Alfred departure deadline slot.
const ALFRED_DEPARTURE_TIMER: usize = 3;

/// `D[6978A]`: Termite feeding deadline slot.
const TERMITE_FEEDING_TIMER: usize = 4;

/// `D[6978E]`: Termite idle deadline slot.
const TERMITE_IDLE_TIMER: usize = 5;

/// `0x22110`: Alfred departure object slot `0x56`.
const ALFRED_DEPARTURE_OBJECT: usize = 0x56;

/// `0x22110`: termite feeding object slot `0x63`.
const TERMITE_FEEDING_OBJECT: usize = 0x63;

/// `0x22110`: termite idle object slot `0x64`.
const TERMITE_IDLE_OBJECT: usize = 0x64;

/// `D[68F1A]`: Alfred departed state used by loc12.
const ALFRED_DEPARTED: usize = 0x4A;

/// `D[68F66]`: Popcorn stage state used by loc12.
const POPCORN_STAGE: usize = 0x96;

/// `D[6911C]`: Popcorn child result byte written by room 12.
const POPCORN_RESULT: usize = 0x24C;

// Slot, original text displacement, original voice-name displacement.
const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4BCC0, 0x4BCB4),
    (1, 0x4BCF4, 0x4BCE8),
    (2, 0x4BD38, 0x4BD2C),
    (3, 0x4BD50, 0x4BD44),
    (4, 0x4BE30, 0x4BE24),
    (5, 0x4BE7C, 0x4BE70),
    (6, 0x4BEE4, 0x4BED8),
    (7, 0x4BF08, 0x4BEFC),
    (9, 0x4C070, 0x4C064),
    (10, 0x4C0A0, 0x4C094),
    (11, 0x4C0FC, 0x4C0F0),
    (12, 0x4A434, 0x4C114),
    (13, 0x4C12C, 0x4C120),
    (15, 0x4C240, 0x4C234),
    (16, 0x4A434, 0x4C274),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // D[36600] is the -1 sentinel: no object-specific busy test.
    if game.room_busy(12) {
        return Ok(());
    }
    set_text_color(game);
    match (slot, cursor) {
        (8, 5..=7) if game.flags[flags::CHAPTER] == 2 => game.start_item(0x17),
        (8, 7) => look_at_termites(game),
        (14, 7) => {
            if drawn(game, 0x5A) {
                play_line(game, 0x4C1D0, 0x4C1C4);
            } else {
                play_line(game, 0x4C1FC, 0x4C1F0);
            }
        }
        (_, 7) => {
            if let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|line| line.0 == slot) {
                play_line(game, text, voice);
            }
        }
        (0, 5) => talk_to_alfred(game),
        (1..=7 | 9..=16, 5) => game.default_talk(),
        (0 | 9 | 10 | 12 | 14..=16, 6) => game.default_use(),
        (1, 6) => take_hand(game),
        (3, 6) => use_outlet(game),
        (3, 0x22) => insert_plug(game),
        (4, 6) => take_toaster_product(game),
        (5, 6) => use_toaster(game),
        (5, 0x0B) => insert_candle(game),
        (6, 6) => take_popcorn(game),
        (7, 6) => take_coin(game),
        (8, 6) => play_line(game, 0x4C00C, 0x4C000),
        (8, 0x30) => feed_termites(game),
        (11, 4) if drawn(game, 0x50) => game.walk_to(13, 2),
        (11, 4) => play_line(game, 0x4C0D8, 0x4C0CC),
        (11, 6) => {
            game.play_sfx(0x11);
            if drawn(game, 0x50) {
                game.scene.hide_object(0x50);
            } else {
                game.scene.show_object(0x50);
            }
        }
        (12, 4) if (1..=5).contains(&game.flags[flags::CHAPTER]) => {
            game.walk_to(u32::from(game.flags[flags::CHAPTER]) + 3, 1);
        }
        (13, 0x28) => insert_coin(game)?,
        (16, 4) => game.walk_to(4, 1),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.hide_object(0x50);
    if game.flags[flags::CHAPTER] == 1
        && game.flag(flags::COMPANION_STAGE)
        && !game.flag(ALFRED_DEPARTED)
    {
        game.scene.show_object(0x54);
        game.scene.show_object(0x57);
        game.scene.enable_slot(0);
    } else {
        game.scene.hide_object(0x54);
        game.scene.hide_object(0x57);
        game.scene.disable_slot(0);
    }
    if game.flags[flags::CHAPTER] == 2
        && game.flags[flags::SECOND_CHAPTER_STAGE] == 7
        && game.items.cursors[items::TOASTER] == 1
        && game.items.cursors[items::CANDLE] == 1
        && game.items.cursors[items::WICK] == 0
    {
        game.set_scheduled_scene(0x9D);
        flags::set_dword(&mut game.flags, flags::FLAG_68F88, 12_u32);
        game.room.scene_deadline = game.clock.ticks.wrapping_add(500);
    }
    game.room.deadlines[TERMITE_IDLE_TIMER] = game.clock.ticks.wrapping_add(100);
    game.play_location_music(); // 0x2222C precedes walk-in at 0x22231.
    game.walk_in();
}

fn talk_to_alfred(game: &mut Game) {
    if game.items.cursors[items::COIN] != 0 {
        game.flag_set(ALFRED_DEPARTED, true);
        game.flags[POPCORN_STAGE] = 1;
        game.start_item(0x16);
        game.room.deadlines[ALFRED_DEPARTURE_TIMER] = game.clock.ticks.wrapping_add(30);
    } else {
        game.start_item(0x15);
    }
}

fn take_hand(game: &mut Game) {
    game.play_sfx(1);
    game.scene.hide_object(0x58);
    game.scene.disable_slot(1);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(
        0x47,
        2,
        0,
        walk.cur_x.wrapping_add(10),
        walk.cur_y.wrapping_add(30),
    );
}

fn use_outlet(game: &mut Game) {
    if drawn(game, 0x5B) {
        game.scene.hide_object(0x5B);
        game.scene.disable_slot(5);
        game.play_sample("PONG.VOC");
        game.grab_item(0x22, 2, 0);
        play_line(game, 0x4BD94, 0x4BD88);
    } else if drawn(game, 0x5A) {
        game.scene.hide_object(0x5A);
        play_line(game, 0x4BDBC, 0x4BDB0);
    } else {
        game.scene.show_object(0x5A);
        play_line(game, 0x4BDDC, 0x4BDD0);
    }
}

fn insert_plug(game: &mut Game) {
    game.room.scene_deadline = 0;
    game.scene.show_object(0x5B);
    game.scene.enable_slot(5);
    remove_held_item(game, 0x22);
    game.play_sample("PROPF.VOC");
    play_line(game, 0x4BE04, 0x4BDF8);
}

fn take_toaster_product(game: &mut Game) {
    if game.room.deadlines[TOASTER_TIMER] != 0 {
        game.default_use();
        return;
    }
    game.scene.disable_slot(4);
    for object in 0x5C..=0x5F {
        game.scene.hide_object(object);
    }
    game.scene.show_object(0x5B);
    // 0x226AF leaves EDX=0x5B across show_object; 0x226D3 writes slot 91.
    // Original room12*72 + 91*4 aliases room17*72 + 1*4. Preserve that
    // exact bounded cross-room write, rather than changing it to slot 5.
    game.scene.hotspots[PROPS_ROOM][PROPS_CABINET_SLOT].enabled = 1;
    game.play_sample("PONG.VOC");
    game.grab_item(0x0C, 2, 0);
    // 0x2273F..0x22766 additionally enables and selects cursor 0x24.
    game.items.cursors[items::WICK] = 1;
    game.input.cursor = 0x24;
    game.play_sfx(1);
}

fn use_toaster(game: &mut Game) {
    if drawn(game, 0x5D) {
        game.scene.hide_object(0x5B);
        game.scene.hide_object(0x5D);
        game.scene.show_object(0x5E);
        game.play_sfx(1);
    } else if drawn(game, 0x5B) {
        game.scene.hide_object(0x5B);
        game.scene.show_object(0x5C);
        game.play_sample("PROPF.VOC");
    } else {
        return;
    }
    play_line(game, 0x4BEA8, 0x4BE9C);
    game.room.deadlines[TOASTER_TIMER] = game.clock.ticks.wrapping_add(30);
}

fn insert_candle(game: &mut Game) {
    game.scene.hide_object(0x5B);
    game.scene.show_object(0x5D);
    remove_held_item(game, 0x0B);
    game.play_sfx(1);
    play_line(game, 0x4BEC0, 0x4BEB4);
}

fn take_popcorn(game: &mut Game) {
    game.play_sfx(1);
    play_line(game, 0x4BEE4, 0x4BED8);
    game.grab_item(0x29, 1, 1);
    game.scene.hide_object(0x51);
    game.scene.disable_slot(6);
}

fn take_coin(game: &mut Game) {
    play_line(game, 0x4BF4C, 0x4BF40);
    game.play_sfx(1);
    game.grab_item(0x28, 1, 1);
    game.scene.hide_object(0x52);
    game.scene.disable_slot(7);
}

fn look_at_termites(game: &mut Game) {
    if drawn(game, 0x65) {
        play_line(game, 0x4BF64, 0x4BF58);
    } else if drawn(game, 0x60) {
        play_line(game, 0x4BFB4, 0x4BFA8);
    } else {
        play_line(game, 0x4BFEC, 0x4BFE0);
    }
}

fn feed_termites(game: &mut Game) {
    if game.flags[flags::CHAPTER] == 2 {
        remove_held_item(game, 0x30);
        game.scene.show_object(0x59);
        game.scene.show_object(0x63);
        game.scene.hide_object(0x65);
        game.room.deadlines[TERMITE_FEEDING_TIMER] = game.clock.ticks.wrapping_add(10);
    } else {
        play_line(game, 0x4C034, 0x4C028);
    }
}

fn insert_coin(game: &mut Game) -> Result<()> {
    game.play_sample("KASSE.VOC");
    remove_held_item(game, 0x28);
    if game.flags[POPCORN_STAGE] == 1 {
        return game.start_child(ChildLaunch::Popcorn, ChildReturn::Popcorn);
    }
    play_line(game, 0x4C1AC, 0x4C1A0);
    game.scene.show_object(0x52);
    game.scene.enable_slot(7);
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flag(flags::HELPER_CLEANUP) {
        for object in 0x48..=0x4E {
            game.scene.hide_object(object);
        }
        game.flag_set(flags::HELPER_CLEANUP, false);
    }
    if take_due(&mut game.room.scene_deadline, game.clock.ticks) {
        game.start_scheduled_helper_scene()?;
    }
    if take_due(
        &mut game.room.deadlines[ALFRED_DEPARTURE_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x54);
        game.scene.hide_object(0x57);
        game.scene.disable_slot(0);
        game.scene.show_object(0x56);
        game.scene.show_object(0x53);
    }
    if drawn(game, 0x56)
        && (crate::num::signed_word(game.scene.frame[ALFRED_DEPARTURE_OBJECT])) >= 0x12
    {
        game.scene.hide_object(0x56);
        game.scene.hide_object(0x53);
    }
    if take_due(&mut game.room.deadlines[TOASTER_TIMER], game.clock.ticks) {
        game.scene.hide_object(0x5C);
        game.scene.show_object(0x5B);
        if drawn(game, 0x5E) {
            game.play_sfx(1);
            game.scene.show_object(0x5F);
            game.scene.enable_slot(4);
            set_text_color(game);
            play_line(game, 0x4C28C, 0x4C280);
        }
    }
    if take_due(
        &mut game.room.deadlines[TERMITE_IDLE_TIMER],
        game.clock.ticks,
    ) {
        if drawn(game, 0x60) {
            game.room.deadlines[TERMITE_IDLE_TIMER] = game.clock.ticks.wrapping_add(10);
            game.scene.hide_object(0x60);
            game.scene.hide_object(0x61);
            game.scene.show_object(0x64);
            game.scene.show_object(0x65);
        } else if drawn(game, 0x64) {
            if (crate::num::signed_word(game.scene.frame[TERMITE_IDLE_OBJECT])) >= 4 {
                game.scene.hide_object(0x64);
            } else {
                game.room.deadlines[TERMITE_IDLE_TIMER] = game.clock.ticks.wrapping_add(10);
            }
        }
    }
    if game.room.deadlines[TERMITE_FEEDING_TIMER] != 0 {
        if drawn(game, 0x63) {
            // 0x23307 checks the signed animation frame before any deadline.
            if (crate::num::signed_word(game.scene.frame[TERMITE_FEEDING_OBJECT])) >= 4 {
                game.scene.hide_object(0x63);
                game.scene.show_object(0x61);
                game.scene.hide_object(0x59);
                game.scene.show_object(0x60);
                game.room.deadlines[TERMITE_FEEDING_TIMER] = game.clock.ticks.wrapping_add(50);
                return Ok(()); // 0x2335C returns immediately.
            }
        } else if (crate::num::signed_dword(game.room.deadlines[TERMITE_FEEDING_TIMER]))
            <= crate::num::signed_dword(game.clock.ticks)
        {
            // 0x2336D uses JG, unlike the earlier strict expiry checks.
            game.scene.hide_object(0x61);
            game.scene.frame[TERMITE_IDLE_OBJECT] = 0;
            game.scene.show_object(0x64);
            game.scene.hide_object(0x60);
            game.scene.show_object(0x58);
            game.room.deadlines[TERMITE_FEEDING_TIMER] = 0;
            game.scene.enable_slot(1);
        }
    }
    Ok(())
}

fn drawn(game: &Game, object: usize) -> bool {
    game.scene.objects[game.scene.location_index()][object].drawn == 1
}

fn remove_held_item(game: &mut Game, item: usize) {
    game.input.cursor = 0;
    game.items.cursors[item] = 0;
}

fn set_text_color(game: &mut Game) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
}

fn play_line(game: &mut Game, text_displacement: u32, voice_displacement: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text_displacement + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice_displacement + 0x50000);
    game.play_line(&voice, &text);
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

/// `0x22E63..0x22F0D`: the coin was consumed before the external call.
pub(crate) fn complete_popcorn(game: &mut Game, result: i32) -> Result<()> {
    if result == 11 {
        game.flags[POPCORN_RESULT] = 2;
        game.flags[POPCORN_STAGE] = 3;
        game.scene.show_object(0x51);
        game.scene.enable_slot(6);
        play_line(game, 0x4C158, 0x4C14C);
        game.flags[POPCORN_RESULT] = 1;
        game.play_sfx(19);
    } else {
        game.scene.show_object(0x52);
        game.scene.enable_slot(7);
        play_line(game, 0x4C184, 0x4C178);
        game.flags[POPCORN_RESULT] = 0;
    }
    Ok(())
}

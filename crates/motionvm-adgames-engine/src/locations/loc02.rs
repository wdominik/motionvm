//! Location index 2 — Tante-Emma-Laden. Handler `0x1DB14`, frame routine
//! `0x1E09C` (via the `0x3FDB4` table). Palette `loc03.pal`, music
//! `ZOFF04.XMI`.
//!
//! Objects: 0x50 door, 0x51 batteries bill, 0x52 base scenery, 0x55 blink,
//! 0x56/0x59 shopkeeper (asleep/awake stage), 0x57 grab flash, 0x5A sweets.

use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[68EFF]`: Door state used by loc02.
const DOOR: usize = 0x2F;

/// `D[68F02]`: Sweets state used by loc02.
const SWEETS: usize = 0x32;

/// `[0x6977A]` / `[0x6977E]` / `[0x69782]` slots in `game.room.deadlines`.
/// `D[6977A]`: Door deadline slot.
const DOOR_TIMER: usize = 0;
/// `D[6977E]`: Flash deadline slot.
const FLASH_TIMER: usize = 1;
/// `D[69782]`: Wake deadline slot.
const WAKE_TIMER: usize = 2;

/// Mirrors the shop handler at `0x1DB14`, branch for branch.
#[expect(
    clippy::too_many_lines,
    reason = "mirrors shop handler at 0x1DB14, branch for branch"
)]
pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) {
    if cursor == -1 {
        enter(game);
        return;
    }
    // `0x17BC8` busy check.
    if game.room_busy(2) {
        return;
    }
    // `0x1DC29..0x1DC38`: only after the busy predicate returns zero.
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    match slot {
        0 => match cursor {
            4 => {
                if game.flag(DOOR) {
                    game.walk_to(1, 1); // `0x195F4(1, 1)`
                }
            }
            5 => game.default_talk(),
            6 => {
                if game.flag(DOOR) {
                    game.play_sfx(2);
                    game.scene.hide_object(0x50);
                    game.flag_set(DOOR, false);
                } else {
                    game.play_sfx(3);
                    game.scene.show_object(0x50);
                    game.flag_set(DOOR, true);
                }
            }
            7 => game.play_line("140.VOC", &game.data.text(0x9A984)),
            _ => {}
        },
        1 => match cursor {
            5 => game.default_talk(),
            7 => game.play_line("SP141.VOC", &game.data.text(0x9A9B8)),
            6 => game.default_use(),
            _ => {}
        },
        2 => match cursor {
            5 => game.default_talk(),
            7 => {
                if game.flag(flags::BATTERY_BILL_TAKEN) {
                    game.play_line("SP144.VOC", &game.data.text(0x9AA40));
                } else if game.flags[flags::SHOPKEEPER_STAGE] < 2 {
                    game.play_line("SP142.VOC", &game.data.text(0x9A9D8));
                } else {
                    game.play_line("SP143.VOC", &game.data.text(0x9AA10));
                }
            }
            6 => {
                if game.flags[flags::SHOPKEEPER_STAGE] == 3 {
                    game.play_sfx(0);
                    game.play_line("SP145.VOC", &game.data.text(0x9AA78));
                    game.scene.hide_object(0x51);
                    game.scene.show_object(0x57);
                    game.scene.disable_slot(2);
                    game.scene.disable_slot(3);
                    game.room.deadlines[FLASH_TIMER] = game.clock.ticks.wrapping_add(0x64);
                    game.grab_item(0x53, 2, 0); // batteries → cursor 0x53
                    game.flag_set(flags::BATTERY_BILL_TAKEN, true);
                } else {
                    game.play_line("SP152.VOC", &game.data.text(0x9AAAC));
                }
            }
            _ => {}
        },
        4 => match cursor {
            5 => match game.flags[flags::SHOPKEEPER_STAGE] {
                0 => {
                    game.flags[flags::SHOPKEEPER_STAGE] = 1;
                    game.use_item(9);
                }
                1 => {
                    if game.flag(flags::PIG_STAGE) && game.flags[flags::PIG_CONFIRMED] == 1 {
                        game.flags[flags::SHOPKEEPER_STAGE] = 2;
                        game.use_item(0xA);
                    } else {
                        game.play_line("SP146.VOC", &game.data.text(0x9AAD0));
                    }
                }
                2 => {
                    game.flags[flags::SHOPKEEPER_STAGE] = 3;
                    game.use_item(0xB);
                    game.room.deadlines[WAKE_TIMER] = game.clock.ticks.wrapping_add(0x14);
                }
                _ => game.play_line("SP147.VOC", &game.data.text(0x9AAF4)),
            },
            7 => game.play_line("SP148.VOC", &game.data.text(0x9AB20)),
            6 => game.default_use(),
            0x40 => {
                // Item cursor 0x40 on the shopkeeper (`0x1DF70`).
                game.input.cursor = 0;
                if let Some(c) = game.items.cursors.get_mut(0x40) {
                    *c = 0;
                }
                game.use_item(0xC);
                game.flag_set(SWEETS, true);
            }
            _ => {}
        },
        5 => match cursor {
            5 => game.default_talk(),
            7 => game.play_line("SP149.VOC", &game.data.text(0x9AB4C)),
            6 => game.default_use(),
            _ => {}
        },
        7 => match cursor {
            5 => game.default_talk(),
            7 => game.play_line("SP150.VOC", &game.data.text(0x9AB7C)),
            6 => {
                if game.flag(SWEETS) {
                    game.play_sfx(1);
                    game.scene.hide_object(0x5A);
                    game.scene.disable_slot(7);
                    game.grab_item(0x1E, 1, 1);
                } else {
                    game.play_line("SP151.VOC", &game.data.text(0x9ABA0));
                }
            }
            _ => {}
        },
        _ => {}
    }
}

fn enter(game: &mut Game) {
    game.room.deadlines[DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x52);
    game.scene.show_object(0x50);
    game.scene.hide_object(0x54);
    game.scene.hide_object(0x53);
    game.scene.hide_object(0x55);
    game.scene.hide_object(0x56);
    if game.flags[flags::SHOPKEEPER_STAGE] == 3 {
        game.scene.show_object(0x56);
    } else {
        game.scene.show_object(0x59);
    }
    if !game.flag(flags::BATTERY_BILL_TAKEN) {
        game.scene.show_object(0x51);
    }
    if !game.flag(SWEETS) {
        game.scene.enable_slot(7);
    }
    game.play_location_music(); // `0x1DC01`.
    game.walk_in();
}

/// `0x1E09C`: door auto-close, shopkeeper blink, grab flash, wake-up.
pub(crate) fn frame(game: &mut Game) {
    let now = game.clock.ticks;
    // `[0x6977A]`: close the door 10 ticks after entering (`0x1794C`).
    if game.room.deadlines[DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[DOOR_TIMER], now)
    {
        game.room.deadlines[DOOR_TIMER] = 0;
        game.play_sample("door2.voc");
        game.scene.hide_object(0x50);
        game.flag_set(DOOR, false);
    }
    // `[0x697D6]` blink: show obj 0x55 for 4 ticks every 0x50 while the
    // shopkeeper is asleep (stage < 2).
    if game.room.blink_deadline != 0 && game.flags[flags::SHOPKEEPER_STAGE] < 2 {
        if signed_tick_at_or_before(game.room.blink_deadline, now) {
            if game.room.blink_phase != 0 {
                game.room.blink_phase = 0;
                game.room.blink_deadline = now.wrapping_add(0x50);
                game.scene.hide_object(0x55);
            } else {
                game.room.blink_deadline = now.wrapping_add(4);
                game.room.blink_phase = 1;
                game.scene.show_object(0x55);
            }
        }
    } else {
        game.room.blink_deadline = now.wrapping_add(0x50);
        game.room.blink_phase = 0;
    }
    // `[0x6977E]`: hide the grab flash.
    if game.room.deadlines[FLASH_TIMER] != 0
        && signed_tick_before(game.room.deadlines[FLASH_TIMER], now)
    {
        game.room.deadlines[FLASH_TIMER] = 0;
        game.scene.hide_object(0x57);
    }
    // `[0x69782]`: swap sleeping → awake shopkeeper.
    if game.room.deadlines[WAKE_TIMER] != 0
        && signed_tick_before(game.room.deadlines[WAKE_TIMER], now)
    {
        game.room.deadlines[WAKE_TIMER] = 0;
        game.scene.hide_object(0x59);
        game.scene.show_object(0x56);
    }
}

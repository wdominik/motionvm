//! Location index 1 — Düsseldorf street.
//!
//! Handler `0x1D018..0x1D97C`, frame `0x1D97C..0x1DB12`.

use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977E]`: Alfred room entry deadline slot.
const ALFRED_ROOM_ENTRY_TIMER: usize = 1;

/// `D[68EFA]`: Door rent state used by loc01.
const DOOR_RENT: usize = 0x2A;

/// `D[68EFB]`: Door shop state used by loc01.
const DOOR_SHOP: usize = 0x2B;

/// `D[68EFD]`: Coin taken state used by loc01.
const COIN_TAKEN: usize = 0x2D;

/// `D[68EFE]`: Helmet taken state used by loc01.
const HELMET_TAKEN: usize = 0x2E;

/// `D[68F63]`: Helmet allowed state used by loc01.
const HELMET_ALLOWED: usize = 0x93;

/// Mirrors the street handler at `0x1D018`, branch for branch.
#[expect(
    clippy::too_many_lines,
    reason = "mirrors street handler at 0x1D018, branch for branch"
)]
pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) {
    if cursor == -1 {
        enter(game);
        return;
    }
    if game.room_busy(1) {
        return;
    }
    // `0x1D256`: colors follow the busy check. Comparisons use the
    // raw cursor; idle cursors 0..3 are not aliases inside this handler.
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    let verb = cursor;
    match slot {
        1 => match verb {
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP112.VOC", &game.data.text(0x9A568)),
            _ => {}
        },
        2 => match verb {
            5 => game.default_talk(),
            6 => toggle_door(game, flags::BANK_DOOR_OPEN, 0x50, 2, 3),
            7 => {
                if game.flag(flags::BANK_DOOR_OPEN) {
                    game.play_line("SP113.VOC", &game.data.text(0x9A584));
                } else {
                    game.play_line("SP114.VOC", &game.data.text(0x9A5AC));
                }
            }
            4 => {
                if game.flag(flags::BANK_DOOR_OPEN) {
                    // `0x1D366`: `0x195F4(0, edx=slot)` — side 2.
                    game.walk_to(0, 2);
                } else {
                    game.play_line("SP115.VOC", &game.data.text(0x9A5D0));
                }
            }
            _ => {}
        },
        3 => match verb {
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP116.VOC", &game.data.text(0x9A610)),
            _ => {}
        },
        4 => match verb {
            5 => game.default_talk(),
            6 => toggle_door(game, DOOR_RENT, 0x51, 2, 3),
            7 => {
                if game.flag(DOOR_RENT) {
                    game.play_line("SP117.VOC", &game.data.text(0x9A630));
                } else {
                    game.play_line("SP118.VOC", &game.data.text(0x9A658));
                }
            }
            4 => {
                if game.flag(DOOR_RENT) {
                    game.walk_to(3, 1);
                } else {
                    game.play_line("SP115.VOC", &game.data.text(0x9A670));
                }
            }
            _ => {}
        },
        5 => match verb {
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP119.VOC", &game.data.text(0x9A6B0)),
            _ => {}
        },
        6 => match verb {
            5 => game.default_talk(),
            6 => toggle_door(game, DOOR_SHOP, 0x5A, 2, 3),
            7 => {
                if game.flag(DOOR_SHOP) {
                    game.play_line("SP120.VOC", &game.data.text(0x9A6D4));
                } else {
                    game.play_line("SP114.VOC", &game.data.text(0x9A5AC));
                }
            }
            4 => {
                if game.flag(DOOR_SHOP) {
                    game.walk_to(2, 2);
                } else {
                    game.play_line("SP115.VOC", &game.data.text(0x9A6EC));
                }
            }
            _ => {}
        },
        7 => match verb {
            5 => game.default_talk(),
            6 => {
                if !game.flag(COIN_TAKEN) {
                    game.play_sfx(1);
                    game.play_line("SP121.VOC", &game.data.text(0x9A72C));
                    game.scene.hide_object(0x53);
                    let x = if game.actors.player_object_base == 0 {
                        67
                    } else {
                        100
                    };
                    game.grab_item_at(0x28, 1, 1, x, 77);
                    game.flag_set(COIN_TAKEN, true);
                } else {
                    game.default_use(); // `0x1D607` jumps to `0x1D85F`.
                }
            }
            7 => {
                if game.flag(COIN_TAKEN) {
                    game.play_line("SP123.VOC", &game.data.text(0x9A77C));
                } else {
                    game.play_line("SP122.VOC", &game.data.text(0x9A75C));
                }
            }
            _ => {}
        },
        8 => match verb {
            5 => game.default_talk(),
            6 => game.play_line("SP124.VOC", &game.data.text(0x9A794)),
            7 => game.play_line("SP125.VOC", &game.data.text(0x9A7B4)),
            _ => {}
        },
        12 => match verb {
            5 => game.default_talk(),
            6 => game.play_line("SP126.VOC", &game.data.text(0x9A7D8)),
            7 => game.play_line("SP127.VOC", &game.data.text(0x9A808)),
            _ => {}
        },
        0 => match verb {
            5 => {
                if !game.flag(flags::WARDEN_BUSY) {
                    game.use_item(7);
                    game.flag_set(flags::WARDEN_BUSY, true);
                    game.scene.hide_object(0x55);
                } else {
                    game.play_line("SP128.VOC", &game.data.text(0x9A830));
                }
            }
            7 => {
                if game.flag(flags::WARDEN_BUSY) {
                    game.play_line("SP129.VOC", &game.data.text(0x9A854));
                } else {
                    game.play_line("SP130.VOC", &game.data.text(0x9A880));
                }
            }
            _ => {}
        },
        9 => match verb {
            5 => game.default_talk(),
            6 => {
                if game.flag(HELMET_TAKEN) || !game.flag(HELMET_ALLOWED) {
                    game.use_item(8);
                } else {
                    game.play_sfx(0);
                    game.play_line("SP133.VOC", &game.data.text(0x9A908));
                    game.scene.hide_object(0x52);
                    game.scene.disable_slot(9);
                    game.grab_item_at(0x26, 1, 1, 148, 90);
                    game.flag_set(HELMET_TAKEN, true);
                }
            }
            7 => {
                if game.flag(HELMET_TAKEN) {
                    game.play_line("SP135.VOC", &game.data.text(0x9A964));
                } else {
                    game.play_line("SP134.VOC", &game.data.text(0x9A930));
                }
            }
            _ => {}
        },
        10 => match verb {
            4 => game.walk_to(4, 2), // `0x1D82A..0x1D83F`
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP131.VOC", &game.data.text(0x9A8AC)),
            _ => {}
        },
        11 => match verb {
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP132.VOC", &game.data.text(0x9A8D4)),
            _ => {}
        },
        _ => {}
    }
}

fn enter(game: &mut Game) {
    // 0x1D02C..0x1D05B: pending scene -> a separate room-local timer.
    if game.room.scheduled_scene_deadline != 0
        && signed_tick_before(game.room.scheduled_scene_deadline, game.clock.ticks)
    {
        game.room.scheduled_scene_deadline = 0;
        game.room.scene_deadline = game.clock.ticks.wrapping_add(0x3C);
    }
    game.scene.disable_slot(14);
    game.scene.hide_object(0x50);
    game.scene.hide_object(0x51);
    game.flag_set(flags::BANK_DOOR_OPEN, false);
    game.flag_set(DOOR_RENT, false);
    game.flag_set(DOOR_SHOP, false);
    game.scene.hide_object(0x5A);
    // `0x1D0CC..0x1D0E4`: the street schedules Alfred's local sequence.
    if game.flags[flags::PIG_STAGE] == 4 {
        game.flags[flags::PIG_STAGE] = 5;
        game.room.deadlines[ALFRED_ROOM_ENTRY_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if game.flag(flags::RENTAL_CLERK_LEFT) {
        game.flags[HELMET_ALLOWED] = 1;
        game.scene.disable_slot(0);
        for object in 0x55..=0x58 {
            game.scene.hide_object(object);
        }
    }
    let b = game.actors.other_player_object_base;
    // `0x1D16E..0x1D225`: after visiting the circus, the other character
    // stays there. Both original bytes must be zero to show them here.
    if !game.flag(flags::COMPANION_STAGE) && !game.flag(flags::RING_VISIT_STAGE) {
        game.actors.companion_idle_deadline = game.clock.ticks.wrapping_add(110); // D[697BA]
        // `0x17B60` three times, then **one** `0x13320` on +2.
        game.scene.place_xy(b + 6, 53, 64);
        game.scene.place_xy(b + 0xB, 53, 64);
        game.scene.place_xy(b + 2, 53, 64);
        game.scene.show_object(b + 2);
        game.scene.enable_slot(14);
        // `0x1D210`: modal pages preserve/hide this companion object.
        flags::set_dword(
            &mut game.flags,
            flags::MODAL_PAGE_SAVED_OBJECT,
            crate::num::unsigned_dword(b + 2),
        );
    } else {
        game.scene.hide_object(b + 2);
    }
    game.play_location_music(); // `0x1D215` / `0x1D22E`.
    game.walk_in();
}

fn toggle_door(game: &mut Game, flag: usize, obj: i32, sfx_close: u32, sfx_open: u32) {
    if game.flag(flag) {
        game.play_sfx(sfx_close);
        game.scene.hide_object(obj);
        game.flag_set(flag, false);
    } else {
        game.play_sfx(sfx_open);
        game.scene.show_object(obj);
        game.flag_set(flag, true);
    }
}

/// `0x1D97C`: Alfred's detour, helper cleanup, scheduled scene, and warden idle.
pub(crate) fn frame(game: &mut Game) -> crate::Result<()> {
    let now = game.clock.ticks;
    if game.room.deadlines[ALFRED_ROOM_ENTRY_TIMER] != 0
        && signed_tick_before(game.room.deadlines[ALFRED_ROOM_ENTRY_TIMER], now)
    {
        game.room.deadlines[ALFRED_ROOM_ENTRY_TIMER] = 0;
        // `0x1D9AF` samples the mouse; after11FA0 the caller returns directly.
        return game.enter_location(29);
    }
    // 0x1D9C3: cleanup runs on the first eligible frame after the dialogue.
    if game.flags[flags::HELPER_CLEANUP] != 0 {
        // [0x68F9C]
        for id in 0x48..=0x4E {
            game.scene.hide_object(id);
        }
        game.flags[flags::HELPER_CLEANUP] = 0;
    }
    if game.room.scene_deadline != 0 && signed_tick_before(game.room.scene_deadline, now) {
        game.room.scene_deadline = 0;
        game.start_scheduled_helper_scene()?;
    }
    // 0x1DA4B: this tail also runs in the frame that starts a scene.
    if game.flags[flags::RENTAL_CLERK_LEFT] != 0 {
        return Ok(());
    } // [0x68F07]
    if game.room.warden_deadline == 0 {
        game.room.blink_phase = 0; // shared [0x6976D], also used by loc02
        game.room.warden_deadline = now.wrapping_add(0x50);
    } else if signed_tick_at_or_before(game.room.warden_deadline, now) {
        if game.room.blink_phase != 0 {
            game.room.blink_phase = 0;
            game.room.warden_deadline = now.wrapping_add(0x50);
            game.scene.hide_object(0x58);
            game.scene.hide_object(0x56);
            game.scene.show_object(0x55);
        } else {
            game.room.blink_phase = 1;
            game.room.warden_deadline = now.wrapping_add(0x19);
            game.scene.hide_object(0x55);
            game.scene.show_object(0x58);
            game.scene.show_object(0x56);
        }
    }
    Ok(())
}

//! Location 3: the car rental office. Handler `0x1E1EC`, frame routine
//! `0x1E85C`.

use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `0x1E1EC`: clerk departure object slot `0x55`.
const CLERK_DEPARTURE_OBJECT: usize = 0x55;

/// `D[68F03]`: Door state used by loc03.
const DOOR: usize = 0x33;

/// `D[68F04]`: Departing state used by loc03.
const DEPARTING: usize = 0x34;

/// `D[68F05]`: Departure requested state used by loc03.
const DEPARTURE_REQUESTED: usize = 0x35;

/// `D[68F06]`: Talked state used by loc03.
const TALKED: usize = 0x36;

/// `D[68F08]`: Earring taken state used by loc03.
const EARRING_TAKEN: usize = 0x38;

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;
/// `D[69782]`: Greeting deadline slot.
const GREETING_TIMER: usize = 2;
/// `D[6978E]`: Greeting cleanup deadline slot.
const GREETING_CLEANUP_TIMER: usize = 5;

/// Additional timer fields outside the game's contiguous `room_deadlines`
/// array. Values are absolute game ticks; each branch retains its
/// strict/inclusive comparison and zero-sentinel rule. Only `blink_deadline` is
/// reset by room loading (`0x11FB3`).
#[derive(Debug, Default)]
pub(crate) struct RentalState {
    /// `[0x697DA]`: Clerk blink deadline.
    pub(crate) blink_deadline: u32,
    /// `[0x697CA]`: Clerk departure deadline.
    pub(crate) departure_deadline: u32,
    /// `[0x697C6]`: Rental door closing deadline.
    pub(crate) door_deadline: u32,
    /// `[0x697CE]`: Inspection response deadline.
    pub(crate) inspection_deadline: u32,
    /// `[0x6979E]`: Clerk greeting deadline.
    pub(crate) greeting_deadline: u32,
}

/// Mirrors the rental handler at `0x1E1EC`, branch for branch.
#[expect(
    clippy::too_many_lines,
    reason = "mirrors rental handler at 0x1E1EC, branch for branch"
)]
pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) {
    if cursor == -1 {
        enter(game);
        return;
    }
    // Runtime list for handler 3; helper 0x17BC8.
    if game.room_busy(3) {
        return;
    }
    // `0x1E289..0x1E298`: the busy return precedes channel-0 styling.
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    match slot {
        2 => match cursor {
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP153.VOC", &game.data.text(0x9ABBC)),
            _ => {}
        },
        3 => match cursor {
            5 => game.default_talk(),
            7 if !game.flag(EARRING_TAKEN) => {
                game.play_line("SP154.VOC", &game.data.text(0x9ABF0));
            }
            6 => {
                if game.flag(EARRING_TAKEN) {
                    game.default_use();
                } else {
                    game.play_sfx(1);
                    game.play_line("SP155.VOC", &game.data.text(0x9AC28));
                    game.scene.hide_object(0x51);
                    let walk = game.actors.walk[3];
                    game.grab_item_at(0x27, 1, 0, walk.cur_x - 0x3C, walk.cur_y - 0x0A);
                    game.flag_set(EARRING_TAKEN, true);
                }
            }
            _ => {}
        },
        4 => match cursor {
            5 => game.default_talk(),
            6 => {
                if game.flag(flags::RENTAL_CLERK_LEFT) {
                    game.play_sfx(3);
                    game.scene.show_object(0x59);
                    game.scene.disable_slot(4);
                    game.scene.enable_slot(10);
                    if !game.flag(EARRING_TAKEN) {
                        game.scene.show_object(0x51);
                        game.scene.enable_slot(3);
                    }
                } else {
                    game.play_line("SP167.VOC", &game.data.text(0x9AC58));
                }
            }
            7 => game.play_line("SP156.VOC", &game.data.text(0x9AC94)),
            _ => {}
        },
        10 => match cursor {
            5 => game.default_talk(),
            6 => {
                if game.flag(flags::RENTAL_CLERK_LEFT) {
                    game.play_sfx(2);
                    game.scene.hide_object(0x59);
                    game.scene.disable_slot(10);
                    game.scene.enable_slot(4);
                    if !game.flag(EARRING_TAKEN) {
                        game.scene.hide_object(0x51);
                        game.scene.disable_slot(3);
                    }
                } else {
                    game.play_line("SP167.VOC", &game.data.text(0x9ACB0));
                }
            }
            7 => game.play_line("SP157.VOC", &game.data.text(0x9ACEC)),
            _ => {}
        },
        5 => match cursor {
            4 if game.flag(DOOR) => {
                game.scene.hide_object(0x57);
                game.walk_to(1, 1);
            }
            5 => game.default_talk(),
            6 => {
                if game.flag(DOOR) {
                    game.play_sfx(2);
                    game.scene.hide_object(0x58);
                    game.flag_set(DOOR, false);
                } else {
                    game.play_sfx(3);
                    game.scene.show_object(0x58);
                    game.flag_set(DOOR, true);
                }
            }
            7 => game.play_line("SP158.VOC", &game.data.text(0x9AD14)),
            _ => {}
        },
        6 => match cursor {
            5 => game.default_talk(),
            7 => game.play_line("SP159.VOC", &game.data.text(0x9AD3C)),
            6 => {
                if game.flag(flags::RENTAL_CLERK_LEFT) {
                    game.play_line("SP160.VOC", &game.data.text(0x9AD70));
                } else {
                    game.play_line("SP161.VOC", &game.data.text(0x9ADA0));
                }
            }
            _ => {}
        },
        7 => match cursor {
            5 => game.default_talk(),
            6 | 7 => {
                if game.flag(flags::RENTAL_CLERK_LEFT) {
                    inspect_rental(game);
                } else {
                    game.play_line("SP163.VOC", &game.data.text(0x9ADF8));
                }
            }
            _ => {}
        },
        8 => match cursor {
            5 => game.default_talk(),
            6 => game.default_use(),
            7 => game.play_line("SP164.VOC", &game.data.text(0x9AE1C)),
            _ => {}
        },
        9 => match cursor {
            5 => {
                if game.flags[flags::WARDEN_BUSY] == 1 && game.flag(TALKED) {
                    game.use_item(0x0E);
                    game.flag_set(DEPARTURE_REQUESTED, true);
                } else {
                    game.use_item(0x0D);
                    game.flag_set(TALKED, true);
                }
            }
            6 => game.default_use(),
            7 => game.play_line("SP165.VOC", &game.data.text(0x9AE44)),
            _ => {}
        },
        _ => {}
    }
}

fn enter(game: &mut Game) {
    if !game.flag(flags::RENTAL_GREETED) {
        game.room.deadlines[GREETING_TIMER] = game.clock.ticks.wrapping_add(0x32);
    }
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(0x0A);
    game.scene.show_object(0x58);
    game.scene.disable_slot(1);
    game.scene.hide_object(0x55);
    game.play_location_music(); // `0x1E262`.
    game.walk_in();
}

fn inspect_rental(game: &mut Game) {
    game.room.rental.inspection_deadline = game.clock.ticks.wrapping_add(0x48);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(0x96);
    game.scene.hide_object(0x50);
    let walk = game.actors.walk[3];
    game.scene.hide_object(walk.cur_actor);
    game.actors.walk[3].cur_actor = walk.actor;
    let pose = game.actors.player_object_base + 0x20;
    game.scene.place_xy(pose, walk.cur_x, walk.cur_y);
    game.scene.show_object(pose);
    game.play_line("SP162.VOC", &game.data.text(0x9ADC0));
}

/// Each timer branch clears its deadline only when strictly overdue.
fn expired(deadline: &mut u32, now: u32) -> bool {
    if *deadline != 0 && signed_tick_before(*deadline, now) {
        *deadline = 0;
        true
    } else {
        false
    }
}

pub(crate) fn frame(game: &mut Game) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    let now = game.clock.ticks;
    if expired(&mut game.room.deadlines[ENTRY_DOOR_TIMER], now) {
        game.play_sample("door2.voc");
        game.scene.hide_object(0x58);
        game.flag_set(DOOR, false);
    }
    update_blink(game);
    if !game.flag(flags::RENTAL_CLERK_LEFT) && game.flag(DEPARTURE_REQUESTED) {
        game.scene.hide_object(0x53);
        game.walk_within(0xA0, 0x64);
        game.room.rental.departure_deadline = now.wrapping_add(0x19);
        game.flag_set(DEPARTURE_REQUESTED, false);
    }
    if expired(&mut game.room.rental.departure_deadline, now) {
        game.flag_set(DEPARTING, true);
        game.scene.disable_slot(9);
        for object in [0x56, 0x54, 0x52, 0x53] {
            game.scene.hide_object(object);
        }
        game.scene.show_object(0x55);
    }
    if game.flag(DEPARTING) {
        // Both comparisons are evaluated every frame, including frame 21.
        if (crate::num::signed_word(game.scene.frame[CLERK_DEPARTURE_OBJECT])) >= 0x11 {
            game.play_sfx(3);
            game.scene.show_object(0x58);
        }
        if (crate::num::signed_word(game.scene.frame[CLERK_DEPARTURE_OBJECT])) >= 0x15 {
            game.room.rental.door_deadline = now.wrapping_add(0x0A);
            game.flag_set(DEPARTING, false);
            game.scene.hide_object(0x55);
            game.flag_set(flags::RENTAL_CLERK_LEFT, true);
            game.scene.hide_object(0x53);
        }
    }
    if expired(&mut game.room.rental.door_deadline, now) {
        game.play_sfx(2);
        game.scene.hide_object(0x58);
    }
    if expired(&mut game.room.rental.inspection_deadline, now) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x20);
        game.scene.show_object(0x50);
        game.scene.show_object(game.actors.walk[3].cur_actor);
    }
    if expired(&mut game.room.deadlines[GREETING_TIMER], now) {
        game.play_line("SP166.VOC", &game.data.text(0x9AE74));
        let walk = game.actors.walk[3];
        game.scene.hide_object(walk.cur_actor);
        game.actors.walk[3].cur_actor = game.actors.player_object_base + 2;
        let pose = game.actors.player_object_base + 0x1E;
        game.scene.place_xy(pose, walk.cur_x, walk.cur_y);
        game.scene.frame[crate::num::index(pose)] = 0; // `0x1EC06`, even when already drawn.
        game.scene.show_object(pose);
        game.actors.idle_deadline = now.wrapping_add(0x96);
        game.room.rental.greeting_deadline = now.wrapping_add(0x28);
        game.flag_set(flags::RENTAL_GREETED, true);
    }
    if expired(&mut game.room.rental.greeting_deadline, now) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x1E);
        game.scene.show_object(game.actors.walk[3].cur_actor);
        game.scene.show_object(0x57);
        game.room.deadlines[GREETING_CLEANUP_TIMER] = now.wrapping_add(0x96);
    }
    if expired(&mut game.room.deadlines[GREETING_CLEANUP_TIMER], now) {
        game.scene.hide_object(0x57);
    }
}

fn update_blink(game: &mut Game) {
    if game.room.rental.blink_deadline == 0
        || game.flags[flags::RENTAL_CLERK_LEFT] == 1
        || game.flags[DEPARTING] == 1
        || game.flags[DEPARTURE_REQUESTED] == 1
    {
        game.room.rental.blink_deadline = game.clock.ticks.wrapping_add(0x50);
        game.room.blink_phase = 0;
    } else if signed_tick_at_or_before(game.room.rental.blink_deadline, game.clock.ticks) {
        if game.room.blink_phase != 0 {
            game.room.rental.blink_deadline = game.clock.ticks.wrapping_add(0x50);
            game.room.blink_phase = 0;
            game.scene.hide_object(0x53);
        } else {
            game.room.rental.blink_deadline = game.clock.ticks.wrapping_add(4);
            game.room.blink_phase = 1;
            game.scene.show_object(0x53);
        }
    }
}

#[cfg(test)]
#[path = "loc03_tests.rs"]
mod tests;

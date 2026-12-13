//! Location 10: rear circus wagons, handler `0x20570`, frame `0x210BC`.
//! `D[...]` identifies unrelocated object-2 operands, not runtime addresses.

use crate::Result;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;

/// `D[6977E]`: Hat offer deadline slot.
const HAT_OFFER_TIMER: usize = 1;

/// `D[69782]`: Hat animation start deadline slot.
const HAT_ANIMATION_START_TIMER: usize = 2;

/// `D[69786]`: Hat animation end deadline slot.
const HAT_ANIMATION_END_TIMER: usize = 3;

/// `D[6978A]`: Letter return deadline slot.
const LETTER_RETURN_TIMER: usize = 4;

/// `0x20570`: hat response object slot `0x59`.
const HAT_RESPONSE_OBJECT: usize = 0x59;

/// `D[68F0E]`: Right door state used by loc10.
const RIGHT_DOOR: usize = 0x3E;

/// `D[68F0F]`: Left door state used by loc10.
const LEFT_DOOR: usize = 0x3F;

/// `D[68F10]`: Letter taken state used by loc10.
const LETTER_TAKEN: usize = 0x40;

/// `D[68F12]`: Mailbox open state used by loc10.
const MAILBOX_OPEN: usize = 0x42;

/// `D[68F13]`: Mailbox closed state used by loc10.
const MAILBOX_CLOSED: usize = 0x43;

/// `D[68F14]`: Mailbox after pickup state used by loc10.
const MAILBOX_AFTER_PICKUP: usize = 0x44;

/// `D[68F15]`: Letter closed state used by loc10.
const LETTER_CLOSED: usize = 0x45;

/// `D[68F16]`: Letter open state used by loc10.
const LETTER_OPEN: usize = 0x46;

/// `D[68F7D]`: Pig taken state used by loc10.
const PIG_TAKEN: usize = 0xAD;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(10) {
        return Ok(());
    }
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;

    match (slot, cursor) {
        (0, 5) => {
            if game.flags[flags::SECOND_CHAPTER_STAGE] < 3 {
                game.start_item(0x13);
                game.flags[flags::SECOND_CHAPTER_STAGE] = 2;
            } else {
                game.play_line("SP197.VOC", &game.data.text(0x9B368));
            }
        }
        (0, 0x2E) => offer_hat(game),
        (1..=7 | 9..=12, 5) => game.default_talk(),
        (0 | 3 | 5 | 7 | 9..=12, 6) => game.default_use(),
        (1, 6) if !game.flag(LETTER_TAKEN) => collect_letter(game),
        (1, 6) => game.default_use(),
        (2, 6) => toggle_mailbox(game),
        (4, 4) if game.flag(RIGHT_DOOR) => game.walk_to(21, 1),
        (4, 6) => toggle_door(game, RIGHT_DOOR, 0x56),
        (6, 4) if game.flag(LEFT_DOOR) => game.walk_to(25, 2),
        (6, 6) => toggle_door(game, LEFT_DOOR, 0x57),
        (7, 4) if game.flags[flags::CHAPTER] == 1 => {
            game.play_line("SP211.VOC", &game.data.text(0x9B5C8));
        }
        (7, 4) => game.walk_to(24, 1),
        (8, 6) => collect_pig(game)?,
        (9, 4) => game.walk_to(11, 1),
        (10, 4) => game.walk_to(9, 1),
        (11, 4) => game.walk_to(14, 1),
        (0, 7) => game.play_line("SP198.VOC", &game.data.text(0x9B390)),
        (1, 7) if game.flag(LETTER_TAKEN) => {
            game.play_line("SP200.VOC", &game.data.text(0x9B3CC));
        }
        (1, 7) => game.play_line("SP199.VOC", &game.data.text(0x9B3AC)),
        (2, 7) => look_mailbox(game),
        (3, 7) => game.play_line("SP207.VOC", &game.data.text(0x9B530)),
        (4, 7) => game.play_line("SP208.VOC", &game.data.text(0x9B55C)),
        (5, 7) => game.play_line("SP209.VOC", &game.data.text(0x9B588)),
        (6, 7) => game.play_line("SP210.VOC", &game.data.text(0x9B5A8)),
        (7, 7) => game.play_line("SP212.VOC", &game.data.text(0x9B5F8)),
        (8, 7) => game.play_line("SP195.VOC", &game.data.text(0x9B088)),
        (9, 7) => game.play_line("SP214.VOC", &game.data.text(0x9B648)),
        (10, 7) => game.play_line("SP213.VOC", &game.data.text(0x9B628)),
        (11, 7) => game.play_line("SP215.VOC", &game.data.text(0x9B664)),
        (12, 7) => game.play_line("SP216.VOC", &game.data.text(0x9B6D4)),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.enable_slot(10);
    game.scene.enable_slot(9);
    for object in [0x50, 0x58, 0x56, 0x57] {
        game.scene.hide_object(object);
    }
    game.scene.disable_slot(0);
    game.flag_set(RIGHT_DOOR, false);
    game.flag_set(LEFT_DOOR, false);
    if game.flags[flags::PIG_STAGE] == 6 && !game.flag(PIG_TAKEN) {
        game.scene.show_object(0x5C);
        game.scene.enable_slot(8);
    }
    match game.flags[flags::CHAPTER] {
        1 => {
            game.scene.show_object(0x51);
            if game.items.cursors[items::RADIO] == 1 {
                game.play_line("SP217.VOC", &game.data.text(0x9B33C));
            }
        }
        2 => {
            if (1..3).contains(&game.flags[flags::SECOND_CHAPTER_STAGE]) {
                game.scene.show_object(0x58);
                game.scene.enable_slot(0);
            }
            if !game.flag(flags::MAILBOX_INITIALIZED) {
                initialize_mailbox(game);
            }
        }
        3 => game.flag_set(MAILBOX_OPEN, false),
        5 if !game.flag(flags::MAILBOX_INITIALIZED)
            && game.flags[flags::FIFTH_CHAPTER_STAGE] == 5 =>
        {
            game.flag_set(LETTER_TAKEN, false);
            game.flag_set(LETTER_OPEN, true);
            game.flag_set(MAILBOX_AFTER_PICKUP, false);
            // 0x2076C also sets LETTER_CLOSED: preserve both original bytes.
            initialize_mailbox(game);
        }
        _ => {}
    }
    game.walk_in();
    game.play_location_music(); // `0x206E4` / `0x2073A` / `0x207A1`.
}

fn initialize_mailbox(game: &mut Game) {
    game.flag_set(LETTER_CLOSED, true);
    game.flag_set(flags::MAILBOX_INITIALIZED, true);
    game.scene.show_object(0x54);
    game.scene.hide_object(0x51);
}

fn toggle_door(game: &mut Game, flag: usize, object: i32) {
    if game.flag(flag) {
        game.play_sfx(2);
        game.scene.hide_object(object);
        game.flag_set(flag, false);
    } else {
        game.play_sfx(3);
        game.scene.show_object(object);
        game.flag_set(flag, true);
    }
}

fn offer_hat(game: &mut Game) {
    game.room.deadlines[HAT_OFFER_TIMER] = game.clock.ticks.wrapping_add(50);
    game.flags[flags::SECOND_CHAPTER_STAGE] = 3;
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
    game.scene.hide_object(0x58);
    game.scene.show_object(0x59);
    game.play_sfx(1);
}

fn collect_letter(game: &mut Game) {
    game.play_sfx(1);
    game.flag_set(LETTER_TAKEN, true);
    game.flag_set(LETTER_OPEN, false);
    game.flag_set(MAILBOX_AFTER_PICKUP, true);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(0x3C, 2, 0, walk.cur_x, walk.cur_y);
    game.scene.hide_object(0x55);
    game.scene.disable_slot(1);
    game.scene.show_object(0x51);
    if game.flags[flags::CHAPTER] == 5 {
        if game.actors.player_object_base == 0 {
            game.play_line("SP201.VOC", &game.data.text(0x9B3EC));
        } else {
            game.play_line("SP202.VOC", &game.data.text(0x9B438));
        }
    } else {
        game.room.deadlines[LETTER_RETURN_TIMER] = game.clock.ticks.wrapping_add(150);
        game.scene.show_object(0x50);
        game.scene.place_xy(
            game.actors.player_object_base + 0x20,
            walk.cur_x,
            walk.cur_y,
        );
        game.start_item(0x8E);
    }
}

fn look_mailbox(game: &mut Game) {
    if game.flag(MAILBOX_OPEN) || game.flag(MAILBOX_CLOSED) {
        game.play_line("SP203.VOC", &game.data.text(0x9B484));
    } else if game.flag(MAILBOX_AFTER_PICKUP) {
        game.play_line("SP204.VOC", &game.data.text(0x9B4A4));
    } else if game.flag(LETTER_OPEN) || game.flag(LETTER_CLOSED) {
        game.play_line("SP205.VOC", &game.data.text(0x9B4C8));
    } else {
        game.play_line("SP206.VOC", &game.data.text(0x9B4F4));
    }
}

fn toggle_mailbox(game: &mut Game) {
    // Ordered branches 0x20AAE..0x20C38; these bytes are not exclusive states.
    let branch = if game.flag(MAILBOX_OPEN) {
        Some((MAILBOX_OPEN, MAILBOX_CLOSED, 0x51, 0x52, 2))
    } else if game.flag(MAILBOX_CLOSED) {
        Some((MAILBOX_CLOSED, MAILBOX_OPEN, 0x52, 0x51, 3))
    } else if game.flag(MAILBOX_AFTER_PICKUP) {
        Some((MAILBOX_AFTER_PICKUP, MAILBOX_CLOSED, 0x53, 0x52, 2))
    } else if game.flag(LETTER_CLOSED) {
        Some((LETTER_CLOSED, LETTER_OPEN, 0x54, 0x55, 3))
    } else if game.flag(LETTER_OPEN) {
        Some((LETTER_OPEN, LETTER_CLOSED, 0x55, 0x54, 2))
    } else {
        None
    };
    if let Some((old, new, hidden, shown, sound)) = branch {
        game.play_sfx(sound);
        game.scene.hide_object(hidden);
        game.scene.show_object(shown);
        game.flag_set(old, false);
        game.flag_set(new, true);
        if old == LETTER_CLOSED {
            game.scene.enable_slot(1);
        }
    }
}

fn collect_pig(game: &mut Game) -> Result<()> {
    game.play_sfx(1);
    game.flag_set(PIG_TAKEN, true);
    game.scene.hide_object(0x5C);
    game.scene.disable_slot(8);
    game.flags[flags::PIG_COUNT] = game.flags[flags::PIG_COUNT].wrapping_add(1);
    // The shipping first-item threshold is 10, so cursor 9 grants no item.
    game.input.cursor = 9;
    match game.flags[flags::PIG_COUNT] {
        1 => game.play_line("SP175.VOC", &game.data.text(0x9AFFC)),
        2 => game.play_line("SP176.VOC", &game.data.text(0x9B020)),
        3 => {
            game.flags[flags::PIG_STAGE] = 7;
            game.play_line("SP177.VOC", &game.data.text(0x9B690));
            game.enter_location(19)?;
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) {
    if take_due(&mut game.room.deadlines[HAT_OFFER_TIMER], game.clock.ticks) {
        let location = game.scene.location_index();
        game.scene.hide_object(game.actors.walk[location].cur_actor);
        game.actors.walk[location].cur_actor = game.actors.player_object_base + 1;
        game.scene.show_object(game.actors.player_object_base + 1);
        game.scene.show_object(0x58);
        game.scene.hide_object(0x59);
        game.items.cursors[items::TOP_HAT] = 0;
        // Inventory derives its list from the enabled bytes when opened.
        // 0x21164 does not grant cursor 6 below the shipping threshold 10.
        game.input.cursor = 6;
        game.start_item(0x14);
        game.room.deadlines[HAT_ANIMATION_START_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[HAT_ANIMATION_START_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x58);
        game.scene.frame[HAT_RESPONSE_OBJECT] = 0;
        game.scene.show_object(0x59);
        game.room.deadlines[HAT_ANIMATION_END_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[HAT_ANIMATION_END_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x59);
        game.scene.show_object(0x58);
    }
    if take_due(
        &mut game.room.deadlines[LETTER_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x50);
    }
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

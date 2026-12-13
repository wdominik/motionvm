//! Vanessa's room: entry/click `0x34A8C`, frame routine `0x357A4`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Coffin sequence deadline slot.
const COFFIN_SEQUENCE_TIMER: usize = 1;

/// `D[69782]`: Monster photograph deadline slot.
const MONSTER_PHOTOGRAPH_TIMER: usize = 2;

/// `D[69786]`: Potion reaction deadline slot.
const POTION_REACTION_TIMER: usize = 3;

/// `D[6978A]`: Potion return deadline slot.
const POTION_RETURN_TIMER: usize = 4;

/// `D[69796]`: Photograph return deadline slot.
const PHOTOGRAPH_RETURN_TIMER: usize = 7;

/// `0x34A8C`: Vanessa approach object slot `0x5A`.
const VANESSA_APPROACH_OBJECT: usize = 0x5A;

/// `0x34A8C`: Vanessa pause object slot `0x5B`.
const VANESSA_PAUSE_OBJECT: usize = 0x5B;

/// `0x34A8C`: Vanessa turn object slot `0x5C`.
const VANESSA_TURN_OBJECT: usize = 0x5C;

/// `0x34A8C`: Vanessa return object slot `0x5D`.
const VANESSA_RETURN_OBJECT: usize = 0x5D;

/// `0x34A8C`: Frank coffin object slot `0x5F`.
const FRANK_COFFIN_OBJECT: usize = 0x5F;

/// `0x34A8C`: Jenny coffin object slot `0x60`.
const JENNY_COFFIN_OBJECT: usize = 0x60;

/// `D[68F51]`: Door state used by loc34.
const DOOR: usize = 0x81;

/// `D[68F52]`: Conversation state used by loc34.
const CONVERSATION: usize = 0x82;

/// `D[68F53]`: Imprint state used by loc34.
const IMPRINT: usize = 0x83;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (1, 0x50AE0, 0x50AD4),
    (2, 0x50B34, 0x50B28),
    (3, 0x50BCC, 0x50BC0),
    (5, 0x50C1C, 0x50C10),
    (6, 0x50E70, 0x50E68),
    (8, 0x50D1C, 0x50D10),
    (9, 0x50D04, 0x50CF8),
    (10, 0x50CE8, 0x50CDC),
    (11, 0x50D34, 0x50D28),
    (12, 0x50E50, 0x50E44),
    (13, 0x50DC4, 0x50DB8),
    (14, 0x50DF8, 0x50DEC),
    (15, 0x50E34, 0x50E28),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // D[36718] has three entries; only the first is protagonist-relative.
    if game.room_busy(34) {
        return Ok(());
    }
    set_colors(game);
    if cursor == 7
        && let Some(&(_, text, voice)) = LOOK_LINES.iter().find(|&&(id, _, _)| id == slot)
    {
        play_line(game, text, voice);
        return Ok(());
    }
    match (slot, cursor) {
        (2, 5) => play_line(game, 0x50AF4, 0x50AE8),
        (3, 5) => talk_to_vanessa(game),
        (1..=15, 5) => game.default_talk(),
        (1 | 3 | 5 | 11 | 14 | 15, 6) => game.default_use(),
        (2, 6) => play_line(game, 0x50B70, 0x50B64),
        (2, 0x3E) => {
            game.input.cursor = 0;
            game.items.cursors[items::ANTI_MONSTER_POTION] = 0;
            game.scene.hide_object(0x6B);
            game.scene.show_object(0x6C);
            game.play_sample("GLUCGLUC.VOC");
            game.flags[flags::FOURTH_CHAPTER_STAGE] = 6;
            game.room.deadlines[POTION_REACTION_TIMER] = game.clock.ticks.wrapping_add(20);
        }
        (7, 7) if drawn(game, 0x65) => play_line(game, 0x50C58, 0x50C4C),
        (7, 7) => play_line(game, 0x50C74, 0x50C68),
        (7, 6) => use_locked_drawer(game),
        (7, 0x1B) => unlock_drawer(game),
        (8, 6) => toggle_drawer(game, 0x62),
        (9, 6) => toggle_drawer(game, 0x64),
        (10, 6) => toggle_drawer(game, 0x63),
        (11, 0x1B) => unlock_monster_door(game),
        (13, 6) if game.flags[flags::CHAPTER] == 2 => enter_coffin(game),
        (13, 0x0C) => {
            game.play_sfx(8);
            game.scene.show_object(0x56);
            game.scene.enable_slot(4);
            game.items.cursors[items::WAX] = 0;
            game.input.cursor = 0;
        }
        (12, 4) if game.flag(DOOR) => game.walk_to(31, 2),
        (12, 6) => toggle_exit(game),
        (6, 6) => {
            game.play_sfx(1);
            play_line(game, 0x50EAC, 0x50EA0);
            game.scene.hide_object(0x61);
            game.scene.disable_slot(6);
            let walk = game.actors.walk[game.scene.location_index()];
            game.flags[flags::MASK_STAGE] = 2;
            game.grab_item_at(0x16, 1, 1, walk.cur_x.wrapping_sub(30), walk.cur_y);
        }
        (4, 7) if !game.flag(IMPRINT) => play_line(game, 0x50EDC, 0x50ED0),
        (4, 7) => play_line(game, 0x50F08, 0x50EFC),
        (4, 6) => take_imprint(game),
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
    game.scene.show_object(0x66);
    game.room.blink_phase = 0;
    // The loops increment first, then store through the drawn-field base -4.
    for object in (0x50..=0x55).chain(0x5A..=0x5E) {
        game.scene.hide_object(object);
    }
    game.scene.hide_object(0x51);
    game.scene.disable_slot(3);
    if game.flags[flags::CHAPTER] == 3 {
        game.scene.show_object(0x51);
        game.scene.enable_slot(3);
    }
    // 0x34B60 calls walk-in only; it does not request location music.
    game.walk_in();
}

fn talk_to_vanessa(game: &mut Game) {
    if game.flags[flags::CHAPTER] != 3 {
        return;
    }
    if game.items.cursors[items::KEY] != 0 {
        play_line(game, 0x50BA4, 0x50B98);
        return;
    }
    let scene = match game.flags[CONVERSATION] {
        0 => 0x6D,
        1 => 0x6E,
        2 => 0x6F,
        _ => return,
    };
    game.room.blink_phase = 1;
    game.flags[CONVERSATION] = if scene == 0x6F {
        0
    } else {
        game.flags[CONVERSATION] + 1
    };
    game.start_item(scene);
}

fn use_locked_drawer(game: &mut Game) {
    if drawn(game, 0x65) {
        game.scene.hide_object(0x61);
        game.scene.disable_slot(6);
        game.scene.hide_object(0x65);
        game.play_sfx(8);
    } else if game.flags[flags::MASK_STAGE] > 1 {
        if game.items.cursors[items::SHOE_POLISH] == 0 {
            game.scene.show_object(0x61);
            game.scene.enable_slot(6);
        }
        game.scene.show_object(0x65);
        game.play_sfx(9);
    } else {
        play_line(game, 0x50C74, 0x50C68);
    }
}

fn unlock_drawer(game: &mut Game) {
    if game.flags[flags::MASK_STAGE] != 1 {
        play_line(game, 0x50C98, 0x50C8C);
        return;
    }
    game.flags[flags::MASK_STAGE] = 2;
    game.play_sfx(1);
    // Cursor 2 is below FIRST_ITEM (10): no inventory grant or key removal.
    game.flags[flags::MASK_STAGE] = 3;
    game.flags[flags::THIRD_CHAPTER_STAGE] = 13;
    game.flags[flags::COFFIN_UNLOCKED] = 1;
    game.input.cursor = 2;
    game.scene.show_object(0x61);
    game.scene.enable_slot(6);
    game.scene.show_object(0x65);
    game.play_sfx(9);
    game.start_item(0x70);
}

fn toggle_drawer(game: &mut Game, object: i32) {
    if drawn(game, object) {
        game.scene.hide_object(object);
        game.play_sfx(8);
    } else {
        game.scene.show_object(object);
        game.play_sfx(9);
    }
}

fn unlock_monster_door(game: &mut Game) {
    if game.flags[flags::CHAPTER] != 4 {
        play_line(game, 0x50D80, 0x50D74);
        return;
    }
    game.flags[DOOR] = 0;
    game.scene.hide_object(0x66);
    game.input.cursor = 2;
    game.scene.show_object(0x6D);
    if game.flags[flags::FOURTH_CHAPTER_STAGE] >= 6 {
        return;
    }
    game.scene.show_object(0x6B);
    game.scene.enable_slot(2);
    game.scene.disable_slot(11);
    play_line(game, 0x50D58, 0x50D4C);
    game.play_sample("SHLOSAUF.VOC");
    game.room.deadlines[MONSTER_PHOTOGRAPH_TIMER] = game.clock.ticks.wrapping_add(20);
}

fn enter_coffin(game: &mut Game) {
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(360);
    game.flags[flags::HYPNOSIS_SEQUENCE] = 0;
    game.room.deadlines[COFFIN_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(100);
    game.scene.hide_object(0x58);
    game.scene.hide_object(0x59);
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    game.scene
        .show_object(if game.actors.player_object_base == 0 {
            0x5F
        } else {
            0x60
        });
}

fn toggle_exit(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flags[DOOR] = 0;
        game.scene.hide_object(0x66);
    } else {
        game.scene.hide_object(0x6D);
        game.scene.hide_object(0x6B);
        game.scene.disable_slot(2);
        game.scene.enable_slot(11);
        game.play_sfx(3);
        game.scene.show_object(0x66);
        game.flags[DOOR] = 1;
    }
}

fn take_imprint(game: &mut Game) {
    if !game.flag(IMPRINT) {
        play_line(game, 0x50F68, 0x50F5C);
    } else if !drawn(game, 0x51) {
        game.play_sfx(1);
        play_line(game, 0x50F44, 0x50F38);
        game.scene.hide_object(0x57);
        game.scene.disable_slot(4);
        game.grab_item(0x37, 1, 0);
        game.flags[IMPRINT] = 2;
    }
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0;
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x66);
        game.flags[DOOR] = 0;
    }
    if take_due(
        &mut game.room.deadlines[MONSTER_PHOTOGRAPH_TIMER],
        game.clock.ticks,
    ) && !game.flag(flags::COFFIN_PHOTOGRAPHED)
    {
        let walk = game.actors.walk[game.scene.location_index()];
        game.scene.hide_object(walk.cur_actor);
        let camera = game.actors.player_object_base + 0x1D;
        game.scene.place_xy(camera, walk.cur_x, walk.cur_y);
        game.scene.frame[crate::num::index(camera)] = 0;
        game.scene.show_object(camera);
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(400);
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(40);
        game.flags[flags::COFFIN_PHOTOGRAPHED] = 1;
        game.play_sfx(6);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x1D);
        game.scene
            .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
        game.scene.show_object(0x50);
        game.room.deadlines[PHOTOGRAPH_RETURN_TIMER] = game.clock.ticks.wrapping_add(150);
    }
    if take_due(
        &mut game.room.deadlines[PHOTOGRAPH_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x50);
    }
    if take_due(
        &mut game.room.deadlines[POTION_REACTION_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x6C);
        game.scene.show_object(0x67);
        game.room.deadlines[POTION_RETURN_TIMER] = game.clock.ticks.wrapping_add(20);
        game.play_sample("SHOT.VOC");
    }
    if take_due(
        &mut game.room.deadlines[POTION_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x67);
        game.scene.disable_slot(2);
        game.scene.show_object(0x68);
        game.scene.show_object(0x6A);
        game.play_sample("ARROW.VOC");
        game.start_item(0x71);
        game.room.viktor_deadline = game.clock.ticks.wrapping_add(20);
    }
    if take_due(&mut game.room.viktor_deadline, game.clock.ticks) {
        game.play_sample("SHOT.VOC");
        for object in [0x68, 0x6A, 0x6D, 0x6B] {
            game.scene.hide_object(object);
        }
        game.scene.disable_slot(2);
        game.scene.enable_slot(11);
    }
    if take_due(
        &mut game.room.deadlines[COFFIN_SEQUENCE_TIMER],
        game.clock.ticks,
    ) {
        coffin_frame(game);
    }
    vanessa_frame(game);
    Ok(())
}

fn coffin_frame(game: &mut Game) {
    match game.flags[flags::HYPNOSIS_SEQUENCE] {
        0 => {
            game.flags[flags::HYPNOSIS_SEQUENCE] = 1;
            game.room.deadlines[COFFIN_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(10);
        }
        1 => {
            game.flags[flags::HYPNOSIS_SEQUENCE] = 2;
            game.room.deadlines[COFFIN_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(35);
            game.scene.frame[if game.actors.player_object_base == 0 {
                FRANK_COFFIN_OBJECT
            } else {
                JENNY_COFFIN_OBJECT
            }] = 0;
        }
        2 => {
            game.room.deadlines[COFFIN_SEQUENCE_TIMER] = game.clock.ticks;
            game.flags[flags::HYPNOSIS_SEQUENCE] = 3;
            game.scene
                .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
            game.scene.show_object(0x58);
            game.scene.show_object(0x59);
            game.scene.hide_object(0x5F);
            game.scene.hide_object(0x60);
        }
        3 => {
            set_colors(game);
            play_line(game, 0x50FC8, 0x50FBC);
            game.flags[flags::HYPNOSIS_SEQUENCE] = 0;
            game.room.deadlines[COFFIN_SEQUENCE_TIMER] = 0;
        }
        _ => {}
    }
}

fn vanessa_frame(game: &mut Game) {
    if game.room.blink_phase == 0 {
        return;
    }
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
    match game.room.blink_phase {
        1 => {
            let actor = game.actors.walk[game.scene.location_index()].cur_actor;
            game.room.blink_phase = 2;
            game.scene.place_xy(actor, 260, 117);
            let location = game.scene.location_index();
            let walk = &mut game.actors.walk[location];
            walk.cur_x = 260;
            walk.cur_y = 117;
            game.scene.hide_object(0x51);
            game.scene.disable_slot(3);
            game.scene.show_object(0x5A);
        }
        2 if (crate::num::signed_word(game.scene.frame[VANESSA_APPROACH_OBJECT])) >= 16 => {
            game.room.blink_phase = 3;
            game.scene.hide_object(0x5A);
            game.scene.frame[VANESSA_PAUSE_OBJECT] = 0;
            game.scene.show_object(0x5B);
        }
        3 if (crate::num::signed_word(game.scene.frame[VANESSA_PAUSE_OBJECT])) >= 17 => {
            game.play_line("", "");
            game.room.blink_phase = 4;
        }
        4 => {
            game.room.blink_phase = 5;
            game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(100);
        }
        // Phase 5 compares the absolute deadline without a zero guard.
        5 if signed_tick_before(game.actors.companion_departure_deadline, game.clock.ticks) => {
            game.actors.companion_departure_deadline = 0;
            game.room.blink_phase = 6;
            game.scene.hide_object(0x5B);
            game.scene.frame[VANESSA_TURN_OBJECT] = 0;
            game.scene.show_object(0x5C);
        }
        6 if (crate::num::signed_word(game.scene.frame[VANESSA_TURN_OBJECT])) >= 10 => {
            game.room.blink_phase = 7;
            game.scene.hide_object(0x5C);
            game.scene.show_object(0x5D);
            game.scene.frame[VANESSA_RETURN_OBJECT] = 0;
        }
        7 if (crate::num::signed_word(game.scene.frame[VANESSA_RETURN_OBJECT])) >= 24 => {
            let location = game.scene.location_index();
            let walk = &mut game.actors.walk[location];
            walk.cur_x = walk.x;
            walk.cur_y = walk.y;
            let (actor, x, y) = (walk.cur_actor, walk.cur_x, walk.cur_y);
            game.scene.place_xy(actor, x, y);
            game.room.blink_phase = 8;
            game.scene.hide_object(0x5D);
            game.scene.show_object(0x51);
            game.scene.enable_slot(3);
            // 0x35F31 clears D[6976C], not the phase byte D[6976D].
            game.actors.idle_step = 0;
            if drawn(game, 0x56) {
                game.flags[IMPRINT] = 1;
                game.scene.hide_object(0x56);
                game.scene.show_object(0x57);
                game.scene.enable_slot(4);
            }
        }
        _ => {}
    }
}

fn drawn(game: &Game, object: i32) -> bool {
    game.scene.objects[game.scene.location_index()][crate::num::index(object)].drawn == 1
}

fn set_colors(game: &mut Game) {
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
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

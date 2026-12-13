//! Location 19: the detectives' office. Handler `0x288F8`, frame `0x2931C`.
//! `D[...]` denotes an unrelocated object-2 operand.

use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::subtitles;
use crate::{Error, Result};

/// `D[6977E]`: Second chapter transition deadline slot.
const SECOND_CHAPTER_TRANSITION_TIMER: usize = 1;

/// `D[69782]`: Companion sequence deadline slot.
const COMPANION_SEQUENCE_TIMER: usize = 2;

/// `D[69786]`: Chapter greeting deadline slot.
const CHAPTER_GREETING_TIMER: usize = 3;

/// `D[6978A]`: Board entry deadline slot.
const BOARD_ENTRY_TIMER: usize = 4;

/// `D[6978E]`: Pig reply deadline slot.
const PIG_REPLY_TIMER: usize = 5;

/// `D[69792]`: Final greeting deadline slot.
const FINAL_GREETING_TIMER: usize = 6;

/// `D[69796]`: Final reply deadline slot.
const FINAL_REPLY_TIMER: usize = 7;

/// `D[6979A]`: Final board launch deadline slot.
const FINAL_BOARD_LAUNCH_TIMER: usize = 8;

/// `0x288F8`: exit gate object slot `0x50`.
const EXIT_GATE_OBJECT: usize = 0x50;

/// `D[68F28]`: Second chapter stage state used by loc19.
const SECOND_CHAPTER_STAGE: usize = 0x58;

/// `D[68F29]`: Door state used by loc19.
const DOOR: usize = 0x59;

/// `D[68FA9]`: Fourth chapter greeted state used by loc19.
const FOURTH_CHAPTER_GREETED: usize = 0xD9;

/// `D[68FAA]`: Final greeted state used by loc19.
const FINAL_GREETED: usize = 0xDA;

/// `D[69138]`: Room-19 reward latch after the first suspect is solved.
const FIRST_SUSPECT_REWARDED: usize = 0x268;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        return enter(game);
    }
    // D[3663C] is the -1 sentinel, so this room has no object busy list.
    if game.room_busy(19) {
        return Ok(());
    }
    set_text_color(game);
    match (slot, cursor) {
        (0, 5) => {
            if game.flags[flags::FOURTH_CHAPTER_STAGE] == 10
                && game.flags[flags::FOURTH_SHOW_STAGE] == 3
            {
                game.room.rental.blink_deadline = game.clock.ticks.wrapping_add(30);
                start_scene(game, 0x22C)?;
            }
        }
        (1, 5) => game.play_line("SP397.VOC", &game.data.text(0x9D90C)),
        (2..=10, 5) => game.default_talk(),
        (0, 7) => game.play_line("SP396.VOC", &game.data.text(0x9D8E0)),
        (1, 7) => game.play_line("SP398.VOC", &game.data.text(0x9D928)),
        (2, 7) => game.play_line("SP399.VOC", &game.data.text(0x9D94C)),
        (3, 7) => game.play_line("SP400.VOC", &game.data.text(0x9D96C)),
        (4, 7) => game.play_line("SP401.VOC", &game.data.text(0x9D988)),
        (5, 7) => game.play_line("SP403.VOC", &game.data.text(0x9D9F0)),
        (6, 7) => game.play_line("SP404.VOC", &game.data.text(0x9DA1C)),
        (7, 7) => game.play_line("SP405.VOC", &game.data.text(0x9DA48)),
        (8, 7) => game.play_line("SP406.VOC", &game.data.text(0x9DA70)),
        (9, 7) => game.play_line("SP408.VOC", &game.data.text(0x9DAE0)),
        (10, 7) => game.play_line("SP409.VOC", &game.data.text(0x9DB04)),
        (0..=3 | 5 | 6 | 10, 6) => game.default_use(),
        (4, 6) => collect_video(game),
        (7, 4) if game.flag(DOOR) => game.walk_to(9, 1),
        (7, 6) => toggle_door(game),
        (8, 6) => {
            if game.flags[flags::PIG_COUNT] < 5 {
                game.play_line("SP407.VOC", &game.data.text(0x9DAB0));
            } else if final_board_ready(game) {
                return game.start_final_board();
            } else {
                return enter_board(game);
            }
        }
        (9, 6) => {
            if game.scene.objects[game.scene.location_index()][EXIT_GATE_OBJECT].drawn == 1 {
                game.scene.hide_object(0x50);
                game.play_sfx(2);
            } else {
                game.scene.show_object(0x50);
                game.play_sfx(3);
            }
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) -> Result<()> {
    for object in 0x48..=0x4E {
        game.scene.hide_object(object);
    }
    game.scene.hide_object(0x11);
    game.scene.hide_object(0x35);
    game.scene.disable_slot(0);
    game.scene.disable_slot(1);
    // 0x289E2 increments before storing through drawn-base minus four.
    for object in 0x52..=0x5F {
        game.scene.hide_object(object);
    }
    let mut walk_in = true;
    match game.flags[flags::CHAPTER] {
        1 if game.flags[flags::PIG_COUNT] == 3 => {
            game.play_line("SP177.VOC", &game.data.text(0x9D89C));
            game.flags[flags::PIG_COUNT] = 4;
            game.flags[flags::NARROW_DIALOGUE] = 1; // D[68F82]
            game.room.deadlines[PIG_REPLY_TIMER] = game.clock.ticks.wrapping_add(70);
        }
        2 if game.flags[SECOND_CHAPTER_STAGE] == 1 => {
            for offset in [2, 9] {
                game.scene
                    .place_xy(game.actors.other_player_object_base + offset, 63, 66);
            }
            game.scene
                .show_object(game.actors.other_player_object_base + 2);
            game.flags[SECOND_CHAPTER_STAGE] = 2;
            game.room.deadlines[COMPANION_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(30);
        }
        3 if game.flags[flags::THIRD_CHAPTER_STAGE] == 0 => {
            game.flags[flags::THIRD_CHAPTER_STAGE] = 1;
            game.scene.hide_object(2);
            game.scene.hide_object(0x26);
            game.scene.show_object(0x58);
            game.scene.enable_slot(1);
            game.scene.show_object(0x59);
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x5B
                } else {
                    0x5A
                });
            game.room.deadlines[CHAPTER_GREETING_TIMER] = game.clock.ticks.wrapping_add(40);
        }
        4 => enter_fourth_chapter(game),
        5 => walk_in = enter_fifth_chapter(game),
        _ => {}
    }
    match game.flags[flags::COMPANION_STAGE] {
        12 => {
            for object in [0x11, 0x35, 0x55, 0x54] {
                game.scene.hide_object(object);
            }
            // 0x28E04 jumps directly to walk-in regardless of the local flag.
            game.walk_in();
        }
        0x3A => {
            start_scene(game, 0x31)?;
            place_both_heads(game);
            for object in [1, 0x25, 0x55, 0x54] {
                game.scene.show_object(object);
            }
            game.flags[flags::COMPANION_STAGE] = 10;
        }
        _ if walk_in => game.walk_in(),
        _ => {}
    }
    game.play_location_music(); // `0x28E9F` / `0x28EB5`.
    Ok(())
}

fn enter_fourth_chapter(game: &mut Game) {
    if game.flags[flags::FOURTH_CHAPTER_STAGE] == 0 {
        game.flags[flags::FOURTH_CHAPTER_STAGE] = 1;
        game.room.deadlines[CHAPTER_GREETING_TIMER] = game.clock.ticks.wrapping_add(40);
    } else {
        game.scene
            .hide_object(if game.actors.player_object_base == 0 {
                0x26
            } else {
                2
            });
    }
    if game.flags[flags::FOURTH_CHAPTER_STAGE] == 10 && game.flags[flags::FOURTH_SHOW_STAGE] == 3 {
        game.scene.show_object(0x55);
        game.scene.show_object(0x54);
        game.scene.enable_slot(0);
        if !game.flag(FOURTH_CHAPTER_GREETED) {
            game.flag_set(FOURTH_CHAPTER_GREETED, true);
            game.room.room_transition_deadline = game.clock.ticks.wrapping_add(40);
        }
    }
}

fn enter_fifth_chapter(game: &mut Game) -> bool {
    if game.flags[flags::FIFTH_CHAPTER_STAGE] == 0 {
        game.scene.show_object(0x51);
        game.scene.enable_slot(4);
        game.flags[flags::FIFTH_CHAPTER_STAGE] = 1;
        set_text_color(game);
        game.room.deadlines[CHAPTER_GREETING_TIMER] = game.clock.ticks.wrapping_add(30);
        game.scene
            .hide_object(if game.actors.player_object_base == 0 {
                0x26
            } else {
                2
            });
    }
    if !final_board_ready(game) {
        return true;
    }
    place_both_heads(game);
    game.scene
        .show_object(game.actors.other_player_object_base + 1);
    let location = game.scene.location_index();
    game.actors.walk[location].cur_actor = game.actors.player_object_base + 1;
    let (x, y) = if game.actors.player_object_base == 0 {
        (143, 75)
    } else {
        (119, 64)
    };
    game.actors.walk[location].cur_x = x;
    game.actors.walk[location].cur_y = y;
    game.scene.show_object(game.actors.player_object_base + 1);
    game.actors.walk_deadline = 0;
    game.actors.walk_destination = None;
    if !game.flag(FINAL_GREETED) {
        game.scene.show_object(0x55);
        game.scene.show_object(0x54);
        game.flag_set(FINAL_GREETED, true);
        game.room.deadlines[FINAL_GREETING_TIMER] = game.clock.ticks.wrapping_add(40);
    } else {
        game.walk_within(x, y);
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
    }
    false
}

fn place_both_heads(game: &mut Game) {
    for object in [0x25, 0x2C] {
        game.scene.place_xy(object, 119, 64);
    }
    for object in [8, 1] {
        game.scene.place_xy(object, 143, 75);
    }
}

fn final_board_ready(game: &Game) -> bool {
    game.flags[flags::FINAL_PROGRESS] == 1
        && game.flags[flags::FIFTH_CHAPTER_STAGE] == 7
        && game.flag(flags::BOARD_READY)
}

fn collect_video(game: &mut Game) {
    game.play_sfx(1);
    game.flags[flags::FIFTH_CHAPTER_STAGE] = game.flags[flags::FIFTH_CHAPTER_STAGE].max(2);
    game.scene.hide_object(0x51);
    game.scene.disable_slot(4);
    let walk = game.actors.walk[game.scene.location_index()];
    game.grab_item_at(0x3B, 2, 0, walk.cur_x, walk.cur_y);
    game.play_line("SP402.VOC", &game.data.text(0x9D9B8));
}

fn toggle_door(game: &mut Game) {
    if game.flag(DOOR) {
        game.play_sfx(2);
        game.flag_set(DOOR, false);
        game.scene.hide_object(0x60);
    } else {
        game.play_sfx(3);
        game.scene.show_object(0x60);
        game.flag_set(DOOR, true);
    }
}

fn enter_board(game: &mut Game) -> Result<()> {
    // 0x29248 / 0x29606 sample current mouse state, already held by Game.
    // Neither call dispatches input or fades; 0x11FA0 owns the room transition.
    game.enter_location(47)
}

fn start_scene(game: &mut Game, scene: u32) -> Result<()> {
    if dialogue::item_setup(scene).is_none()
        || dialogue::dialogue_def(scene, game.actors.player_object_base).is_none()
    {
        return Err(Error::missing(format!(
            "room-19 scene {scene:#x} (0x13E78)"
        )));
    }
    game.start_item(scene);
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    // Keep this order: each early return prevents later deadlines firing.
    if take_due(
        &mut game.room.deadlines[FINAL_BOARD_LAUNCH_TIMER],
        game.clock.ticks,
    ) {
        return game.start_final_board();
    }
    if take_due(&mut game.room.rental.blink_deadline, game.clock.ticks) {
        return game.start_child(ChildLaunch::Ladder, ChildReturn::OfficeLadder);
    }
    frame_after_ladder(game)
}

/// `0x2938D`: zero alone enters chapter5; nonzero resumes the frame tail.
pub(crate) fn complete_ladder(game: &mut Game, result: i32) -> Result<()> {
    if result == 0 {
        game.play_sfx(4);
        game.flags[flags::MAILBOX_INITIALIZED] = 0;
        game.start_chapter_transition(5, 19)
    } else {
        frame_after_ladder(game)
    }
}

/// `0x293B6`: do not repeat the already-consumed board/ladder deadlines.
fn frame_after_ladder(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.room_transition_deadline, game.clock.ticks) {
        game.room.rental.blink_deadline = game.clock.ticks.wrapping_add(30);
        start_scene(game, 0x22B)?;
    }
    if game.flags[flags::CHAPTER] == 1
        && game.flags[flags::FIRST_SUSPECT_SOLVED] == 1
        && game.flags[FIRST_SUSPECT_REWARDED] == 0
    {
        game.play_sfx(0);
        for cursor in [0x2A, 0x4E, 0x53] {
            game.items.cursors[cursor] = 0;
            game.input.cursor = 0;
        }
        game.flags[SECOND_CHAPTER_STAGE] = 1;
        game.room.deadlines[SECOND_CHAPTER_TRANSITION_TIMER] = game.clock.ticks.wrapping_add(20);
        game.flags[FIRST_SUSPECT_REWARDED] = 1;
        start_scene(game, 0x34)?;
    }
    if take_due(
        &mut game.room.deadlines[FINAL_REPLY_TIMER],
        game.clock.ticks,
    ) {
        start_scene(game, 0x22D)?;
        game.room.deadlines[FINAL_BOARD_LAUNCH_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[FINAL_GREETING_TIMER],
        game.clock.ticks,
    ) {
        let location = game.scene.location_index();
        game.scene.hide_object(game.actors.walk[location].cur_actor);
        let actor = game.actors.walk[location].actor;
        game.actors.walk[location].cur_actor = actor;
        game.scene.show_object(actor);
        start_scene(game, 0x20)?;
        game.room.deadlines[FINAL_REPLY_TIMER] = game.clock.ticks.wrapping_add(20);
    }
    if take_due(
        &mut game.room.deadlines[SECOND_CHAPTER_TRANSITION_TIMER],
        game.clock.ticks,
    ) {
        game.flags[flags::BANK_DOOR_OPEN] = 0; // D[68EF9]
        return game.start_chapter_transition(2, 19);
    }
    if take_due(&mut game.room.deadlines[PIG_REPLY_TIMER], game.clock.ticks) {
        game.room.deadlines[BOARD_ENTRY_TIMER] = game.clock.ticks.wrapping_add(20);
        game.set_scheduled_scene(1); // D[68F84]
        start_scene(game, 0x93)?;
    }
    if take_due(
        &mut game.room.deadlines[BOARD_ENTRY_TIMER],
        game.clock.ticks,
    ) {
        return enter_board(game);
    }
    if take_due(&mut game.room.viktor_deadline, game.clock.ticks) {
        game.walk_to(9, 1);
        return Ok(());
    }
    if take_due(
        &mut game.room.deadlines[CHAPTER_GREETING_TIMER],
        game.clock.ticks,
    ) {
        match game.flags[flags::CHAPTER] {
            3 => start_scene(game, 0x36)?,
            5 => {
                if game.actors.player_object_base == 0 {
                    game.play_line("SP394.VOC", &game.data.text(0x9DB24));
                } else {
                    game.play_line("SP395.VOC", &game.data.text(0x9DB5C));
                }
            }
            _ => {
                game.room.viktor_deadline = game.clock.ticks.wrapping_add(20);
                start_scene(game, 0x37)?;
            }
        }
    }
    if take_due(
        &mut game.room.deadlines[COMPANION_SEQUENCE_TIMER],
        game.clock.ticks,
    ) {
        game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(20);
        start_scene(game, 0x35)?;
    }
    if take_due(
        &mut game.actors.companion_departure_deadline,
        game.clock.ticks,
    ) {
        game.scene
            .hide_object(game.actors.other_player_object_base + 2);
        game.scene
            .place_xy(game.actors.other_player_object_base + 0x11, 63, 66);
        game.scene
            .show_object(game.actors.other_player_object_base + 0x11);
        play_companion_sample(game);
    }
    companion_sequence(game)
}

fn companion_sequence(game: &mut Game) -> Result<()> {
    let location = game.scene.location_index();
    match game.flags[flags::COMPANION_STAGE] {
        10 => {
            let actor = game.actors.walk[location].actor;
            game.actors.walk[location].cur_actor = actor;
            game.flags[flags::COMPANION_STAGE] = 11;
            game.scene.show_object(actor);
            start_scene(game, 0x32)?;
        }
        11 => {
            let companion = game.actors.other_player_object_base + 0x11;
            if game.actors.player_object_base == 0 {
                game.actors.walk[location].cur_x = 143;
                game.actors.walk[location].cur_y = 75;
                game.scene.place_xy(companion, 119, 64);
                if game.flags[flags::SPEECH_MODE] == 0 {
                    play_companion_sample(game);
                }
                game.scene.hide_object(0x2C);
                game.scene.hide_object(0x25);
                game.actors.walk[location].cur_actor = 1;
            } else {
                game.actors.walk[location].cur_x = 119;
                game.actors.walk[location].cur_y = 64;
                game.scene.place_xy(companion, 143, 75);
                if game.flags[flags::SPEECH_MODE] == 0 {
                    play_companion_sample(game);
                }
                game.scene.hide_object(8);
                game.scene.hide_object(1);
                game.actors.walk[location].cur_actor = 0x25;
            }
            game.scene.frame[crate::num::index(companion)] = 0;
            game.scene.show_object(companion);
            let walk = game.actors.walk[location];
            game.walk_within(walk.cur_x, walk.cur_y);
            game.flags[flags::COMPANION_STAGE] = 12;
            start_scene(game, 0x33)?;
            game.scene.enable_slot(0);
        }
        12 => {
            game.flags[flags::COMPANION_STAGE] = 13;
            game.scene.hide_object(0x52);
            game.scene.hide_object(0x53);
            game.scene.show_object(0x54);
            game.scene.show_object(0x55);
            game.walk_to(9, 1);
        }
        _ => {}
    }
    Ok(())
}

fn play_companion_sample(game: &Game) {
    game.play_sample(if game.actors.player_object_base == 0 {
        "JENNY.VOC"
    } else {
        "FRANK.VOC"
    });
}

fn set_text_color(game: &mut Game) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
}

fn take_due(deadline: &mut u32, ticks: u32) -> bool {
    // CMP/JGE compares signed dwords; equality does not fire the timer.
    if *deadline != 0 && (crate::num::signed_dword(*deadline)) < crate::num::signed_dword(ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

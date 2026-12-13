//! Circus ring: entry/click `0x234E4`, frame `0x244D8`.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Show sequence deadline slot.
const SHOW_SEQUENCE_TIMER: usize = 1;

/// `D[69782]`: Arrival photograph deadline slot.
const ARRIVAL_PHOTOGRAPH_TIMER: usize = 2;

/// `D[6978E]`: Ring idle deadline slot.
const RING_IDLE_TIMER: usize = 5;

/// `D[69796]`: Finale deadline slot.
const FINALE_TIMER: usize = 7;

/// `0x234E4`: ring idle object slot `0x57`.
const RING_IDLE_OBJECT: usize = 0x57;

/// `0x234E4`: show introduction object slot `0x59`.
const SHOW_INTRODUCTION_OBJECT: usize = 0x59;

/// `0x234E4`: first show repeat object slot `0x5F`.
const FIRST_SHOW_REPEAT_OBJECT: usize = 0x5F;

/// `0x234E4`: first show second pose object slot `0x60`.
const FIRST_SHOW_SECOND_POSE_OBJECT: usize = 0x60;

/// `0x234E4`: first show third pose object slot `0x61`.
const FIRST_SHOW_THIRD_POSE_OBJECT: usize = 0x61;

/// `0x234E4`: first show fourth pose object slot `0x62`.
const FIRST_SHOW_FOURTH_POSE_OBJECT: usize = 0x62;

/// `D[68F6A]`: First show state used by loc13.
const FIRST_SHOW: usize = 0x9A;

/// `D[68F6B]`: Second show state used by loc13.
const SECOND_SHOW: usize = 0x9B;

enum SequenceProgress {
    Continue,
    Waiting,
}

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    // Runtime list for handler 13; helper 0x17BC8.
    if game.room_busy(13) || game.flag(flags::SHOW_LOCK) {
        return Ok(());
    }
    set_colors(game);
    match (slot, cursor) {
        (0..=5, 7) => {
            let (text, voice) = [
                (0x4C2BC, 0x4C2B0),
                (0x4C2D4, 0x4C2C8),
                (0x4C300, 0x4C2F4),
                (0x4C320, 0x4C314),
                (0x4C348, 0x4C33C),
                (0x4C374, 0x4C368),
            ][crate::num::index(slot)];
            play_line(game, text, voice);
        }
        (1, 5) => game.start_item(0x18),
        (0 | 2..=5, 5) => game.default_talk(),
        (1, 4) | (0..=3 | 5, 6) => game.default_use(),
        (3, 4) => {
            game.scene.hide_object(0x50);
            game.walk_to(12, 1);
        }
        (4, 4) => {
            if drawn(game, 0x6D) {
                game.scene.hide_object(0x50);
                game.walk_to(14, 1);
            } else {
                play_line(game, 0x4C0D8, 0x4C0CC);
            }
        }
        (4, 6) => {
            game.play_sfx(0x11);
            if drawn(game, 0x6D) {
                game.scene.hide_object(0x6D);
            } else {
                game.scene.show_object(0x6D);
            }
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    let location = game.scene.location_index();
    for object in &mut game.scene.objects[location] {
        object.drawn = 0;
    }
    for slot in 0..=2 {
        game.scene.disable_slot(slot);
    }
    let early_return = match game.flags[flags::CHAPTER] {
        1 => game.flags[flags::FIRST_CHAPTER_STAGE] == 10 && game.flags[FIRST_SHOW] != 13,
        2 => game.flags[flags::SECOND_CHAPTER_STAGE] == 9,
        3 => {
            game.flags[flags::THIRD_CHAPTER_STAGE] == 16
                && game.flags[flags::MASK_STAGE] == 4
                && (game.flags[flags::THIRD_SHOW_STAGE] <= 1 || game.flag(flags::SHOW_LOCK))
        }
        4 => {
            game.flags[flags::FOURTH_CHAPTER_STAGE] == 10
                && game.flags[flags::FOURTH_SHOW_STAGE] != 3
        }
        5 if game.flag(flags::FINAL_READY) => {
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x6A
                } else {
                    0x6B
                });
            game.scene.show_object(0x6C);
            game.flag_set(flags::SHOW_LOCK, true);
            let walk = game.actors.walk[location];
            game.actors.walk[location].cur_actor = walk.actor;
            game.scene.place_xy(walk.actor, walk.x, walk.y);
            game.scene.show_object(walk.actor);
            return;
        }
        _ => false,
    };
    if early_return {
        game.scene.hide_object(game.actors.walk[location].cur_actor);
        return;
    }
    if game.flags[flags::CHAPTER] == 1 {
        game.scene.enable_slot(0);
        game.scene.show_object(0x51);
        game.scene.enable_slot(1);
        game.scene.show_object(0x57);
        game.room.blink_phase = 0;
        game.room.deadlines[RING_IDLE_TIMER] = game.clock.ticks.wrapping_add(80);
        if !game.flag(flags::RING_ARRIVAL_SEEN) {
            game.room.deadlines[ARRIVAL_PHOTOGRAPH_TIMER] = game.clock.ticks.wrapping_add(50);
        }
        if !game.flag(flags::COMPANION_STAGE) && game.flags[flags::RING_VISIT_STAGE] < 3 {
            game.flags[flags::RING_VISIT_STAGE] = 2;
            let actor = if game.actors.player_object_base == 0 {
                0x26
            } else {
                2
            };
            game.scene.place_xy(actor, 70, 85);
            game.scene.show_object(actor);
        } else {
            game.scene.hide_object(0x26);
            game.scene.hide_object(2);
        }
    }
    game.play_location_music(); // 0x237CC, before the walk-in call.
    game.walk_in();
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    let progress = match game.flags[flags::CHAPTER] {
        1 if game.flags[flags::FIRST_CHAPTER_STAGE] == 10 && game.flags[FIRST_SHOW] != 13 => {
            prepare_show(game);
            chapter_one(game)?
        }
        2 if game.flags[flags::SECOND_CHAPTER_STAGE] == 9 && game.flags[SECOND_SHOW] != 8 => {
            prepare_show(game);
            chapter_two(game)?
        }
        3 if game.flags[flags::THIRD_CHAPTER_STAGE] == 16 && game.flags[flags::MASK_STAGE] == 4 => {
            if game.flags[flags::THIRD_SHOW_STAGE] == 8 {
                game.items.cursors[items::RUBBER_MASK] = 0; // `0x24616`: D[69801].
                game.input.cursor = 0;
                return game.start_chapter_transition(4, 11);
            }
            if game.flags[flags::THIRD_SHOW_STAGE] > 1 && !game.flag(flags::SHOW_LOCK) {
                return Ok(()); // 0x245D6 skips the common timer tail.
            }
            prepare_show(game);
            chapter_three(game)?
        }
        4 if game.flags[flags::FOURTH_CHAPTER_STAGE] == 10 => {
            if game.flags[flags::FOURTH_SHOW_STAGE] == 3 {
                return Ok(()); // 0x24650 also skips the common timer tail.
            }
            prepare_show(game);
            chapter_four(game)?
        }
        5 if game.flag(flags::FINAL_READY) && game.room.deadlines[FINALE_TIMER] == 0 => {
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
            game.room.deadlines[FINALE_TIMER] = game.clock.ticks.wrapping_add(60);
            play_line(game, 0x4C468, 0x4C45C);
            SequenceProgress::Continue
        }
        _ => SequenceProgress::Continue,
    };
    if matches!(progress, SequenceProgress::Waiting) {
        return Ok(());
    }
    frame_after_sequence(game)
}

fn prepare_show(game: &mut Game) {
    game.scene
        .hide_object(game.actors.walk[game.scene.location_index()].cur_actor);
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
}

/// `0x246A7`: resume the caller after a sequence or blocking return.
pub(crate) fn frame_after_sequence(game: &mut Game) -> Result<()> {
    if take_due(&mut game.room.deadlines[FINALE_TIMER], game.clock.ticks) {
        return game.start_ending(
            crate::ending::Kind::Finale,
            Continuation::LocationThirteenAfterFinale,
        );
    }
    if take_due(
        &mut game.room.deadlines[ARRIVAL_PHOTOGRAPH_TIMER],
        game.clock.ticks,
    ) {
        game.actors.idle_deadline = game.clock.ticks.wrapping_add(150);
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(50);
        game.flag_set(flags::RING_ARRIVAL_SEEN, true);
        let walk = game.actors.walk[game.scene.location_index()];
        game.scene.hide_object(walk.cur_actor);
        let actor = game.actors.player_object_base + 0x1E;
        game.scene.frame[crate::num::index(actor)] = 0;
        game.scene.place_xy(actor, walk.cur_x, walk.cur_y);
        game.scene.show_object(actor);
        game.play_sfx(6);
    }
    if take_due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.scene
            .hide_object(game.actors.player_object_base + 0x1E);
        let location = game.scene.location_index();
        let actor = game.actors.walk[location].actor;
        game.actors.walk[location].cur_actor = actor;
        game.scene.show_object(actor);
        game.scene.show_object(0x50);
        game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(150);
    }
    if take_due(
        &mut game.room.deadlines[SHOW_SEQUENCE_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x50);
    }
    if take_due(&mut game.room.deadlines[RING_IDLE_TIMER], game.clock.ticks) {
        if game.room.blink_phase == 0 {
            game.scene.frame[RING_IDLE_OBJECT] = 0;
            game.room.blink_phase = 1;
            game.room.deadlines[RING_IDLE_TIMER] = game.clock.ticks.wrapping_add(8);
        } else {
            game.play_sfx(0x12);
            game.room.blink_phase = 0;
            game.room.deadlines[RING_IDLE_TIMER] = game.clock.ticks.wrapping_add(70);
        }
    }
    Ok(())
}

fn begin_show(game: &mut Game, state: usize, text: u32) {
    game.flag_set(flags::SHOW_LOCK, true);
    play_line(game, text, 0x4C380);
    game.scene.show_object(0x6D);
    game.scene.frame[SHOW_INTRODUCTION_OBJECT] = 0;
    game.scene.show_object(0x59);
    game.play_sfx(0x0A);
    game.flags[state] = 1;
}

fn introduce_show(game: &mut Game, state: usize, scene: u32) {
    if (crate::num::signed_word(game.scene.frame[SHOW_INTRODUCTION_OBJECT])) >= 21 {
        game.flags[state] = 2;
        game.start_item(scene);
    }
}

fn chapter_one(game: &mut Game) -> Result<SequenceProgress> {
    set_colors(game);
    match game.flags[FIRST_SHOW] {
        0 => begin_show(game, FIRST_SHOW, 0x4C38C),
        1 => introduce_show(game, FIRST_SHOW, 0x19),
        2 => {
            game.fade_out_then(Continuation::LocationThirteenChapterOneAfterFadeOut);
            return Ok(SequenceProgress::Waiting);
        }
        3 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.play_sfx(0x10);
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(30);
            game.flags[FIRST_SHOW] = 4;
            game.fade_in_then(Continuation::LocationThirteenAfterSequence);
            return Ok(SequenceProgress::Waiting);
        }
        4 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.start_item(0x1A);
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(20);
            game.flags[FIRST_SHOW] = 5;
        }
        5 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            play_line(game, 0x4C3C0, 0x4C3B4);
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = 0;
            game.play_sfx(4);
            game.scene.hide_object(0x65);
            game.scene.show_object(0x64);
            game.scene.hide_object(0x5E);
            game.scene.frame[FIRST_SHOW_REPEAT_OBJECT] = 0;
            game.scene.show_object(0x5F);
            game.flags[FIRST_SHOW] = 6;
        }
        6 if (crate::num::signed_word(game.scene.frame[FIRST_SHOW_REPEAT_OBJECT])) >= 19 => {
            game.scene.hide_object(0x5F);
            game.scene.frame[FIRST_SHOW_SECOND_POSE_OBJECT] = 0;
            game.scene.show_object(0x60);
            game.scene.show_object(0x5E);
            game.play_sample("DAMAGE2.VOC");
            game.flags[FIRST_SHOW] = 7;
        }
        7 if (crate::num::signed_word(game.scene.frame[FIRST_SHOW_SECOND_POSE_OBJECT])) >= 10 => {
            play_line(game, 0x4C3C0, 0x4C3B4);
            game.scene.hide_object(0x5E);
            game.scene.hide_object(0x60);
            game.scene.frame[FIRST_SHOW_REPEAT_OBJECT] = 0;
            game.scene.show_object(0x5F);
            game.flags[FIRST_SHOW] = 8;
        }
        8 if (crate::num::signed_word(game.scene.frame[FIRST_SHOW_REPEAT_OBJECT])) >= 19 => {
            game.scene.hide_object(0x5F);
            game.scene.frame[FIRST_SHOW_THIRD_POSE_OBJECT] = 0;
            game.scene.show_object(0x61);
            game.play_sample("UPDOWN2.VOC");
            game.flags[FIRST_SHOW] = 9;
        }
        9 if (crate::num::signed_word(game.scene.frame[FIRST_SHOW_THIRD_POSE_OBJECT])) >= 28 => {
            play_line(game, 0x4C3C0, 0x4C3B4);
            game.scene.show_object(0x5E);
            game.scene.hide_object(0x5E); // Literal 0x23E8C, not object0x61.
            game.scene.frame[FIRST_SHOW_REPEAT_OBJECT] = 0;
            game.scene.show_object(0x5F);
            game.flags[FIRST_SHOW] = 10;
        }
        10 if (crate::num::signed_word(game.scene.frame[FIRST_SHOW_REPEAT_OBJECT])) >= 19 => {
            game.scene.hide_object(0x61);
            game.scene.hide_object(0x5F);
            game.scene.frame[FIRST_SHOW_FOURTH_POSE_OBJECT] = 0;
            game.scene.show_object(0x62);
            game.play_sample("BANG.VOC");
            game.flags[FIRST_SHOW] = 11;
        }
        11 if (crate::num::signed_word(game.scene.frame[FIRST_SHOW_FOURTH_POSE_OBJECT])) >= 9 => {
            game.play_narration_sample("SP817.VOC");
            game.start_modal_page_then(3, Continuation::LocationThirteenAfterPageThree)?;
            return Ok(SequenceProgress::Waiting);
        }
        12 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = 0;
            game.flags[FIRST_SHOW] = 13;
            game.flags[flags::SHOPKEEPER_STAGE] = 5; // D[68F01]
            game.flags[flags::PIG_STAGE] = 6; // D[68F35]
            let actor = game.actors.player_object_base + 1;
            let location = game.scene.location_index();
            let walk = &mut game.actors.walk[location];
            walk.cur_actor = actor;
            walk.cur_x = 45;
            walk.cur_y = 90;
            game.scene.place_xy(actor, 45, 90);
            game.place_player_parts(45, 90);
            game.scene.show_object(actor);
            game.start_item(0x1B);
            game.flag_set(flags::SHOW_LOCK, false);
        }
        _ => {}
    }
    Ok(SequenceProgress::Continue)
}

/// `0x23B22`: continue only after the original fade-out returns.
pub(crate) fn chapter_one_after_fade_out(game: &mut Game) -> Result<()> {
    game.play_sfx(4);
    game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(30);
    game.flags[FIRST_SHOW] = 3;
    for object in [0x59, 0x5A, 0x5B, 0] {
        game.scene.hide_object(object);
    }
    for object in [0x69, 0x5C, 0x5D, 0x65, 0x5E, 0x63] {
        game.scene.show_object(object);
    }
    frame_after_sequence(game)
}

/// `0x23F63`: page 4 makes a separate call from page 3.
pub(crate) fn after_page_three(game: &mut Game) -> Result<()> {
    game.start_modal_page_then(4, Continuation::LocationThirteenAfterPageFour)
}

/// `0x23F6D`: state11 completes after both modal pages return.
pub(crate) fn after_page_four(game: &mut Game) -> Result<()> {
    for object in [0x62, 0x64, 0x65, 0x66] {
        game.scene.hide_object(object);
    }
    game.scene.show_object(0x68);
    game.scene.show_object(0x67);
    game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(10);
    game.flags[FIRST_SHOW] = 12;
    frame_after_sequence(game)
}

fn chapter_two(game: &mut Game) -> Result<SequenceProgress> {
    match game.flags[SECOND_SHOW] {
        0 => begin_show(game, SECOND_SHOW, 0x4C3E4),
        1 => introduce_show(game, SECOND_SHOW, 0x1C),
        2 => {
            game.fade_out_then(Continuation::LocationThirteenChapterTwoAfterFadeOut);
            return Ok(SequenceProgress::Waiting);
        }
        3 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.scene.show_object(0x51);
            game.scene.show_object(0x57);
            game.play_sfx(0x10);
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(8);
            game.flags[SECOND_SHOW] = 4;
            game.fade_in_then(Continuation::LocationThirteenAfterSequence);
            return Ok(SequenceProgress::Waiting);
        }
        4 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.play_sfx(0x12);
            game.play_sample("FFFT2.VOC");
            game.scene.frame[RING_IDLE_OBJECT] = 0;
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(50);
            game.flags[SECOND_SHOW] = 5;
        }
        5 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.play_sfx(0x12);
            game.scene.frame[RING_IDLE_OBJECT] = 0;
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(30);
            game.flags[SECOND_SHOW] = 6;
        }
        6 if signed_tick_before(game.room.deadlines[SHOW_SEQUENCE_TIMER], game.clock.ticks) => {
            game.scene.hide_object(0x57);
            game.room.deadlines[SHOW_SEQUENCE_TIMER] = 0;
            game.flags[SECOND_SHOW] = 7;
            game.start_item(0x1D);
        }
        7 => {
            game.flags[SECOND_SHOW] = 8;
            game.flags[flags::CLOWN_STAGE] = 1; // D[68EF6]
            game.flags[flags::SECOND_CHAPTER_STAGE] = 10;
            game.flag_set(flags::SHOW_LOCK, false);
            // 0x242CE only samples INT33 state, already owned by the game's
            // input.
            game.enter_location_then(26, Continuation::LocationThirteenAfterSequence)?;
            return Ok(SequenceProgress::Waiting);
        }
        _ => {}
    }
    Ok(SequenceProgress::Continue)
}

/// `0x24128`: the timer starts from the post-fade clock, not its start.
pub(crate) fn chapter_two_after_fade_out(game: &mut Game) -> Result<()> {
    game.play_sfx(4);
    game.room.deadlines[SHOW_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(30);
    game.flags[SECOND_SHOW] = 3;
    game.scene.hide_object(0x59);
    frame_after_sequence(game)
}

fn chapter_three(game: &mut Game) -> Result<SequenceProgress> {
    match game.flags[flags::THIRD_SHOW_STAGE] {
        0 => begin_show(game, flags::THIRD_SHOW_STAGE, 0x4C40C),
        1 => introduce_show(game, flags::THIRD_SHOW_STAGE, 0x1E),
        2 => {
            game.play_sfx(4);
            game.flags[flags::THIRD_SHOW_STAGE] = 3;
            // 0x24398 samples current mouse state without dispatching a click.
            game.enter_location_then(14, Continuation::LocationThirteenAfterSequence)?;
            return Ok(SequenceProgress::Waiting);
        }
        5 => {
            game.start_child(ChildLaunch::MemoryHard, ChildReturn::ArenaMemory)?;
            return Ok(SequenceProgress::Waiting);
        }
        // Raw table0x242E4 maps both states3 and4 directly to0x243EE.
        _ => {}
    }
    Ok(SequenceProgress::Continue)
}

fn chapter_four(game: &mut Game) -> Result<SequenceProgress> {
    match game.flags[flags::FOURTH_SHOW_STAGE] {
        0 => begin_show(game, flags::FOURTH_SHOW_STAGE, 0x4C434),
        1 => introduce_show(game, flags::FOURTH_SHOW_STAGE, 0x1F),
        2 => {
            game.scene.hide_object(0x59);
            game.flags[flags::SHOW_LOCK] = 0;
            game.play_sfx(4);
            game.start_ending(
                crate::ending::Kind::Room44,
                Continuation::LocationThirteenAfterRoom44,
            )?;
            return Ok(SequenceProgress::Waiting);
        }
        _ => {}
    }
    Ok(SequenceProgress::Continue)
}

/// `0x246D9`: the final helper has returned through room13. Both pages
/// suspend this caller; their tail enters room21 without the common timers.
pub(crate) fn after_finale(game: &mut Game) -> Result<()> {
    let voice = game.data.exe.data_disp_string(0x4C48C)?;
    game.play_narration_sample(&voice);
    game.start_modal_page_then(5, Continuation::LocationThirteenAfterFinalePageFive)
}

fn drawn(game: &Game, object: usize) -> bool {
    game.scene.objects[game.scene.location_index()][object].drawn == 1
}

fn set_colors(game: &mut Game) {
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, 0x50000 + text);
    let voice = dialogue::read_cstr(&game.data.exe, 0x50000 + voice);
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

/// `0x243B6..0x243E7`; failure enters room14 before clearing the show lock.
pub(crate) fn complete_memory(game: &mut Game, result: i32) -> Result<()> {
    if result == 1 {
        game.play_sfx(4);
        game.flags[flags::THIRD_SHOW_STAGE] = 8;
        after_memory_return(game)
    } else {
        game.play_sfx(5);
        game.enter_location_then(14, Continuation::ArenaMemoryReturned)
    }
}

/// `0x243E7` then the outer frame tail at `0x246A7`.
pub(crate) fn after_memory_return(game: &mut Game) -> Result<()> {
    game.flags[flags::SHOW_LOCK] = 0;
    frame_after_sequence(game)
}

//! Utility room: entry/click `0x267DC`, frame `0x279D0`.

use crate::Result;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::{Continuation, Game};
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Cooler deadline slot.
const COOLER_TIMER: usize = 1;

/// `D[69782]`: Balloon deadline slot.
const BALLOON_TIMER: usize = 2;

/// `D[69786]`: Cabinet close deadline slot.
const CABINET_CLOSE_TIMER: usize = 3;

/// `D[6978E]`: Short sequence deadline slot.
const SHORT_SEQUENCE_TIMER: usize = 5;

/// `0x267DC`: cooler open object slot `0x56`.
const COOLER_OPEN_OBJECT: usize = 0x56;

/// `0x267DC`: cooler closed object slot `0x58`.
const COOLER_CLOSED_OBJECT: usize = 0x58;

/// `D[68F23]`: Door state used by loc17.
const DOOR: usize = 0x53;

/// `D[68F24]`: Cabinet state used by loc17.
const CABINET: usize = 0x54;

/// `D[68F95]`: Balloon taken state used by loc17.
const BALLOON_TAKEN: usize = 0xC5;

const LOOK_LINES: &[(i32, u32, u32)] = &[
    (0, 0x4CCFC, 0x4CCF0),
    (1, 0x4CD24, 0x4CD18),
    (2, 0x4D150, 0x4D144),
    (3, 0x4CE3C, 0x4CE30),
    (5, 0x4D03C, 0x4D030),
    (6, 0x4D090, 0x4D084),
    (7, 0x4D1DC, 0x4D1D0),
    (8, 0x4D1A4, 0x4D198),
    (9, 0x4D1C4, 0x4D1B8),
    (11, 0x4D244, 0x4D238),
    (12, 0x4D424, 0x4D418),
    (13, 0x4D450, 0x4D444),
    (14, 0x4D120, 0x4D114),
    (15, 0x4D218, 0x4D20C),
];

/// Mirrors the utility room handler at `0x267DC`, branch for branch.
#[expect(
    clippy::too_many_lines,
    reason = "mirrors utility room handler at 0x267DC, branch for branch"
)]
pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(17) {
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
        (0..=16, 5) => game.default_talk(),
        (5 | 6 | 8 | 9 | 14 | 15, 6) | (1 | 7, 4) => game.default_use(),
        (0, 4) if game.flag(DOOR) => game.walk_to(16, 2),
        (0, 6) => {
            if game.flag(DOOR) {
                game.play_sfx(2);
                game.flags[DOOR] = 0;
                game.scene.hide_object(0x68);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x68);
                game.flags[DOOR] = 1;
            }
        }
        (1, 6) => use_cabinet(game),
        (2, 6) => {
            game.play_sfx(1);
            game.grab_item(0x0F, 2, 1);
            game.flags[flags::MACHINE_STAGE] = 20;
            game.scene.hide_object(0x60);
            game.scene.disable_slot(2);
            play_line(game, 0x4D184, 0x4D178);
        }
        (3, 4) => walk_cooler(game)?,
        (3, 6) => use_cooler(game)?,
        (4, 7) => {
            if drawn(game, 0x63) {
                play_line(game, 0x4CEF4, 0x4CEE8);
            } else {
                play_line(game, 0x4CF38, 0x4CF2C);
            }
        }
        (4, 6) => use_balloon(game),
        (4, 0x11) => {
            play_line(game, 0x4D010, 0x4D004);
            game.play_sfx(1);
            remove_item(game, 0x11);
            game.scene.hide_object(0x59);
            game.scene.show_object(0x58);
            if game.flags[flags::THIRD_CHAPTER_STAGE] == 8 {
                start_short_sequence(game);
            } else if drawn(game, 0x63) {
                game.flags[flags::THIRD_CHAPTER_STAGE] = 8;
            }
        }
        (5, 0x1D) => {
            game.play_sfx(1);
            play_line(game, 0x4D070, 0x4D064);
            game.scene.show_object(0x63);
            game.input.cursor = 2; // Below the item threshold; the held item is retained.
            game.scene.disable_slot(5);
            if drawn(game, 0x58) {
                game.flags[flags::HYPNOSIS_SEQUENCE] = 0;
                game.flags[flags::THIRD_CHAPTER_STAGE] = 8;
                game.room.deadlines[SHORT_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(5);
            }
        }
        (6, 0x1D) => play_line(game, 0x4D0C4, 0x4D0B8),
        (6, 0x14) => {
            game.play_sfx(1);
            play_line(game, 0x4D0E4, 0x4D0D8);
            game.scene.show_object(0x62);
            game.scene.disable_slot(6);
            game.scene.enable_slot(5);
            remove_item(game, 0x14);
            game.actors.idle_step = 2;
            game.flags[flags::INVENTOR_STAGE] = 7;
        }
        (7, 6) => {
            game.play_sfx(1);
            game.grab_item(0x23, 2, 0);
            game.scene.hide_object(0x65);
            game.scene.disable_slot(7);
        }
        (10, 7) => {
            if game.flag(flags::BRUSH_CONVERTED) {
                play_line(game, 0x4D2B0, 0x4D2A4);
            } else {
                play_line(game, 0x4D2EC, 0x4D2E0);
            }
        }
        (10, 6) => {
            if game.flag(flags::BRUSH_CONVERTED) {
                play_line(game, 0x4D314, 0x4D308);
            } else {
                play_line(game, 0x4D338, 0x4D32C);
            }
        }
        (10, 0x18) => {
            game.flags[flags::BRUSH_CONVERTED] = 1;
            remove_item(game, 0x18);
            grant_if_absent(game, items::PAINTED_BRUSH);
            game.input.cursor = 0x0D;
            game.play_sfx(1);
            play_line(game, 0x4D37C, 0x4D370);
        }
        (11, 6) if !game.flag(BALLOON_TAKEN) => {
            game.play_sfx(1);
            play_line(game, 0x4D278, 0x4D26C);
            game.grab_item(0x1D, 2, 0);
            game.scene.hide_object(0x5B);
            game.flags[BALLOON_TAKEN] = 1;
            game.scene.disable_slot(11);
        }
        (12, 6) => {
            if drawn(game, 0x66) {
                game.play_sfx(2);
                game.scene.hide_object(0x66);
                game.scene.hide_object(0x5B);
                game.scene.disable_slot(11);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x66);
                if !game.flag(BALLOON_TAKEN) {
                    game.scene.show_object(0x5B);
                    game.scene.enable_slot(11);
                }
            }
        }
        (13, 6) => {
            if drawn(game, 0x67) {
                game.play_sfx(2);
                game.scene.hide_object(0x67);
                game.scene.hide_object(0x64);
                game.scene.disable_slot(10);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x67);
                game.scene.show_object(0x64);
                game.scene.enable_slot(10);
            }
        }
        (16, 7) => {
            if drawn(game, 0x59) {
                play_line(game, 0x4D3A4, 0x4D398);
            } else {
                play_line(game, 0x4D3D0, 0x4D3C4);
            }
        }
        (16, 6) => {
            game.flags[flags::MASK_STAGE] = 1;
            play_line(game, 0x4D40C, 0x4D400);
            game.play_sfx(1);
            game.grab_item(0x1A, 2, 1);
            game.scene.hide_object(0x5A);
            game.scene.disable_slot(16);
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.disable_slot(11);
    game.scene.hide_object(0x5C);
    match game.flags[flags::CHAPTER] {
        3 if game.scene.objects[game.scene.location_index()][COOLER_CLOSED_OBJECT].drawn == 0
            && game.scene.objects[game.scene.location_index()][COOLER_OPEN_OBJECT].drawn == 0
            && game.flags[flags::THIRD_CHAPTER_STAGE] < 10 =>
        {
            game.scene.show_object(0x61);
            game.scene.show_object(0x59);
            game.scene.enable_slot(4);
        }
        4 => game.scene.hide_object(0x61),
        _ => {}
    }
    game.play_location_music();
    game.walk_in();
}

fn use_cabinet(game: &mut Game) {
    if game.flags[flags::CHAPTER] >= 3 {
        play_line(game, 0x4CD48, 0x4CD3C);
    } else if game.flag(CABINET) {
        game.play_sfx(2);
        game.flags[CABINET] = 0;
        game.scene.show_object(0x50);
        game.scene.hide_object(0x53);
        game.scene.hide_object(0x51);
    } else {
        game.play_sfx(3);
        game.flags[CABINET] = 1;
        game.scene.hide_object(0x50);
        game.scene.hide_object(0x61);
        game.scene.show_object(0x53);
        game.scene.show_object(0x51);
        game.room.deadlines[CABINET_CLOSE_TIMER] = game.clock.ticks.wrapping_add(20);
        game.start_item(if game.flags[flags::CHAPTER] == 1 {
            0x2E
        } else {
            0x14D
        });
    }
}

fn walk_cooler(game: &mut Game) -> Result<()> {
    if !drawn(game, 0x61) {
        return Ok(());
    }
    if game.items.cursors[items::DART] == 1 {
        match game.flags[flags::THIRD_CHAPTER_STAGE] {
            8 => return start_external_page(game),
            0..=7 => play_line(game, 0x4CD78, 0x4CD6C),
            _ => play_line(game, 0x4CDAC, 0x4CDA0),
        }
    } else if game.flags[flags::CHAPTER] == 3 {
        play_line(game, 0x4CDE4, 0x4CDD8);
    } else {
        play_line(game, 0x4CE1C, 0x4CE10);
    }
    Ok(())
}

fn use_cooler(game: &mut Game) -> Result<()> {
    match game.flags[flags::CHAPTER] {
        3 => {
            if !drawn(game, 0x61) {
                return Ok(());
            }
            if game.items.cursors[items::DART] == 1 {
                match game.flags[flags::THIRD_CHAPTER_STAGE] {
                    8 => return start_external_page(game),
                    0..=7 => play_line(game, 0x4CE4C, 0x4CD6C),
                    _ => play_line(game, 0x4CE74, 0x4CDA0),
                }
            } else {
                play_line(game, 0x4CEA0, 0x4CDD8);
            }
        }
        4 => {
            if drawn(game, 0x61) {
                game.play_sample("CARDOOR.VOC");
                game.scene.hide_object(0x61);
                game.scene.hide_object(0x60);
                game.scene.disable_slot(2);
            } else {
                game.play_sample("STAHLTUR.VOC");
                game.scene.show_object(0x61);
                if game.flags[flags::MACHINE_STAGE] == 15 {
                    game.scene.show_object(0x60);
                    game.scene.enable_slot(2);
                }
            }
        }
        _ => {
            let walk = game.actors.walk[game.scene.location_index()];
            let actor = game.actors.player_object_base + 0x0F;
            game.flags[flags::HYPNOSIS_SEQUENCE] = 0;
            game.scene
                .place_xy(actor, walk.cur_x.wrapping_add(70), walk.cur_y);
            game.scene.frame[crate::num::index(actor)] = 0;
            game.scene.show_object(actor);
            game.scene.hide_object(walk.cur_actor);
            game.room.deadlines[COOLER_TIMER] = game.clock.ticks.wrapping_add(8);
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
        }
    }
    Ok(())
}

fn start_external_page(game: &mut Game) -> Result<()> {
    game.play_narration_sample("SP816.VOC");
    game.start_modal_page_then(2, Continuation::LocationSeventeenAfterPageTwo)
}

/// The two slot-3 branches resume at `0x26B6E` / `0x26C6F` after page2.
pub(crate) fn after_page_two(game: &mut Game) -> Result<()> {
    game.start_child(ChildLaunch::Miniature, ChildReturn::Miniature)
}

fn use_balloon(game: &mut Game) {
    if drawn(game, 0x63) && drawn(game, 0x58) {
        start_short_sequence(game);
    } else if drawn(game, 0x56) {
        if game.flags[flags::THIRD_CHAPTER_STAGE] == 9 {
            game.scene.disable_slot(4);
            game.scene.hide_object(0x56);
            game.scene.show_object(0x54);
            play_line(game, 0x4CF7C, 0x4CF70);
            game.flags[flags::THIRD_CHAPTER_STAGE] = 10;
            game.room.deadlines[BALLOON_TIMER] = game.clock.ticks.wrapping_add(10);
            grant_if_absent(game, items::GUITAR_CABLE);
            game.input.cursor = 0x11;
            game.input.cursor = 2; // The threshold check does not grant cursor 2.
        } else {
            play_line(game, 0x4CF94, 0x4CF88);
        }
    } else {
        play_line(game, 0x4CFD4, 0x4CFC8);
    }
}

fn start_short_sequence(game: &mut Game) {
    game.flags[flags::HYPNOSIS_SEQUENCE] = 0;
    game.room.deadlines[SHORT_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(5);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.flag(flags::HELPER_CLEANUP) {
        for object in 0x48..=0x4E {
            game.scene.hide_object(object);
        }
        game.flags[flags::HELPER_CLEANUP] = 0;
    }
    if take_due(&mut game.room.scene_deadline, game.clock.ticks) {
        game.start_scheduled_helper_scene()?;
    }
    if take_due(&mut game.room.deadlines[COOLER_TIMER], game.clock.ticks) {
        game.scene.show_object(0x61);
        game.scene
            .hide_object(game.actors.player_object_base + 0x0F);
        let object = if game.actors.player_object_base == 0 {
            0x5C
        } else {
            0x5D
        };
        game.scene.frame[crate::num::index(object)] = 0;
        game.scene.show_object(object);
        game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(8);
    }
    if take_due(&mut game.room.deadlines[BALLOON_TIMER], game.clock.ticks) {
        game.play_sfx(3);
        game.scene.hide_object(0x54);
        game.scene.hide_object(0x61);
    }
    if take_due(
        &mut game.room.deadlines[CABINET_CLOSE_TIMER],
        game.clock.ticks,
    ) {
        game.play_sfx(2);
        game.flags[CABINET] = 0;
        for object in [0x53, 0x51, 0x52] {
            game.scene.hide_object(object);
        }
    }
    if take_due(
        &mut game.room.deadlines[SHORT_SEQUENCE_TIMER],
        game.clock.ticks,
    ) {
        short_sequence(game);
    }
    if take_due(
        &mut game.actors.companion_departure_deadline,
        game.clock.ticks,
    ) {
        fade_sequence(game);
    }
    Ok(())
}

fn short_sequence(game: &mut Game) {
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
    let walk = game.actors.walk[game.scene.location_index()];
    match game.flags[flags::HYPNOSIS_SEQUENCE] {
        0 => {
            game.scene.place_xy(walk.cur_actor, 0, 51);
            game.scene.hide_object(0x59);
            game.scene.hide_object(0x63);
            game.scene.show_object(0x55);
            game.room.deadlines[SHORT_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(12);
        }
        1 => {
            game.scene.hide_object(0x58);
            game.scene.show_object(0x57);
            game.scene.show_object(0x5A);
            game.scene.enable_slot(16);
            game.room.deadlines[SHORT_SEQUENCE_TIMER] = game.clock.ticks.wrapping_add(23);
        }
        2 => {
            game.scene.hide_object(0x55);
            game.scene.hide_object(0x57);
            game.scene.show_object(0x56);
            game.scene.place_xy(walk.cur_actor, walk.cur_x, walk.cur_y);
            game.room.deadlines[SHORT_SEQUENCE_TIMER] = 0;
        }
        _ => return,
    }
    increment_state(game);
}

fn fade_sequence(game: &mut Game) {
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(200);
    match game.flags[flags::HYPNOSIS_SEQUENCE] {
        0 | 4 => game.fade_out_then(Continuation::LocationSeventeenAfterFadeOut),
        1 => {
            game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(20);
            game.play_sfx(2);
            for object in [0x61, 0x5C, 0x5D] {
                game.scene.hide_object(object);
            }
            increment_state(game);
        }
        2 | 5 => {
            if game.flags[flags::HYPNOSIS_SEQUENCE] == 2 {
                play_line(game, 0x4D47C, 0x4D470);
            } else {
                play_line(game, 0x4D49C, 0x4D490);
            }
            game.fade_in_then(Continuation::LocationSeventeenAfterSpeechFadeIn);
        }
        3 => {
            game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(20);
            game.scene.show_object(0x61);
            game.play_sfx(2);
            game.scene.show_object(0x50);
            game.scene
                .show_object(if game.actors.player_object_base == 0 {
                    0x5E
                } else {
                    0x5F
                });
            increment_state(game);
        }
        6 => {
            for object in [0x61, 0x5E, 0x5F, 0x50] {
                game.scene.hide_object(object);
            }
            game.scene
                .show_object(game.actors.walk[game.scene.location_index()].cur_actor);
            game.fade_out_then(Continuation::LocationSeventeenAfterFadeOut);
        }
        7 => {
            game.actors.companion_departure_deadline = 0;
            game.fade_in_then(Continuation::LocationSeventeenAfterFinalFadeIn);
        }
        _ => increment_state(game),
    }
}

/// `0x27EE8`: time and byte-state writes happen after the64-wait fade returns.
pub(crate) fn after_fade_out(game: &mut Game) -> Result<()> {
    game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(10);
    increment_state(game);
    Ok(())
}

/// Identical return tails at `0x27E00` / `0x27E74`, after the68-wait fade.
pub(crate) fn after_speech_fade_in(game: &mut Game) -> Result<()> {
    game.actors.companion_departure_deadline = game.clock.ticks.wrapping_add(20);
    increment_state(game);
    Ok(())
}

/// `0x27F0F`: this subtitle and color setup occur only after the last fade.
pub(crate) fn after_final_fade_in(game: &mut Game) -> Result<()> {
    set_colors(game);
    play_line(game, 0x4D4C8, 0x4D4BC);
    increment_state(game);
    Ok(())
}

fn increment_state(game: &mut Game) {
    game.flags[flags::HYPNOSIS_SEQUENCE] = game.flags[flags::HYPNOSIS_SEQUENCE].wrapping_add(1);
}

fn drawn(game: &Game, object: usize) -> bool {
    game.scene.objects[game.scene.location_index()][object].drawn == 1
}

/// `0x27692` / `0x26FAB` leave every nonzero raw item byte unchanged.
fn grant_if_absent(game: &mut Game, item: usize) {
    if game.items.cursors[item] == 0 {
        game.items.cursors[item] = 1;
    }
}

fn remove_item(game: &mut Game, item: usize) {
    game.input.cursor = 0;
    game.items.cursors[item] = 0;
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

/// Both `0x26B78` and `0x26C79` accept only raw result11.
pub(crate) fn complete_miniature(game: &mut Game, result: i32) -> Result<()> {
    if result == 11 {
        game.flags[flags::MINIATURE_RESULT] = 2;
        game.flags[flags::THIRD_CHAPTER_STAGE] = 9;
    }
    Ok(())
}

#[cfg(test)]
#[path = "loc17_tests.rs"]
mod tests;

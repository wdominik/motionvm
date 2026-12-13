//! Locker room: handler `0x38070`, actual frame leaf `0x3FEF3`.
//! Six locker uses call SUB7/MMIND and accept only its raw success result.

use crate::children::session::{ChildLaunch, ChildReturn};
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::timing::signed_tick_before;
use crate::{Error, Result};

/// `0x38070`: local object-table row, index `42`.
const LOCATION: usize = 42;

/// `D[6977E]`: Locker greeting deadline slot.
const LOCKER_GREETING_TIMER: usize = 1;

/// `D[68F75]`: First of six final-clue pickup bytes indexed by room-42 slots 5 through 10.
const FINAL_CLUE_TAKEN_BASE: usize = 0xA5;

const LOOK: [(u32, u32); 14] = [
    (0x51F50, 0x51F44),
    (0x51F6C, 0x4995C),
    (0x51FB0, 0x4995C),
    (0x521D8, 0x521CC),
    (0x52218, 0x5220C),
    (0x52000, 0x51FF4),
    (0x52054, 0x52048),
    (0x5209C, 0x52090),
    (0x520DC, 0x520D0),
    (0x52110, 0x52104),
    (0x52124, 0x52118),
    (0x4E878, 0x52164),
    (0x5217C, 0x52170),
    (0x521A8, 0x5219C),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.scene.hide_object(0x59);
        game.scene.disable_slot(2);
        game.scene.hide_object(0x56);
        game.scene.disable_slot(1);
        for id in 0x5D..=0x62 {
            game.scene.hide_object(id);
        }
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(42) {
        return Ok(());
    }
    // Unlike neighboring handlers, this routine does not set channel colors.
    match (slot, cursor) {
        (0, 5) => {
            game.scene.show_object(0x53);
            game.scene.hide_object(0x51);
            game.start_item(0x84);
            game.room.deadlines[LOCKER_GREETING_TIMER] = game.clock.ticks.wrapping_add(30);
        }
        (1..=13, 5) => game.default_talk(),
        (0..=13, 7) => {
            let (text, voice) = LOOK[crate::num::index(slot)];
            line(game, text, voice);
            match slot {
                1 => game.play_dialogue_sample("JE140C_1.VOC"),
                2 => game.play_dialogue_sample("FR140C_1.VOC"),
                _ => {}
            }
        }
        (0..=2 | 11..=13, 6) => game.default_use(),
        (5..=10, 6) => use_locker(game, slot)?,
        (3, 6) => {
            game.play_sfx(1);
            line(game, 0x521F8, 0x521EC);
            game.scene.hide_object(0x5C);
            game.scene.disable_slot(3);
            game.scene.hide_object(0x5F);
            game.grab_item(0x3D, 1, 0);
        }
        (4, 6) => {
            game.flags[flags::BOARD_READY] = 1;
            game.play_sfx(1);
            line(game, 0x52238, 0x5222C);
            game.scene.hide_object(0x5B);
            game.scene.disable_slot(4);
            game.scene.hide_object(0x60);
            game.grab_item(0x39, 1, 1);
        }
        (11, 4) => game.walk_to(41, 1),
        _ => {}
    }
    Ok(())
}

fn use_locker(game: &mut Game, slot: i32) -> Result<()> {
    let object = 0x5D + slot - 5;
    if slot == 5 && game.scene.objects[LOCATION][crate::num::index(object)].drawn == 1 {
        game.scene.hide_object(object);
    } else if game.flags[FINAL_CLUE_TAKEN_BASE + crate::num::index(slot - 5)] == 1 {
        game.scene.show_object(object);
    } else {
        return game.start_child(ChildLaunch::Mastermind, ChildReturn::Locker(slot));
    }
    Ok(())
}

/// Exact post-launch branches after the blocking room reload returns.
pub(crate) fn complete_locker(game: &mut Game, slot: i32, result: i32) -> Result<()> {
    if !(5..=10).contains(&slot) {
        return Err(Error::format("invalid locker return slot"));
    }
    if result != 1 {
        return Ok(());
    }
    match slot {
        5 | 6 | 10 => {
            game.scene.show_object(0x5D + slot - 5);
            game.play_sfx(5);
            line(
                game,
                match slot {
                    5 => 0x5201C,
                    6 => 0x52064,
                    _ => 0x52138,
                },
                0x52010,
            );
        }
        7 => {
            game.scene.show_object(0x5F);
            game.scene.enable_slot(3);
            game.scene.show_object(0x5C);
            game.play_sfx(1);
            line(game, 0x520B8, 0x520AC);
        }
        8 => {
            game.scene.show_object(0x5B);
            game.scene.enable_slot(4);
            game.scene.show_object(0x60);
            game.play_sfx(1);
            line(game, 0x520F0, 0x520E4);
        }
        9 => {
            game.scene.show_object(0x61);
            let (object, hotspot) = if game.actors.player_object_base == 0 {
                (0x59, 2)
            } else {
                (0x56, 1)
            };
            game.scene.show_object(object);
            game.scene.enable_slot(hotspot);
            game.scene.show_object(0x61);
            game.scene.show_object(0x61);
            game.play_sfx(0);
            game.flags[flags::FIFTH_CHAPTER_STAGE] = 7;
            game.start_item(0x85);
        }
        _ => unreachable!(),
    }
    game.flags[FINAL_CLUE_TAKEN_BASE + crate::num::index(slot - 5)] = 1;
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.room.deadlines[LOCKER_GREETING_TIMER] != 0
        && signed_tick_before(game.room.deadlines[LOCKER_GREETING_TIMER], game.clock.ticks)
    {
        game.room.deadlines[LOCKER_GREETING_TIMER] = 0;
        game.scene.hide_object(0x53);
        game.scene.show_object(0x51);
    }
    Ok(())
}

fn line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

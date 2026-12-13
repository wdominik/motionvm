//! Photo shop: handler `0x388E0`, frame `0x38D14`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::{signed_tick_at_or_before, signed_tick_before};

/// `D[6977A]`: Entry door deadline slot.
const ENTRY_DOOR_TIMER: usize = 0;

/// `D[6977E]`: Actor return deadline slot.
const ACTOR_RETURN_TIMER: usize = 1;

/// `D[69782]`: Photograph deadline slot.
const PHOTOGRAPH_TIMER: usize = 2;

/// `D[68F60]`: Door state used by loc43.
const DOOR: usize = 0x90;

/// `D[68F61]`: Conversation state used by loc43.
const CONVERSATION: usize = 0x91;

const LOOK: [(u32, u32); 7] = [
    (0x52258, 0x5224C),
    (0x522C8, 0x522BC),
    (0x522EC, 0x522E0),
    (0x5231C, 0x52310),
    (0x52348, 0x5233C),
    (0x4A434, 0x52468),
    (0x52394, 0x52388),
];

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.room.deadlines[ENTRY_DOOR_TIMER] = game.clock.ticks.wrapping_add(10);
        game.scene.show_object(0x57);
        game.scene.hide_object(0x51);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(43) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0 | 2..=6, 5) => game.default_talk(),
        (0..=6, 7) => {
            let (text, voice) = LOOK[crate::num::index(slot)];
            line(game, text, voice);
        }
        (0..=4 | 6, 6) => game.default_use(),
        (1, 5) => talk(game),
        (1, 0x26) if game.flags[CONVERSATION] >= 1 => {
            game.input.cursor = 0;
            game.items.cursors[items::HELMET] = 0;
            if game.flags[flags::FIFTH_CHAPTER_STAGE] < 4 {
                game.flags[flags::FIFTH_CHAPTER_STAGE] = 4;
            }
            game.flags[CONVERSATION] = 2;
            game.play_sfx(0);
            game.start_item(0x88);
        }
        (6, 0x3B) if game.flags[flags::FIFTH_CHAPTER_STAGE] == 4 => photograph(game),
        (6, 0x3B) => line(game, 0x52438, 0x5242C),
        (5, 4) if game.flag(DOOR) => game.walk_to(41, 1),
        (5, 6) => {
            if game.flag(DOOR) {
                game.play_sfx(2);
                game.flags[DOOR] = 0;
                game.scene.hide_object(0x57);
            } else {
                game.play_sfx(3);
                game.scene.show_object(0x57);
                game.flags[DOOR] = 1;
            }
        }
        _ => {}
    }
    Ok(())
}

fn talk(game: &mut Game) {
    match game.flags[CONVERSATION] {
        0 => {
            game.flags[CONVERSATION] = 1;
            game.start_item(0x86);
        }
        1 => {
            if game.items.cursors[items::VIDEO_CASSETTE] != 0 {
                if game.flags[flags::FIFTH_CHAPTER_STAGE] < 3 {
                    game.flags[flags::FIFTH_CHAPTER_STAGE] = 3;
                }
                game.flags[CONVERSATION] = 2;
            }
            game.start_item(0x86);
        }
        _ => line(game, 0x52298, 0x5228C),
    }
}

fn photograph(game: &mut Game) {
    game.items.cursors[items::VIDEO_CASSETTE] = 0;
    game.input.cursor = 0;
    game.scene.show_object(0x52);
    let text = dialogue::read_cstr(&game.data.exe, 0xA23D8);
    let channel = &mut game.subtitles.channels[subtitles::DIALOGUE];
    channel.color = 0xA7;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    channel.centered = 1;
    channel.wrap = 0x13F;
    channel.x = 0;
    channel.y = 0xAA;
    channel.seed = 100;
    channel.set_text(&text);
    game.play_narration_sample("SP798.VOC");
    game.flags[flags::FIFTH_CHAPTER_STAGE] = 5;
    game.flags[CONVERSATION] = 3;
    game.room.deadlines[PHOTOGRAPH_TIMER] = game.clock.ticks.wrapping_add(70);
    game.flags[flags::VIDEO_STATEMENT] = 1;
    game.flags[flags::MAILBOX_INITIALIZED] = 1;
    game.actors.idle_deadline = game.clock.ticks.wrapping_add(500);
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.room.deadlines[ENTRY_DOOR_TIMER] != 0
        && signed_tick_at_or_before(game.room.deadlines[ENTRY_DOOR_TIMER], game.clock.ticks)
    {
        game.room.deadlines[ENTRY_DOOR_TIMER] = 0;
        game.play_sample("DOOR2.VOC");
        game.scene.hide_object(0x57);
        game.flags[DOOR] = 0;
    }
    if due(&mut game.room.deadlines[PHOTOGRAPH_TIMER], game.clock.ticks) {
        let walk = game.actors.walk[43];
        game.scene.hide_object(walk.cur_actor);
        game.actors.walk[43].cur_actor = walk.actor;
        let pose = game.actors.player_object_base + 0x1E;
        game.scene.frame[crate::num::index(pose)] = 0;
        game.scene.place_xy(pose, walk.cur_x, walk.cur_y);
        game.scene.show_object(pose);
        game.play_sfx(6);
        game.room.rental.greeting_deadline = game.clock.ticks.wrapping_add(40);
    }
    if due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        game.flags[flags::VIDEO_SUSPECT] = 1;
        game.scene.hide_object(0x52);
        restore_actor(game);
    }
    // `0x38E6F` retests the same DWORD after the preceding branch cleared it.
    if due(&mut game.room.rental.greeting_deadline, game.clock.ticks) {
        restore_actor(game);
        game.play_sfx(1);
    }
    if due(
        &mut game.room.deadlines[ACTOR_RETURN_TIMER],
        game.clock.ticks,
    ) {
        game.scene.hide_object(0x51);
    }
    Ok(())
}

fn restore_actor(game: &mut Game) {
    game.scene
        .hide_object(game.actors.player_object_base + 0x1E);
    game.scene.show_object(game.actors.walk[43].cur_actor);
    game.scene.show_object(0x51);
    game.room.deadlines[ACTOR_RETURN_TIMER] = game.clock.ticks.wrapping_add(150);
}

fn due(deadline: &mut u32, ticks: u32) -> bool {
    if *deadline != 0 && signed_tick_before(*deadline, ticks) {
        *deadline = 0;
        true
    } else {
        false
    }
}

fn line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

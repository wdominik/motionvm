//! The Sparkasse interior (room 0), held to its handler in the disassembly, on
//! the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc00};
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 0, true).unwrap();
    game.boot_state_post();
    game.boot.phase = Phase::Play;
    game.scene.location = 0;
    game.clock.ticks = 1000;
    game.flags[2..10].fill(0);
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.actors.walk_deadline = 0;
    Some(game)
}

#[test]
fn bank_busy_gate_precedes_click_colors() {
    let Some(mut game) = fixture() else { return };
    assert_eq!(
        game.data.exe.va_slice(0x865AC, 8).unwrap(),
        &[255, 255, 255, 255, 1, 0, 0, 0]
    );
    for timer in 0..3 {
        game.subtitles.channels[0].color = 17;
        game.subtitles.channels[0].cardinal_outline = 18;
        game.subtitles.channels[0].diagonal_outline = 19;
        game.actors.arrival_deadline = u32::from(timer == 0);
        game.actors.walk_deadline = u32::from(timer == 1);
        game.actors.actor_swap_deadline = u32::from(timer == 2);
        locations::dispatch(&mut game, 6, 5).unwrap();
        assert_eq!(
            (
                game.subtitles.channels[0].color,
                game.subtitles.channels[0].cardinal_outline,
                game.subtitles.channels[0].diagonal_outline
            ),
            (17, 18, 19)
        );
        assert_eq!(game.flags[0x27], 0);
    }
    game.actors.actor_swap_deadline = 0;
    locations::dispatch(&mut game, 0, -1).unwrap();
    assert_eq!(
        (
            game.subtitles.channels[0].color,
            game.subtitles.channels[0].cardinal_outline,
            game.subtitles.channels[0].diagonal_outline
        ),
        (0xE0, 0x99, 0x80)
    );
}

#[test]
fn door_walk_and_toggle_require_exactly_one_in_the_original_byte() {
    let Some(mut game) = fixture() else { return };
    for value in [0, 1, 2, 255] {
        game.actors.walk_deadline = 0;
        game.actors.walk_destination = None;
        game.flags[0x27] = value;
        loc00::handle(&mut game, 4, 5).unwrap();
        assert_eq!(
            game.actors.walk_destination,
            if value == 1 { Some(1) } else { None }
        );
        game.actors.walk_deadline = 0;
        game.flags[0x27] = value;
        loc00::handle(&mut game, 6, 5).unwrap();
        assert_eq!(game.flags[0x27], u8::from(value != 1));
        assert_eq!(game.scene.object_drawn(0x53), value != 1);
    }
}

#[test]
fn deposit_preserves_dword_wrap_and_consumes_pending_cash_before_scene_setup() {
    for (balance, pending, expected) in [
        (i32::MAX, 1, i32::MIN),
        (i32::MIN, -1, i32::MAX),
        (-5, 10, 5),
    ] {
        let Some(mut game) = fixture() else { return };
        game.account.money = balance;
        game.account.money_pending = pending;
        game.items.cursors[0x4D] = 2;
        game.room.deadlines[4] = 999;
        loc00::frame(&mut game).unwrap();
        assert_eq!(
            (game.account.money, game.account.money_pending),
            (expected, 0)
        );
        assert_eq!(game.items.cursors[0x4D], 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.dialogue.item, 0x8F);
    }
}

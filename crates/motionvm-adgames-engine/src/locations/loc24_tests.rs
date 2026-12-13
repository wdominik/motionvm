//! Delayed item grants at `0x2E228`, `0x2E2E1`, `0x2E43C`, and `0x2E512`.

use super::frame;
use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use std::sync::{Arc, Mutex};

#[test]
fn delayed_grants_at_0x2e228_0x2e2e1_0x2e43c_0x2e512_preserve_nonzero_bytes() {
    let Some(root) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    for item in [0x32, 0x4B, 0x13, 0x3A] {
        for enabled in [0, 1, 2, 255] {
            let data = GameData::load(&root).expect("shipping game data");
            let mut game =
                Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 24, true).unwrap();
            game.scene.location = 24;
            game.clock.ticks = 1001;
            game.items.cursors[item] = enabled;
            match item {
                0x32 => game.room.rental.inspection_deadline = 1000,
                0x4B => {
                    game.flags[super::FISH_STAGE] = 1;
                    game.room.deadlines[super::FISH_ACTION_TIMER] = 1000;
                }
                0x13 => game.room.deadlines[super::AUTOGRAPH_REPLY_TIMER] = 1000,
                0x3A => game.room.rental.greeting_deadline = 1000,
                _ => unreachable!(),
            }

            frame(&mut game).unwrap();

            assert_eq!(game.items.cursors[item], enabled.max(1));
            assert_eq!(game.items.cursors[2], 0);
            assert_eq!(
                game.input.cursor,
                if item == 0x32 {
                    2
                } else {
                    i32::try_from(item).unwrap()
                }
            );
        }
    }
}

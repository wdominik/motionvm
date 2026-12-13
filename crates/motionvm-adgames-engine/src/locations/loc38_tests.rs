//! Inventor grants retain raw inventory bytes at `0x36BF8`, `0x36CF5`, and `0x37024`.

use super::{frame, handle};
use crate::audio::Mixer;
use crate::data::GameData;
use crate::{Game, flags, items};
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game data");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 38, true).unwrap();
    game.scene.location = 38;
    game.flags[flags::CHAPTER] = 3;
    game.flags[flags::WITHDRAWAL_CHAPTER] = 3;
    game.clock.ticks = 1001;
    Some(game)
}

#[test]
fn powder_purchases_at_0x36bf8_and_0x37024_preserve_nonzero_inventory_bytes() {
    for delayed in [false, true] {
        for enabled in [0, 1, 2, 255] {
            let Some(mut game) = fixture() else {
                return;
            };
            game.flags[flags::INVENTOR_STAGE] = 1;
            game.items.cursors[items::ANTI_PEPPER_POWDER] = enabled;
            game.account.money_pending = 75;
            if delayed {
                game.room.deadlines[super::POWDER_TRANSACTION_TIMER] = 1000;
                frame(&mut game).unwrap();
            } else {
                handle(&mut game, 5, 0).unwrap();
            }

            assert_eq!(
                game.items.cursors[items::ANTI_PEPPER_POWDER],
                enabled.max(1)
            );
            assert_eq!(game.account.money_pending, 0);
            assert_eq!(game.flags[flags::INVENTOR_STAGE], 2);
            assert_eq!(game.dialogue.item, 0x7C);
            assert_eq!(game.input.cursor, 0x4F);
        }
    }
}

#[test]
fn gas_exchange_at_0x36cf5_preserves_nonzero_inventory_bytes() {
    for enabled in [0, 1, 2, 255] {
        let Some(mut game) = fixture() else {
            return;
        };
        game.flags[flags::INVENTOR_STAGE] = 4;
        game.items.cursors[items::REPLACEMENT_AUTOGRAPH] = 1;
        game.items.cursors[items::LIGHT_GAS] = enabled;

        handle(&mut game, 5, 0).unwrap();

        assert_eq!(game.items.cursors[items::LIGHT_GAS], enabled.max(1));
        assert_eq!(game.items.cursors[items::REPLACEMENT_AUTOGRAPH], 0);
        assert_eq!(game.flags[flags::THIRD_CHAPTER_STAGE], 7);
        assert_eq!(game.flags[flags::INVENTOR_STAGE], 5);
        assert_eq!(game.dialogue.item, 0x7F);
        assert_eq!(game.input.cursor, 0x14);
    }
}

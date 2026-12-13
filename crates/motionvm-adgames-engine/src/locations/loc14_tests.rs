//! Photograph pickup and combination inventory bytes at `0x24F27..0x24FFD`.

use super::handle;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::{Game, flags, items};
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game data");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 14, true)
        .expect("backstage fixture");
    game.scene.location = 14;
    game.clock.ticks = 1001;
    Some(game)
}

#[test]
fn photograph_half_grant_at_0x24f2f_preserves_nonzero_inventory_bytes() {
    for enabled in [0, 1, 2, 255] {
        let Some(mut game) = fixture() else {
            return;
        };
        game.items.cursors[items::FIRST_PHOTO_HALF] = 0;
        game.items.cursors[items::SECOND_PHOTO_HALF] = enabled;
        game.scene.show_object(0x55);
        game.scene.enable_slot(7);

        handle(&mut game, 6, 7).unwrap();

        assert_eq!(game.items.cursors[items::SECOND_PHOTO_HALF], enabled.max(1));
        assert_eq!(game.input.cursor, 0x43);
        assert_eq!(game.flags[flags::PHOTO_COMPLETE], 0);
        assert_eq!(game.scene.objects[14][0x55].drawn, 0);
        assert_eq!(game.scene.hotspots[14][7].enabled, 0);
        assert_eq!(game.room.deadlines[super::PHOTOGRAPH_RETURN_TIMER], 0);
    }
}

#[test]
fn photograph_combination_at_0x24f97_preserves_nonzero_inventory_bytes() {
    for first_half in [1, 2, 255] {
        for enabled in [0, 1, 2, 255] {
            let Some(mut game) = fixture() else {
                return;
            };
            game.items.cursors[items::FIRST_PHOTO_HALF] = first_half;
            game.items.cursors[items::SECOND_PHOTO_HALF] = 255;
            game.items.cursors[items::VANESSA_PHOTO] = enabled;

            handle(&mut game, 6, 7).unwrap();

            assert_eq!(game.items.cursors[items::VANESSA_PHOTO], enabled.max(1));
            assert_eq!(game.items.cursors[items::FIRST_PHOTO_HALF], 0);
            assert_eq!(game.items.cursors[items::SECOND_PHOTO_HALF], 0);
            assert_eq!(game.flags[flags::PHOTO_COMPLETE], 1);
            assert_eq!(game.items.cursors[2], 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.scene.objects[14][0x50].drawn, 1);
            assert_eq!(game.room.deadlines[super::PHOTOGRAPH_RETURN_TIMER], 1151);
        }
    }
}

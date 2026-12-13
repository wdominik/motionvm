//! Alfred's sequence grant at `0x31B87` and candle DWORD offsets at `0x317AF`.

use super::{frame, handle};
use crate::audio::Mixer;
use crate::data::GameData;
use crate::{Game, flags, items};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game data");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 29, true).unwrap();
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 29;
    game.clock.ticks = 1001;
    Some(game)
}

#[test]
fn sequence_cursor_at_0x31b87_preserves_nonzero_inventory_bytes() {
    for enabled in [0, 1, 2, 255] {
        let Some(mut game) = fixture(0) else {
            return;
        };
        game.flags[flags::PIG_STAGE] = 5;
        game.flags[super::SEQUENCE] = 1;
        game.scene.frame[super::GUITAR_SEQUENCE_FIRST_OBJECT] = 0;
        game.items.cursors[items::SEQUENCE_CURSOR] = enabled;

        frame(&mut game).unwrap();

        assert_eq!(game.items.cursors[items::SEQUENCE_CURSOR], enabled.max(1));
        assert_eq!(game.input.cursor, 0x54);
        assert_eq!(game.flags[super::SEQUENCE], 1);
    }
}

#[test]
fn candle_offsets_at_0x317af_and_0x317b2_wrap_before_pose_words() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.actors.walk[29].cur_x = i32::MAX;
        game.actors.walk[29].cur_y = i32::MAX;

        handle(&mut game, 6, 11).unwrap();

        for pose in [actor + 0x0E, actor + 0x19] {
            let object = usize::try_from(pose).unwrap();
            let typ = usize::try_from(game.scene.objects[29][object].typ).unwrap();
            let (_, x, y) = game.scene.types[typ].slots[0];
            assert_eq!((x, y), (14, 34));
        }
        assert_eq!(game.items.cursors[items::CANDLE], 1);
        assert_eq!(game.flags[super::CANDLE_TAKEN], 1);
        assert_eq!(game.actors.actor_swap_deadline, 1011);
    }
}

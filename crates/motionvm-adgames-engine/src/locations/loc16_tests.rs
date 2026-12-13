//! Dressing-room grant bytes and DWORD pickup offsets at `0x25E55..0x266B9`.

use super::{frame, handle};
use crate::audio::Mixer;
use crate::data::GameData;
use crate::{Game, flags, items};
use std::sync::{Arc, Mutex};

/// `0x2666C` selects the second radio item after removing item `2A`.
const SECOND_RADIO_ITEM: usize = 0x4E;

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game data");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 16, true).unwrap();
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 16;
    game.clock.ticks = 1001;
    Some(game)
}

#[test]
fn radio_grants_at_0x2667e_and_0x266a9_preserve_nonzero_inventory_bytes() {
    for stage in [0, 1, 255] {
        for enabled in [0, 1, 2, 255] {
            let Some(mut game) = fixture(0) else {
                return;
            };
            let item = if stage == 0 {
                items::RADIO
            } else {
                SECOND_RADIO_ITEM
            };
            game.flags[flags::PIG_STAGE] = stage;
            game.items.cursors[item] = enabled;
            game.room.deadlines[super::RADIO_COMPLETION_TIMER] = 1000;

            frame(&mut game).unwrap();

            assert_eq!(game.items.cursors[item], enabled.max(1));
            assert_eq!(game.flags[flags::PIG_STAGE], if stage == 0 { 1 } else { 2 });
            assert_eq!(game.items.cursors[2], 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.dialogue.item, 0x89);
            if stage != 0 {
                assert_eq!(game.items.cursors[items::RADIO], 0);
            }
        }
    }
}

#[test]
fn pickup_offsets_at_0x25e55_0x25f27_0x25fe1_wrap_before_pose_words() {
    for actor in [0, 0x24] {
        for slot in [1, 2, 3] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.actors.walk[16].cur_x = i32::MIN;
            game.actors.walk[16].cur_y = i32::MIN;

            handle(&mut game, 6, slot).unwrap();

            for pose in [actor + 0x0D, actor + 0x1A] {
                let object = usize::try_from(pose).unwrap();
                let typ = usize::try_from(game.scene.objects[16][object].typ).unwrap();
                let (_, x, y) = game.scene.types[typ].slots[0];
                assert_eq!((x, y), (-50, if slot == 1 { 0 } else { -10 }));
            }
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.actor_swap_deadline, 1011);
        }
    }
}

//! Manure pickup inventory bytes and side effects at `0x2186F..0x218F7`.

use super::handle;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::{Game, flags, items};
use std::sync::{Arc, Mutex};

/// `0x21866` accepts this cursor without removing its inventory byte.
const SCRAPER_ITEM: usize = 0x23;

#[test]
fn manure_grant_at_0x218d6_preserves_nonzero_inventory_bytes() {
    for enabled in [0, 1, 2, 255] {
        let Some(root) = motionvm_adgames_testutil::game_data() else {
            return;
        };
        let data = GameData::load(&root).expect("shipping game data");
        let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 11, true)
            .expect("service-yard fixture");
        game.scene.location = 11;
        game.flags[flags::MANURE_PLACED] = 1;
        game.items.cursors[items::BAT_DROPPINGS] = enabled;
        game.items.cursors[SCRAPER_ITEM] = 2;
        game.scene.show_object(0x61);
        game.scene.enable_slot(4);

        handle(&mut game, 0x23, 4).unwrap();

        assert_eq!(game.items.cursors[items::BAT_DROPPINGS], enabled.max(1));
        assert_eq!(game.items.cursors[SCRAPER_ITEM], 2);
        assert_eq!(game.input.cursor, 0x20);
        assert_eq!(game.flags[flags::MANURE_PLACED], 0);
        assert_eq!(game.scene.objects[11][0x61].drawn, 0);
        assert_eq!(game.scene.hotspots[11][4].enabled, 0);
        assert_eq!(game.actors.actor_swap_deadline, 0);
    }
}

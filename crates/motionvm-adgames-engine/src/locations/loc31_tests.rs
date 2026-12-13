//! Funnel return byte preservation at `CRAZY.EXE 0x333A3..0x333E0`.

use super::frame;
use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::items;
use std::sync::{Arc, Mutex};

#[test]
fn funnel_return_at_0x333a3_preserves_nonzero_inventory_bytes() {
    let Some(root) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    for enabled in [0, 1, 2, 255] {
        let data = GameData::load(&root).expect("shipping game data");
        let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 31, true).unwrap();
        game.scene.location = 31;
        game.scene.show_object(0x58);
        game.scene.frame[super::LIQUID_ANIMATION_OBJECT] = 28;
        game.items.cursors[items::FUNNEL] = enabled;

        frame(&mut game).unwrap();

        assert_eq!(game.items.cursors[items::FUNNEL], enabled.max(1));
        assert_eq!(game.items.cursors[2], 0);
        assert_eq!(game.input.cursor, 2);
        assert!(!game.scene.object_drawn(0x58));
        assert!(game.scene.object_drawn(0x55));
    }
}

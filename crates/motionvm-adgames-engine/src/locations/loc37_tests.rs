//! Key transaction byte preservation at `CRAZY.EXE 0x36ACF..0x36AEF`.

use super::frame;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::{Game, flags, items};
use std::sync::{Arc, Mutex};

#[test]
fn key_transaction_at_0x36acf_preserves_nonzero_inventory_bytes() {
    let Some(root) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    for enabled in [0, 1, 2, 255] {
        let data = GameData::load(&root).expect("shipping game data");
        let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 37, true).unwrap();
        game.scene.location = 37;
        game.flags[flags::CHAPTER] = 3;
        game.flags[flags::WITHDRAWAL_CHAPTER] = 3;
        game.account.money_pending = 25;
        game.items.cursors[items::KEY_IMPRESSION] = 1;
        game.items.cursors[items::KEY] = enabled;
        game.room.deadlines[super::KEY_TRANSACTION_TIMER] = 1000;
        game.clock.ticks = 1001;

        frame(&mut game).unwrap();

        assert_eq!(game.items.cursors[items::KEY], enabled.max(1));
        assert_eq!(game.items.cursors[items::KEY_IMPRESSION], 0);
        assert_eq!(game.input.cursor, 0x1B);
        assert_eq!(game.account.money_pending, 0);
        assert_eq!(game.dialogue.item, 0x78);
        assert_eq!(game.room.deadlines[super::KEY_TRANSACTION_TIMER], 0);
    }
}

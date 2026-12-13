//! Raw item-grant regressions for `CRAZY.EXE` branches `0x27692` and `0x26FAB`.

use super::handle;
use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::flags;
use crate::game::Phase;
use crate::items;
use std::sync::{Arc, Mutex};

/// `0x2767E`: the item removed by the painted-brush conversion.
const PLAIN_BRUSH: usize = 0x18;

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 17, true)
        .expect("original props-room fixture");
    game.boot.phase = Phase::Play;
    game.boot_state_post();
    game.flags[flags::CHAPTER] = 3;
    game.flags[flags::SOUND_MODE] = 0;
    game.flags[flags::SPEECH_MODE] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

#[test]
fn painted_brush_grant_preserves_nonzero_raw_bytes_at_0x27692() {
    for enabled in [0, 1, 2, 255] {
        let Some(mut game) = fixture() else { return };
        game.items.cursors[items::PAINTED_BRUSH] = enabled;
        game.items.cursors[PLAIN_BRUSH] = 1;
        handle(&mut game, 0x18, 10).expect("original brush conversion branch");
        assert_eq!(
            game.items.cursors[items::PAINTED_BRUSH],
            if enabled == 0 { 1 } else { enabled },
            "0x27692 skips the grant for every nonzero original item byte"
        );
        assert_eq!(
            game.items.cursors[PLAIN_BRUSH], 0,
            "0x2767E consumes the brush"
        );
        assert_eq!(
            game.input.cursor, 0x0D,
            "0x276B1 selects the result regardless of its byte"
        );
        assert_eq!(
            game.flags[flags::BRUSH_CONVERTED],
            1,
            "0x27666 records conversion"
        );
    }
}

#[test]
fn returned_cable_grant_preserves_nonzero_raw_bytes_at_0x26fab() {
    for enabled in [0, 1, 2, 255] {
        let Some(mut game) = fixture() else { return };
        game.items.cursors[items::GUITAR_CABLE] = enabled;
        game.flags[flags::THIRD_CHAPTER_STAGE] = 9;
        game.scene.hide_object(0x63);
        game.scene.show_object(0x56);
        handle(&mut game, 6, 4).expect("original cable return branch");
        assert_eq!(
            game.items.cursors[items::GUITAR_CABLE],
            if enabled == 0 { 1 } else { enabled },
            "0x26FAB skips the grant for every nonzero original item byte"
        );
        assert_eq!(
            game.input.cursor, 2,
            "0x26FE8 selects the ordinary use cursor"
        );
        assert_eq!(
            game.flags[flags::THIRD_CHAPTER_STAGE],
            10,
            "0x26F8F advances the chapter stage"
        );
        assert_eq!(
            game.room.deadlines[2], 1010,
            "0x26F9E arms the strict ten-tick continuation"
        );
    }
}

//! Read-only child seed inspection at MEMORY `0x124C2..0x124CA`, before its 121 draws.

use super::Game;
use crate::audio::Mixer;
use crate::children::ChildKey;
use crate::children::session::{ChildLaunch, ChildReturn, Session};
use crate::data::GameData;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

#[test]
fn memory_0x124c2_seed_is_sampled_after_fade_and_survives_later_irqs() {
    let Some(root) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 14, true).unwrap();
    game.boot.phase = Phase::Play;
    game.set_bios_ticks(0x12F0);
    game.start_child(ChildLaunch::MemoryHard, ChildReturn::ArenaMemory)
        .unwrap();
    for _ in 0..63 {
        game.retrace().unwrap();
        assert_eq!(game.inspect().child_seed, None);
    }
    game.set_bios_ticks(0x3456);
    game.retrace().unwrap();
    assert_eq!(game.inspect().child_seed, Some(0x56));
    let Some(Session::Memory(memory)) = game
        .child
        .call
        .as_ref()
        .and_then(|call| call.session.as_ref())
    else {
        panic!("the original launcher fade must construct hard Memory");
    };
    let expected_random_state = (0..121).fold(0x56_u32, |state, _| {
        state.wrapping_mul(0x41C6_4E6D).wrapping_add(0x3039)
    });
    assert_eq!(memory.state().random_seed, expected_random_state);
    for _ in 0..16 {
        game.tick().unwrap();
        assert_eq!(game.inspect().child_seed, Some(0x56));
    }
    assert_ne!(game.inspect().bios_ticks, 0x3456);
    game.set_child_key(ChildKey::Escape, true);
    for _ in 0..20 {
        game.tick().unwrap();
        if game.active_child().is_none() {
            break;
        }
    }
    assert_eq!(game.active_child(), None);
    assert_eq!(game.inspect().child_seed, None);
}

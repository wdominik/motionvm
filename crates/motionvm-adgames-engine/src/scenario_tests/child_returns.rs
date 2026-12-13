//! What each room does when a child program returns to it.

use crate::audio::{Mixer, SharedMixer};
use crate::data::GameData;
use crate::game::{Game, Phase};
use crate::locations::{loc11, loc12, loc13, loc17, loc19, loc20, loc42};
use std::sync::{Arc, Mutex};

fn fixture(location: u32, chapter: u8) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mixer: SharedMixer = Arc::new(Mutex::new(Mixer::new(22050)));
    let mut game = Game::new(data, mixer, location, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = location;
    game.flags[0x10] = chapter;
    game.flags[2..10].fill(0);
    game.clock.ticks = 1000;
    Some(game)
}

#[test]
fn generator_accepts_only_eleven_and_consumes_three_parts_before_arena_entry() {
    for result in [-1, 0, 1, 10, 11, 12, 256] {
        let Some(mut game) = fixture(11, 4) else {
            return;
        };
        for item in [0x0F, 0x52, 0x36] {
            game.items.cursors[item] = 255;
        }
        game.flags[0x24E] = 1;
        game.flags[0xA3] = 9;
        loc11::complete_generator(&mut game, result).unwrap();
        if result == 11 {
            assert_eq!(game.flags[0x24E], 2);
            assert_eq!(game.flags[0xA3], 10);
            assert_eq!(game.scene.location, 13);
            assert!(game.is_blocked());
            for item in [0x0F, 0x52, 0x36] {
                assert_eq!(game.items.cursors[item], 0);
            }
            assert_eq!(game.input.cursor, 0);
        } else {
            assert_eq!(game.scene.location, 11);
            assert_eq!((game.flags[0x24E], game.flags[0xA3]), (1, 9));
            for item in [0x0F, 0x52, 0x36] {
                assert_eq!(game.items.cursors[item], 255);
            }
        }
    }
}

#[test]
fn popcorn_success_and_failure_keep_distinct_hotspots_and_final_status_bytes() {
    for result in [-1, 0, 1, 11, 12, 13, 256] {
        let Some(mut game) = fixture(12, 2) else {
            return;
        };
        game.flags[0x96] = 1;
        game.flags[0x24C] = 1;
        game.scene.hide_object(0x51);
        game.scene.hide_object(0x52);
        game.scene.disable_slot(6);
        game.scene.disable_slot(7);
        loc12::complete_popcorn(&mut game, result).unwrap();
        let success = result == 11;
        assert_eq!(game.flags[0x96], if success { 3 } else { 1 });
        assert_eq!(game.flags[0x24C], u8::from(success));
        assert_eq!(game.scene.object_drawn(0x51), success);
        assert_eq!(game.scene.object_drawn(0x52), !success);
        assert_eq!(game.scene.hotspots[12][6].enabled, i16::from(success));
        assert_eq!(game.scene.hotspots[12][7].enabled, i16::from(!success));
        assert_eq!(
            game.items.cursors[0x28], 0,
            "return object does not grant the coin yet"
        );
    }
}

#[test]
fn miniature_accepts_only_eleven_for_both_actor_paths() {
    for actor in [0, 0x24] {
        for result in [0, 1, 10, 11, 12, 13] {
            let Some(mut game) = fixture(17, 3) else {
                return;
            };
            game.actors.player_object_base = actor;
            game.flags[0xA2] = 8;
            game.flags[0x250] = 1;
            loc17::complete_miniature(&mut game, result).unwrap();
            assert_eq!(game.flags[0xA2], if result == 11 { 9 } else { 8 });
            assert_eq!(game.flags[0x250], if result == 11 { 2 } else { 1 });
        }
    }
}

#[test]
fn arena_failure_clears_show_lock_only_after_the_blocking_backstage_return() {
    let Some(mut game) = fixture(13, 3) else {
        return;
    };
    game.flags[0x9C] = 5;
    game.flags[0xDD] = 1;
    loc13::complete_memory(&mut game, 2).unwrap();
    assert_eq!(game.scene.location, 14);
    assert!(game.is_blocked());
    assert_eq!(game.flags[0xDD], 1);
    for _ in 0..50 {
        game.tick().unwrap();
        if !game.is_blocked() {
            break;
        }
    }
    assert!(!game.is_blocked());
    assert_eq!(game.flags[0xDD], 0);
    assert_eq!(game.flags[0x9C], 5);
    let Some(mut game) = fixture(13, 3) else {
        return;
    };
    game.flags[0x9C] = 5;
    game.flags[0xDD] = 1;
    loc13::complete_memory(&mut game, 1).unwrap();
    assert_eq!(game.scene.location, 13);
    assert_eq!(game.flags[0x9C], 8);
    assert_eq!(game.flags[0xDD], 0);
}

#[test]
fn ladder_zero_alone_starts_chapter_five_and_nonzero_resumes_later_deadlines() {
    let Some(mut game) = fixture(19, 4) else {
        return;
    };
    game.flags[0x41] = 9;
    loc19::complete_ladder(&mut game, 0).unwrap();
    assert_eq!(game.flags[0x10], 5);
    assert_eq!(game.flags[0x41], 0);
    assert_eq!(game.scene.location, 48);
    assert!(game.is_blocked());
    for result in [-1, 1, 2, 3, 11] {
        let Some(mut game) = fixture(19, 4) else {
            return;
        };
        game.flags[0x41] = 9;
        game.room.room_transition_deadline = 999;
        loc19::complete_ladder(&mut game, result).unwrap();
        assert_eq!(game.flags[0x10], 4);
        assert_eq!(game.flags[0x41], 9);
        assert_eq!(game.room.rental.blink_deadline, 1030);
        assert_eq!(game.room.room_transition_deadline, 0);
        assert_eq!(game.dialogue.item, 0x22B);
    }
}

#[test]
fn strudel_page_delay_begins_only_when_page_returns() {
    let Some(mut game) = fixture(20, 2) else {
        return;
    };
    game.flags[0xA1] = 8;
    game.items.cursors[0x31] = 1;
    loc20::complete_strudel(&mut game, 11).unwrap();
    assert_eq!(game.flags[0x24D], 2);
    assert_eq!(game.flags[0xA1], 9);
    assert_eq!(game.items.cursors[0x31], 0);
    assert_eq!(game.modal_page_index(), Some(1));
    assert_eq!(game.room.deadlines[5], 0);
    game.clock.ticks = 1234;
    loc20::after_strudel_page(&mut game);
    assert_eq!(game.room.deadlines[5], 1254);
}

#[test]
fn all_six_lockers_reject_every_nonwinning_mastermind_status() {
    for result in [-1, 0, 2, 3, 4, 11] {
        for slot in 5..=10 {
            let Some(mut game) = fixture(42, 5) else {
                return;
            };
            let flags = game.flags;
            let objects = game.scene.objects[42];
            loc42::complete_locker(&mut game, slot, result).unwrap();
            assert_eq!(game.flags, flags);
            for (a, b) in game.scene.objects[42].iter().zip(objects) {
                assert_eq!(a.drawn, b.drawn);
            }
        }
    }
}

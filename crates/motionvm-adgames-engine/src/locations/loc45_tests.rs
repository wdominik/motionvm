//! ATM entry, keypad, and timer tests against `0x38F38`, `0x391D0`, and `0x397D4`.

use super::*;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn finish_blocking(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().expect("blocking room transition");
    }
    panic!("room transition did not finish");
}

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping data");
    // Verify the two-byte prefix independently against the shipped data.
    assert_eq!(data.exe.data_disp_string(0x52474).unwrap(), INPUT_PREFIX);
    let mut game =
        Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 45, true).expect("game");
    game.boot.phase = Phase::Play;
    game.account.pin = *b"0123";
    game.flags[flags::CHAPTER] = 1;
    game.enter_location(45).expect("ATM entry");
    finish_blocking(&mut game);
    Some(game)
}

fn type_pin(game: &mut Game, digits: &str) {
    for key in digits.chars().chain(std::iter::once('\r')) {
        game.key(key).expect("ATM key");
    }
}

#[test]
fn keyboard_mapping_matches_ascii_dispatch() {
    assert_eq!(key_slot('0'), Some(0));
    assert_eq!(key_slot('9'), Some(9));
    assert_eq!(key_slot('\r'), Some(10));
    assert_eq!(key_slot('\u{1b}'), Some(11));
    assert_eq!(key_slot('\n'), None);
    assert_eq!(key_slot('９'), None);
    assert_eq!(key_slot('\u{8}'), None);
}

#[test]
fn pin_zero_length_limit_and_success_follow_original_branches() {
    let Some(mut game) = fixture() else { return };
    handle(&mut game, 7, 0).unwrap();
    assert_eq!(game.account.atm_input, "/0");
    game.key('\r').unwrap();
    assert_eq!(game.flags[flags::ATM_SUBMISSIONS], 0);
    for key in "01234".chars() {
        game.key(key).unwrap();
    }
    assert_eq!(game.account.atm_input, "/00123");
    assert!(game.scene.object_drawn(0x5F));
    assert!(!game.scene.object_drawn(0x5E));
    game.key('\r').unwrap();
    assert_eq!(game.flags[flags::ATM_PHASE], 1);
    assert_eq!(game.flags[flags::ATM_SUBMISSIONS], 1);
    assert_eq!(game.account.atm_input, INPUT_PREFIX);
    assert!(game.scene.object_drawn(0x62));
    assert!(!game.scene.object_drawn(0x5F));
}

#[test]
fn third_submission_exits_even_when_correct() {
    let Some(mut game) = fixture() else { return };
    type_pin(&mut game, "9999");
    assert_eq!(game.flags[flags::ATM_PHASE], 0);
    assert_eq!(game.flags[flags::ATM_SUBMISSIONS], 1);
    assert!(game.scene.object_drawn(0x66));
    type_pin(&mut game, "9999");
    assert_eq!(game.scene.location, 45);
    type_pin(&mut game, "0123");
    assert_eq!(game.scene.location, 0);
    assert_eq!(game.flags[flags::ATM_SUBMISSIONS], 3);
}

#[test]
fn balance_withdrawal_and_insufficient_funds_preserve_menu_rules() {
    let Some(mut game) = fixture() else { return };
    type_pin(&mut game, "0123");
    game.key('1').unwrap();
    assert_eq!(game.flags[flags::ATM_PHASE], 2);
    assert_eq!(game.subtitles.channels[1].text, "1000");
    assert_eq!(
        (game.subtitles.channels[1].x, game.subtitles.channels[1].y),
        (0x73, 0x54)
    );
    game.key('2').unwrap();
    assert_eq!(game.flags[flags::ATM_PHASE], 2);
    game.key('\u{1b}').unwrap();
    assert_eq!(game.flags[flags::ATM_PHASE], 1);
    assert!(game.subtitles.channels[1].text.is_empty());
    assert_eq!(game.subtitles.channels[1].countdown, 0x48);
    for (choice, amount) in [('1', 50), ('2', 100), ('3', 200)] {
        let balance = game.account.money;
        let cash = game.account.money_pending;
        game.key('2').unwrap();
        game.key(choice).unwrap();
        assert_eq!(game.account.money, balance - amount);
        assert_eq!(game.account.money_pending, cash + amount);
        assert_eq!(game.flags[flags::ATM_PHASE], 1);
        assert_eq!(game.input.cursor, 0x4D);
        assert!(game.items.cursors[0x4D] != 0);
        assert!(game.items.carrying_foreign_money());
    }
    game.account.money = 49;
    game.key('2').unwrap();
    game.key('1').unwrap();
    assert_eq!(game.account.money, 49);
    assert_eq!(game.account.money_pending, 350);
    assert_eq!(game.flags[flags::ATM_PHASE], 1);
    assert_eq!(game.flags[flags::WITHDRAWAL_CHAPTER], 1);
    game.key('3').unwrap();
    assert_eq!(game.scene.location, 0);
}

#[test]
fn frame_deadlines_are_strict_and_rapid_keys_rearm_release() {
    let Some(mut game) = fixture() else { return };
    game.clock.ticks = 100;
    frame(&mut game);
    assert!(game.scene.object_drawn(0x60));
    game.clock.ticks = 101;
    frame(&mut game);
    assert!(!game.scene.object_drawn(0x60));
    assert!(game.scene.object_drawn(0x61));
    game.key('0').unwrap();
    game.clock.ticks = 104;
    game.key('1').unwrap();
    assert_eq!(game.room.deadlines[KEY_RELEASE_TIMER], 109);
    game.clock.ticks = 109;
    frame(&mut game);
    assert!(game.scene.object_drawn(0x50));
    assert!(game.scene.object_drawn(0x51));
    game.clock.ticks = 110;
    frame(&mut game);
    assert!(!game.scene.object_drawn(0x50));
    assert!(!game.scene.object_drawn(0x51));
    assert!(game.scene.object_drawn(0x5D));
}

#[test]
fn entry_at_0x38fa8_selects_use_without_granting_a_non_item_cursor() {
    let Some(mut game) = fixture() else { return };
    for raw_value in [0, 1, 2, 255] {
        game.items.cursors[6] = raw_value;
        let inventory = game.items.cursors;
        handle(&mut game, -1, -1).unwrap();
        assert_eq!(game.input.cursor, 6, "0x38FC5 selects the Use cursor");
        assert_eq!(
            game.items.cursors, inventory,
            "0x38FA8 skips the inventory write below the threshold initialized at 0x3FFE4"
        );
    }
}

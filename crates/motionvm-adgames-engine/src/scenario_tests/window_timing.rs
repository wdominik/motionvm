//! A window that catches up on late frames keeps the input on the ticks it was given for.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::input::{Action, TimedInputQueue};
use std::sync::{Arc, Mutex};

const FRAME: u64 = 1_193_182 * 800 * 449;

fn fixture() -> Option<Game> {
    let path = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&path).expect("original resources");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 0, true)
        .expect("game initialization");
    game.boot.phase = Phase::Play;
    game.boot.opening = 2;
    Some(game)
}

#[test]
fn catch_up_budget_preserves_future_input_and_all_elapsed_time() {
    let Some(mut game) = fixture() else { return };
    let original_mouse = (game.input.mouse_x, game.input.mouse_y);
    let mut input = TimedInputQueue::default();
    input
        .enqueue(u128::from(2 * FRAME), Action::Move { x: 31, y: 42 })
        .unwrap();
    let target = u128::from(3 * FRAME);
    input.advance_to(&mut game, target, FRAME).unwrap();
    assert_eq!(game.elapsed_time_units(), u128::from(FRAME));
    assert_eq!((game.input.mouse_x, game.input.mouse_y), original_mouse);
    input.advance_to(&mut game, target, FRAME).unwrap();
    assert_eq!(game.elapsed_time_units(), u128::from(2 * FRAME));
    assert_eq!((game.input.mouse_x, game.input.mouse_y), (31, 42));
    input.advance_to(&mut game, target, FRAME).unwrap();
    assert_eq!(game.elapsed_time_units(), target);
    assert_eq!(
        game.clock.ticks, 0,
        "three VGA frames precede the first AIL callback"
    );
}

#[test]
fn equal_time_keyboard_events_keep_arrival_order_through_catch_up() {
    let Some(mut game) = fixture() else { return };
    let mut input = TimedInputQueue::default();
    let at = u128::from(FRAME + 1);
    input.enqueue(at, Action::Key('q')).unwrap();
    input.enqueue(at, Action::Key('u')).unwrap();
    input
        .advance_to(&mut game, u128::from(3 * FRAME), FRAME)
        .unwrap();
    assert!(game.account.name.is_empty());
    input
        .advance_to(&mut game, u128::from(3 * FRAME), 2 * FRAME)
        .unwrap();
    assert_eq!(game.account.name, "qu");
}

#[test]
fn clock_or_input_cannot_move_backward_after_the_queue_is_drained() {
    let Some(mut game) = fixture() else { return };
    let mut input = TimedInputQueue::default();
    input
        .enqueue(u128::from(FRAME), Action::Move { x: 10, y: 10 })
        .unwrap();
    input
        .advance_to(&mut game, u128::from(FRAME), FRAME)
        .unwrap();
    assert!(input.enqueue(0, Action::Key('q')).is_err());
    assert!(input.advance_to(&mut game, 0, FRAME).is_err());
    assert_eq!(game.elapsed_time_units(), u128::from(FRAME));
}

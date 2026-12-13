//! Verifies quit-loop state, timing, and palette shutdown against the game
//! loop's contract.

use super::*;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 0, true).unwrap();
    game.boot.phase = Phase::Play;
    game.flags[2..10].fill(0);
    game.boot_state_post();
    game.room.scheduled_scene_deadline = 0;
    game.enter_location(0).unwrap();
    for _ in 0..133 {
        game.retrace().unwrap();
    }
    Some(game)
}

fn finish_entry(game: &mut Game) {
    for edge in 0..201 {
        assert!(game.is_blocked(), "quit entry returned before edge {edge}");
        game.retrace().unwrap();
    }
    assert!(!game.is_blocked());
    assert_eq!(game.scene.location, 48);
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::Quit));
}

fn finish_shutdown(game: &mut Game) {
    assert!(game.exit.quit);
    for edge in 0..64 {
        assert!(!game.has_exited(), "shutdown returned before edge {edge}");
        game.retrace().unwrap();
    }
    assert!(game.has_exited());
    assert_eq!(
        game.presentation.display_palette,
        [0; motionvm_adgames_formats::palette::VGA_BYTES]
    );
}

#[test]
fn alt_q_completes_credits_return_and_outer_keyboard_drain_before_shutdown_fade() {
    let Some(mut game) = fixture() else { return };
    game.queue_quit();
    game.retrace().unwrap();
    finish_entry(&mut game);
    assert_eq!(game.quit_state().unwrap().phase, 13);
    game.queue_key('\u{1b}');
    game.queue_key('d');
    game.retrace().unwrap();
    assert!(game.quit_state().is_none());
    assert!(
        game.input.keyboard.is_empty(),
        "outer400F6 drain resumes after17F99 returns"
    );
    assert_eq!(&game.flags[6..10], &2_u32.to_le_bytes());
    assert!(game.is_blocked(), "3FFFE enters final11580 fade");
    finish_shutdown(&mut game);
}

#[test]
fn menu_quit_publishes_its_release_tail_before_main_checks_the_exit_flag() {
    let Some(mut game) = fixture() else { return };
    game.queue_save_menu();
    game.retrace().unwrap();
    game.input.mouse_x = 225;
    game.input.mouse_y = 148;
    game.input.set_mouse_button(1, true);
    game.retrace().unwrap();
    game.input.set_mouse_button(1, false);
    game.retrace().unwrap();
    finish_entry(&mut game);
    game.queue_key('\u{1b}');
    game.retrace().unwrap();
    assert!(game.exit.quit);
    assert!(!game.has_exited());
    assert!(!game.is_blocked());
    assert!(game.persistence.menu.is_some());
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::SaveMenu));
    let final_menu_pixels = game.presentation.framebuffer.pixels;
    game.retrace().unwrap();
    assert_eq!(
        game.presentation.displayed_framebuffer.pixels,
        final_menu_pixels
    );
    assert!(game.persistence.menu.is_none());
    assert!(game.is_blocked());
    finish_shutdown(&mut game);
}

#[test]
fn final_bank_timer_runs_the_full_helper_and_resumes_its_tail_in_room_forty_eight() {
    let Some(mut game) = fixture() else { return };
    game.room.deadlines[3] = 1;
    game.clock.ticks = 2;
    game.caller.running_cpu = true;
    game.caller.stage = CallerStage::Compose(LoopOwner::World);
    crate::locations::loc00::frame(&mut game).unwrap();
    game.caller.running_cpu = false;
    finish_entry(&mut game);
    assert_eq!(game.quit_state().unwrap().phase, 1);
    // A source continuation must use current ticks/current room. This
    // deliberately supplied tail flag tests1CF4A independently of entry.
    game.flags[0x24] = 1;
    game.clock.ticks = 900;
    game.queue_key('\u{1b}');
    game.retrace().unwrap();
    assert!(game.exit.quit);
    assert_eq!(game.flags[0x24], 0);
    assert_eq!(game.scene.hotspots[48][9].enabled, 1);
    assert_eq!(game.room.deadlines[1], 910);
    assert_eq!(game.actors.idle_deadline, 1050);
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::World));
    game.retrace().unwrap();
    finish_shutdown(&mut game);
}

//! Inventory regressions, run through the whole game, grounded in `0x12E64` and `0x19270`.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::timing::SubTickAudioBudget;
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn bank_game() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mixer = Arc::new(Mutex::new(Mixer::new(22050)));
    let mut game = Game::new(data, mixer, 0, true).expect("game");
    game.boot.phase = Phase::Play;
    game.boot_state_pre();
    game.boot_state_post();
    game.enter_location(0).expect("bank");
    for _ in 0..100 {
        if !game.is_blocked() {
            break;
        }
        game.tick().expect("bank entry fade");
    }
    assert!(
        !game.is_blocked(),
        "bank entry must finish before interaction"
    );
    game.flags[6] = 0;
    game.items.cursors[43] = 1; // Post-account-opening fixture: Cash's EC card.
    game.input.cursor = 0;
    Some(game)
}

fn press(game: &mut Game, x: i32, y: i32) {
    game.input.mouse_x = x;
    game.input.mouse_y = y;
    game.left_click().expect("mouse press");
}

#[test]
fn player_click_uses_all_poses_and_inclusive_rectangle_edges() {
    for base in [0, 0x24] {
        let Some(mut game) = bank_game() else { return };
        game.actors.player_object_base = base;
        game.actors.walk[0].cur_x = 10;
        game.actors.walk[0].cur_y = 20;
        // The original predicate reads the current actor ID, not its drawn bit.
        for offset in [2, 9, 1, 8, 5, 6, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18] {
            game.actors.walk[0].cur_actor = base + offset;
            game.scene.hide_object(base + offset);
            for (x, y) in [(45, 49), (76, 80)] {
                game.input.cursor = 43;
                press(&mut game, x, y);
                assert!(
                    game.items.modal.is_some(),
                    "pose {offset}, boundary ({x},{y})"
                );
                game.key('\u{1b}').unwrap();
            }
        }
        for (x, y) in [(44, 60), (77, 60), (60, 48), (60, 81)] {
            game.input.cursor = 0;
            press(&mut game, x, y);
            assert!(game.items.modal.is_none(), "outside boundary ({x},{y})");
        }
    }
}

#[test]
fn player_inventory_respects_mode_flags_and_rejects_other_actor_poses() {
    let Some(mut game) = bank_game() else { return };
    game.actors.walk[0].cur_x = 10;
    game.actors.walk[0].cur_y = 20;
    game.input.cursor = 0;
    for flag in [0xD0, 0xD1, 0xD2] {
        game.actors.walk[0].cur_actor = game.actors.player_object_base + 2;
        game.flags[flag] = 1;
        press(&mut game, 60, 60);
        assert!(game.items.modal.is_none(), "mode flag {flag:#x}");
        game.flags[flag] = 0;
    }
    for offset in [0, 3, 4, 7, 10, 0x11, 0x12, 0x19] {
        game.actors.walk[0].cur_actor = game.actors.player_object_base + offset;
        press(&mut game, 60, 60);
        assert!(game.items.modal.is_none(), "ineligible pose {offset:#x}");
    }
}

#[test]
fn room_loading_inventory_gate_remains_set_until_the_last_fade_returns() {
    let Some(mut game) = bank_game() else { return };
    assert_eq!(game.flags[0xD2], 0);
    game.enter_location(45).unwrap();
    assert_eq!(game.flags[0xD2], 1);
    for _ in 0..40 {
        if !game.is_blocked() {
            break;
        }
        assert_eq!(game.flags[0xD2], 1);
        game.tick().unwrap();
    }
    assert!(!game.is_blocked());
    assert_eq!(game.flags[0xD2], 0);
    game.fade_in();
    assert_eq!(
        game.flags[0xD2], 0,
        "a direct fade does not arm the room-entry gate"
    );
}

#[test]
fn sampled_right_press_releases_the_cash_cursor_for_card_selection() {
    let Some(mut game) = bank_game() else { return };
    game.input.cursor = 0x4D; // Cash selected by the ATM withdrawal.
    game.open_inventory().unwrap();
    assert_eq!(game.input.cursor, 0x4D);
    game.input.set_mouse_button(2, true);
    game.tick().unwrap();
    assert_eq!(game.input.cursor, 2);
    game.tick().unwrap();
    assert_eq!(
        game.input.cursor, 2,
        "a held button must not toggle on every poll"
    );
    game.input.set_mouse_button(2, false);
    game.tick().unwrap();
    game.input.mouse_x = 76;
    game.input.mouse_y = 52;
    game.input.set_mouse_button(1, true);
    game.tick().unwrap();
    game.input.set_mouse_button(1, false);
    game.tick().unwrap();
    assert_eq!(game.input.cursor, 43);
}

#[test]
fn modal_ticks_and_audio_continue_while_world_deadlines_and_frames_wait() {
    let Some(mut game) = bank_game() else { return };
    game.walk_to(1, 2);
    game.room.deadlines[3] = game.clock.ticks + 1; // The bank ending timer would quit if its frame ran.
    let sample = VocSample::parse(game.data.files_bytes("door.voc").unwrap()).unwrap();
    // Six divisor-9943 IRQs make up the shorter legacy interval. This bound
    // lets the complete sample play for every phase of AIL's 6/7 cadence.
    let sample_ticks = (u64::try_from(sample.pcm.len()).unwrap() * 1_193_182)
        .div_ceil(u64::from(sample.rate) * 6 * 9_943)
        + 2;
    let elapsed = u32::try_from(sample_ticks.max(40)).unwrap();
    {
        let mut mixer = game.mixer.lock().unwrap();
        mixer.stop_xmi();
        mixer.play_voc(sample);
    }
    game.subtitles.channels[2].countdown = elapsed + 10;
    game.open_inventory().unwrap();
    let frames = game.scene.frame;
    let timers = game.room.deadlines;
    let walk_deadline = game.actors.walk_deadline;
    let animation_tick = game.scene.last_animation_tick;
    let start = game.clock.ticks;
    let started_units = game.elapsed_time_units();
    let mut budget = SubTickAudioBudget::default();
    let mut mixed_frames = 0_u64;
    let mut heard_audio = false;
    let mut advance_audio = |game: &Game, units| {
        // Use the same hardware-boundary callback as the replay tool;
        // audio advances while the world loop is suspended.
        let frames = budget.frames(22_050, units);
        mixed_frames += u64::try_from(frames).unwrap();
        let mut buffer = vec![0.0; frames * 2];
        game.mixer.lock().unwrap().fill(&mut buffer);
        heard_audio |= buffer.iter().any(|&sample| sample != 0.0);
    };
    for _ in 0..elapsed {
        game.tick_with_clock(|_| {}, &mut advance_audio).unwrap();
        assert_eq!(game.scene.location, 0);
        assert_eq!(game.scene.frame, frames);
        assert_eq!(game.room.deadlines, timers);
        assert_eq!(game.actors.walk_deadline, walk_deadline);
        assert_eq!(game.actors.walk_destination, Some(1));
        assert_eq!(game.scene.last_animation_tick, animation_tick);
        assert!(
            !game.exit.quit,
            "the bank frame handler must remain blocked"
        );
        assert_eq!(game.flags[0x11], 0, "inventory is not a conversation");
    }
    // A completed source frame can precede the first CPU pass after its IRQ.
    // Resume at the next retrace before checking the modal subtitle consumer.
    const FRAME_UNITS: u128 = 1_193_182 * 800 * 449;
    let until_retrace = FRAME_UNITS - game.elapsed_time_units() % FRAME_UNITS;
    game.advance_hardware(u64::try_from(until_retrace).unwrap(), &mut advance_audio)
        .unwrap();
    assert_eq!(game.clock.ticks, start + elapsed);
    let elapsed_units = game.elapsed_time_units() - started_units;
    assert_eq!(
        u128::from(mixed_frames),
        elapsed_units * 22_050 / (1_193_182_u128 * 25_175_000)
    );
    assert_eq!(game.subtitles.channels[2].countdown, 10);
    assert!(heard_audio);
    assert!(!game.mixer.lock().unwrap().voc_playing());
    game.key('\u{1b}').unwrap();
    assert!(game.items.modal.is_none());
    game.tick().unwrap();
    assert_eq!(
        game.scene.location, 1,
        "the expired walk deadline runs after closing"
    );
}

#[test]
fn selection_uses_press_hit_on_release_and_survives_closing() {
    let Some(mut game) = bank_game() else { return };
    game.open_inventory().unwrap();
    assert_eq!(game.input.cursor, 2);
    press(&mut game, 70, 50);
    game.tick().unwrap();
    assert_eq!(game.input.cursor, 2, "press alone cannot select an item");
    game.input.mouse_x = 319;
    game.input.mouse_y = 199;
    game.left_release().unwrap();
    assert_eq!(game.input.cursor, 43, "release uses the original press hit");
    assert!(
        game.items.modal.is_some(),
        "selection does not close the panel"
    );
    press(&mut game, 48, 130);
    assert!(game.items.modal.is_some(), "close also waits for release");
    game.left_release().unwrap();
    assert!(game.items.modal.is_none());
    assert_eq!(
        game.input.cursor, 43,
        "held EC card must survive panel close"
    );
}

#[test]
fn dialogue_and_opening_modes_do_not_open_inventory() {
    let Some(mut game) = bank_game() else { return };
    game.start_item(2);
    assert_eq!(game.flags[0x11], 1);
    game.open_inventory().unwrap();
    assert!(game.items.modal.is_none());
    game.flags[0x11] = 0;
    for opening in 1..=4 {
        game.boot.opening = opening;
        game.open_inventory().unwrap();
        assert!(game.items.modal.is_none(), "opening phase {opening}");
    }
    game.boot.opening = 0;
    for phase in [Phase::Intro, Phase::CursorSelect] {
        game.boot.phase = phase;
        game.open_inventory().unwrap();
        assert!(game.items.modal.is_none());
    }
    game.boot.phase = Phase::Play;
    game.open_inventory().unwrap();
    assert!(game.items.modal.is_some());
}

#[test]
fn selected_ec_card_reaches_atm_through_the_original_bank_hotspot() {
    let Some(mut game) = bank_game() else { return };
    game.open_inventory().unwrap();
    press(&mut game, 70, 50);
    game.left_release().unwrap();
    game.key('\u{1b}').unwrap();
    assert_eq!(game.input.cursor, 43);
    assert!(game.items.modal.is_none());
    // Find a real hit in original location-0 slot 4, without forcing a slot or
    // teleporting to location 45. This exercises the game's polygon dispatch.
    let point = (0..200)
        .find_map(|y| {
            (0..320).find_map(|x| {
                game.input.mouse_x = x;
                game.input.mouse_y = y;
                (game.hit_test() == 4).then_some((x, y))
            })
        })
        .expect("enabled original ATM hotspot");
    press(&mut game, point.0, point.1);
    assert_eq!(game.scene.location, 45);
    assert_eq!(game.input.cursor, 6);
    assert_eq!(game.account.atm_input, "/0");
    assert!(game.scene.object_drawn(0x60), "ATM welcome screen");
}

#[test]
fn looking_at_ec_card_uses_original_line_and_save_menu_suspends_inventory() {
    let Some(mut game) = bank_game() else { return };
    game.open_inventory().unwrap();
    game.right_click();
    assert_eq!(game.input.cursor, 7);
    press(&mut game, 70, 50);
    game.left_release().unwrap();
    crate::content_tests::assert_text(
        &(game.subtitles.channels[0].text),
        0x98BB0,
        28,
        0x5B34946C7599182F,
    );
    assert_eq!(game.subtitles.channels[0].color, 0xE0);
    assert_eq!(game.subtitles.channels[0].cardinal_outline, 0x99);
    assert_eq!(game.subtitles.channels[0].diagonal_outline, 0x80);
    press(&mut game, 180, 130);
    game.left_release().unwrap();
    assert!(game.save_menu_state().is_some());
    assert!(
        game.items.modal.is_some(),
        "nested save menu retains the inventory caller"
    );
}

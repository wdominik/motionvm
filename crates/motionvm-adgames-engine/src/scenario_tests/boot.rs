//! Boot-order regressions from `0x188B2..0x188BE` and `0x1A160..0x1A17A`.
//! The original WAHNSINN flag bypasses the manual check after the intro;
//! skipping the intro is a separate front-door option or the Escape key.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn fixture(skip_intro: bool, skip_manual_check: bool) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game resources");
    let mixer = Arc::new(Mutex::new(Mixer::new(22_050)));
    let mut game = Game::new(data, mixer, 0, skip_intro).expect("game initialization");
    game.boot.skip_manual_check = skip_manual_check;
    game.boot().expect("boot");
    finish_transition(&mut game);
    Some(game)
}

fn finish_transition(game: &mut Game) {
    for _ in 0..128 {
        if !game.is_blocked() {
            return;
        }
        game.tick().expect("transition");
    }
    panic!("boot transition did not finish within 128 game ticks");
}

fn assert_opening(game: &Game) {
    assert_eq!(game.boot.phase, Phase::Play);
    assert_eq!(game.scene.location, 0);
    assert_eq!(game.boot.opening, 1);
    assert_eq!(game.dialogue.item, 0);
    assert_eq!(game.dialogue.line_count, 12);
    assert_eq!(
        game.flags[0x11], 1,
        "account-opening dialogue must be active"
    );
    assert_eq!(
        game.flags[0x10], 1,
        "post-check initialization sets chapter 1"
    );
    assert_eq!(game.account.money, 1000);
}

#[test]
fn wahnsinn_keeps_intro_and_skips_only_the_following_manual_check() {
    let Some(mut game) = fixture(false, true) else {
        return;
    };
    assert_eq!(game.boot.phase, Phase::Intro);
    assert_eq!(game.scene.location, 48);
    assert_eq!(game.boot.opening, 0);
    assert_eq!(game.boot.intro.case, 0);
    game.key('\u{1b}').expect("Escape skips intro");
    finish_transition(&mut game);
    assert_opening(&game);
}

#[test]
fn explicit_intro_skip_combines_with_wahnsinn_to_start_account_opening() {
    let Some(game) = fixture(true, true) else {
        return;
    };
    assert_opening(&game);
}

#[test]
fn ordinary_intro_skip_preserves_the_manual_check() {
    let Some(game) = fixture(true, false) else {
        return;
    };
    assert_eq!(game.boot.phase, Phase::CursorSelect);
    assert_eq!(game.scene.location, 46);
    assert_eq!(game.boot.opening, 0);
    assert_eq!(game.flags[0x11], 0);
    assert!(!game.subtitles.channels[1].text.is_empty());
    assert!(!game.subtitles.channels[2].text.is_empty());
}

#[test]
fn ordinary_escape_from_intro_also_preserves_the_manual_check() {
    let Some(mut game) = fixture(false, false) else {
        return;
    };
    assert_eq!(game.boot.phase, Phase::Intro);
    game.key('\u{1b}').expect("Escape skips intro");
    finish_transition(&mut game);
    assert_eq!(game.boot.phase, Phase::CursorSelect);
    assert_eq!(game.scene.location, 46);
    assert_eq!(game.boot.opening, 0);
}

#[test]
fn boot_grants_the_original_instant_camera_before_the_ec_card_handover() {
    let Some(mut game) = fixture(true, true) else {
        return;
    };
    assert!(game.items.cursors[0x35] != 0);
    assert!(game.items.cursors[0x54] == 0);
    assert!(
        game.items.cursors[0x2B] == 0,
        "EC card belongs to the later handover"
    );
    let (voice, description) = crate::inventory::look_line(&game.data, 0x35).unwrap();
    assert_eq!(voice, "sp68.voc");
    crate::content_tests::assert_text(&(description), 0x98CE8, 50, 0x168DF4883434A322);
    assert!(game.data.voc_bytes(&voice).is_ok());

    // The boot writes target these cursor bytes, rather than inventing a
    // blanket inventory reset. Intro cursor 0x54 must be retired explicitly.
    game.items.cursors[0x54] = 1;
    game.boot_state_pre();
    assert!(game.items.cursors[0x54] == 0);
    assert!(game.items.cursors[0x35] != 0);
    assert_eq!(game.input.cursor, 0x35);
}

#[test]
fn opening_dialogues_rearm_the_clerk_cycle_until_their_last_dialogue_tick() {
    let tick_and_resume_loop = |game: &mut Game| {
        game.tick().unwrap();
        // Opening rearming belongs to the CPU loop, not the IRQ. Resume its
        // next retrace wait after the source-frame capture returned by tick.
        const FRAME_UNITS: u128 = 1_193_182 * 800 * 449;
        let until_retrace = FRAME_UNITS - game.elapsed_time_units() % FRAME_UNITS;
        game.advance_hardware(u64::try_from(until_retrace).unwrap(), |_, _| {})
            .unwrap();
    };
    for opening in [1, 3] {
        let Some(mut game) = fixture(true, true) else {
            return;
        };
        if opening == 3 {
            game.end_dialogue();
            game.start_item(1);
            game.boot.opening = 3;
        }
        for _ in 0..10 {
            tick_and_resume_loop(&mut game);
            assert_eq!(game.room.bank_scenery_deadline, game.clock.ticks + 80);
            assert_eq!(game.room.bank_scenery_step, 0);
        }
        let last_dialogue_tick = game.clock.ticks;
        game.key('\u{1b}').expect("skip opening dialogue");
        assert_eq!(game.flags[0x11], 0);
        assert_eq!(game.room.bank_scenery_deadline, last_dialogue_tick + 80);
        for _ in 0..79 {
            tick_and_resume_loop(&mut game);
            assert_eq!(
                game.room.bank_scenery_step, 0,
                "clerk cycle must remain deferred"
            );
        }
        assert_eq!(game.clock.ticks, last_dialogue_tick + 79);
        assert!(game.scene.object_drawn(0x57));
        tick_and_resume_loop(&mut game);
        assert_eq!(game.clock.ticks, last_dialogue_tick + 80);
        assert_eq!(game.room.bank_scenery_step, 1);
        assert!(game.scene.object_drawn(0x59));
        assert!(!game.scene.object_drawn(0x57));
    }
}

#[test]
fn ordinary_dialogue_does_not_rearm_the_opening_clerk_deadline() {
    let Some(mut game) = fixture(true, true) else {
        return;
    };
    game.end_dialogue();
    game.boot.opening = 0;
    game.start_item(2);
    game.room.bank_scenery_deadline = 1234;
    game.tick().unwrap();
    assert_eq!(game.room.bank_scenery_deadline, 1234);
}

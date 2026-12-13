use super::{resume_case, run_case};
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Game;
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game resources");
    let mixer = Arc::new(Mutex::new(Mixer::new(22_050)));
    let mut game = Game::new(data, mixer, 0, false).expect("game initialization");
    game.scene.location = 48;
    game.clock.ticks = 100;
    game.boot.intro.wait_sprite = 0x1E;
    game.boot.intro.wait_kind = 7;
    game.boot.intro.deadline = 123;
    for object in 0x1D..=0x40 {
        game.scene.hide_object(object);
    }
    Some(game)
}

#[test]
fn palette_cases_preserve_the_sprite_and_wait_boundaries() {
    let Some(mut game) = fixture() else { return };
    run_case(&mut game, 3).unwrap();
    assert!(!game.scene.object_drawn(0x1F));
    assert!(!game.scene.object_drawn(0x21));
    assert_eq!(game.boot.intro.wait_sprite, 0x1E);
    assert_eq!(game.boot.intro.wait_kind, 7);
    resume_case(&mut game, 3).unwrap();
    assert!(game.scene.object_drawn(0x1F));
    assert!(game.scene.object_drawn(0x21));
    assert_eq!(
        (game.boot.intro.wait_sprite, game.boot.intro.wait_kind),
        (0x1F, 0x1C)
    );

    let Some(mut game) = fixture() else { return };
    game.scene.show_object(0x1E);
    run_case(&mut game, 10).unwrap();
    assert!(!game.scene.object_drawn(0x1E));
    assert!(!game.scene.object_drawn(0x27));
    assert_eq!(game.boot.intro.wait_sprite, 0x27);
    assert_eq!(game.boot.intro.deadline, 123);
    game.clock.ticks = 200; // Hardware time elapsed while the caller waited.
    resume_case(&mut game, 10).unwrap();
    assert!(game.scene.object_drawn(0x27));
    assert_eq!(game.boot.intro.deadline, 230);

    let Some(mut game) = fixture() else { return };
    run_case(&mut game, 14).unwrap();
    game.clock.ticks = 200;
    resume_case(&mut game, 14).unwrap();
    assert_eq!(
        game.boot.intro.deadline, 123,
        "case 14 does not rearm its wait"
    );
    assert_eq!(
        (game.boot.intro.wait_sprite, game.boot.intro.wait_kind),
        (0x1E, 7)
    );
    assert!(!game.scene.object_drawn(0x28));
    assert!(!game.scene.object_drawn(0x40));
}

#[test]
fn speech_and_dialogue_deadlines_begin_after_the_fade_returns() {
    for (case, wait, sprites) in [
        (16, 110, &[][..]),
        (21, 100, &[0x2A, 0x2B, 0x29][..]),
        (29, 125, &[0x3D, 0x3B, 0x39, 0x34][..]),
    ] {
        let Some(mut game) = fixture() else { return };
        game.flags[6] = 2;
        run_case(&mut game, case).unwrap();
        assert_eq!(game.boot.intro.deadline, 123);
        assert!(!game.boot.intro.pending_line);
        assert!(!game.mixer.lock().unwrap().voc_playing());
        for &sprite in sprites {
            assert!(!game.scene.object_drawn(sprite));
        }
        if case == 29 {
            assert!(
                game.scene.object_drawn(0x40),
                "background is shown before the ramp"
            );
        }
        game.clock.ticks = 200;
        resume_case(&mut game, case).unwrap();
        assert_eq!(game.boot.intro.deadline, 200 + wait);
        assert_eq!(game.boot.intro.wait_kind, 0x63);
        assert!(game.boot.intro.pending_line);
        assert!(game.mixer.lock().unwrap().voc_playing());
        for &sprite in sprites {
            assert!(game.scene.object_drawn(sprite));
        }
    }
}

#[test]
fn fade_out_preserves_visible_scene_until_its_continuation() {
    for (case, wait, sprites) in [
        (19, 10, &[0x28, 0x40][..]),
        (28, 5, &[0x28, 0x2D, 0x33, 0x40][..]),
    ] {
        let Some(mut game) = fixture() else { return };
        game.boot.intro.wait_sprite = 0x28;
        for &sprite in sprites {
            game.scene.show_object(sprite);
        }
        game.subtitles.channels[2].text = "existing subtitle".into();
        game.subtitles.channels[2].seed = 72;
        game.subtitles.channels[2].countdown = 25;
        run_case(&mut game, case).unwrap();
        for &sprite in sprites {
            assert!(game.scene.object_drawn(sprite));
        }
        assert_eq!(game.subtitles.channels[2].text, "existing subtitle");
        assert_eq!(game.subtitles.channels[2].countdown, 25);
        assert_eq!(game.boot.intro.deadline, 123);
        game.clock.ticks = 200;
        resume_case(&mut game, case).unwrap();
        for &sprite in sprites {
            assert!(!game.scene.object_drawn(sprite));
        }
        assert!(game.subtitles.channels[2].text.is_empty());
        assert_eq!(game.subtitles.channels[2].countdown, 72);
        assert_eq!(game.boot.intro.deadline, 200 + wait);
    }
}

//! The dialogue lifecycle, held to the instructions that run it, on states
//! set up directly rather than played to.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::persistence;
use motionvm_adgames_formats::voc::VocSample;
use motionvm_adgames_formats::xmi::XmiSong;
use std::sync::{Arc, Mutex};

fn fixture(room: u32, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game =
        Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), room, true).expect("game");
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 36 - actor;
    game.boot_state_post();
    game.scene.location = room;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.flags[0xE] = 2;
    game.clock.ticks = 100;
    Some(game)
}

fn play_sample(game: &Game) {
    let sample = VocSample::parse(game.data.voc_bytes("DOOR2.VOC").unwrap()).unwrap();
    game.mixer.lock().unwrap().play_voc(sample);
    assert!(game.mixer.lock().unwrap().voc_playing());
}

#[test]
fn teardown_clears_zero_heads_as_raw_words_in_both_actor_setups() {
    for actor in [0, 36] {
        let Some(mut game) = fixture(13, actor) else {
            return;
        };
        // 16E2E and16E52 are unconditional WORD stores. Their argument loads
        // are separate from the later guarded secondary-head stores.
        assert_eq!(
            game.data.exe.va_slice(0x16E2E, 10).unwrap(),
            &[0x66, 0xC7, 0x84, 0x90, 0x9E, 0xD2, 2, 0, 0, 0]
        );
        assert_eq!(
            game.data.exe.va_slice(0x16E52, 10).unwrap(),
            &[0x66, 0xC7, 0x84, 0x90, 0x9E, 0xD2, 2, 0, 0, 0]
        );
        for scene in [0x19, 0x1A, 0x1C, 0x1D, 0x1E, 0x1F] {
            game.start_item(scene);
            assert_eq!(game.dialogue.player_talk, 0, "scene {scene:x}");
            assert_eq!(game.dialogue.actor, 0, "scene {scene:x}");
        }
        for scene in [0x17, 0x5D, 0x65, 0x66, 0x80, 0x81, 0x82, 0x83, 0x89, 0x8E] {
            game.start_item(scene);
            assert_eq!(game.dialogue.npc_talk_a, 0, "scene {scene:x}");
        }
        for (room, scene) in [(13, 0x19), (39, 0x80)] {
            game.scene.location = room;
            game.actors.walk[usize::try_from(room).unwrap()].cur_actor = actor + 1;
            for sprite_type in [-1, 0, 1] {
                for drawn in [-1, 0, 1, 2] {
                    game.start_item(scene);
                    game.scene.objects[usize::try_from(room).unwrap()][0].typ = sprite_type;
                    game.scene.objects[usize::try_from(room).unwrap()][0].drawn = drawn;
                    game.scene.frame[0] = 17;
                    game.end_dialogue();
                    assert_eq!(
                        game.scene.objects[usize::try_from(room).unwrap()][0].drawn,
                        0
                    );
                    assert_eq!(
                        game.scene.frame[0], 17,
                        "raw store does not restart animation"
                    );
                    let saved = persistence::snapshot(&game, -1).unwrap();
                    assert_eq!(
                        saved
                            .object(usize::try_from(room).unwrap(), 0)
                            .unwrap()
                            .drawn,
                        0
                    );
                }
            }
        }
    }
}

#[test]
fn opening_escape_stops_the_sample_before_returning_and_grants_only_the_card_scene() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    for (site, length) in [(0x1A8B6, 72), (0x1ACB5, 72)] {
        let code = game.data.exe.va_slice(site, length).unwrap();
        assert_eq!(&code[..5], &[0xBA, 0x5C, 0x99, 4, 0]);
        assert_eq!(&code[5..12], &[0x83, 0x3D, 0xA0, 0x2F, 3, 0, 0]);
        assert_eq!(&code[24..34], &[0xC7, 5, 0xA0, 0x2F, 3, 0, 0, 0, 0, 0]);
        assert_eq!(code[67], 0xE8, "teardown follows the sample calls");
    }
    for sound in [0, 1, 2] {
        for (opening, scene) in [(1, 0), (3, 1)] {
            game.boot.opening = opening;
            game.flags[2] = sound;
            game.items.cursors[0x2B] = 0;
            game.input.cursor = 2;
            game.start_item(scene);
            game.dialogue.current_voc = 7;
            game.dialogue.voc_started = 1;
            game.subtitles.channels[1].seed = 31;
            game.subtitles.channels[1].set_text("preserved trailing bytes");
            play_sample(&game);
            game.key('\u{1b}').unwrap();
            assert!(!game.mixer.lock().unwrap().voc_playing());
            assert_eq!(
                (
                    game.flags[0x11],
                    game.dialogue.item,
                    game.dialogue.line_cursor
                ),
                (0, 0, 0)
            );
            assert_eq!(game.dialogue.voc_started, 0);
            assert_eq!(
                game.dialogue.current_voc, 7,
                "teardown preserves the last voice number"
            );
            assert_eq!(game.actors.idle_deadline, 250);
            assert_eq!(game.subtitles.channels[1].countdown, 31);
            assert_eq!(&game.subtitles.channels[1].raw_text[..5], b"\0rese");
            assert_eq!(game.items.cursors[0x2B], u8::from(scene == 1));
            assert_eq!(game.input.cursor, if scene == 1 { 0x2B } else { 2 });
        }
    }
}

#[test]
fn dialogue_music_release_and_restart_use_the_full_speech_dword() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    let song = XmiSong::parse(game.data.files_bytes("zoff02.xmi").unwrap()).unwrap();
    game.flags[2..6].copy_from_slice(&2_u32.to_le_bytes());
    for mode in [0_i32, 1, 2, 0x100, 0x101, i32::MIN, -1] {
        game.flags[6..10].copy_from_slice(&mode.to_le_bytes());
        {
            let mut mixer = game.mixer.lock().unwrap();
            mixer.music_enabled = true;
            mixer.play_xmi(song.clone());
        }
        play_sample(&game);
        game.start_item(2);
        assert_eq!(game.mixer.lock().unwrap().music_playing(), mode == 0);
        assert!(game.mixer.lock().unwrap().voc_playing());
        game.mixer.lock().unwrap().stop_xmi();
        game.end_dialogue();
        assert_eq!(game.mixer.lock().unwrap().music_playing(), mode != 0);
        assert!(game.mixer.lock().unwrap().voc_playing());
    }
    game.flags[6..10].copy_from_slice(&1_u32.to_le_bytes());
    for sound in [0_i32, 1, 2, 0x100, 0x101, i32::MAX, i32::MIN, -1] {
        game.flags[2..6].copy_from_slice(&sound.to_le_bytes());
        game.start_item(2);
        game.end_dialogue();
        let mixer = game.mixer.lock().unwrap();
        assert_eq!(mixer.music_enabled, sound >= 2);
        assert_eq!(mixer.music_playing(), sound >= 2);
    }
}

#[test]
fn cash_card_grants_preserve_nonzero_inventory_bytes_in_both_paths() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    for existing in [0, 1, 2, u8::MAX] {
        for skip in [false, true] {
            game.items.cursors[0x2B] = existing;
            game.input.cursor = 2;
            game.boot.opening = 3;
            game.start_item(1);
            if skip {
                game.key('\u{1b}').unwrap();
                assert_eq!(game.flags[0x11], 0);
            } else {
                game.dialogue.line_cursor = 2;
                assert!(!game.dialogue.lines[2].npc);
                game.frame_step().unwrap();
                assert_eq!(game.dialogue.line_cursor, 3);
                assert_eq!(game.flags[0x11], 1);
            }
            assert_eq!(
                game.items.cursors[0x2B],
                if existing == 0 { 1 } else { existing }
            );
            assert_eq!(game.input.cursor, 0x2B);
        }
    }
}

#[test]
fn dialogue_voice_wait_and_subtitle_comparison_use_signed_dword_values() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    for mode in [0_i32, 1, 2, 0x100, 0x101, i32::MIN, -1] {
        game.flags[6..10].copy_from_slice(&mode.to_le_bytes());
        game.start_item(2);
        game.dialogue.voc_started = 1;
        play_sample(&game);
        game.frame_step().unwrap();
        if mode != 0 {
            assert_eq!(game.dialogue.line_cursor, 0);
            assert_eq!(
                (game.dialogue.line_deadline, game.dialogue.mouth_deadline),
                (125, 125)
            );
            game.mixer.lock().unwrap().stop_voc();
            game.frame_step().unwrap();
            assert_eq!(
                (game.dialogue.line_deadline, game.dialogue.mouth_deadline),
                (106, 0)
            );
            assert_eq!(game.dialogue.voc_started, 0);
        } else {
            assert_eq!(game.dialogue.line_cursor, 1);
        }

        game.start_item(2);
        game.dialogue.voc_started = 0;
        game.subtitles.channels[1].set_text("unchanged subtitle");
        let expected = game.dialogue.lines[0].text.clone();
        game.frame_step().unwrap();
        assert_eq!(game.dialogue.line_cursor, 1);
        assert_eq!(
            game.subtitles.channels[1].text,
            if mode < 2 {
                &expected
            } else {
                "unchanged subtitle"
            }
        );
        assert_eq!(
            game.subtitles.channels[1].seed,
            if mode == 0 { 50 } else { 0x8235 }
        );
    }
}

#[test]
fn every_text_speed_byte_retains_the_original_jump_table_default() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    for speed in u8::MIN..=u8::MAX {
        game.flags[0xE] = speed;
        game.start_item(2);
        game.subtitles.channels[1].seed = 73;
        game.frame_step().unwrap();
        let (hold, mouth) = match speed {
            1 => (15, 10),
            2 => (50, 40),
            3 => (100, 70),
            4 => (3, 2),
            _ => (0, 0),
        };
        assert_eq!(
            game.subtitles.channels[1].countdown, 73,
            "previous seed at speed {speed}"
        );
        assert_eq!(game.subtitles.channels[1].seed, hold, "speed {speed}");
        assert_eq!(game.dialogue.line_deadline, 100 + hold, "speed {speed}");
        assert_eq!(game.dialogue.mouth_deadline, 100 + mouth, "speed {speed}");
    }
}

#[test]
fn regular_dialogue_completion_preserves_voice_and_reaches_the_same_raw_teardown() {
    let Some(mut game) = fixture(39, 36) else {
        return;
    };
    game.actors.walk[39].cur_actor = 37;
    game.start_item(0x80);
    game.dialogue.walker_visible = false;
    game.dialogue.line_cursor = game.dialogue.line_count;
    game.dialogue.line_deadline = 99;
    game.dialogue.mouth_deadline = 100;
    game.scene.last_animation_tick = game.clock.ticks;
    game.scene.objects[39][0].drawn = 2;
    play_sample(&game);
    game.frame_step().unwrap();
    assert_eq!(game.flags[0x11], 0);
    assert_eq!(game.scene.objects[39][0].drawn, 0);
    assert_eq!(game.actors.idle_deadline, 250);
    assert!(
        game.mixer.lock().unwrap().voc_playing(),
        "16DD0 has no sample stop"
    );
    assert_eq!(game.actors.walk[39].cur_actor, 37);
    assert_eq!(game.scene.objects[39][37].drawn, 1);
}

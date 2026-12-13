//! What the parent does after the puzzle returns, on states set up from the
//! disassembly.
use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc04, loc35};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(room: u32, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), room, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.flags[0x10] = 2;
    game.flags[0xA1] = 4;
    game.flags[0x4C] = 1;
    game.flags[0x249] = 0;
    game.flags[0x92] = 1;
    game.flags[0x94] = 1;
    game.flags[2..6].fill(0);
    game.flags[6..10].fill(0);
    game.enter_location(room).unwrap();
    finish(&mut game);
    Some(game)
}

fn finish(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("room transition did not finish");
}

fn complete(game: &mut Game, source: u32, result: i32) {
    match source {
        5 => loc04::complete_puzzle(game, result).unwrap(),
        35 => loc35::complete_puzzle(game, result).unwrap(),
        _ => unreachable!(),
    }
}

#[test]
fn source_return_sites_compare_exact_one_and_load_the_opposite_parent_room() {
    let Some(game) = fixture(5, 0) else { return };
    for (start, room) in [(0x1F249, 35u8), (0x36171, 5u8)] {
        assert_eq!(game.data.exe.va_slice(start, 3).unwrap(), [0x83, 0xf8, 1]);
        assert_eq!(
            game.data.exe.va_slice(start + 0x6b, 5).unwrap(),
            [0xb8, room, 0, 0, 0]
        );
    }
    assert_eq!(
        game.data.exe.data_disp_string(0x4AFA0).unwrap(),
        "LACHER.VOC"
    );
}

#[test]
fn both_parent_success_paths_restore_playable_rooms_and_roundtrip_for_both_actors() {
    for actor in [0, 0x24] {
        for (source, destination, return_slot) in [(5, 35, 7), (35, 5, 5)] {
            let Some(mut game) = fixture(source, actor) else {
                return;
            };
            let inventory = game.items.cursors;
            complete(&mut game, source, 1);
            assert_eq!((game.flags[0xA1], game.flags[0x249]), (5, 1));
            assert_eq!(game.scene.location, destination);
            assert_eq!(game.actors.walk_destination, None);
            assert_eq!(game.items.cursors, inventory);
            finish(&mut game);
            assert_eq!(game.actors.player_object_base, actor);
            locations::dispatch(&mut game, 4, return_slot).unwrap();
            assert_eq!(game.actors.walk_destination, Some(source));
            game.clock.ticks = game.actors.walk_deadline;
            game.frame_step().unwrap();
            finish(&mut game);
            assert_eq!(game.scene.location, source);
            assert_eq!((game.flags[0xA1], game.flags[0x249]), (5, 1));
        }
    }
}

#[test]
fn every_non_one_raw_result_preserves_progress_and_clears_only_completion() {
    for source in [5, 35] {
        for result in [i32::MIN, -1, 0, 2, 3, 10, 11, 12, 255, i32::MAX] {
            let Some(mut game) = fixture(source, 0) else {
                return;
            };
            game.flags[0xA1] = 99;
            game.flags[0x249] = 255;
            complete(&mut game, source, result);
            assert_eq!((game.flags[0xA1], game.flags[0x249]), (99, 0));
            assert_eq!(game.scene.location, if source == 5 { 35 } else { 5 });
            assert_eq!(game.actors.walk_destination, None);
            assert!(!game.mixer.lock().unwrap().voc_playing());
            finish(&mut game);
            assert!(!game.is_blocked());
        }
    }
}

#[test]
fn failure_sample_replaces_current_voice_and_uses_the_full_sound_dword() {
    for source in [5, 35] {
        for mode in [0u32, 1, 0x100, 0x8000_0000] {
            let Some(mut game) = fixture(source, 0) else {
                return;
            };
            game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
            game.mixer
                .lock()
                .unwrap()
                .play_voc(VocSample::parse(game.data.voc_bytes("SP168.VOC").unwrap()).unwrap());
            complete(&mut game, source, 2);
            let mut expected = Mixer::new(22_050);
            if mode != 0 {
                expected.play_voc(
                    VocSample::parse(game.data.voc_bytes("LACHER.VOC").unwrap()).unwrap(),
                );
            }
            // Isolate the asserted sample from the destination room music.
            game.mixer.lock().unwrap().stop_xmi();
            let mut actual_pcm = [0.0; 128];
            let mut expected_pcm = [0.0; 128];
            game.mixer.lock().unwrap().fill(&mut actual_pcm);
            expected.fill(&mut expected_pcm);
            assert_eq!(actual_pcm, expected_pcm);
        }
    }
}

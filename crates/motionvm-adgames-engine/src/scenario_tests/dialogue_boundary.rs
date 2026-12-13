//! The runner reads the next speaker before checking the script count.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 22, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 22;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.flags[0xE] = 3; // Original text pacing: line 100, mouth 70.
    game.clock.ticks = 1000;
    game.walk_in();
    Some(game)
}

#[test]
fn original_adjacent_speaker_bytes_are_loaded_without_extending_scripts() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        for (scene, table, count, byte_va, expected) in [
            (0x22B, 0x83F14, 12, 0x83F90, 1),
            (0x22D, 0x83FD4, 12, 0x84050, 1),
            (0x25, 0x838AC, 6, 0x838EC, 1),
            (0x3F, 0x842A8, 6, 0x842E8, 1),
            (0x40, 0x842E4, 6, 0x84324, 1),
            (0x47, 0x84440, 8, 0x84494, 1),
            (0x49, 0x844C4, 24, 0x845B8, 1),
            (0x4B, 0x84604, 8, 0x84658, 1),
            (0x48, 0x84490, 5, 0x844C6, 0),
            (0x4C, 0x84654, 17, 0x84702, 0),
            (0x4D, 0x84700, 6, 0x84740, 0),
            (0x4E, 0x8473C, 19, 0x847FE, 0),
            (0x4F, 0x847FC, 7, 0x84846, 0),
            (0x50, 0x84844, 34, 0x8499C, 0),
        ] {
            assert_eq!(dialogue::dialogue_def(scene, actor).unwrap().1, table);
            assert_eq!(dialogue::item_setup(scene).unwrap().lines, count);
            assert_eq!(table + u32::try_from(count).unwrap() * 10 + 4, byte_va);
            assert_eq!(game.data.exe.va_slice(byte_va, 1).unwrap(), [expected]);
            assert_eq!(
                dialogue::read_speaker_byte(&game.data.exe, table, count).unwrap(),
                expected
            );
            game.start_item(scene);
            assert_eq!(game.dialogue.trailing_speaker, expected);
            assert_eq!(game.dialogue.line_count, count);
            assert_eq!(
                game.dialogue.lines.len(),
                count,
                "no additional executable line"
            );
        }
    }
}

#[test]
fn final_mouth_close_uses_adjacent_data_before_the_script_end_check() {
    for actor in [0, 0x24] {
        for (scene, count, trailing_speaker) in [(0x4B, 8, 1), (0x4C, 17, 0)] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.start_item(scene);
            for line in 0..count {
                game.clock.ticks = game.clock.ticks.max(game.dialogue.line_deadline + 1);
                game.frame_step().unwrap();
                assert_eq!(game.dialogue.line_cursor, line + 1);
                assert_eq!(game.dialogue.item, scene);
            }
            assert!(game.dialogue.lines.last().unwrap().npc);
            assert_eq!(game.dialogue.trailing_speaker, trailing_speaker);
            assert!(game.scene.object_drawn(0x54));
            assert!(game.scene.object_drawn(0x5C));
            assert!(!game.scene.object_drawn(0x55));

            // JGE at 0x19C8C preserves the talking pose at equality.
            game.clock.ticks = game.dialogue.mouth_deadline;
            game.frame_step().unwrap();
            assert!(game.scene.object_drawn(0x54));
            assert!(game.scene.object_drawn(0x5C));
            game.clock.ticks += 1;
            assert!(game.clock.ticks < game.dialogue.line_deadline);
            game.frame_step().unwrap();
            assert_eq!(game.scene.object_drawn(0x54), trailing_speaker == 1);
            assert_eq!(game.scene.object_drawn(0x5C), trailing_speaker == 1);
            assert_eq!(game.scene.object_drawn(0x55), trailing_speaker != 1);
            assert_eq!(game.dialogue.line_cursor, count);
            assert_eq!(
                game.dialogue.item, scene,
                "mouth-close does not end the script"
            );

            let saved_actor = game.dialogue.actor;
            game.clock.ticks = game.dialogue.line_deadline;
            game.frame_step().unwrap();
            assert_eq!(game.dialogue.item, scene, "line deadline is also strict");
            game.clock.ticks += 1;
            game.frame_step().unwrap();
            assert_eq!(game.dialogue.item, 0);
            assert_eq!(game.flags[0x11], 0);
            assert_eq!(game.actors.walk[22].cur_actor, saved_actor);
            assert!(game.scene.object_drawn(saved_actor));
            assert!(!game.scene.object_drawn(0x54));
            assert!(!game.scene.object_drawn(0x5C));
            assert!(game.scene.object_drawn(0x55));
        }
    }
}

#[test]
fn mouth_close_inside_the_script_still_uses_the_next_record() {
    let Some(mut game) = fixture(0) else { return };
    game.start_item(0x4B);
    assert_eq!(game.dialogue.trailing_speaker, 1);
    assert!(!game.dialogue.lines[2].npc);
    game.dialogue.line_cursor = 2;
    game.dialogue.mouth_deadline = game.clock.ticks - 1;
    game.dialogue.line_deadline = game.clock.ticks + 100;
    game.scene.show_object(0x54);
    game.scene.show_object(0x5C);
    game.scene.hide_object(0x55);
    game.frame_step().unwrap();
    assert!(!game.scene.object_drawn(0x54));
    assert!(!game.scene.object_drawn(0x5C));
    assert!(game.scene.object_drawn(0x55));
    assert_eq!(game.dialogue.line_cursor, 2);
}

#[test]
fn an_unreadable_speaker_byte_is_an_error_instead_of_a_fabricated_player() {
    let Some(game) = fixture(0) else { return };
    assert!(dialogue::read_speaker_byte(&game.data.exe, 0, 0).is_err());
    assert!(dialogue::read_speaker_byte(&game.data.exe, u32::MAX - 3, 0).is_err());
    assert!(dialogue::read_speaker_byte(&game.data.exe, 0x84604, usize::MAX).is_err());
}

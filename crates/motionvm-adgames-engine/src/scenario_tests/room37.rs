//! The chapter-three street and the key maker (room 37), held to its handler in
//! the disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc37};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 37, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 37;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[37].cur_actor = game.actors.walk[37].actor;
    game.flags[0x10] = 3;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

fn assert_line(game: &Game, displacement: u32) {
    let expected = game.data.exe.data_disp_string(displacement).unwrap();
    assert_eq!(
        game.subtitles.channels[0]
            .text
            .chars()
            .map(crate::video::to_cp437)
            .collect::<Vec<_>>(),
        expected
            .chars()
            .map(|c| u8::try_from(c).unwrap())
            .collect::<Vec<_>>()
    );
}

fn wait_ready(game: &mut Game, room: u32) {
    for _ in 0..180 {
        if game.scene.location == room && !game.is_blocked() && !game.actors.busy() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("movement did not finish in room {room}");
}

#[test]
fn busy_table_dialogues_and_all_speaker_resources_match_original_bytes() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        assert_eq!(
            game.data.exe.va_slice(0x86738, 8).unwrap(),
            [255, 255, 255, 255, 1, 0, 0, 0]
        );
        for (scene, table, count, prefix) in [
            (0x76, 0x85984, 7, "sc"),
            (0x77, 0x859CC, 2, "sc"),
            (0x78, 0x859E0, 8, "sc"),
            (0x79, 0x85A30, 2, "sc"),
        ] {
            let table = if scene == 0x83 && actor != 0 {
                0x85DF0
            } else {
                table
            };
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(scene);
            assert_eq!(game.dialogue.item, scene);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(game.dialogue.prefix, prefix);
            assert_eq!(dialogue::voice_id(scene), scene);
            let (talk, listen) = if scene == 0x83 {
                (7, 0)
            } else if scene >= 0x80 {
                (9, 2)
            } else {
                (8, 1)
            };
            assert_eq!(
                (
                    game.dialogue.player_talk,
                    game.dialogue.player_listen,
                    game.dialogue.player_color
                ),
                (actor + talk, actor + listen, 0xA7)
            );
            let expected = (0x50, 0, 0x51, 0x53, 0x50, 0, 0xD0);
            assert_eq!(
                (
                    game.dialogue.npc_idle_a,
                    game.dialogue.npc_idle_b,
                    game.dialogue.npc_talk_a,
                    game.dialogue.npc_talk_b,
                    game.dialogue.npc_listen_a,
                    game.dialogue.npc_listen_b,
                    game.dialogue.npc_color
                ),
                expected
            );
            assert_eq!(
                game.dialogue.trailing_speaker,
                game.data
                    .exe
                    .va_slice(table + u32::try_from(count * 10).unwrap() + 4, 1)
                    .unwrap()[0]
            );
            for (line, row) in game.dialogue.lines.iter().zip(raw.as_chunks::<10>().0) {
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(row[..4].try_into().unwrap())
                );
                assert_eq!(line.npc, row[4] == 1);
                let expected = game
                    .data
                    .exe
                    .data_disp_string(u32::from_le_bytes(row[6..].try_into().unwrap()))
                    .unwrap();
                assert_eq!(
                    line.text
                        .chars()
                        .map(crate::video::to_cp437)
                        .collect::<Vec<_>>(),
                    expected
                        .chars()
                        .map(|c| u8::try_from(c).unwrap())
                        .collect::<Vec<_>>()
                );
                if line.voc_no != 99 {
                    let speaker = if line.npc {
                        prefix
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    VocSample::parse(
                        game.data
                            .voc_bytes(&format!("{speaker}{scene}_{}.voc", line.voc_no))
                            .unwrap(),
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn shared_busy_deadlines_gate_colors_and_all_original_look_lines() {
    for timer in 0..3 {
        let Some(mut game) = fixture(0) else { return };
        match timer {
            0 => game.actors.arrival_deadline = 1,
            1 => game.actors.walk_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        game.subtitles.channels[0].color = 17;
        locations::dispatch(&mut game, 7, 0).unwrap();
        assert_eq!(game.subtitles.channels[0].color, 17);
        assert!(game.subtitles.channels[0].text.is_empty());
    }
    for (slot, text) in [
        (0, 0x512F0),
        (1, 0x5135C),
        (2, 0x514F4),
        (3, 0x513B4),
        (4, 0x513EC),
        (5, 0x51428),
        (6, 0x51478),
        (7, 0x514A8),
    ] {
        let Some(mut game) = fixture(0) else { return };
        loc37::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
        assert_eq!(
            (
                game.subtitles.channels[0].color,
                game.subtitles.channels[0].cardinal_outline,
                game.subtitles.channels[0].diagonal_outline
            ),
            (0xE0, 0x99, 0x80)
        );
    }
}

#[test]
fn entry_closes_bank_only_and_talk_requires_the_expected_progress_and_item() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x88] = 2;
        game.flags[0x87] = 1;
        game.room.deadlines[1] = 777;
        game.scene.show_object(0x54);
        loc37::handle(&mut game, -1, -1).unwrap();
        assert_eq!(
            (game.flags[0x88], game.flags[0x87], game.room.deadlines[1]),
            (0, 1, 777)
        );
        assert!(!game.scene.object_drawn(0x54));
    }
    for progress in [0, 1, 2, 255] {
        for impression in [false, true] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0x87] = progress;
            game.items.cursors[0x37] = u8::from(impression);
            loc37::handle(&mut game, 5, 0).unwrap();
            assert_eq!(
                game.dialogue.item,
                if progress == 0 {
                    0x76
                } else if progress == 1 && impression {
                    0x77
                } else {
                    0
                }
            );
            assert_eq!(
                game.flags[0x87],
                if progress == 0 {
                    1
                } else if progress == 1 && impression {
                    2
                } else {
                    progress
                }
            );
            assert_eq!(
                game.room.deadlines[1],
                if progress == 1 && impression { 1020 } else { 0 }
            );
            if progress == 1 && !impression {
                assert_line(&game, 0x5126C);
            } else if progress > 1 {
                assert_line(&game, 0x512A8);
            }
        }
    }
    let Some(mut game) = fixture(0) else { return };
    loc37::handle(&mut game, 0x37, 0).unwrap();
    assert_line(&game, 0x5132C);
    assert_eq!(game.dialogue.item, 0);
    game.subtitles.channels[0].set_text("unchanged");
    loc37::handle(&mut game, 5, 3).unwrap();
    assert_eq!(game.subtitles.channels[0].text, "unchanged");
    loc37::handle(&mut game, 4, 3).unwrap();
    assert_line(&game, 0x51380);
}

#[test]
fn key_purchase_uses_signed_cash_and_helper_byte_then_consumes_impression() {
    for actor in [0, 0x24] {
        for helper in [0, 2, 3, 255] {
            for cash in [i32::MIN, -1, 24, 25, i32::MAX] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.flags[0x28] = helper;
                game.account.money_pending = cash;
                game.items.cursors[0x37] = 1;
                game.items.cursors[0x1B] = 0;
                game.room.deadlines[1] = 1000;
                loc37::frame(&mut game).unwrap();
                assert_eq!(game.room.deadlines[1], 1000);
                game.clock.ticks = 1001;
                loc37::frame(&mut game).unwrap();
                assert_eq!(game.room.deadlines[1], 0);
                let success = helper == 3 && cash >= 25;
                assert_eq!(
                    game.account.money_pending,
                    if success { cash - 25 } else { cash }
                );
                assert_eq!(game.items.cursors[0x37] != 0, !success);
                assert_eq!(game.items.cursors[0x1B] != 0, success);
                assert_eq!(
                    game.dialogue.item,
                    if helper != 3 {
                        0x79
                    } else if success {
                        0x78
                    } else {
                        0
                    }
                );
                if success {
                    assert_eq!(game.input.cursor, 0x1B);
                } else if helper == 3 {
                    assert_line(&game, 0x51524);
                }
            }
        }
    }
}

#[test]
fn bank_and_workshop_exits_preserve_their_distinct_walk_and_use_rules() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        loc37::handle(&mut game, 4, 2).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        loc37::handle(&mut game, 6, 2).unwrap();
        assert_eq!(game.flags[0x88], 1);
        assert!(game.scene.object_drawn(0x54));
        loc37::handle(&mut game, 6, 2).unwrap();
        assert_eq!(game.flags[0x88], 0);
        assert!(!game.scene.object_drawn(0x54));
        game.flags[0x88] = 255;
        loc37::handle(&mut game, 4, 2).unwrap();
        assert_eq!(game.actors.walk_destination, Some(0));
        for cursor in [4, 6] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            loc37::handle(&mut game, cursor, 5).unwrap();
            assert_eq!(game.actors.walk_destination, Some(38));
        }
    }
}

#[test]
fn circus_street_round_trip_runs_real_movement_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x23] = 1;
        game.enter_location(6).unwrap();
        wait_ready(&mut game, 6);
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, Some(37));
        wait_ready(&mut game, 37);
        locations::dispatch(&mut game, 4, 6).unwrap();
        assert_eq!(game.actors.walk_destination, Some(6));
        wait_ready(&mut game, 6);
    }
}

//! The Chinese shop (room 36), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc36};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 36, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 36;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[36].cur_actor = game.actors.walk[36].actor;
    game.flags[0x10] = 2;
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
            game.data.exe.va_slice(0x86730, 8).unwrap(),
            [255, 255, 255, 255, 1, 0, 0, 0]
        );
        for (scene, table, count, prefix) in [
            (0x72, 0x857BC, 15, "ch"),
            (0x73, 0x85854, 14, "ch"),
            (0x74, 0x858E0, 1, "ch"),
            (0x75, 0x858EC, 15, "ch"),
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
            let expected = (0x50, 0x53, 0x51, 0x53, 0x50, 0x53, 0xD0);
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
        (0, 0x51168),
        (1, 0x51184),
        (2, 0x511BC),
        (3, 0x511E8),
        (4, 0x5123C),
        (5, 0x4A434),
    ] {
        let Some(mut game) = fixture(0) else { return };
        loc36::handle(&mut game, 7, slot).unwrap();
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
fn entry_preserves_story_and_other_timers_and_door_uses_signed_inclusive_deadline() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x86] = 2;
        game.flags[0xA1] = 6;
        game.room.deadlines[1] = 777;
        loc36::handle(&mut game, -1, -1).unwrap();
        assert_eq!(
            (
                game.room.deadlines[0],
                game.room.deadlines[1],
                game.flags[0x86],
                game.flags[0xA1]
            ),
            (1010, 777, 2, 6)
        );
        assert!(game.scene.object_drawn(0x54));
    }
    for (deadline, now, closes) in [
        (1000, 999, false),
        (1000, 1000, true),
        (0, 1000, false),
        (0x8000_0000, 1, true),
        (1, 0x8000_0000, false),
    ] {
        let Some(mut game) = fixture(0) else { return };
        game.room.deadlines[0] = deadline;
        game.clock.ticks = now;
        game.flags[0x86] = 2;
        game.scene.show_object(0x54);
        loc36::frame(&mut game).unwrap();
        assert_eq!(game.scene.object_drawn(0x54), !closes);
        assert_eq!(game.flags[0x86], if closes { 0 } else { 2 });
    }
}

#[test]
fn progress_uses_unsigned_byte_and_dialogue_defers_unconditional_wrapping_payment() {
    for progress in [0, 5, 6, 7, 128, 255] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0xA1] = progress;
        loc36::handle(&mut game, 5, 0).unwrap();
        assert_eq!(
            game.dialogue.item,
            if progress < 6 {
                0x72
            } else if progress == 6 {
                0x73
            } else {
                0
            }
        );
        assert_eq!(game.room.deadlines[1], if progress == 6 { 1030 } else { 0 });
        if progress > 6 {
            assert_line(&game, 0x51148);
        }
    }
    for helper in [0, 1, 2, 3, 255] {
        for cash in [0, 49, 50, i32::MIN] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0xA1] = 6;
            game.flags[0x28] = helper;
            game.account.money_pending = cash;
            loc36::handle(&mut game, 5, 0).unwrap();
            game.clock.ticks = 1031;
            game.frame_step().unwrap();
            assert_eq!(game.account.money_pending, cash);
            assert_eq!(game.room.deadlines[1], 1030);
            game.end_dialogue();
            game.frame_step().unwrap();
            assert_eq!(game.room.deadlines[1], 0);
            assert_eq!(game.dialogue.item, if helper == 2 { 0x75 } else { 0x74 });
            assert_eq!(
                game.account.money_pending,
                if helper == 2 {
                    cash.wrapping_sub(50)
                } else {
                    cash
                }
            );
            assert_eq!(game.flags[0xA1], if helper == 2 { 7 } else { 6 });
        }
    }
}

#[test]
fn shop_round_trip_runs_both_protagonists_and_closed_door_negative_branch() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.enter_location(35).unwrap();
        wait_ready(&mut game, 35);
        locations::dispatch(&mut game, 6, 3).unwrap();
        locations::dispatch(&mut game, 4, 3).unwrap();
        wait_ready(&mut game, 36);
        assert_eq!(game.flags[0x86], 0);
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, 5).unwrap();
        assert_eq!(game.flags[0x86], 1);
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, Some(35));
        wait_ready(&mut game, 35);
        assert_eq!(game.flags[0x85], 0);
    }
}

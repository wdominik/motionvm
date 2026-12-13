//! The harbor (room 39), held to its handler in the disassembly, on the shipped
//! assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc39};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 39, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 39;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[39].cur_actor = game.actors.walk[39].actor;
    game.flags[0x10] = 4;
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
            game.data.exe.va_slice(0x86748, 8).unwrap(),
            [255, 255, 255, 255, 1, 0, 0, 0]
        );
        for (scene, table, count, prefix) in [
            (0x80, 0x85CB8, 15, "pa"),
            (0x81, 0x85D50, 4, "pa"),
            (0x82, 0x85D78, 4, "pa"),
            (0x83, 0x85DA0, 8, "pa"),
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
            let expected = (0, 0, 0, 0, 0, 0, 0xD0);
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
fn pending_newspaper_grant_at_373e6_preserves_nonzero_item_bytes() {
    for existing in [0, 1, 2, 255] {
        let Some(mut game) = fixture(0) else {
            return;
        };
        game.flags[0x28] = 4;
        game.items.cursors[0x41] = 0;
        loc39::handle(&mut game, 5, 6).unwrap();
        assert_eq!(game.dialogue.item, 0x80);
        game.end_dialogue();
        game.items.cursors[0x41] = existing;
        game.clock.ticks = game.room.deadlines[1];
        loc39::frame(&mut game).unwrap();
        assert_eq!(game.items.cursors[0x41], existing);
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks += 1;
        loc39::frame(&mut game).unwrap();
        assert_eq!(game.items.cursors[0x41], existing.max(1));
        assert_eq!(game.dialogue.item, 0x81);
        assert_eq!(game.input.cursor, 0x41);
        assert_eq!(game.room.deadlines[1], 0);
        assert_eq!(game.room.deadlines[2], game.clock.ticks + 20);
        assert!(game.scene.object_drawn(0x50));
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
        locations::dispatch(&mut game, 7, 1).unwrap();
        assert_eq!(game.subtitles.channels[0].color, 17);
        assert!(game.subtitles.channels[0].text.is_empty());
    }
    for (slot, text) in [
        (1, 0x518DC),
        (2, 0x51908),
        (3, 0x5192C),
        (4, 0x51950),
        (5, 0x51A40),
        (6, 0x519A8),
        (7, 0x519D8),
        (8, 0x51A10),
    ] {
        let Some(mut game) = fixture(0) else { return };
        loc39::handle(&mut game, 7, slot).unwrap();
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
fn entry_closes_bank_only_and_newspaper_ownership_gates_talk() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x8B] = 255;
        game.room.deadlines[1] = 777;
        game.scene.show_object(0x51);
        game.scene.show_object(0x50);
        loc39::handle(&mut game, -1, -1).unwrap();
        assert_eq!((game.flags[0x8B], game.room.deadlines[1]), (0, 777));
        assert!(!game.scene.object_drawn(0x51));
        assert!(game.scene.object_drawn(0x50));
        for owned in [false, true] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.items.cursors[0x41] = u8::from(owned);
            loc39::handle(&mut game, 5, 6).unwrap();
            assert_eq!(game.dialogue.item, if owned { 0 } else { 0x80 });
            assert_eq!(game.room.deadlines[1], if owned { 0 } else { 1020 });
            if owned {
                assert_line(&game, 0x51974);
            }
        }
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.subtitles.channels[0].set_text("unchanged");
        loc39::handle(&mut game, 7, 0).unwrap();
        assert_eq!(game.subtitles.channels[0].text, "unchanged");
    }
}

#[test]
fn three_scene_return_timers_use_strict_deadlines_and_restore_default_walker() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x28] = 4;
        game.items.cursors[0x41] = 0;
        loc39::handle(&mut game, 5, 6).unwrap();
        game.clock.ticks = 1021;
        game.frame_step().unwrap();
        assert_eq!(game.room.deadlines[1], 1020);
        game.end_dialogue();
        game.frame_step().unwrap();
        assert_eq!(
            (
                game.dialogue.item,
                game.input.cursor,
                game.room.deadlines[1],
                game.room.deadlines[2]
            ),
            (0x81, 0x41, 0, 1041)
        );
        assert!(game.items.cursors[0x41] != 0);
        assert!(game.scene.object_drawn(0x50));
        game.end_dialogue();
        game.clock.ticks = 1041;
        loc39::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[2], 1041);
        game.actors.walk[39].cur_actor = actor + 0x13;
        game.scene.show_object(actor + 0x13);
        game.clock.ticks = 1042;
        loc39::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(actor + 0x13));
        assert_eq!(game.actors.walk[39].cur_actor, game.actors.walk[39].actor);
        assert_eq!(
            (
                game.dialogue.item,
                game.room.deadlines[2],
                game.room.deadlines[3]
            ),
            (0x83, 0, 1062)
        );
        game.end_dialogue();
        game.clock.ticks = 1062;
        loc39::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x50));
        game.clock.ticks = 1063;
        loc39::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x50));
        assert_eq!(game.room.deadlines[3], 0);
    }
    for helper in [0, 3, 5, 255] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0x28] = helper;
        game.items.cursors[0x41] = 0;
        game.room.deadlines[1] = 999;
        loc39::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x82);
        assert!(game.items.cursors[0x41] == 0);
        assert_eq!((game.room.deadlines[1], game.room.deadlines[2]), (0, 0));
    }
}

#[test]
fn bank_and_ship_walks_preserve_door_guards_and_literal_unprefixed_voice() {
    let Some(mut game) = fixture(0) else { return };
    loc39::handle(&mut game, 4, 5).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    loc39::handle(&mut game, 6, 5).unwrap();
    assert_eq!(game.flags[0x8B], 1);
    assert!(game.scene.object_drawn(0x51));
    loc39::handle(&mut game, 6, 5).unwrap();
    assert_eq!(game.flags[0x8B], 0);
    assert!(!game.scene.object_drawn(0x51));
    game.flags[0x8B] = 255;
    loc39::handle(&mut game, 4, 5).unwrap();
    assert_eq!(game.actors.walk_destination, Some(0));
    let Some(mut game) = fixture(0) else { return };
    loc39::handle(&mut game, 4, 3).unwrap();
    assert_eq!(game.actors.walk_destination, Some(40));
    let Some(mut game) = fixture(0) else { return };
    game.flags[2] = 2;
    game.flags[6] = 1;
    loc39::handle(&mut game, 7, 6).unwrap();
    assert_eq!(game.data.exe.data_disp_string(0x519A0).unwrap(), "742.VOC");
    assert!(game.data.voc_bytes("742.VOC").is_ok());
    assert!(game.mixer.lock().unwrap().voc_playing());
}

#[test]
fn circus_harbor_round_trip_runs_real_movement_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x23] = 1;
        game.enter_location(7).unwrap();
        wait_ready(&mut game, 7);
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, Some(39));
        wait_ready(&mut game, 39);
        locations::dispatch(&mut game, 4, 8).unwrap();
        assert_eq!(game.actors.walk_destination, Some(7));
        wait_ready(&mut game, 7);
    }
}

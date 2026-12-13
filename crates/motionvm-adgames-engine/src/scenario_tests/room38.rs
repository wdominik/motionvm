//! The inventor's workshop (room 38), held to its handler in the disassembly,
//! on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc38};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 38, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 38;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[38].cur_actor = game.actors.walk[38].actor;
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
            game.data.exe.va_slice(0x86740, 8).unwrap(),
            [255, 255, 255, 255, 1, 0, 0, 0]
        );
        for (scene, table, count, prefix) in [
            (0x7A, 0x85A44, 27, "er"),
            (0x7B, 0x85B54, 4, "er"),
            (0x7C, 0x85B7C, 4, "er"),
            (0x7D, 0x85BA4, 11, "er"),
            (0x7E, 0x85C14, 7, "er"),
            (0x7F, 0x85C5C, 9, "er"),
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
            let expected = (0x52, 0, 0x53, 0x54, 0x51, 0, 0xD0);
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
            assert_scene_records_and_voices(&game, actor, scene, prefix, &raw);
        }
    }
}

fn assert_scene_records_and_voices(game: &Game, actor: i32, scene: u32, prefix: &str, raw: &[u8]) {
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
        (0, 0x51704),
        (2, 0x4F2A4),
        (3, 0x4F2C0),
        (4, 0x51834),
        (5, 0x4A434),
        (6, 0x51850),
        (7, 0x51870),
    ] {
        let Some(mut game) = fixture(0) else { return };
        loc38::handle(&mut game, 7, slot).unwrap();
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
fn entry_preserves_progress_and_door_closes_at_signed_equality() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x89] = 255;
        game.flags[0x8A] = 4;
        game.room.deadlines[1] = 777;
        loc38::handle(&mut game, -1, -1).unwrap();
        assert_eq!(
            (
                game.room.deadlines[0],
                game.room.deadlines[1],
                game.flags[0x89],
                game.flags[0x8A]
            ),
            (1010, 777, 255, 4)
        );
        assert!(game.scene.object_drawn(0x58));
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
        game.flags[0x89] = 1;
        game.scene.show_object(0x58);
        loc38::frame(&mut game).unwrap();
        assert_eq!(game.scene.object_drawn(0x58), !closes);
        assert_eq!(game.flags[0x89], u8::from(!closes));
    }
}

#[test]
fn first_conversation_and_helper_return_preserve_signed_cash_gate_and_order() {
    for helper in [0, 3, 255] {
        for cash in [i32::MIN, -1, 74, 75, i32::MAX] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0x8A] = 0;
            game.flags[0x28] = helper;
            game.account.money_pending = cash;
            game.items.cursors[0x4F] = 0;
            loc38::handle(&mut game, 5, 0).unwrap();
            assert_eq!(
                (game.dialogue.item, game.flags[0x8A], game.room.deadlines[1]),
                (0x7A, 1, 1020)
            );
            game.clock.ticks = 1021;
            game.frame_step().unwrap();
            assert_eq!(game.room.deadlines[1], 1020);
            game.end_dialogue();
            game.frame_step().unwrap();
            let bought = helper == 3 && cash >= 75;
            assert_eq!(
                game.account.money_pending,
                if bought { cash - 75 } else { cash }
            );
            assert_eq!(game.items.cursors[0x4F] != 0, bought);
            assert_eq!(
                game.dialogue.item,
                if helper != 3 {
                    0x7B
                } else if bought {
                    0x7C
                } else {
                    0
                }
            );
            assert_eq!(game.flags[0x8A], if bought { 2 } else { 1 });
            if helper == 3 && !bought {
                assert_line(&game, 0x518A4);
            }
        }
    }
}

#[test]
fn direct_purchase_and_photo_exchange_follow_all_five_talk_states() {
    for actor in [0, 0x24] {
        for cash in [-1, 74, 75] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x8A] = 1;
            game.account.money_pending = cash;
            game.items.cursors[0x4F] = 0;
            loc38::handle(&mut game, 5, 0).unwrap();
            assert_eq!(game.items.cursors[0x4F] != 0, cash >= 75);
            assert_eq!(game.flags[0x8A], if cash >= 75 { 2 } else { 1 });
            if cash < 75 {
                assert_line(&game, 0x51550);
            } else {
                assert_eq!(
                    (
                        game.input.cursor,
                        game.dialogue.item,
                        game.account.money_pending
                    ),
                    (0x4F, 0x7C, 0)
                );
            }
        }
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x8A] = 2;
        loc38::handle(&mut game, 5, 0).unwrap();
        assert_eq!((game.dialogue.item, game.flags[0x8A]), (0x7D, 3));
        for signed in [false, true] {
            for unsigned in [false, true] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.flags[0x8A] = 3;
                game.items.cursors[0x13] = u8::from(signed);
                game.items.cursors[0x12] = u8::from(unsigned);
                loc38::handle(&mut game, 5, 0).unwrap();
                assert_eq!(game.dialogue.item, if signed { 0x7E } else { 0 });
                assert_eq!(game.flags[0x8A], if signed { 4 } else { 3 });
                assert_eq!(game.items.cursors[0x13] != 0, signed);
                assert_eq!(game.items.cursors[0x12] != 0, unsigned);
                if signed {
                    assert_eq!(game.flags[0xA2], 5);
                } else {
                    assert_line(&game, if unsigned { 0x51588 } else { 0x515E0 });
                }
            }
        }
        for forged in [false, true] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x8A] = 4;
            game.items.cursors[0x3A] = u8::from(forged);
            game.items.cursors[0x14] = 0;
            loc38::handle(&mut game, 5, 0).unwrap();
            assert!(game.items.cursors[0x3A] == 0);
            assert_eq!(game.items.cursors[0x14] != 0, forged);
            if forged {
                assert_eq!(
                    (
                        game.flags[0x8A],
                        game.flags[0xA2],
                        game.input.cursor,
                        game.dialogue.item
                    ),
                    (5, 7, 0x14, 0x7F)
                );
            } else {
                assert_line(&game, 0x51638);
            }
        }
        for phase in [5, 6, 128, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x8A] = phase;
            loc38::handle(&mut game, 5, 0).unwrap();
            assert_line(&game, 0x516A4);
            assert_eq!(game.flags[0x8A], phase);
        }
    }
}

#[test]
fn item_cursor_replies_do_not_perform_the_talk_exchange_and_absent_slot_is_inert() {
    for (cursor, text) in [
        (6, 0x5173C),
        (0x13, 0x51774),
        (0x12, 0x517A0),
        (0x3A, 0x517F0),
    ] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0x8A] = 4;
        game.items.cursors[0x3A] = 1;
        loc38::handle(&mut game, cursor, 0).unwrap();
        assert_line(&game, text);
        assert_eq!(game.flags[0x8A], 4);
        assert!(game.items.cursors[0x3A] != 0);
        assert_eq!(game.dialogue.item, 0);
    }
    for cursor in [4, 5, 6, 7, 0x3A] {
        let Some(mut game) = fixture(0) else { return };
        game.subtitles.channels[0].set_text("unchanged");
        loc38::handle(&mut game, cursor, 1).unwrap();
        assert_eq!(game.subtitles.channels[0].text, "unchanged");
    }
}

#[test]
fn workshop_street_round_trip_runs_both_actors_and_the_entry_door_timeout() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.enter_location(37).unwrap();
        wait_ready(&mut game, 37);
        locations::dispatch(&mut game, 6, 5).unwrap();
        wait_ready(&mut game, 38);
        assert_eq!((game.room.deadlines[0], game.flags[0x89]), (0, 0));
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, 5).unwrap();
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, Some(37));
        wait_ready(&mut game, 37);
    }
}

//! The detectives' office (room 19), held to its handler in the disassembly, on
//! the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc19};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original assets");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 19, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 19;
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
}

fn clear_walk(game: &mut Game) {
    game.actors.arrival_deadline = 0;
    game.actors.walk_deadline = 0;
    game.actors.walk_destination = None;
    game.actors.actor_swap_deadline = 0;
}

fn position(game: &Game, object: i32) -> (i16, i16) {
    let row = game.scene.objects[19][usize::try_from(object).unwrap()];
    let (_, x, y) = game.scene.types[usize::try_from(row.typ).unwrap()].slots[0];
    (x, y)
}

fn assert_original_line(game: &Game, displacement: u32) {
    let expected: Vec<u8> = game
        .data
        .exe
        .data_disp_string(displacement)
        .unwrap()
        .chars()
        .map(|ch| u8::try_from(ch).unwrap())
        .collect();
    let actual: Vec<u8> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn original_dispatch_chapter_table_and_resources_are_exact() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB67_u32), (0x3FCF4, 0x2FE36_u32)] {
        let selected: Vec<usize> = game
            .data
            .exe
            .va_slice(table, 48 * 4)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(index, bytes)| (u32::from_le_bytes(*bytes) == target).then_some(index))
            .collect();
        assert_eq!(selected, [19]);
    }
    let branches: Vec<u32> = game
        .data
        .exe
        .va_slice(0x288E4, 20)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
        .collect();
    assert_eq!(branches, [0x28A15, 0x28A51, 0x28AB2, 0x28B3C, 0x28BE4]);
    assert_eq!(game.scene.overlay.palettes[19], (20, "loc16.pal".into()));
    assert_eq!(
        game.data.exe.va_slice(0x8663C, 8).unwrap(),
        &[255, 255, 255, 255, 1, 0, 0, 0]
    );
}

#[test]
fn first_chapter_pig_return_is_exactly_three_and_starts_scene_93() {
    for count in [2, 3, 4, 5, 255] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x97] = count;
        enter(&mut game);
        assert_eq!(game.flags[0x97], if count == 3 { 4 } else { count });
        assert_eq!(game.room.deadlines[5], if count == 3 { 1070 } else { 0 });
        assert_eq!(game.flags[0xB2], u8::from(count == 3));
        assert_eq!(game.scene.hotspots[19][0].enabled, 0);
        assert_eq!(game.scene.hotspots[19][1].enabled, 0);
        if count == 3 {
            assert_original_line(&game, 0x4D89C);
            game.clock.ticks = 1070;
            loc19::frame(&mut game).unwrap();
            assert_eq!(game.room.deadlines[5], 1070);
            game.clock.ticks = 1071;
            loc19::frame(&mut game).unwrap();
            assert_eq!(game.dialogue.item, 0x93);
            assert_eq!(game.dialogue.line_count, 11);
            assert_eq!(dialogue::voice_id(game.dialogue.item), 0x94);
            assert_eq!(game.room.deadlines[5], 0);
            assert_eq!(game.room.deadlines[4], 1091);
            assert_eq!(&game.flags[0xB4..0xB8], &[1, 0, 0, 0]);
        }
    }
}

#[test]
fn door_clicks_persist_across_entry_and_return_to_room_nine() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        clear_walk(&mut game);
        loc19::handle(&mut game, 4, 7).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        loc19::handle(&mut game, 6, 7).unwrap();
        assert_eq!(game.flags[0x59], 1);
        assert!(game.scene.object_drawn(0x60));
        enter(&mut game);
        clear_walk(&mut game);
        assert_eq!(game.flags[0x59], 1, "entry does not reset the door flag");
        assert!(game.scene.object_drawn(0x60));
        loc19::handle(&mut game, 4, 7).unwrap();
        assert_eq!(game.actors.walk_destination, Some(9));
        assert_eq!(game.actors.walk_deadline, 1035);
        assert_eq!(game.actors.companion, actor + 0x13);
        clear_walk(&mut game);
        loc19::handle(&mut game, 6, 7).unwrap();
        assert_eq!(game.flags[0x59], 0);
        assert!(!game.scene.object_drawn(0x60));
    }
}

#[test]
fn video_pickup_uses_current_coordinates_and_preserves_later_stage() {
    for actor in [0, 0x24] {
        for stage in [0, 1, 2, 7] {
            let Some(mut game) = fixture(5, actor) else {
                return;
            };
            game.flags[0xA4] = stage;
            enter(&mut game);
            clear_walk(&mut game);
            game.actors.walk[19].cur_x = 183;
            game.actors.walk[19].cur_y = 92;
            loc19::handle(&mut game, 6, 4).unwrap();
            assert_eq!(game.flags[0xA4], stage.max(2));
            assert_eq!(game.scene.hotspots[19][4].enabled, 0);
            assert!(!game.scene.object_drawn(0x51));
            assert!(game.items.cursors[0x3B] != 0);
            assert_eq!(
                game.items.cursors[2], 0,
                "17D4B skips cursor2 below FIRST_ITEM10"
            );
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.swap_actor, actor + 0x19);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(position(&game, actor + 0x0F), (183, 92));
            assert_eq!(position(&game, actor + 0x19), (183, 92));
            assert_original_line(&game, 0x4D9B8);
        }
    }
}

#[test]
fn source_timer_busy_test_uses_the_timer_even_without_a_rust_destination() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.actors.walk_destination = None;
    game.actors.walk_deadline = 1001;
    loc19::handle(&mut game, 6, 7).unwrap();
    assert_eq!(game.flags[0x59], 0);
    game.actors.walk_deadline = 0;
    loc19::handle(&mut game, 6, 7).unwrap();
    assert_eq!(game.flags[0x59], 1);
}

#[test]
fn chapter_two_places_the_companion_and_preserves_strict_departure_deadlines() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.flags[0x58] = 1;
        enter(&mut game);
        assert_eq!(game.flags[0x58], 2);
        for offset in [2, 9] {
            assert_eq!(
                position(&game, game.actors.other_player_object_base + offset),
                (63, 66)
            );
        }
        assert!(
            game.scene
                .object_drawn(game.actors.other_player_object_base + 2)
        );
        assert_eq!(game.room.deadlines[2], 1030);
        game.clock.ticks = 1030;
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.actors.companion_departure_deadline, 0);
        game.clock.ticks = 1031;
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x35);
        assert_eq!(game.actors.companion_departure_deadline, 1051);
        game.clock.ticks = 1051;
        loc19::frame(&mut game).unwrap();
        assert!(
            game.scene
                .object_drawn(game.actors.other_player_object_base + 2)
        );
        game.clock.ticks = 1052;
        loc19::frame(&mut game).unwrap();
        assert!(
            !game
                .scene
                .object_drawn(game.actors.other_player_object_base + 2)
        );
        assert!(
            game.scene
                .object_drawn(game.actors.other_player_object_base + 0x11)
        );
        assert_eq!(
            position(&game, game.actors.other_player_object_base + 0x11),
            (63, 66)
        );
    }
}

#[test]
fn chapter_three_four_and_five_entry_branches_keep_their_distinct_gates() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        enter(&mut game);
        assert_eq!(game.flags[0xA2], 1);
        assert_eq!(game.room.deadlines[3], 1040);
        assert_eq!(game.scene.hotspots[19][1].enabled, 1);
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x5B } else { 0x5A })
        );
        game.clock.ticks = 1041;
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x36);
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        game.flags[0xA3] = 10;
        game.flags[0x9D] = 3;
        enter(&mut game);
        assert_eq!(game.scene.hotspots[19][0].enabled, 1);
        assert_eq!(game.flags[0xD9], 1);
        assert_eq!(game.room.room_transition_deadline, 1040);
        game.room.room_transition_deadline = 0;
        enter(&mut game);
        assert_eq!(
            game.room.room_transition_deadline, 0,
            "greeting is armed only once"
        );
        let Some(mut game) = fixture(5, actor) else {
            return;
        };
        enter(&mut game);
        assert_eq!(game.flags[0xA4], 1);
        assert_eq!(game.scene.hotspots[19][4].enabled, 1);
        assert!(game.scene.object_drawn(0x51));
        assert_eq!(game.room.deadlines[3], 1030);
        game.clock.ticks = 1031;
        loc19::frame(&mut game).unwrap();
        assert_original_line(&game, if actor == 0 { 0x4DB24 } else { 0x4DB5C });
    }
}

#[test]
fn returning_companion_runs_one_stage_per_frame() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flags[0x60] = 0x3A;
        enter(&mut game);
        assert_eq!(game.dialogue.item, 0x31);
        assert_eq!(game.flags[0x60], 10);
        assert_eq!(
            game.actors.arrival_deadline, 0,
            "special entry omits walk-in"
        );
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x60], 11);
        assert_eq!(game.dialogue.item, 0x32);
        assert_eq!(
            game.dialogue.actor,
            game.actors.other_player_object_base + 1
        );
        assert!(game.dialogue.keep_walker);
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x60], 12);
        assert_eq!(game.dialogue.item, 0x33);
        assert_eq!(game.scene.hotspots[19][0].enabled, 1);
        let (active, other) = if actor == 0 {
            ((143, 75), (119, 64))
        } else {
            ((119, 64), (143, 75))
        };
        assert_eq!(
            (game.actors.walk[19].cur_x, game.actors.walk[19].cur_y),
            active
        );
        assert_eq!(
            position(&game, game.actors.other_player_object_base + 0x11),
            other
        );
        assert_eq!(game.actors.arrival_deadline, 1030);
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x60], 13);
        assert_eq!(game.actors.walk_destination, Some(9));
        assert_eq!(game.actors.walk_deadline, 1035);
        assert!(!game.scene.object_drawn(0x52));
        assert!(!game.scene.object_drawn(0x53));
        assert!(game.scene.object_drawn(0x54));
        assert!(game.scene.object_drawn(0x55));
    }
}

#[test]
fn early_return_and_signed_timer_boundary_are_preserved() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.room.deadlines[8] = 999;
    game.room.room_transition_deadline = 999;
    loc19::frame(&mut game).unwrap();
    assert!(game.final_board_active());
    assert_eq!(game.scene.location, 47);
    assert_eq!(
        game.dialogue.item, 0,
        "later room-19 scene is not dispatched after the board call"
    );
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.room.deadlines[8] = 0x8000_0000;
    game.room.room_transition_deadline = 0;
    assert!(
        loc19::frame(&mut game).is_ok() && game.final_board_active(),
        "signed JGE treats negative deadline as due"
    );
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.room.deadlines[8] = 1;
    game.clock.ticks = 0x8000_0000;
    loc19::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[8], 1);
}

#[test]
fn room_lines_match_original_cp437_strings() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, cursor, text) in [
        (0, 7, 0x4D8E0),
        (1, 5, 0x4D90C),
        (1, 7, 0x4D928),
        (2, 7, 0x4D94C),
        (3, 7, 0x4D96C),
        (4, 7, 0x4D988),
        (5, 7, 0x4D9F0),
        (6, 7, 0x4DA1C),
        (7, 7, 0x4DA48),
        (8, 7, 0x4DA70),
        (8, 6, 0x4DAB0),
        (9, 7, 0x4DAE0),
        (10, 7, 0x4DB04),
    ] {
        loc19::handle(&mut game, cursor, slot).unwrap();
        assert_original_line(&game, text);
    }
}

#[test]
fn ordinary_and_high_scenes_load_original_voice_assets_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (id, count, table) in [
            (0x20, 9, 0x837F4),
            (0x31, 2, 0x83C08),
            (0x32, 5, 0x83C1C),
            (0x33, 7, 0x83C50),
            (0x34, 40, 0x83C98),
            (0x35, 5, 0x83E28),
            (0x36, 13, 0x83E5C),
            (0x37, 5, 0x83EE0),
            (0x22B, 12, 0x83F14),
            (0x22C, 7, 0x83F8C),
            (0x22D, 12, 0x83FD4),
        ] {
            let setup = dialogue::item_setup(id).unwrap();
            assert_eq!(setup.lines, count);
            let (prefix, source_table) = dialogue::dialogue_def(id, actor).unwrap();
            assert_eq!(source_table, table);
            let lines = dialogue::read_script(&game.data.exe, table, count).unwrap();
            for line in lines {
                assert!(
                    !line.text.is_empty(),
                    "scene {id:#x} contains an invalid string pointer"
                );
                if line.voc_no == 99 {
                    continue;
                }
                let player_is_frank = if id == 0x32 || id == 0x22D {
                    actor != 0
                } else {
                    actor == 0
                };
                let speaker = if line.npc {
                    prefix
                } else if player_is_frank {
                    "fr"
                } else {
                    "je"
                };
                let name = format!("{speaker}{}_{}.voc", dialogue::voice_id(id), line.voc_no);
                let bytes = game
                    .data
                    .voc_bytes(&name)
                    .unwrap_or_else(|error| panic!("{id:#x} {name}: {error}"));
                VocSample::parse(bytes).unwrap();
            }
            game.start_item(id);
            assert_eq!(game.dialogue.line_count, count);
            let player = if id == 0x32 || id == 0x22D {
                game.actors.other_player_object_base
            } else {
                actor
            };
            assert_eq!(game.dialogue.player_talk, player + 8);
            assert_eq!(game.dialogue.player_listen, player + 1);
            if id == 0x35 || id == 0x37 {
                assert_eq!(
                    game.dialogue.npc_idle_a,
                    game.actors.other_player_object_base + 2
                );
                assert_eq!(
                    game.dialogue.npc_talk_a,
                    game.actors.other_player_object_base + 9
                );
                assert_eq!(
                    game.dialogue.npc_idle_b, 0,
                    "relative zero is the no-object sentinel"
                );
            }
        }
    }
}

#[test]
fn scene_93_uses_the_eleven_record_table_selected_by_the_original_dispatch() {
    let Some(game) = fixture(1, 0) else { return };
    let leaf = u32::from_le_bytes(
        game.data
            .exe
            .va_slice(0x13D4C, 4)
            .unwrap()
            .try_into()
            .unwrap(),
    ) + 0x10000;
    assert_eq!(leaf, 0x1577E);
    assert_eq!(
        game.data.exe.va_slice(leaf, 10).unwrap(),
        &[0xC7, 0x05, 0x5E, 0x97, 0x06, 0x00, 0x0B, 0, 0, 0]
    );
    assert_eq!(dialogue::item_setup(0x93).unwrap().lines, 11);
    // The historical port shifted scenes 0x92..=0x96 by one table. Follow
    // 0x1B319 -> 0x1B351 -> 0x1C5CE, not the preceding 0x1C5B6 leaf.
    assert_eq!(
        game.data.exe.va_slice(0x1C5CE, 5).unwrap(),
        &[0xBB, 0x94, 0, 0, 0]
    );
    let definition = dialogue::dialogue_def(0x93, 0).unwrap();
    assert_eq!(definition.1, 0x86148);
    assert_eq!(dialogue::voice_id(0x93), 0x94);
    let records = game.data.exe.va_slice(0x86148, 11 * 10).unwrap();
    for record in records.as_chunks::<10>().0 {
        let text = u32::from_le_bytes(record[6..10].try_into().unwrap());
        assert!(game.data.exe.va_slice(0x50000 + text, 1).is_ok());
    }
}

#[test]
fn final_greeting_chain_uses_companion_heads_and_enters_the_modal_board() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(5, actor) else {
            return;
        };
        game.flags[0x9F] = 1;
        game.flags[0xA4] = 7;
        game.flags[0xD5] = 1;
        enter(&mut game);
        assert_eq!(game.flags[0xDA], 1);
        assert_eq!(game.room.deadlines[6], 1040);
        assert_eq!(game.actors.walk[19].cur_actor, actor + 1);
        assert_eq!(game.actors.arrival_deadline, 0);
        assert_eq!(position(&game, 0x25), (119, 64));
        assert_eq!(position(&game, 1), (143, 75));
        game.clock.ticks = 1041;
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x20);
        assert_eq!(game.room.deadlines[7], 1061);
        game.clock.ticks = 1062;
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x22D);
        assert_eq!(
            game.dialogue.actor,
            game.actors.other_player_object_base + 1
        );
        assert_eq!(
            game.dialogue.player_talk,
            game.actors.other_player_object_base + 8
        );
        assert_eq!(game.dialogue.npc_talk_a, actor + 8);
        assert_eq!(game.room.deadlines[8], 1082);
        game.clock.ticks = 1083;
        loc19::frame(&mut game).unwrap();
        assert!(game.final_board_active());
        assert_eq!(game.scene.location, 47);
        assert!(game.is_blocked());
    }
}

#[test]
fn chapter_one_case_completion_removes_exact_items_and_starts_the_interlude() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x267] = 1;
    for item in [0x2A, 0x4D, 0x4E, 0x53] {
        game.items.cursors[item] = 1;
    }
    loc19::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x268], 1);
    assert_eq!(game.flags[0x58], 1);
    assert_eq!(game.input.cursor, 0);
    assert_eq!(game.dialogue.item, 0x34);
    assert_eq!(game.room.deadlines[1], 1020);
    assert!(game.items.cursors[0x4D] != 0);
    for item in [0x2A, 0x4E, 0x53] {
        assert!(game.items.cursors[item] == 0);
    }
    game.clock.ticks = 1020;
    loc19::frame(&mut game).unwrap();
    game.clock.ticks = 1021;
    loc19::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x10], 2);
    assert_eq!(game.scene.location, 48);
    assert_eq!(game.input.cursor, 0x54);
    assert!(game.is_blocked());
}

#[test]
fn board_entry_loads_immediately_and_only_the_room_loader_blocks() {
    for from_timer in [false, true] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x97] = 5;
        game.actors.companion_departure_deadline = 999;
        game.presentation.palette.fill(48);
        if from_timer {
            game.room.deadlines[4] = 999;
            loc19::frame(&mut game).unwrap();
        } else {
            loc19::handle(&mut game, 6, 8).unwrap();
        }
        assert!(game.is_blocked(), "the room loader still owns its fade");
        assert_eq!(game.scene.location, 47, "0x40342 introduces no fade wait");
        assert_eq!(
            game.clock.ticks, 1000,
            "room setup precedes the first retrace"
        );
        assert_eq!(game.presentation.palette, [48; 768]);
        assert_eq!(
            game.actors.companion_departure_deadline, 0,
            "0x11FA9 resets D[697AA]"
        );
        assert_eq!(game.room.deadlines, [0; 9]);
    }
}

#[test]
fn corrected_helper_runner_chain_preserves_records_and_original_voice_availability() {
    for actor in [0, 0x24] {
        for (scene, table, count, prefix) in [
            (0x92, 0x86114, 5, "ca"),
            (0x93, 0x86148, 11, "ca"),
            (0x94, 0x861B8, 22, "ca"),
            (0x95, 0x86294, 20, "ca"),
            (0x96, 0x8635C, 3, "ot"),
        ] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.start_item(scene);
            assert_eq!(dialogue::dialogue_def(scene, actor), Some((prefix, table)));
            assert_eq!(game.dialogue.line_count, count);
            assert_eq!(game.dialogue.lines.len(), count);
            for line in &game.dialogue.lines {
                if line.voc_no == 99 {
                    continue;
                }
                let speaker = if line.npc {
                    prefix
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let voice = format!("{speaker}{}_{}.voc", scene + 1, line.voc_no);
                if scene == 0x92 {
                    // The actual runner requests voice147. No corresponding
                    // entries ship in any of the three archive indexes.
                    for catalog in [&game.data.dialogue, &game.data.speech, &game.data.files] {
                        assert!(
                            catalog.find(&voice).is_none(),
                            "unexpected original {voice}"
                        );
                    }
                    assert!(game.data.voc_bytes(&voice).is_err());
                    continue;
                }
                let bytes = game
                    .data
                    .voc_bytes(&voice)
                    .unwrap_or_else(|error| panic!("{scene:#x} {voice}: {error}"));
                VocSample::parse(bytes).unwrap();
            }
            if matches!(scene, 0x94 | 0x95) {
                let listen = if actor == 0 { 0x5A } else { 0x5C };
                assert_eq!(
                    (
                        game.dialogue.actor,
                        game.dialogue.player_listen,
                        game.dialogue.player_talk
                    ),
                    (listen, listen, listen + 1)
                );
            }
        }
    }
}

//! Alfred's tent (room 29) and the street detour, held to its handler in the
//! disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc01, loc29};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 29, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 29;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[29].cur_actor = game.actors.walk[29].actor;
    game.flags[0x10] = chapter;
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
            .map(|ch| u8::try_from(ch).unwrap())
            .collect::<Vec<_>>()
    );
}

#[test]
fn tables_identify_room_and_route_with_sparse_polygon_ids() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FBF3_u32), (0x3FCF4, 0x2FE7C_u32)] {
        let selected: Vec<_> = game
            .data
            .exe
            .va_slice(table, 192)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, b)| (u32::from_le_bytes(*b) == target).then_some(i))
            .collect();
        assert_eq!(selected, [29]);
    }
    let busy: Vec<_> = game
        .data
        .exe
        .va_slice(0x866C8, 28)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    assert_eq!(busy, [0x60, 0x61, 0x62, 0x5E, 0x5F, 0x1D, 6]);
    let targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x317DC, 40)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(
        targets,
        [
            0x31843, 0x3187C, 0x318D2, 0x31942, 0x319C4, 0x31A00, 0x31A3C, 0x31A78, 0x31AA1,
            0x31B20
        ]
    );
    assert_eq!(game.scene.overlay.palettes[29], (30, "loc26.pal".into()));
    assert_eq!(
        (
            game.actors.walk[29].selector,
            game.actors.walk[29].x,
            game.actors.walk[29].y
        ),
        (1, 114, 56)
    );
    for (room, poly, x, y) in [(11, 90, 175, 80), (29, 311, 170, 60)] {
        game.scene.location = room;
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(
            game.scene.hotspots[usize::try_from(room).unwrap()][9].polygon,
            poly
        );
        assert_eq!(game.hit_test(), 9);
    }
}

#[test]
fn chapter_one_entry_resets_only_the_expected_fields_and_walks_in() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.room.room29_speech_latch = 9;
        game.flags[0x71] = 2;
        game.flags[0x74] = 8;
        game.scene.frame[0x57] = 19;
        game.scene.objects[29][0x51].drawn = 2;
        game.scene.objects[29][0x5B].drawn = 1;
        game.scene.hotspots[29][0].enabled = 2;
        game.room.rental.greeting_deadline = 777;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.room.room29_speech_latch, 0);
        assert_eq!(
            (game.flags[0x71], game.flags[0x73], game.flags[0x74]),
            (2, 1, 8)
        );
        assert_eq!(game.scene.frame[0x57], 0);
        assert!(game.scene.object_drawn(0x57));
        for object in [0x55, 0x56, 0x58, 0x5B] {
            assert!(!game.scene.object_drawn(object));
        }
        assert_eq!(
            (
                game.scene.hotspots[29][4].enabled,
                game.scene.hotspots[29][12].enabled
            ),
            (0, 1)
        );
        assert_eq!(game.scene.objects[29][0x51].drawn, 2);
        assert_eq!(game.scene.hotspots[29][0].enabled, 2);
        assert_eq!(game.room.rental.greeting_deadline, 777);
        assert_eq!(game.actors.walk[29].cur_actor, actor + 1);
        assert_eq!(game.room.deadlines, [0; 9]);
    }
}

#[test]
fn pig_entry_precedes_chapter_logic_and_preserves_sequence_state() {
    for raw in [0, 1, 2] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        let actor = game.actors.walk[29].cur_actor;
        game.scene.show_object(actor);
        game.flags[0x65] = 5;
        game.flags[0x74] = 7;
        game.scene.objects[29][0x5B].drawn = raw;
        game.room.deadlines[1] = 998;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.scene.object_drawn(0x58), raw == 0);
        assert!(!game.scene.object_drawn(actor));
        assert_eq!(game.actors.walk[29].cur_actor, actor);
        assert_eq!(
            (
                game.actors.idle_deadline,
                game.room.deadlines[1],
                game.actors.arrival_deadline
            ),
            (1200, 998, 0)
        );
        assert_eq!((game.flags[0x73], game.flags[0x74]), (0, 7));
        assert_eq!(game.scene.hotspots[29][12].enabled, 0);
    }
}

#[test]
fn later_entry_story_thresholds_and_helper_exact_value_are_preserved() {
    for story in [0, 4, 5, 6, 7, 255] {
        for helper in [0, 1, 2] {
            let Some(mut game) = fixture(2, 0) else {
                return;
            };
            game.flags[0xA1] = story;
            game.flags[0x25] = helper;
            game.scene.objects[29][0x5B].drawn = 2;
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.scene.hotspots[29][12].enabled, i16::from(story < 5));
            assert_eq!(game.room.deadlines[1], if story == 6 { 0 } else { 1080 });
            assert_eq!(
                game.room.deadlines[3],
                if story == 6 && helper != 1 { 1040 } else { 0 }
            );
            if story == 6 {
                assert_eq!(game.scene.object_drawn(0x58), helper == 1);
                assert_eq!(game.scene.object_drawn(0x5A), helper != 1);
                assert!(game.scene.object_drawn(0x5D));
                assert!(game.scene.object_drawn(0x64));
                assert_eq!(game.scene.hotspots[29][0].enabled, 1);
            } else if story > 6 {
                for object in [0x5A, 0x5D, 0x64] {
                    assert!(!game.scene.object_drawn(object));
                }
                assert_eq!(game.scene.hotspots[29][0].enabled, 0);
            }
        }
    }
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.flags[0xA1] = 6;
    game.flags[0x258] = 2;
    game.room.deadlines[3] = 777;
    locations::dispatch(&mut game, -1, -1).unwrap();
    assert_eq!(game.room.deadlines[3], 777);
}

#[test]
fn busy_guard_uses_five_absolute_poses_and_one_relative_pose_before_colors() {
    for actor in [0, 0x24] {
        for object in [0x60, 0x61, 0x62, 0x5E, 0x5F, actor + 0x1D] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.scene.objects[29][usize::try_from(object).unwrap()].drawn = 1;
            game.subtitles.channels[0].color = 11;
            locations::dispatch(&mut game, 6, 9).unwrap();
            assert_eq!(game.flags[0x71], 0);
            assert_eq!(game.subtitles.channels[0].color, 11);
            game.scene.objects[29][usize::try_from(object).unwrap()].drawn = 2;
            locations::dispatch(&mut game, 6, 9).unwrap();
            assert_eq!(game.flags[0x71], 1);
        }
    }
    for timer in 0..3 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        match timer {
            0 => game.actors.walk_deadline = 1,
            1 => game.actors.arrival_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        locations::dispatch(&mut game, 6, 9).unwrap();
        assert_eq!(game.flags[0x71], 0);
    }
}

#[test]
fn every_look_line_uses_exact_original_cp437_and_reused_door_pointer() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4F8E8),
        (1, 0x4F914),
        (2, 0x4F9B4),
        (3, 0x4F9E8),
        (4, 0x4FB64),
        (5, 0x4FA04),
        (6, 0x4FA40),
        (7, 0x4FA88),
        (8, 0x4FAD4),
        (9, 0x4A434),
        (10, 0x4FB40),
        (11, 0x4FBC8),
        (12, 0x4FB08),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    game.subtitles.channels[0].text = "sentinel".into();
    locations::dispatch(&mut game, 7, 13).unwrap();
    assert_eq!(game.subtitles.channels[0].text, "sentinel");
}

#[test]
fn feeding_keeps_item_and_cursor_two_enable_and_clears_only_plant_deadlines() {
    for taken in [0, 2] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.items.cursors[0x1E] = 1;
        game.items.cursors[2] = 0;
        game.flags[0xD3] = taken;
        game.room.deadlines[1] = 999;
        game.room.deadlines[2] = 998;
        game.room.deadlines[3] = 997;
        game.flags[0x73] = 2;
        game.scene.show_object(0x57);
        locations::dispatch(&mut game, 0x1E, 1).unwrap();
        assert_eq!(game.scene.hotspots[29][4].enabled, i16::from(taken == 0));
        assert_eq!(
            (
                game.room.deadlines[1],
                game.room.deadlines[2],
                game.room.deadlines[3]
            ),
            (0, 0, 997)
        );
        assert!(game.items.cursors[0x1E] != 0);
        assert!(game.items.cursors[2] == 0);
        assert_eq!((game.input.cursor, game.flags[0x73]), (2, 2));
        assert!(game.scene.object_drawn(0x5B));
        assert!(!game.scene.object_drawn(0x57));
        assert!(!game.scene.object_drawn(0x58));
        assert_line(&game, 0x4F950);
    }
    for raw in [1, 2, -1] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.scene.objects[29][0x5A].drawn = raw;
        game.room.deadlines[1] = 999;
        locations::dispatch(&mut game, 0x1E, 1).unwrap();
        assert_eq!(game.room.deadlines[1], 999);
        assert_line(&game, 0x4F97C);
    }
}

#[test]
fn pickups_preserve_pose_direction_side_and_coordinates() {
    for actor in [0, 0x24] {
        for (slot, item, pose, still, x, y, object, flag) in [
            (4, 0x11, 0x0D, 0x1A, 100, 70, 0x65, 0xD3),
            (11, 11, 0x0E, 0x19, 115, 105, 0x51, 0x72),
        ] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            game.actors.walk[29].cur_x = 100;
            game.actors.walk[29].cur_y = 70;
            locations::dispatch(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.flags[flag], 1);
            assert_eq!(game.actors.walk[29].cur_actor, actor + pose);
            assert_eq!(game.actors.swap_actor, actor + still);
            assert_eq!(
                (game.actors.actor_swap_deadline, game.actors.idle_deadline),
                (1010, 1150)
            );
            assert!(!game.scene.object_drawn(object));
            assert_eq!(
                game.scene.hotspots[29][usize::try_from(slot).unwrap()].enabled,
                0
            );
            for id in [actor + pose, actor + still] {
                let typ = usize::try_from(game.scene.objects[29][usize::try_from(id).unwrap()].typ)
                    .unwrap();
                assert_eq!(
                    (
                        game.scene.types[typ].slots[0].1,
                        game.scene.types[typ].slots[0].2
                    ),
                    (x, y)
                );
            }
        }
    }
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.flags[0x72] = 2;
    locations::dispatch(&mut game, 6, 11).unwrap();
    assert!(game.items.cursors[11] == 0);
    assert_eq!((game.actors.actor_swap_deadline, game.flags[0x72]), (0, 2));
}

#[test]
fn door_toggles_and_walk_uses_side_one_without_chapter_gate() {
    for chapter in [1, 2, 5] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        locations::dispatch(&mut game, 4, 9).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        assert_line(&game, 0x4C0D8);
        locations::dispatch(&mut game, 6, 9).unwrap();
        assert!(game.scene.object_drawn(0x67));
        assert_eq!(game.flags[0x71], 1);
        locations::dispatch(&mut game, 6, 9).unwrap();
        assert!(!game.scene.object_drawn(0x67));
        assert_eq!(game.flags[0x71], 0);
        game.flags[0x71] = 2;
        locations::dispatch(&mut game, 4, 9).unwrap();
        assert_eq!(game.actors.walk_destination, Some(11));
        assert_eq!(
            game.actors.walk[29].cur_actor,
            game.actors.player_object_base + 0x11
        );
    }
}

#[test]
fn talk_tests_are_independent_and_compare_raw_drawn_words_to_one() {
    for (first, second, expected) in [(0, 1, 98), (1, 0, 99), (1, 1, 98), (2, 2, 0)] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.scene.objects[29][0x5A].drawn = first;
        game.scene.objects[29][0x58].drawn = second;
        locations::dispatch(&mut game, 5, 0).unwrap();
        assert_eq!(game.dialogue.item, expected);
        assert_eq!(game.actors.walk[29].cur_actor, game.actors.walk[29].actor);
    }
}

#[test]
fn dialogues_match_all_original_records_heads_and_both_voice_variants() {
    for actor in [0, 0x24] {
        for (scene, table, count) in [(98, 0x84FC8, 13), (99, 0x8504C, 9)] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(scene);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(
                (
                    game.dialogue.player_talk,
                    game.dialogue.player_listen,
                    game.dialogue.player_color
                ),
                (actor + 7, actor, 0xA7)
            );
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
                (0x5D, 0x64, 0x5C, 0x64, 0x5D, 0x64, 0xD0)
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
                        .map(|ch| u8::try_from(ch).unwrap())
                        .collect::<Vec<_>>()
                );
                if line.voc_no != 99 {
                    let prefix = if line.npc {
                        "al"
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    VocSample::parse(
                        game.data
                            .voc_bytes(&format!("{prefix}{scene}_{}.voc", line.voc_no))
                            .unwrap(),
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn inspection_deadlines_are_strict_and_shared_timer_restores_correct_actor() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.room.deadlines[3] = 1000;
        loc29::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[3], 1000);
        game.clock.ticks = 1001;
        loc29::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.deadlines[3],
                game.room.deadlines[4],
                game.flags[0x258]
            ),
            (0, 1041, 1)
        );
        assert!(game.scene.object_drawn(actor + 0x1D));
        assert_eq!(game.actors.walk[29].cur_actor, game.actors.walk[29].actor);
        game.clock.ticks = 1041;
        loc29::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(actor + 0x1D));
        game.clock.ticks = 1042;
        loc29::frame(&mut game).unwrap();
        assert_eq!(
            (game.room.deadlines[4], game.room.rental.greeting_deadline),
            (0, 1192)
        );
        assert!(!game.scene.object_drawn(actor + 0x1D));
        assert!(game.scene.object_drawn(game.actors.walk[29].actor));
        assert!(game.scene.object_drawn(0x50));
        game.clock.ticks = 1192;
        loc29::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x50));
        game.clock.ticks = 1193;
        loc29::frame(&mut game).unwrap();
        assert_eq!(game.room.rental.greeting_deadline, 0);
        assert!(!game.scene.object_drawn(0x50));
    }
}

#[test]
fn timer_source_order_rearms_later_deadlines_and_resets_before_plant_threshold() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.room.deadlines[3] = 999;
    game.room.deadlines[4] = 999;
    game.room.rental.greeting_deadline = 999;
    game.room.deadlines[1] = 999;
    game.room.deadlines[2] = 999;
    game.flags[0x73] = 1;
    game.scene.frame[0x57] = 17;
    loc29::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.room.deadlines[4],
            game.room.rental.greeting_deadline,
            game.room.deadlines[2]
        ),
        (1040, 0, 1080)
    );
    assert_eq!((game.scene.frame[0x57], game.flags[0x73]), (0, 1));
    assert_eq!(game.actors.walk_destination, None);
    game.room.deadlines[2] = 1000;
    loc29::frame(&mut game).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    game.clock.ticks = 1001;
    loc29::frame(&mut game).unwrap();
    assert_eq!(game.actors.walk_destination, Some(11));
    assert_line(&game, 0x4FC34);
}

#[test]
fn plant_sequence_uses_signed_frame_thresholds_and_schedules_return() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x73] = 1;
    for frame in [16, 0xFFFF] {
        game.scene.frame[0x57] = frame;
        loc29::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x73], 1);
    }
    game.scene.frame[0x57] = 17;
    loc29::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.flags[0x73],
            game.scene.frame[0x57],
            game.actors.idle_deadline
        ),
        (2, 0, 1200)
    );
    game.scene.frame[0x57] = 17;
    loc29::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x73], 3);
    assert!(game.scene.object_drawn(0x55));
    assert_eq!(game.actors.walk_destination, Some(11));
    assert_line(&game, 0x4FC60);
    game.scene.frame[0x55] = 11;
    loc29::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x73], 0);
    assert!(!game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x56));
    assert_line(&game, 0x4FC78);
}

#[test]
fn local_sequence_preempts_timer_tail_and_preserves_show_reset_quirks() {
    for drawn in [0, 1] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x65] = 5;
        game.room.deadlines[3] = 999;
        game.scene.objects[29][0x5E].drawn = drawn;
        loc29::frame(&mut game).unwrap();
        assert_eq!(
            (game.flags[0x74], game.input.cursor, game.room.deadlines[3]),
            (1, 0x54, 999)
        );
        assert!(game.items.cursors[0x54] != 0);
        assert_eq!(game.scene.frame[0x5E], if drawn == 0 { 0 } else { 22 });
        assert_line(&game, 0x4FC04);
        game.scene.frame[0x5E] = 22;
        loc29::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.flags[0x74],
                game.scene.frame[0x5E],
                game.scene.frame[0x5F]
            ),
            (2, 10, 0)
        );
        assert!(!game.scene.object_drawn(0x5E));
        assert!(game.scene.object_drawn(0x5F));
    }
}

#[test]
fn local_sequence_thresholds_and_two_repeated_cycles_match_the_jump_table() {
    for (state, object, threshold, next, shown) in [
        (1, 0x5E, 22, 2, 0x5F),
        (2, 0x5F, 20, 3, 0x60),
        (3, 0x60, 19, 4, 0x61),
        (4, 0x61, 13, 5, 0x62),
        (5, 0x62, 24, 6, 0x61),
        (6, 0x61, 13, 7, 0x62),
        (7, 0x62, 24, 8, 0x62),
        (8, 0x62, 24, 9, 0x63),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x65] = 5;
        game.flags[0x74] = state;
        game.room.room29_speech_latch = 1;
        game.scene.show_object(object);
        for frame in [threshold - 1, 0xFFFF] {
            game.scene.frame[usize::try_from(object).unwrap()] = frame;
            loc29::frame(&mut game).unwrap();
            assert_eq!(game.flags[0x74], state);
        }
        game.scene.frame[usize::try_from(object).unwrap()] = threshold;
        loc29::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x74], next);
        assert_eq!(game.actors.idle_deadline, 1200);
        assert!(game.scene.object_drawn(shown));
        assert_eq!(game.scene.frame[usize::try_from(shown).unwrap()], 0);
        if object != shown {
            assert!(!game.scene.object_drawn(object));
        }
    }
}

#[test]
fn guitar_latch_returns_before_next_state_and_uses_speech_gate() {
    for speech in [0, 1] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x65] = 5;
        game.flags[0x74] = 3;
        game.scene.frame[0x60] = 19;
        game.flags[6] = speech;
        loc29::frame(&mut game).unwrap();
        assert_eq!((game.room.room29_speech_latch, game.flags[0x74]), (1, 3));
        assert_eq!(game.mixer.lock().unwrap().voc_playing(), speech != 0);
        loc29::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x74], 4);
    }
}

#[test]
fn drinking_uses_full_dword_sample_mode_independently_of_speech() {
    for mode in [0_u32, 1, 0x100] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x65] = 5;
        game.flags[0x74] = 8;
        game.scene.frame[0x62] = 24;
        game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
        loc29::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x74], 9);
        assert_eq!(game.mixer.lock().unwrap().voc_playing(), mode != 0);
    }
}

#[test]
fn final_sequence_entry_is_blocking_and_has_no_ordinary_room_tail() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x65] = 5;
    game.flags[0x74] = 9;
    game.scene.frame[0x63] = 20;
    game.room.deadlines[3] = 999;
    game.room.rental.greeting_deadline = 999;
    game.scene.objects[29][0x50].drawn = 2;
    loc29::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 1);
    assert_eq!(game.flags[0x74], 10);
    assert!(game.items.cursors[0x54] == 0);
    assert_eq!(game.input.cursor, 0);
    assert!(game.is_blocked());
    assert_eq!(game.room.rental.greeting_deadline, 999);
    let mut beam = VgaClock::default();
    let mut edges = 0;
    while edges < 133 {
        let (units, event) = beam.next_event();
        beam.events_for(units);
        game.advance_hardware(units, |_, _| {}).unwrap();
        if event == VgaEvent::Retrace {
            edges += 1;
        }
        if edges < 133 {
            assert!(game.is_blocked());
        }
    }
    assert!(!game.is_blocked());
    assert_eq!(game.scene.objects[29][0x50].drawn, 2);
    assert_eq!(game.room.rental.greeting_deadline, 999);
}

#[test]
fn street_entry_arms_only_pig_stage_four_and_strict_detour_preempts_tail() {
    for stage in [3, 4, 5, 6] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.scene.location = 1;
        game.flags[0x65] = stage;
        game.room.deadlines[1] = 777;
        loc01::handle(&mut game, -1, -1);
        assert_eq!(
            (game.flags[0x65], game.room.deadlines[1]),
            if stage == 4 { (5, 1020) } else { (stage, 777) }
        );
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.location = 1;
    game.flags[0x65] = 4;
    loc01::handle(&mut game, -1, -1);
    game.flags[0xCC] = 1;
    game.scene.objects[1][0x48].drawn = 2;
    game.room.scene_deadline = 1;
    game.clock.ticks = 1020;
    game.room.scene_deadline = 0;
    loc01::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 1);
    assert_eq!(game.room.deadlines[1], 1020);
    game.flags[0xCC] = 1;
    game.scene.objects[1][0x48].drawn = 2;
    game.room.scene_deadline = 1;
    game.clock.ticks = 1021;
    loc01::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 29);
    assert!(game.is_blocked());
    assert_eq!(game.flags[0xCC], 1);
    assert_eq!(game.scene.objects[1][0x48].drawn, 2);
    assert_eq!(game.flags[0x11], 0);
    assert_eq!(game.room.deadlines, [0; 9]);
    assert_eq!(game.room.scene_deadline, 0);
}

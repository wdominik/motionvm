//! The upper hall (room 31) and its three doors, held to its handler in the
//! disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc31};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 31, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 31;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[31].cur_actor = game.actors.walk[31].actor;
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
fn dispatch_chapter_table_and_sparse_polygons_are_exact() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FC0F_u32), (0x3FCF4, 0x2FE8A_u32)] {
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
        assert_eq!(selected, [31]);
    }
    let targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x32C84, 20)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(targets, [0x331EC, 0x331EC, 0x3321C, 0x33202, 0x3321C]);
    let busy: Vec<_> = game
        .data
        .exe
        .va_slice(0x866F4, 20)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    assert_eq!(busy, [0x51, 0x52, 0x53, 0x54, 4]);
    assert_eq!(game.scene.overlay.palettes[31], (32, "loc28.pal".into()));
    assert_eq!(
        (
            game.actors.walk[31].selector,
            game.actors.walk[31].x,
            game.actors.walk[31].y
        ),
        (2, 83, 71)
    );
    for (slot, poly, x, y) in [
        (0, 325, 25, 60),
        (1, 326, 270, 60),
        (4, 329, 120, 65),
        (5, 330, 45, 130),
        (6, 331, 205, 75),
    ] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(game.scene.hotspots[31][slot].polygon, poly);
        assert_eq!(game.hit_test(), i32::try_from(slot).unwrap());
    }
}

#[test]
fn entry_closes_three_doors_but_preserves_funnel_progress_and_deadlines() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        game.flags[0x78] = 2;
        game.flags[0x79] = 2;
        game.flags[0x7A] = 2;
        for object in [0x50, 0x5B, 0x5C, 0x56, 0x58] {
            game.scene.objects[31][object].drawn = 2;
        }
        game.scene.frame[0x58] = 27;
        game.room.deadlines[3] = 777;
        game.flags[0x48] = 2;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(&game.flags[0x78..=0x7A], &[0, 0, 0]);
        for object in [0x50, 0x5B, 0x5C] {
            assert!(!game.scene.object_drawn(object));
        }
        for object in [0x56, 0x58] {
            assert_eq!(game.scene.objects[31][object].drawn, 2);
        }
        assert_eq!(
            (
                game.scene.frame[0x58],
                game.room.deadlines[3],
                game.flags[0x48]
            ),
            (27, 777, 2)
        );
        assert_eq!(game.actors.walk[31].cur_actor, actor + 2);
    }
}

#[test]
fn all_four_absolute_busy_objects_and_common_timers_precede_color_writes() {
    for actor in [0, 0x24] {
        for object in 0x51..=0x54 {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.scene.objects[31][object].drawn = 1;
            game.subtitles.channels[0].color = 12;
            locations::dispatch(&mut game, 6, 6).unwrap();
            assert_eq!(
                (game.flags[0x79], game.subtitles.channels[0].color),
                (0, 12)
            );
            game.scene.objects[31][object].drawn = 2;
            locations::dispatch(&mut game, 6, 6).unwrap();
            assert_eq!(game.flags[0x79], 1);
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
        locations::dispatch(&mut game, 6, 6).unwrap();
        assert_eq!(game.flags[0x79], 0);
    }
}

#[test]
fn original_look_lines_and_raw_funnel_test_are_preserved() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x50148),
        (1, 0x501A8),
        (2, 0x50260),
        (3, 0x5028C),
        (4, 0x50304),
        (5, 0x50354),
        (6, 0x50374),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for raw in [1, 2, -1] {
        game.scene.objects[31][0x56].drawn = raw;
        locations::dispatch(&mut game, 7, 1).unwrap();
        assert_line(&game, if raw == 1 { 0x50174 } else { 0x501A8 });
    }
}

#[test]
fn liquid_requires_exact_funnel_drawn_word_and_keeps_rejected_item() {
    for raw in [0, 2, -1] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.scene.objects[31][0x56].drawn = raw;
        game.items.cursors[0x2D] = 1;
        game.input.cursor = 0x2D;
        locations::dispatch(&mut game, 0x2D, 1).unwrap();
        assert_line(&game, 0x5020C);
        assert!(game.items.cursors[0x2D] != 0);
        assert_eq!(game.input.cursor, 0x2D);
        assert_eq!((game.room.deadlines[3], game.flags[0x48]), (0, 0));
    }
}

#[test]
fn liquid_consumption_sets_yard_manure_flag_and_player_specific_pose() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        let walker = game.actors.walk[31].cur_actor;
        game.scene.show_object(walker);
        game.scene.show_object(0x56);
        game.items.cursors[0x2D] = 1;
        game.flags[2] = 1;
        locations::dispatch(&mut game, 0x2D, 1).unwrap();
        assert!(game.items.cursors[0x2D] == 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(
            (
                game.flags[0x48],
                game.actors.idle_deadline,
                game.room.deadlines[3]
            ),
            (1, 1300, 1016)
        );
        assert!(!game.scene.object_drawn(walker));
        assert_eq!(game.actors.walk[31].cur_actor, game.actors.walk[31].actor);
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x51 } else { 0x52 })
        );
        assert!(!game.scene.object_drawn(0x56));
        assert!(game.scene.object_drawn(0x58));
        assert_eq!(
            (
                game.actors.actor_swap_deadline,
                game.actors.arrival_deadline
            ),
            (0, 0)
        );
        assert!(game.mixer.lock().unwrap().voc_playing());
        assert_line(&game, 0x501D8);
    }
}

#[test]
fn funnel_installation_has_no_extra_flag_gate_or_walk_pose_swap() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(5, actor) else {
            return;
        };
        game.items.cursors[0x36] = 1;
        game.flags[0x48] = 2;
        locations::dispatch(&mut game, 0x36, 1).unwrap();
        assert!(game.items.cursors[0x36] == 0);
        assert_eq!(game.input.cursor, 0);
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x53 } else { 0x54 })
        );
        assert_eq!(game.actors.walk[31].cur_actor, game.actors.walk[31].actor);
        assert!(!game.scene.object_drawn(0x55));
        assert!(game.scene.object_drawn(0x56));
        assert_eq!(
            (
                game.room.deadlines[2],
                game.actors.idle_deadline,
                game.flags[0x48]
            ),
            (1006, 1150, 2)
        );
        assert_eq!(
            (
                game.actors.actor_swap_deadline,
                game.actors.arrival_deadline
            ),
            (0, 0)
        );
        assert_line(&game, 0x5024C);
    }
}

#[test]
fn funnel_reward_requires_raw_drawn_one_and_signed_frame_twenty_eight() {
    for (raw, frame, grants) in [
        (1, 27, false),
        (1, 28, true),
        (1, 0xFFFF, false),
        (2, 28, false),
        (0, 28, false),
    ] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.scene.objects[31][0x58].drawn = raw;
        game.scene.frame[0x58] = frame;
        game.items.cursors[0x36] = 0;
        game.items.cursors[2] = 0;
        game.input.cursor = 0x2D;
        game.scene.hide_object(0x55);
        loc31::frame(&mut game).unwrap();
        assert_eq!(game.items.cursors[0x36] != 0, grants);
        assert!(game.items.cursors[2] == 0);
        assert_eq!(game.input.cursor, if grants { 2 } else { 0x2D });
        assert_eq!(game.scene.object_drawn(0x55), grants);
    }
}

#[test]
fn action_deadlines_are_strict_signed_and_restore_current_actor() {
    for (timer, objects) in [(2, [0x53, 0x54]), (3, [0x51, 0x52])] {
        for (deadline, ticks, fires) in [
            (0, 1000, false),
            (1000, 1000, false),
            (999, 1000, true),
            (u32::MAX, 0, true),
            (1, u32::MAX, false),
        ] {
            let Some(mut game) = fixture(2, 0) else {
                return;
            };
            game.room.deadlines[timer] = deadline;
            game.clock.ticks = ticks;
            let actor = game.actors.walk[31].cur_actor;
            game.scene.hide_object(actor);
            for object in objects {
                game.scene.show_object(object);
            }
            loc31::frame(&mut game).unwrap();
            assert_eq!(game.room.deadlines[timer], if fires { 0 } else { deadline });
            assert_eq!(game.scene.object_drawn(actor), fires);
            for object in objects {
                assert_eq!(game.scene.object_drawn(object), !fires);
            }
        }
    }
}

#[test]
fn vanessa_door_checks_story_only_when_opening_in_chapter_three() {
    for (chapter, stage, allowed) in [(1, 0, true), (3, 11, false), (3, 12, true), (4, 0, true)] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xA2] = stage;
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_eq!(game.flag(0x78), allowed);
        assert_eq!(game.scene.object_drawn(0x5B), allowed);
        if !allowed {
            assert_line(&game, 0x502C8);
        }
    }
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.flags[0x78] = 2;
    game.scene.show_object(0x5B);
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert_eq!(game.flags[0x78], 0);
    assert!(!game.scene.object_drawn(0x5B));
}

#[test]
fn viktor_door_preserves_different_walk_and_use_chapter_tests() {
    for chapter in [0, 1, 2] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.dialogue.item, 0x66);
        assert_eq!(game.actors.walk_destination, None);
    }
    for (chapter, stage, dialogue, opens) in [
        (0, 9, false, false),
        (1, 0, true, false),
        (2, 0, true, false),
        (3, 0, false, true),
        (4, 5, false, false),
        (4, 6, false, true),
        (5, 0, false, true),
        (6, 9, false, false),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xA3] = stage;
        locations::dispatch(&mut game, 6, 5).unwrap();
        assert_eq!(game.dialogue.item == 0x66, dialogue);
        assert_eq!(game.flag(0x7A), opens);
        if chapter == 4 && stage < 6 {
            assert_line(&game, 0x50330);
        }
    }
    // Chapter4's refusal also precedes closing an already-open door.
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.flags[0x7A] = 1;
    game.scene.show_object(0x50);
    locations::dispatch(&mut game, 6, 5).unwrap();
    assert_eq!(game.flags[0x7A], 1);
}

#[test]
fn all_exits_preserve_side_one_and_closed_doors_do_not_walk() {
    for (slot, flag, destination) in [(4, 0x78, 34), (5, 0x7A, 32), (6, 0x79, 33)] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        game.flags[flag] = 2;
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(destination));
        assert_eq!(game.actors.companion, game.actors.player_object_base + 0x13);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    locations::dispatch(&mut game, 4, 0).unwrap();
    assert_eq!(game.actors.walk_destination, Some(30));
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    locations::dispatch(&mut game, 6, 6).unwrap();
    assert!(game.scene.object_drawn(0x5C));
    locations::dispatch(&mut game, 6, 6).unwrap();
    assert!(!game.scene.object_drawn(0x5C));
}

#[test]
fn knock_dialogue_matches_three_records_and_five_voice_resources() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        let raw = game.data.exe.va_slice(0x850E4, 30).unwrap().to_vec();
        game.start_item(0x66);
        assert_eq!(game.dialogue.lines.len(), 3);
        assert_eq!(
            (
                game.dialogue.player_talk,
                game.dialogue.player_listen,
                game.dialogue.player_color
            ),
            (actor + 9, actor + 2, 0xA7)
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
            (0, 0, 0, 0, 0, 0, 0xD0)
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
            let prefix = if line.npc {
                "v"
            } else if actor == 0 {
                "fr"
            } else {
                "je"
            };
            VocSample::parse(
                game.data
                    .voc_bytes(&format!("{prefix}102_{}.voc", line.voc_no))
                    .unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn global_dialogue_dispatch_defers_action_timers_until_dialogue_ends() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[2] = 999;
    game.start_item(0x66);
    game.frame_step().unwrap();
    assert_eq!(game.room.deadlines[2], 999);
    assert!(game.flag(0x11));
    game.end_dialogue();
    game.frame_step().unwrap();
    assert_eq!(game.room.deadlines[2], 0);
}

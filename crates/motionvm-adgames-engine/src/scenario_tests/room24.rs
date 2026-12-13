//! Don Castillo's room (room 24), held to its handler in the disassembly, on
//! the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc24};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 24, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 24;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

fn enter(game: &mut Game) {
    loc24::handle(game, -1, -1).unwrap();
}

fn pose(game: &Game, object: i32) -> (i16, i16) {
    let typ = game.scene.objects[usize::try_from(game.scene.location).unwrap()]
        [usize::try_from(object).unwrap()]
    .typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
    (x, y)
}

fn assert_line(game: &Game, displacement: u32) {
    let expected = game.data.exe.data_disp_string(displacement).unwrap();
    let original: Vec<_> = expected
        .chars()
        .map(|ch| u8::try_from(ch).unwrap())
        .collect();
    let actual: Vec<_> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, original);
}

#[test]
fn boundaries_dispatch_busy_table_and_resource_records_match() {
    let Some(game) = fixture(2, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FBAD_u32), (0x3FCF4, 0x2FE59_u32)] {
        let indices: Vec<_> = game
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
        assert_eq!(indices, [24]);
    }
    assert_eq!(game.data.exe.va_slice(0x2E19F, 1).unwrap(), [0xC3]);
    assert_eq!(game.data.exe.va_slice(0x2E612, 1).unwrap(), [0xC3]);
    assert_eq!(
        game.data.exe.va_slice(0x8666C, 16).unwrap(),
        [0x20, 0, 0, 0, 0x1E, 0, 0, 0, 0x1D, 0, 0, 0, 3, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[24], (25, "loc21.pal".into()));
    assert_eq!(
        (
            game.actors.walk[24].selector,
            game.actors.walk[24].x,
            game.actors.walk[24].y
        ),
        (2, 140, 73)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E70, 4).unwrap(),
        [0x68, 0x85, 4, 0]
    );
    assert_eq!(
        game.data.exe.data_disp_string(0x48568).unwrap(),
        "ZOFF25.XMI"
    );
    assert_eq!(game.scene.objects[24][0x50].typ, 412);
    assert_eq!(game.scene.objects[24][0x69].typ, 437);
    assert_eq!(game.scene.hotspots[24][4].polygon, 250);
}

#[test]
fn entry_hides_five_objects_and_preserves_other_objects_and_deadlines() {
    for chapter in [1, 2, 3, 4, 5] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        for object in &mut game.scene.objects[24][0x59..=0x69] {
            object.drawn = 1;
        }
        game.room.rental.inspection_deadline = 77;
        game.room.rental.greeting_deadline = 88;
        game.scene.hotspots[24][3].enabled = 7;
        enter(&mut game);
        for object in 0x5A..=0x5E {
            assert_eq!(
                game.scene.object_drawn(object),
                chapter == 3 && object == 0x5B
            );
        }
        assert!(game.scene.object_drawn(0x59));
        assert!(game.scene.object_drawn(0x5F));
        assert_eq!(game.scene.object_drawn(0x68), chapter == 2);
        assert!(
            game.scene.object_drawn(0x69),
            "chapter2 omits hiding persistent object69"
        );
        assert_eq!(
            game.scene.hotspots[24][1].enabled,
            i16::from(chapter == 2 || chapter == 3)
        );
        assert_eq!(game.scene.hotspots[24][3].enabled, 7);
        assert_eq!(game.room.rental.inspection_deadline, 77);
        assert_eq!(game.room.rental.greeting_deadline, 88);
        assert_eq!(
            game.room.viktor_deadline,
            if chapter == 2 { 1200 } else { 0 }
        );
        assert_eq!(game.actors.idle_deadline, 1150);
    }
}

#[test]
fn busy_pose_ids_are_relative_exact_one_and_checked_before_colors() {
    for actor in [0, 0x24] {
        for offset in [0x20, 0x1E, 0x1D] {
            let Some(mut game) = fixture(3, actor) else {
                return;
            };
            game.subtitles.channels[0].color = 7;
            game.scene.objects[24][usize::try_from(actor + offset).unwrap()].drawn = 1;
            loc24::handle(&mut game, 7, 1).unwrap();
            assert!(game.subtitles.channels[0].text.is_empty());
            assert_eq!(game.subtitles.channels[0].color, 7);
            game.scene.objects[24][usize::try_from(actor + offset).unwrap()].drawn = 2;
            loc24::handle(&mut game, 7, 1).unwrap();
            assert_line(&game, 0x4EA44);
            assert_eq!(game.subtitles.channels[0].color, 0xE0);
        }
    }
    for timer in 0..3 {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        match timer {
            0 => game.actors.walk_deadline = 1,
            1 => game.actors.arrival_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        loc24::handle(&mut game, 7, 1).unwrap();
        assert!(game.subtitles.channels[0].text.is_empty());
    }
}

#[test]
fn both_drawers_test_object_66_including_the_asymmetric_second_drawer() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    loc24::handle(&mut game, 6, 12).unwrap();
    assert!(game.scene.object_drawn(0x66));
    loc24::handle(&mut game, 6, 11).unwrap();
    assert!(
        game.scene.object_drawn(0x66),
        "slot11 closing does not hide66"
    );
    assert!(!game.scene.object_drawn(0x67));
    loc24::handle(&mut game, 6, 12).unwrap();
    assert!(!game.scene.object_drawn(0x66));
    loc24::handle(&mut game, 6, 11).unwrap();
    assert!(game.scene.object_drawn(0x67));
    game.scene.frame[0x67] = 7;
    loc24::handle(&mut game, 6, 11).unwrap();
    assert!(
        game.scene.object_drawn(0x67),
        "slot11 reopens while66isclear"
    );
    assert_eq!(game.scene.frame[0x67], 7);
    loc24::handle(&mut game, 6, 12).unwrap();
    assert!(game.scene.object_drawn(0x66));
    assert!(!game.scene.object_drawn(0x67));
}

#[test]
fn fish_pelican_and_newspaper_follow_original_deadlines_and_cursor_threshold() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        enter(&mut game);
        loc24::handle(&mut game, 6, 7).unwrap();
        assert_eq!(game.flags[0x68], 1);
        assert_eq!(game.room.deadlines[1], 1040);
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x63 } else { 0x64 })
        );
        assert_eq!(game.scene.hotspots[24][6].enabled, 0);
        game.clock.ticks = 1040;
        loc24::frame(&mut game).unwrap();
        assert!(game.items.cursors[0x4B] == 0);
        game.clock.ticks += 1;
        loc24::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x68], 2);
        assert_eq!(game.input.cursor, 0x4B);
        assert!(game.items.cursors[0x4B] != 0);
        loc24::handle(&mut game, 0x4B, 16).unwrap();
        assert_eq!(game.flags[0x68], 3);
        assert!(game.items.cursors[0x4B] == 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.scene.hotspots[24][2].enabled, 1);
        assert!(game.scene.object_drawn(0x58));
        loc24::handle(&mut game, 6, 2).unwrap();
        assert_eq!(game.flags[0x67], 1);
        assert_eq!(game.room.rental.inspection_deadline, 1113);
        assert!(game.scene.object_drawn(actor + 0x20));
        assert_eq!(pose(&game, actor + 0x20), (140, 73));
        assert!(game.items.cursors[0x32] == 0);
        game.clock.ticks = 1113;
        loc24::frame(&mut game).unwrap();
        assert!(game.items.cursors[0x32] == 0);
        game.clock.ticks += 1;
        game.items.cursors[2] = 0;
        loc24::frame(&mut game).unwrap();
        assert!(game.items.cursors[0x32] != 0);
        assert_eq!(game.input.cursor, 2);
        assert!(
            game.items.cursors[2] == 0,
            "selection does not grant below threshold10"
        );
        assert!(!game.scene.object_drawn(actor + 0x20));
        assert!(!game.scene.object_drawn(0x52));
    }
}

#[test]
fn kick_timer_reads_live_fish_state_without_an_invented_action_tag() {
    for stage in [0, 1, 2, 3] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        enter(&mut game);
        game.flags[0x68] = stage;
        loc24::handle(&mut game, 4, 13).unwrap();
        assert_eq!(
            game.flags[0x68], stage,
            "kick does not change the shared state"
        );
        assert_eq!(game.room.deadlines[1], 1040);
        assert!(game.scene.object_drawn(0x60));
        game.clock.ticks = 1041;
        loc24::frame(&mut game).unwrap();
        if stage == 1 {
            assert!(game.items.cursors[0x4B] != 0);
            assert_eq!(game.flags[0x68], 2);
            assert!(
                game.scene.object_drawn(0x60),
                "fish branch does not hide the kick pose"
            );
        } else {
            assert!(game.items.cursors[0x4B] == 0);
            assert!(!game.scene.object_drawn(0x60));
            assert!(game.scene.object_drawn(0x56));
            assert!(game.scene.object_drawn(0x62));
            assert_eq!(game.scene.hotspots[24][3].enabled, 1);
        }
    }
}

#[test]
fn pickup_helpers_preserve_direction_side_coordinates_and_flags() {
    for actor in [0, 0x24] {
        for (slot, item, text) in [(3, 0x2F, 0x4EE68), (14, 0x3F, 0x4EED4)] {
            let Some(mut game) = fixture(3, actor) else {
                return;
            };
            enter(&mut game);
            game.actors.walk[24].cur_x = 120;
            game.actors.walk[24].cur_y = 88;
            loc24::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.walk[24].cur_actor, actor + 0xC);
            assert_eq!(pose(&game, actor + 0xC), (120, 88));
            assert_eq!(pose(&game, actor + 0x1A), (120, 88));
            assert_eq!(
                game.scene.hotspots[24][usize::try_from(slot).unwrap()].enabled,
                0
            );
            assert_eq!(game.flags[0x69], u8::from(slot == 3));
            assert_line(&game, text);
        }
    }
}

#[test]
fn photograph_resets_its_pose_and_restores_default_actor_at_the_strict_deadline() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        enter(&mut game);
        game.flags[0xA2] = 5;
        game.flags[6] = 1;
        game.scene.frame[usize::try_from(actor + 0x1D).unwrap()] = 7;
        loc24::handle(&mut game, 5, 1).unwrap();
        assert_eq!(game.flags[0xA2], 6);
        assert_eq!(game.scene.frame[usize::try_from(actor + 0x1D).unwrap()], 0);
        assert_eq!(game.actors.walk[24].cur_actor, game.actors.walk[24].actor);
        assert!(!game.scene.object_drawn(game.actors.walk[24].actor));
        assert!(game.scene.object_drawn(actor + 0x1D));
        assert_eq!(pose(&game, actor + 0x1D), (140, 73));
        assert_eq!(game.room.rental.greeting_deadline, 1040);
        assert_eq!(game.actors.idle_deadline, 1400);
        assert!(
            game.dialogue.voc_started != 0,
            "127D0 sets shared voice status"
        );
        assert_line(&game, 0x4E9C0);
        game.clock.ticks = 1040;
        loc24::frame(&mut game).unwrap();
        assert!(game.items.cursors[0x3A] == 0);
        game.clock.ticks += 1;
        loc24::frame(&mut game).unwrap();
        assert!(game.items.cursors[0x3A] != 0);
        assert_eq!(game.input.cursor, 0x3A);
        assert!(game.scene.object_drawn(game.actors.walk[24].actor));
        assert!(!game.scene.object_drawn(actor + 0x1D));
        assert_line(&game, 0x4EEF0);
    }
}

#[test]
fn autograph_item_gate_and_three_deadlines_preserve_the_scene() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    }; // Item12's branch has no chapter check.
    enter(&mut game);
    game.flags[0xA2] = 2;
    game.items.cursors[0x12] = 1;
    loc24::handle(&mut game, 0x12, 1).unwrap();
    assert!(game.items.cursors[0x12] != 0);
    assert_line(&game, 0x4EADC);
    game.flags[0xA2] = 3;
    loc24::handle(&mut game, 0x12, 1).unwrap();
    assert!(game.items.cursors[0x12] == 0);
    assert_eq!(game.flags[0xA2], 4);
    assert_eq!(game.actors.walk[24].cur_actor, 1);
    assert_eq!(game.room.deadlines[2], 1025);
    game.clock.ticks = 1025;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[3], 0);
    game.clock.ticks += 1;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[3], 1096);
    assert!(game.scene.object_drawn(0x5D));
    game.clock.ticks = 1097;
    loc24::frame(&mut game).unwrap();
    assert!(game.items.cursors[0x13] != 0);
    assert_eq!(game.room.deadlines[4], 1102);
    assert_eq!(game.input.cursor, 0x13);
    game.clock.ticks = 1102;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0);
    game.clock.ticks += 1;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x57);
    assert_eq!(game.dialogue.line_count, 8);
    assert_eq!(
        game.flags[0xA2], 4,
        "scene start does not invent later story progress"
    );
}

#[test]
fn crowbar_pose_uses_original_fixed_coordinates_without_consuming_the_item() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        enter(&mut game);
        game.items.cursors[0x3D] = 1;
        loc24::handle(&mut game, 0x3D, 9).unwrap();
        assert!(game.items.cursors[0x3D] != 0);
        assert_eq!(pose(&game, actor + 0x23), (84, 53));
        assert!(game.scene.object_drawn(actor + 0x23));
        assert_eq!(game.actors.walk[24].cur_actor, game.actors.walk[24].actor);
        assert!(!game.scene.object_drawn(game.actors.walk[24].cur_actor));
        assert_eq!(game.room.deadlines[5], 1045);
        game.clock.ticks = 1046;
        loc24::frame(&mut game).unwrap();
        assert_eq!(game.scene.hotspots[24][14].enabled, 1);
        assert_eq!(game.scene.hotspots[24][9].enabled, 0);
        assert!(game.scene.object_drawn(0x59));
        assert!(!game.scene.object_drawn(actor + 0x23));
    }
}

#[test]
fn every_look_response_matches_original_cp437_strings() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    for (slot, text) in [
        (1, 0x4EA44),
        (2, 0x4EDB8),
        (3, 0x4EE24),
        (4, 0x4A434),
        (5, 0x4EB40),
        (6, 0x4EB74),
        (7, 0x4EB9C),
        (8, 0x4EBC8),
        (9, 0x4EBF4),
        (10, 0x4EC50),
        (11, 0x4EC90),
        (12, 0x4EC70),
        (13, 0x4ECB0),
        (14, 0x4EE90),
        (15, 0x4ED20),
        (16, 0x4ED4C),
    ] {
        loc24::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    game.flags[0x69] = 1;
    loc24::handle(&mut game, 7, 3).unwrap();
    assert_line(&game, 0x4EE4C);
}

#[test]
fn strict_signed_deadlines_keep_order_and_periodic_sound_rearms_from_current_tick() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    enter(&mut game);
    game.clock.ticks = 1200;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 1200);
    game.clock.ticks = 1201;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 1401);
    game.room.viktor_deadline = 1;
    game.clock.ticks = 0x8000_0000;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 1);
    game.room.viktor_deadline = 0x8000_0000;
    game.clock.ticks = 1;
    loc24::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 201);
    game.clock.ticks = 100;
    game.room.deadlines[2] = 1;
    game.room.deadlines[3] = 1;
    loc24::frame(&mut game).unwrap();
    assert_eq!(
        game.room.deadlines[3], 170,
        "earlier branch overwrites the later due deadline"
    );
    assert!(game.items.cursors[0x13] == 0);
}

#[test]
fn scene_57_keeps_original_count_voice_variants_and_distinct_listening_pose() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        enter(&mut game);
        assert_eq!(dialogue::dialogue_def(0x57, actor), Some(("ca", 0x84B9C)));
        game.start_item(0x57);
        assert_eq!(game.dialogue.line_count, 8);
        assert_eq!(game.dialogue.player_talk, actor + 8);
        assert_eq!(game.dialogue.player_listen, actor + 1);
        assert_eq!(
            (game.dialogue.npc_idle_a, game.dialogue.npc_idle_b),
            (0x5B, 0)
        );
        assert_eq!(
            (game.dialogue.npc_talk_a, game.dialogue.npc_talk_b),
            (0x5C, 0x5E)
        );
        assert_eq!(
            (game.dialogue.npc_listen_a, game.dialogue.npc_listen_b),
            (0x5A, 0x5E)
        );
        assert_eq!(game.dialogue.trailing_speaker, 1);
        for line in &game.dialogue.lines {
            if line.voc_no == 99 {
                continue;
            }
            let prefix = if line.npc {
                "ca"
            } else if actor == 0 {
                "fr"
            } else {
                "je"
            };
            let name = format!("{prefix}87_{}.voc", line.voc_no);
            let bytes = game.data.voc_bytes(&name).unwrap();
            assert!(!VocSample::parse(bytes).unwrap().pcm.is_empty());
        }
        game.scene.show_object(0x5A);
        game.scene.show_object(0x5E);
        game.end_dialogue();
        assert!(!game.scene.object_drawn(0x5A));
        assert!(!game.scene.object_drawn(0x5E));
        assert!(game.scene.object_drawn(0x5B));
    }
}

#[test]
fn allowed_route_round_trips_through_room_ten_using_real_walk_deadlines() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        game.scene.location = 10;
        locations::dispatch(&mut game, -1, -1).unwrap();
        locations::dispatch(&mut game, 4, 7).unwrap();
        assert_eq!(game.actors.walk_destination, Some(24));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 24 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 24);
        assert!(!game.is_blocked());
        assert_eq!(game.actors.walk_deadline, 0);
        locations::dispatch(&mut game, 4, 4).unwrap();
        assert_eq!(game.actors.walk_destination, Some(10));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 10 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 10);
        assert!(!game.is_blocked());
        assert_eq!(game.actors.walk_deadline, 0);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.location = 10;
    locations::dispatch(&mut game, -1, -1).unwrap();
    locations::dispatch(&mut game, 4, 7).unwrap();
    assert_eq!(
        game.actors.walk_destination, None,
        "original chapter1 gate is not bypassed"
    );
}

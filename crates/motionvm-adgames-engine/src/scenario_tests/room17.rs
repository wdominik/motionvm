//! The utility room (room 17), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc17};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 17, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 17;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[17].cur_actor = game.actors.walk[17].actor;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

fn assert_line(game: &Game, displacement: u32) {
    let expected: Vec<_> = game
        .data
        .exe
        .data_disp_string(displacement)
        .unwrap()
        .chars()
        .map(|ch| u8::try_from(ch).unwrap())
        .collect();
    assert_eq!(
        game.subtitles.channels[0]
            .text
            .chars()
            .map(crate::video::to_cp437)
            .collect::<Vec<_>>(),
        expected
    );
}

fn position(game: &Game, object: i32) -> (i16, i16) {
    let kind =
        usize::try_from(game.scene.objects[17][usize::try_from(object).unwrap()].typ).unwrap();
    let (_, x, y) = game.scene.types[kind].slots[0];
    (x, y)
}

#[test]
fn dispatch_tables_and_eight_state_table_preserve_the_original_boundaries() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB4B_u32), (0x3FCF4, 0x2FE28_u32)] {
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
        assert_eq!(selected, [17]);
    }
    let states: Vec<_> = game
        .data
        .exe
        .va_slice(0x279B0, 32)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(
        states,
        [
            0x27EE3, 0x27D9C, 0x27DEC, 0x27E18, 0x27EE3, 0x27E60, 0x27E8C, 0x27F00
        ]
    );
    assert_eq!(
        game.data.exe.va_slice(0x8662C, 8).unwrap(),
        [255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[17], (18, "loc14.pal".into()));
    assert_eq!(
        (
            game.actors.walk[17].selector,
            game.actors.walk[17].x,
            game.actors.walk[17].y
        ),
        (2, 74, 55)
    );
    for (room, slot, poly, x, y) in [(16, 6, 146, 170, 60), (17, 0, 153, 45, 60)] {
        assert_eq!(game.scene.hotspots[room][slot].polygon, poly);
        assert!(crate::overlay::hit_polygon(
            &game.scene.overlay.polygons[usize::try_from(poly).unwrap()],
            x,
            y
        ));
    }
}

#[test]
fn entry_checks_raw_zero_and_unsigned_stage_without_resetting_door_or_timers() {
    for (chapter, a, b, stage, show) in [
        (1, 0, 0, 0, false),
        (3, 0, 0, 9, true),
        (3, 0, 0, 10, false),
        (3, 0, 0, 255, false),
        (3, 2, 0, 0, false),
        (3, 0, 2, 0, false),
        (4, 0, 0, 0, false),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.scene.objects[17][0x58].drawn = a;
        game.scene.objects[17][0x56].drawn = b;
        game.scene.objects[17][0x61].drawn = 2;
        game.scene.objects[17][0x59].drawn = 2;
        game.scene.objects[17][0x5C].drawn = 2;
        game.scene.hotspots[17][4].enabled = 2;
        game.scene.hotspots[17][11].enabled = 2;
        game.flags[0x53] = 255;
        game.flags[0xA2] = stage;
        game.room.deadlines = [777; 9];
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.scene.objects[17][0x5C].drawn, 0);
        assert_eq!(game.scene.hotspots[17][11].enabled, 0);
        assert_eq!(
            game.scene.objects[17][0x61].drawn,
            if chapter == 4 {
                0
            } else if show {
                1
            } else {
                2
            }
        );
        assert_eq!(game.scene.objects[17][0x59].drawn, if show { 1 } else { 2 });
        assert_eq!(game.scene.hotspots[17][4].enabled, if show { 1 } else { 2 });
        assert_eq!(game.flags[0x53], 255);
        assert_eq!(game.room.deadlines, [777; 9]);
        assert_eq!(game.actors.idle_deadline, 1150);
    }
}

#[test]
fn busy_precedes_colors_but_objects_and_show_lock_do_not_add_a_gate() {
    for which in 0..3 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        match which {
            0 => game.actors.arrival_deadline = 1,
            1 => game.actors.walk_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        game.subtitles.channels[0].color = 11;
        game.subtitles.channels[0].cardinal_outline = 12;
        game.subtitles.channels[0].diagonal_outline = 13;
        locations::dispatch(&mut game, 6, 0).unwrap();
        assert_eq!(game.flags[0x53], 0);
        assert_eq!(
            (
                game.subtitles.channels[0].color,
                game.subtitles.channels[0].cardinal_outline,
                game.subtitles.channels[0].diagonal_outline
            ),
            (11, 12, 13)
        );
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0xDD] = 1;
    game.scene.objects[17][0x5C].drawn = 1;
    locations::dispatch(&mut game, 6, 0).unwrap();
    assert_eq!(game.flags[0x53], 1);
}

#[test]
fn all_look_texts_preserve_cp437_and_raw_object_conditions() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4CCFC),
        (1, 0x4CD24),
        (2, 0x4D150),
        (3, 0x4CE3C),
        (5, 0x4D03C),
        (6, 0x4D090),
        (7, 0x4D1DC),
        (8, 0x4D1A4),
        (9, 0x4D1C4),
        (11, 0x4D244),
        (12, 0x4D424),
        (13, 0x4D450),
        (14, 0x4D120),
        (15, 0x4D218),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for raw in [0, 1, 2] {
        game.scene.objects[17][0x63].drawn = raw;
        locations::dispatch(&mut game, 7, 4).unwrap();
        assert_line(&game, if raw == 1 { 0x4CEF4 } else { 0x4CF38 });
        game.scene.objects[17][0x59].drawn = raw;
        locations::dispatch(&mut game, 7, 16).unwrap();
        assert_line(&game, if raw == 1 { 0x4D3A4 } else { 0x4D3D0 });
        game.flags[0xC4] = crate::num::low_byte(i32::from(raw));
        locations::dispatch(&mut game, 7, 10).unwrap();
        assert_line(&game, if raw != 0 { 0x4D2B0 } else { 0x4D2EC });
        locations::dispatch(&mut game, 6, 10).unwrap();
        assert_line(&game, if raw != 0 { 0x4D314 } else { 0x4D338 });
    }
}

#[test]
fn door_accepts_nonzero_byte_and_returns_to_dressing_room_side_two() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    locations::dispatch(&mut game, 4, 0).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    locations::dispatch(&mut game, 6, 0).unwrap();
    assert_eq!(game.flags[0x53], 1);
    assert!(game.scene.object_drawn(0x68));
    game.flags[0x53] = 2;
    locations::dispatch(&mut game, 6, 0).unwrap();
    assert_eq!(game.flags[0x53], 0);
    assert!(!game.scene.object_drawn(0x68));
    game.flags[0x53] = 255;
    locations::dispatch(&mut game, 4, 0).unwrap();
    assert_eq!(
        (
            game.actors.walk_destination,
            game.actors.walk_deadline,
            game.actors.companion
        ),
        (Some(16), 1035, 0x14)
    );
}

#[test]
fn cabinet_dialogue_chapter_gates_and_close_preserve_armed_timer() {
    for chapter in [0, 1, 2, 3, 4, 255] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.scene.show_object(0x50);
        game.scene.show_object(0x61);
        locations::dispatch(&mut game, 6, 1).unwrap();
        if chapter < 3 {
            assert_eq!(
                (game.flags[0x54], game.room.deadlines[3], game.dialogue.item),
                (1, 1020, if chapter == 1 { 0x2E } else { 0x14D })
            );
            assert!(!game.scene.object_drawn(0x50));
            assert!(!game.scene.object_drawn(0x61));
            assert!(game.scene.object_drawn(0x53));
            locations::dispatch(&mut game, 6, 1).unwrap();
            assert_eq!(game.flags[0x54], 0);
            assert!(game.scene.object_drawn(0x50));
            assert!(!game.scene.object_drawn(0x53));
            assert!(!game.scene.object_drawn(0x51));
            assert_eq!(game.room.deadlines[3], 1020);
        } else {
            assert_line(&game, 0x4CD48);
            assert_eq!(
                (game.flags[0x54], game.room.deadlines[3], game.dialogue.item),
                (0, 0, 0)
            );
        }
    }
}

#[test]
fn four_pickups_use_exact_reach_sides_and_current_coordinates() {
    for actor in [0, 0x24] {
        for (slot, item, object, pose, flag, value) in [
            (2, 0x0F, 0x60, 0x0E, 0x7B, 20),
            (7, 0x23, 0x65, 0x0F, 0x7B, 0),
            (11, 0x1D, 0x5B, 0x0F, 0xC5, 1),
            (16, 0x1A, 0x5A, 0x0E, 0x80, 1),
        ] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.actors.walk[17].cur_x = 120;
            game.actors.walk[17].cur_y = 87;
            game.scene.enable_slot(slot);
            game.scene.show_object(object);
            locations::dispatch(&mut game, 6, i32::try_from(slot).unwrap()).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(
                (game.actors.walk[17].cur_actor, game.actors.swap_actor),
                (actor + pose, actor + 0x19)
            );
            assert_eq!(position(&game, actor + pose), (120, 87));
            assert_eq!(position(&game, actor + 0x19), (120, 87));
            assert_eq!(game.flags[flag], value);
            assert!(!game.scene.object_drawn(object));
            assert_eq!(game.scene.hotspots[17][slot].enabled, 0);
        }
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0xC5] = 2;
    game.scene.show_object(0x5B);
    locations::dispatch(&mut game, 6, 11).unwrap();
    assert!(game.items.cursors[0x1D] == 0);
    assert!(game.scene.object_drawn(0x5B));
}

#[test]
fn drawers_preserve_taken_item_gate_and_use_raw_drawn_one() {
    for taken in [0, 1, 255] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0xC5] = taken;
        game.scene.objects[17][0x66].drawn = 2;
        game.scene.hotspots[17][11].enabled = 2;
        game.scene.objects[17][0x5B].drawn = 2;
        locations::dispatch(&mut game, 6, 12).unwrap();
        assert_eq!(game.scene.objects[17][0x66].drawn, 1);
        assert_eq!(
            game.scene.objects[17][0x5B].drawn,
            if taken == 0 { 1 } else { 2 }
        );
        assert_eq!(
            game.scene.hotspots[17][11].enabled,
            if taken == 0 { 1 } else { 2 }
        );
        locations::dispatch(&mut game, 6, 12).unwrap();
        assert!(!game.scene.object_drawn(0x66));
        assert!(!game.scene.object_drawn(0x5B));
        assert_eq!(game.scene.hotspots[17][11].enabled, 0);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.objects[17][0x67].drawn = 2;
    locations::dispatch(&mut game, 6, 13).unwrap();
    assert!(game.scene.object_drawn(0x67));
    assert!(game.scene.object_drawn(0x64));
    assert_eq!(game.scene.hotspots[17][10].enabled, 1);
    locations::dispatch(&mut game, 6, 13).unwrap();
    assert!(!game.scene.object_drawn(0x67));
    assert!(!game.scene.object_drawn(0x64));
    assert_eq!(game.scene.hotspots[17][10].enabled, 0);
}

#[test]
fn conversion_and_gas_installation_preserve_the_original_items_and_byte_writes() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.items.cursors[0x18] = 1;
    game.input.cursor = 0x18;
    locations::dispatch(&mut game, 0x18, 10).unwrap();
    assert!(game.items.cursors[0x18] == 0);
    assert!(game.items.cursors[0x0D] != 0);
    assert_eq!((game.input.cursor, game.flags[0xC4]), (0x0D, 1));
    assert_line(&game, 0x4D37C);
    game.items.cursors[0x14] = 1;
    locations::dispatch(&mut game, 0x14, 6).unwrap();
    assert!(game.scene.object_drawn(0x62));
    assert_eq!(
        (
            game.scene.hotspots[17][6].enabled,
            game.scene.hotspots[17][5].enabled
        ),
        (0, 1)
    );
    assert!(game.items.cursors[0x14] == 0);
    assert_eq!(
        (game.input.cursor, game.actors.idle_step, game.flags[0x8A]),
        (0, 2, 7)
    );
    assert_line(&game, 0x4D0E4);
    game.items.cursors[0x1D] = 1;
    locations::dispatch(&mut game, 0x1D, 6).unwrap();
    assert!(game.items.cursors[0x1D] != 0);
    assert_line(&game, 0x4D0C4);
}

#[test]
fn gas_and_balloon_item_paths_retain_the_asymmetric_state_and_timer_rules() {
    for raw in [0, 1, 2] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.scene.objects[17][0x58].drawn = raw;
        game.items.cursors[0x1D] = 1;
        game.items.cursors[2] = 0;
        game.flags[0x55] = 7;
        locations::dispatch(&mut game, 0x1D, 5).unwrap();
        assert!(game.items.cursors[0x1D] != 0);
        assert!(game.items.cursors[2] == 0);
        assert_eq!(game.input.cursor, 2);
        assert!(game.scene.object_drawn(0x63));
        assert_eq!(game.scene.hotspots[17][5].enabled, 0);
        assert_eq!(
            (game.flags[0xA2], game.flags[0x55], game.room.deadlines[5]),
            if raw == 1 { (8, 0, 1005) } else { (0, 7, 0) }
        );
    }
    for (stage, raw, expected_stage, timer) in [(8, 0, 8, 1005), (7, 1, 8, 0), (7, 2, 7, 0)] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0xA2] = stage;
        game.scene.objects[17][0x63].drawn = raw;
        game.items.cursors[0x11] = 1;
        locations::dispatch(&mut game, 0x11, 4).unwrap();
        assert!(game.items.cursors[0x11] == 0);
        assert_eq!(game.input.cursor, 0);
        assert!(!game.scene.object_drawn(0x59));
        assert!(game.scene.object_drawn(0x58));
        assert_eq!(
            (game.flags[0xA2], game.room.deadlines[5]),
            (expected_stage, timer)
        );
        assert_line(&game, 0x4D010);
    }
}

#[test]
fn balloon_use_prioritizes_combination_before_reward_and_selects_cursor_two() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.scene.show_object(0x63);
    game.scene.show_object(0x58);
    game.scene.show_object(0x56);
    game.flags[0xA2] = 9;
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert_eq!(game.room.deadlines[5], 1005);
    assert_eq!(game.flags[0xA2], 9);
    assert!(game.items.cursors[0x11] == 0);
    for (drawn, stage, text) in [(1, 8, 0x4CF94), (2, 9, 0x4CFD4)] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.scene.objects[17][0x56].drawn = drawn;
        game.flags[0xA2] = stage;
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_line(&game, text);
        assert_eq!(game.flags[0xA2], stage);
    }
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.scene.show_object(0x56);
    game.flags[0xA2] = 9;
    game.items.cursors[2] = 0;
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert_eq!(
        (game.flags[0xA2], game.room.deadlines[2], game.input.cursor),
        (10, 1010, 2)
    );
    assert!(game.items.cursors[0x11] != 0);
    assert!(game.items.cursors[2] == 0);
    assert!(!game.scene.object_drawn(0x56));
    assert!(game.scene.object_drawn(0x54));
    assert_eq!(game.scene.hotspots[17][4].enabled, 0);
    assert_line(&game, 0x4CF7C);
}

#[test]
fn cooler_walk_and_chapter_three_use_have_distinct_refusal_texts_and_raw_gate() {
    for (cursor, stage, item, text) in [
        (4, 7, true, 0x4CD78),
        (4, 9, true, 0x4CDAC),
        (4, 7, false, 0x4CDE4),
        (6, 7, true, 0x4CE4C),
        (6, 9, true, 0x4CE74),
        (6, 7, false, 0x4CEA0),
    ] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.scene.show_object(0x61);
        game.flags[0xA2] = stage;
        game.items.cursors[0x21] = u8::from(item);
        locations::dispatch(&mut game, cursor, 3).unwrap();
        assert_line(&game, text);
        game.scene.objects[17][0x61].drawn = 2;
        game.subtitles.channels[0].text = "sentinel".into();
        locations::dispatch(&mut game, cursor, 3).unwrap();
        assert_eq!(game.subtitles.channels[0].text, "sentinel");
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.show_object(0x61);
    locations::dispatch(&mut game, 4, 3).unwrap();
    assert_line(&game, 0x4CE1C);
}

#[test]
fn chapter_four_cooler_samples_use_sample_mode_and_only_stage_fifteen_reveals_item() {
    for stage in [14, 15, 16] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.flags[0x7B] = stage;
        game.scene.objects[17][0x61].drawn = 2;
        game.flags[2] = 1;
        game.flags[6] = 0;
        locations::dispatch(&mut game, 6, 3).unwrap();
        assert!(game.scene.object_drawn(0x61));
        assert_eq!(game.scene.object_drawn(0x60), stage == 15);
        assert_eq!(game.scene.hotspots[17][2].enabled, i16::from(stage == 15));
        assert!(game.mixer.lock().unwrap().voc_playing());
        game.flags[2] = 0;
        game.flags[6] = 2;
        locations::dispatch(&mut game, 6, 3).unwrap();
        assert!(!game.mixer.lock().unwrap().voc_playing());
        assert!(!game.scene.object_drawn(0x61));
        assert!(!game.scene.object_drawn(0x60));
        assert_eq!(game.scene.hotspots[17][2].enabled, 0);
    }
}

#[test]
fn ordinary_cooler_use_places_reach_without_mutating_walk_coordinates() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.actors.walk[17].cur_x = 120;
        game.actors.walk[17].cur_y = 80;
        let current = game.actors.walk[17].cur_actor;
        game.scene.show_object(current);
        game.flags[0x55] = 7;
        locations::dispatch(&mut game, 6, 3).unwrap();
        assert_eq!(position(&game, actor + 0x0F), (190, 80));
        assert!(game.scene.object_drawn(actor + 0x0F));
        assert!(!game.scene.object_drawn(current));
        assert_eq!(game.actors.walk[17].cur_actor, current);
        assert_eq!(
            (
                game.flags[0x55],
                game.room.deadlines[1],
                game.actors.idle_deadline
            ),
            (0, 1008, 1500)
        );
        game.clock.ticks = 1008;
        loc17::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], 1008);
        game.clock.ticks = 1009;
        loc17::frame(&mut game).unwrap();
        let animation = if actor == 0 { 0x5C } else { 0x5D };
        assert!(game.scene.object_drawn(animation));
        assert_eq!(game.scene.frame[usize::try_from(animation).unwrap()], 0);
        assert!(!game.scene.object_drawn(actor + 0x0F));
        assert!(game.scene.object_drawn(0x61));
        assert_eq!(game.actors.companion_departure_deadline, 1017);
    }
}

#[test]
fn helper_cleanup_precedes_new_helper_setup_and_timer_side_effects_keep_order() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for object in &mut game.scene.objects[17][0x48..=0x4E] {
        object.drawn = 1;
    }
    game.flags[0xCC] = 1;
    game.room.scene_deadline = 999;
    game.set_scheduled_scene(0x2E);
    game.room.deadlines[1] = 999;
    game.room.deadlines[2] = 999;
    game.room.deadlines[3] = 999;
    game.actors.companion_departure_deadline = 999;
    game.flags[0x55] = 0;
    loc17::frame(&mut game).unwrap();
    assert!(
        game.scene.objects[17][0x48..=0x4E]
            .iter()
            .all(|o| o.drawn == 0)
    );
    assert_eq!(
        game.flags[0xCC], 1,
        "170E8 re-arms cleanup after the old cleanup ran"
    );
    assert_eq!(game.dialogue.item, 0x2E);
    assert!(game.flag(0xB2));
    assert!(
        !game.scene.object_drawn(0x61),
        "rt2 hides the object just shown by rt1"
    );
    assert!(!game.scene.object_drawn(0x51));
    assert!(!game.scene.object_drawn(0x52));
    assert!(!game.scene.object_drawn(0x53));
    assert_eq!(game.flags[0x54], 0);
    assert_eq!(
        game.actors.companion_departure_deadline, 1008,
        "rt1 overwrites the earlier due shared timer before its check"
    );
    assert!(!game.is_blocked());
    loc17::frame(&mut game).unwrap();
    assert_eq!(game.flags[0xCC], 0);
}

#[test]
fn short_sequence_moves_actor_and_restores_saved_position_with_strict_deadlines() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    let actor = game.actors.walk[17].cur_actor;
    game.actors.walk[17].cur_x = 121;
    game.actors.walk[17].cur_y = 86;
    game.scene.show_object(0x59);
    game.scene.show_object(0x63);
    game.scene.show_object(0x58);
    game.room.deadlines[5] = 1000;
    loc17::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x55], 0);
    game.clock.ticks = 1001;
    loc17::frame(&mut game).unwrap();
    assert_eq!(position(&game, actor), (0, 51));
    assert_eq!(
        (game.actors.walk[17].cur_x, game.actors.walk[17].cur_y),
        (121, 86)
    );
    assert_eq!((game.flags[0x55], game.room.deadlines[5]), (1, 1013));
    assert!(!game.scene.object_drawn(0x59));
    assert!(!game.scene.object_drawn(0x63));
    assert!(game.scene.object_drawn(0x55));
    game.clock.ticks = 1014;
    loc17::frame(&mut game).unwrap();
    assert_eq!((game.flags[0x55], game.room.deadlines[5]), (2, 1037));
    assert!(!game.scene.object_drawn(0x58));
    assert!(game.scene.object_drawn(0x57));
    assert!(game.scene.object_drawn(0x5A));
    assert_eq!(game.scene.hotspots[17][16].enabled, 1);
    game.clock.ticks = 1038;
    loc17::frame(&mut game).unwrap();
    assert_eq!((game.flags[0x55], game.room.deadlines[5]), (3, 0));
    assert_eq!(position(&game, actor), (121, 86));
    assert!(!game.scene.object_drawn(0x55));
    assert!(!game.scene.object_drawn(0x57));
    assert!(game.scene.object_drawn(0x56));
    game.flags[0x55] = 255;
    game.room.deadlines[5] = 1;
    loc17::frame(&mut game).unwrap();
    assert_eq!((game.flags[0x55], game.room.deadlines[5]), (255, 0));
}

#[test]
fn both_sequences_share_the_same_state_byte_and_run_in_source_order() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.flags[0x55] = 0;
    game.room.deadlines[5] = 999;
    game.actors.companion_departure_deadline = 999;
    game.scene.show_object(0x61);
    game.scene.show_object(0x5C);
    loc17::frame(&mut game).unwrap();
    assert_eq!(
        game.flags[0x55], 2,
        "short state0 increments to1 before fade sequence dispatch"
    );
    assert_eq!(game.room.deadlines[5], 1012);
    assert_eq!(game.actors.companion_departure_deadline, 1020);
    assert!(!game.is_blocked());
    assert!(!game.scene.object_drawn(0x61));
    assert!(!game.scene.object_drawn(0x5C));
}

#[test]
fn nonblocking_fade_states_preserve_actor_selection_and_byte_wrapping() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flags[0x55] = 3;
        game.actors.companion_departure_deadline = 999;
        loc17::frame(&mut game).unwrap();
        assert_eq!(
            (game.flags[0x55], game.actors.companion_departure_deadline),
            (4, 1020)
        );
        assert!(game.scene.object_drawn(0x61));
        assert!(game.scene.object_drawn(0x50));
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x5E } else { 0x5F })
        );
        assert!(!game.is_blocked());
    }
    for state in [8, 254, 255] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x55] = state;
        game.actors.companion_departure_deadline = 999;
        loc17::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x55], state.wrapping_add(1));
        assert_eq!(game.actors.companion_departure_deadline, 0);
        assert_eq!(game.actors.idle_deadline, 1200);
        assert!(!game.is_blocked());
    }
}

#[test]
fn every_fade_defers_state_and_deadline_writes_until_its_exact_return() {
    for (state, edges, delay) in [
        (0, 64, 10),
        (2, 68, 20),
        (4, 64, 10),
        (5, 68, 20),
        (6, 64, 10),
        (7, 68, 0),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x55] = state;
        game.actors.companion_departure_deadline = 999;
        game.subtitles.channels[0].text = "before".into();
        for object in [0x61, 0x5E, 0x5F, 0x50] {
            game.scene.show_object(object);
        }
        loc17::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        assert_eq!(game.flags[0x55], state);
        assert_eq!(game.actors.companion_departure_deadline, 0);
        if state == 6 {
            for object in [0x61, 0x5E, 0x5F, 0x50] {
                assert!(!game.scene.object_drawn(object));
            }
            assert!(game.scene.object_drawn(game.actors.walk[17].cur_actor));
        }
        if matches!(state, 2 | 5) {
            assert_line(&game, if state == 2 { 0x4D47C } else { 0x4D49C });
        }
        if state == 7 {
            assert_eq!(game.subtitles.channels[0].text, "before");
        }
        let mut beam = VgaClock::default();
        let mut observed = 0;
        while observed < edges {
            let (units, event) = beam.next_event();
            beam.events_for(units);
            game.advance_hardware(units, |_, _| {}).unwrap();
            if event == VgaEvent::Retrace {
                observed += 1;
            }
            if observed < edges {
                assert!(game.is_blocked());
                assert_eq!(game.flags[0x55], state);
                assert_eq!(game.actors.companion_departure_deadline, 0);
            }
        }
        assert!(!game.is_blocked());
        assert_eq!(game.flags[0x55], state + 1);
        assert_eq!(
            game.actors.companion_departure_deadline,
            if delay == 0 {
                0
            } else {
                game.clock.ticks + delay
            }
        );
        if state == 7 {
            assert_line(&game, 0x4D4C8);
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
}

#[test]
fn fade_continuations_do_not_restart_earlier_frame_checks() {
    for callback in [
        loc17::after_fade_out,
        loc17::after_speech_fade_in,
        loc17::after_final_fade_in,
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0xCC] = 1;
        game.room.deadlines[1] = 999;
        game.room.deadlines[2] = 999;
        game.room.deadlines[3] = 999;
        game.room.deadlines[5] = 999;
        game.flags[0x55] = 7;
        callback(&mut game).unwrap();
        assert_eq!(game.flags[0xCC], 1);
        assert_eq!(
            [
                game.room.deadlines[1],
                game.room.deadlines[2],
                game.room.deadlines[3],
                game.room.deadlines[5]
            ],
            [999; 4]
        );
        assert_eq!(game.flags[0x55], 8);
    }
}

#[test]
fn external_launcher_occurs_after_real_page_two_without_fabricating_a_result() {
    for actor in [0, 0x24] {
        for (chapter, cursor) in [(1, 4), (3, 4), (3, 6)] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.scene.show_object(0x61);
            game.items.cursors[0x21] = 1;
            game.flags[0xA2] = 8;
            game.flags[0x250] = 1;
            locations::dispatch(&mut game, cursor, 3).unwrap();
            assert_eq!(game.modal_page_index(), Some(2));
            assert_eq!(game.flags[0xA2], 8);
            let frames = game.scene.frame;
            game.tick().unwrap();
            assert_eq!(game.scene.frame, frames);
            game.queue_key('\u{1B}');
            game.tick().unwrap();
            assert_eq!(
                game.pending_child(),
                Some(crate::children::session::ChildLaunch::Miniature)
            );
            assert!(game.is_blocked());
            assert_eq!(game.modal_page_index(), None);
            assert_eq!((game.flags[0xA2], game.flags[0x250]), (8, 1));
            assert!(game.items.cursors[0x21] != 0);
        }
    }
}

#[test]
fn all_fifteen_script_records_and_twenty_three_voices_match_original_data() {
    let mut names = BTreeSet::new();
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (scene, table, count) in [(0x2E, 0x83AE0, 6), (0x14D, 0x83B1C, 9)] {
            assert_eq!(dialogue::dialogue_def(scene, actor), Some(("te", table)));
            assert_eq!(dialogue::voice_id(scene), scene);
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(scene);
            assert_eq!(game.dialogue.lines.len(), count);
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
                (0x52, 0, 0x51, 0, 0x52, 0, 0xD0)
            );
            for (line, row) in game.dialogue.lines.iter().zip(raw.as_chunks::<10>().0) {
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(row[..4].try_into().unwrap())
                );
                assert_eq!(line.npc, row[4] == 1);
                let original = game
                    .data
                    .exe
                    .data_disp_string(u32::from_le_bytes(row[6..].try_into().unwrap()))
                    .unwrap();
                assert_eq!(
                    line.text
                        .chars()
                        .map(crate::video::to_cp437)
                        .collect::<Vec<_>>(),
                    original
                        .chars()
                        .map(|ch| u8::try_from(ch).unwrap())
                        .collect::<Vec<_>>()
                );
                if line.voc_no == 99 {
                    continue;
                }
                let prefix = if line.npc {
                    "te"
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let name = format!("{prefix}{scene}_{}.voc", line.voc_no);
                VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap();
                names.insert(name);
            }
            game.end_dialogue();
        }
    }
    assert_eq!(names.len(), 23);
}

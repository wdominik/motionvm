//! Room 23, held to its handler in the disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc23};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 23, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.scene.location = 23;
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
    game.actors.arrival_deadline = 0;
    game.actors.walk_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.actors.walk_destination = None;
}

fn assert_line(game: &Game, displacement: u32) {
    let original: Vec<u8> = game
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
    assert_eq!(actual, original);
}

fn position(game: &Game, object: i32) -> (i16, i16) {
    let sprite = &game.scene.types
        [usize::try_from(game.scene.objects[23][usize::try_from(object).unwrap()].typ).unwrap()];
    (sprite.slots[0].1, sprite.slots[0].2)
}

#[test]
fn original_tables_identify_unique_room_handler_state_machine_and_geometry() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB9F_u32), (0x3FCF4, 0x2FE52_u32)] {
        let matches: Vec<usize> = game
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
        assert_eq!(matches, [23]);
    }
    for (table, targets) in [
        (0x2C510, vec![0x2C60F, 0x2C630, 0x2C705, 0x2C67C, 0x2C6DF]),
        (
            0x2CFAC,
            vec![
                0x2D0E6, 0x2D145, 0x2D215, 0x2D265, 0x2D2B6, 0x2D352, 0x2D36C, 0x2D38D,
            ],
        ),
    ] {
        let actual: Vec<u32> = game
            .data
            .exe
            .va_slice(table, targets.len() * 4)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
            .collect();
        assert_eq!(actual, targets);
    }
    assert_eq!(
        game.data.exe.va_slice(0x86664, 8).unwrap(),
        [0x5E, 0, 0, 0, 1, 0, 0, 0]
    );
    for (room, slot, polygon, x, y) in [
        (21, 10, 216, 223, 50),
        (23, 11, 245, 45, 53),
        (23, 5, 239, 255, 120),
    ] {
        assert_eq!(game.scene.hotspots[room][slot].polygon, polygon);
        assert!(crate::overlay::hit_polygon(
            &game.scene.overlay.polygons[usize::try_from(polygon).unwrap()],
            x,
            y
        ));
    }
}

#[test]
fn common_entry_preserves_the_original_omissions_and_resets_exact_blink_range() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    for object in &mut game.scene.objects[23][0x48..=0x64] {
        object.drawn = 1;
    }
    game.flags[0x63] = 2;
    game.room.scene_deadline = 777;
    game.room.deadlines[1] = 888;
    game.room.blink_phase = 2;
    game.scene.enable_slot(4);
    game.scene.enable_slot(6);
    enter(&mut game);
    for object in (0x55..=0x5F).chain([0x62, 0x63]) {
        assert_eq!(
            game.scene.objects[23][object].drawn, 0,
            "hidden {object:#x}"
        );
    }
    for object in (0x48..=0x54).chain([0x60, 0x61, 0x64]) {
        assert_eq!(
            game.scene.objects[23][object].drawn, 1,
            "preserved/shown {object:#x}"
        );
    }
    assert_eq!(
        game.flags[0x63], 2,
        "entry shows the door without setting its flag"
    );
    assert_eq!(
        (game.room.scene_deadline, game.room.deadlines[1]),
        (777, 888)
    );
    assert_eq!(
        (
            game.room.deadlines[0],
            game.room.viktor_deadline,
            game.room.blink_phase
        ),
        (1010, 1080, 0)
    );
    assert_eq!(game.scene.hotspots[23][4].enabled, 1);
    assert_eq!(game.scene.hotspots[23][6].enabled, 0);
}

#[test]
fn chapter_entry_conditions_keep_scheduler_and_slot_writes_separate() {
    for stage in [0, 2, 3, 255] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.flags[0xA1] = stage;
        enter(&mut game);
        assert_eq!(game.scene.object_drawn(0x5D), stage < 3);
        assert_eq!(game.scene.hotspots[23][4].enabled, i16::from(stage < 3));
    }
    for stage in [1, 2, 3] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.flags[0xA3] = stage;
        game.room.scene_deadline = 77;
        game.set_scheduled_scene(11);
        enter(&mut game);
        assert_eq!(game.room.scene_deadline, if stage == 2 { 1500 } else { 77 });
        assert_eq!(game.scheduled_scene(), if stage == 2 { 0x99 } else { 11 });
        if stage == 2 {
            assert_eq!(&game.flags[0xB8..0xBC], &23_u32.to_le_bytes());
        }
        assert!(game.scene.object_drawn(0x61));
        assert!(game.scene.object_drawn(0x5A));
        assert_eq!(game.scene.hotspots[23][4].enabled, 1);
    }
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    game.scene.show_object(0x61);
    game.scene.enable_slot(4);
    enter(&mut game);
    assert!(!game.scene.object_drawn(0x61));
    assert!(!game.scene.object_drawn(0x5A));
    assert_eq!(game.scene.hotspots[23][4].enabled, 0);
    for held in [false, true] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.items.cursors[0x2A] = u8::from(held);
        enter(&mut game);
        if held {
            assert_line(&game, 0x4E544);
        } else {
            assert!(game.subtitles.channels[0].text.is_empty());
        }
    }
}

#[test]
fn busy_checks_use_raw_one_and_precede_subtitle_color_mutation() {
    for gate in 0..4 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.subtitles.channels[0].color = 3;
        match gate {
            0 => game.actors.walk_deadline = 1,
            1 => game.actors.arrival_deadline = 1,
            2 => game.actors.actor_swap_deadline = 1,
            _ => {
                game.scene.objects[23][0x5E].typ = -1;
                game.scene.objects[23][0x5E].drawn = 1;
            }
        }
        loc23::handle(&mut game, 7, 5).unwrap();
        assert!(game.subtitles.channels[0].text.is_empty());
        assert_eq!(game.subtitles.channels[0].color, 3);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.objects[23][0x5E].drawn = 2;
    loc23::handle(&mut game, 7, 5).unwrap();
    assert_line(&game, 0x4E658);
    assert_eq!(game.subtitles.channels[0].color, 0xE0);
}

#[test]
fn off_hotspot_item_uses_literal_inclusive_rectangle_without_chapter_gate() {
    for actor in [0, 0x24] {
        for (x, y, allowed) in [
            (80, 30, true),
            (240, 270, true),
            (79, 30, false),
            (241, 30, false),
            (80, 29, false),
            (80, 271, false),
        ] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.input.mouse_x = x;
            game.input.mouse_y = y;
            game.room.scene_deadline = 1500;
            game.items.cursors[2] = 0;
            loc23::handle(&mut game, 0x15, -1).unwrap();
            assert_eq!(game.flags[0xA3], if allowed { 3 } else { 0 });
            assert_eq!(game.room.scene_deadline, if allowed { 0 } else { 1500 });
            assert_eq!(game.dialogue.item, if allowed { 0x53 } else { 0 });
            assert!(
                game.items.cursors[2] == 0,
                "cursor 2 does not grant an inventory item"
            );
            if allowed {
                assert_eq!(game.input.cursor, 2);
                assert_eq!(
                    (game.dialogue.player_talk, game.dialogue.player_listen),
                    if actor == 0 {
                        (0x66, 0x65)
                    } else {
                        (0x68, 0x67)
                    }
                );
            }
        }
    }
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.input.mouse_x = 100;
    game.input.mouse_y = 100;
    game.flags[0xA3] = 3;
    game.room.scene_deadline = 1500;
    loc23::handle(&mut game, 0x15, -1).unwrap();
    assert_line(&game, 0x4E570);
    assert_eq!(game.room.scene_deadline, 1500);
    assert_eq!(game.dialogue.item, 0);
}

#[test]
fn pendulum_sequence_requires_chapter_four_and_exact_stage_three() {
    for chapter in [1, 3, 4, 5] {
        for stage in [2, 3, 4] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            game.flags[0xA3] = stage;
            loc23::handle(&mut game, 0x1C, 4).unwrap();
            assert_eq!(game.flags[0x55], u8::from(chapter == 4 && stage == 3));
            if chapter == 4 && stage != 3 {
                assert_line(&game, if stage < 3 { 0x4E5EC } else { 0x4E610 });
            }
        }
    }
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        game.flags[0xA3] = 3;
        game.actors.walk[23].cur_actor = actor + 5;
        game.actors.walk[23].actor = actor + 2;
        game.actors.walk[23].cur_x = 75;
        game.actors.walk[23].cur_y = 90;
        game.scene.hide_object(actor + 2);
        game.scene.show_object(actor + 5);
        loc23::handle(&mut game, 0x1C, 4).unwrap();
        assert_eq!(game.flags[0xA3], 4);
        assert_eq!(
            (game.actors.idle_deadline, game.room.deadlines[1]),
            (1250, 1025)
        );
        assert!(!game.scene.object_drawn(actor + 5));
        assert!(
            !game.scene.object_drawn(actor + 2),
            "default actor assignment does not show it"
        );
        assert_eq!(game.actors.walk[23].cur_actor, actor + 2);
        assert!(game.scene.object_drawn(actor + 0x21));
        assert_eq!(position(&game, actor + 0x21), (95, 90));
    }
}

#[test]
fn conversation_selection_uses_chapter_and_raw_object_zero() {
    for chapter in [0, 1, 2, 4, 5] {
        for drawn in [0, 2] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            game.scene.objects[23][0x56].drawn = drawn;
            loc23::handle(&mut game, 5, 5).unwrap();
            if drawn == 0 {
                assert_eq!(game.dialogue.item, if chapter == 1 { 0x51 } else { 0xDE });
            } else {
                assert_eq!(game.dialogue.item, 0);
                assert_line(&game, 0x4E62C);
            }
        }
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc23::handle(&mut game, 5, 4).unwrap();
        assert_eq!(game.dialogue.item, if chapter == 2 { 0x52 } else { 0 });
        if chapter == 4 {
            assert_line(&game, 0x4E598);
        }
    }
}

#[test]
fn item_offer_and_both_pickups_keep_consumption_cursor_and_coordinates() {
    for flag in [0, 1, 2] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x65] = flag;
        game.items.cursors[0x29] = 1;
        game.input.cursor = 0x29;
        loc23::handle(&mut game, 0x29, 7).unwrap();
        assert_line(&game, if flag == 0 { 0x4E7B0 } else { 0x4E79C });
        assert_eq!(game.items.cursors[0x29] != 0, flag == 0);
        assert_eq!(game.input.cursor, if flag == 0 { 0x29 } else { 0 });
        if flag != 0 {
            for object in [0x57, 0x56, 0x52] {
                assert!(game.scene.object_drawn(object));
            }
            for object in [0x54, 0x55] {
                assert!(!game.scene.object_drawn(object));
            }
            assert_eq!(game.scene.hotspots[23][3].enabled, 1);
        }
    }
    for actor in [0, 0x24] {
        for (slot, object, item, text) in [(2, 0x53, 0x19, 0x4E92C), (3, 0x52, 0x4E, 0x4E8D8)] {
            let Some(mut game) = fixture(4, actor) else {
                return;
            };
            game.items.cursors[0x2A] = 1;
            game.actors.walk[23].cur_x = 80;
            game.actors.walk[23].cur_y = 100;
            game.scene.show_object(object);
            loc23::handle(&mut game, 6, slot).unwrap();
            assert_line(&game, text);
            assert!(game.items.cursors[item] != 0);
            assert!(game.items.cursors[0x2A] == 0);
            assert_eq!(game.flags[0x65], 2);
            assert_eq!(
                game.input.cursor, 0,
                "caller overrides grab_item's cursor 2"
            );
            assert!(!game.scene.object_drawn(object));
            assert_eq!(
                game.scene.hotspots[23][usize::try_from(slot).unwrap()].enabled,
                0
            );
            assert_eq!(position(&game, actor + 0x0F), (140, 100));
            assert_eq!(position(&game, actor + 0x19), (140, 100));
        }
    }
}

#[test]
fn cabinet_uses_raw_one_and_reveals_evidence_only_in_chapter_four() {
    for chapter in [1, 4] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.scene.objects[23][0x63].drawn = 2;
        game.scene.hide_object(0x62);
        game.scene.disable_slot(6);
        loc23::handle(&mut game, 6, 10).unwrap();
        assert!(game.scene.object_drawn(0x63));
        assert_eq!(game.scene.object_drawn(0x62), chapter == 4);
        assert_eq!(game.scene.hotspots[23][6].enabled, i16::from(chapter == 4));
        loc23::handle(&mut game, 6, 10).unwrap();
        assert!(!game.scene.object_drawn(0x63));
        assert!(!game.scene.object_drawn(0x62));
        assert_eq!(game.scene.hotspots[23][6].enabled, 0);
    }
    for (cursor, text) in [(7, 0x4E67C), (6, 0x4E6DC)] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        loc23::handle(&mut game, cursor, 6).unwrap();
        assert_eq!(game.flags[0x25E], 1);
        assert_line(&game, text);
    }
}

#[test]
fn return_door_requires_open_flag_and_automatic_close_includes_equality() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    loc23::handle(&mut game, 4, 11).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    loc23::handle(&mut game, 6, 11).unwrap();
    assert_eq!(game.flags[0x63], 1);
    loc23::handle(&mut game, 4, 11).unwrap();
    assert_eq!(game.actors.walk_destination, Some(21));
    assert_eq!(game.actors.walk_deadline, 1035);
    game.actors.walk_deadline = 0;
    game.clock.ticks = 1009;
    loc23::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x63], 1);
    game.clock.ticks = 1010;
    loc23::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x63], 0);
    assert_eq!(game.room.deadlines[0], 0);
    assert!(!game.scene.object_drawn(0x64));
}

#[test]
fn scheduler_cleanup_runs_before_new_helper_and_strict_deadline() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.flags[0xCC] = 1;
    game.set_scheduled_scene(0x99);
    game.room.scene_deadline = 1000;
    for object in 0x48..=0x4E {
        game.scene.show_object(object);
    }
    loc23::frame(&mut game).unwrap();
    assert_eq!(game.room.scene_deadline, 1000);
    assert_eq!(game.flags[0xCC], 0);
    for object in 0x48..=0x4E {
        assert!(!game.scene.object_drawn(object));
    }
    game.clock.ticks = 1001;
    game.room.deadlines[0] = 1001;
    game.scene.show_object(0x64);
    loc23::frame(&mut game).unwrap();
    assert_eq!(game.room.scene_deadline, 0);
    assert_eq!(game.dialogue.item, 0x99);
    assert_eq!((game.flags[0xCC], game.flags[0xB2]), (1, 1));
    assert_eq!(
        game.room.deadlines[0], 0,
        "same frame continues after starting helper dialogue"
    );
    assert!(!game.scene.object_drawn(0x64));
}

#[test]
fn hypnosis_first_four_states_preserve_exact_delays_and_evidence_writes() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        game.flags[0x55] = 1;
        game.room.deadlines[1] = 1000;
        game.actors.walk[23].cur_x = 70;
        game.actors.walk[23].cur_y = 90;
        game.scene.show_object(actor + 0x21);
        loc23::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x55], 1, "strict equality does not fire");
        game.clock.ticks = 1001;
        loc23::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.flags[0x55],
                game.room.deadlines[1],
                game.actors.idle_deadline
            ),
            (2, 1031, 1101)
        );
        assert_eq!(game.subtitles.channels[0].color, 0xEF);
        assert_line(&game, 0x4E970);
        assert!(!game.scene.object_drawn(0x54));
        assert!(game.scene.object_drawn(0x55));
        game.clock.ticks = 1032;
        loc23::frame(&mut game).unwrap();
        assert_eq!((game.flags[0x55], game.room.deadlines[1]), (3, 1092));
        assert_eq!((game.flags[0x252], game.flags[0x253]), (1, 1));
        assert!(!game.scene.object_drawn(actor + 0x21));
        assert!(game.scene.object_drawn(actor + 0x1E));
        assert_eq!(position(&game, actor + 0x1E), (70, 90));
        for object in [0x58, 0x5E] {
            assert!(game.scene.object_drawn(object));
        }
        for object in [0x5A, 0x61] {
            assert!(!game.scene.object_drawn(object));
        }
        assert_eq!(game.subtitles.channels[0].color, 0xE0);
        assert_line(&game, 0x4E99C);
        game.clock.ticks = 1093;
        loc23::frame(&mut game).unwrap();
        assert_eq!((game.flags[0x55], game.room.deadlines[1]), (4, 1143));
        assert!(game.subtitles.channels[0].text.is_empty());
        assert!(game.scene.object_drawn(0x50));
        assert!(game.scene.object_drawn(0x54));
        assert!(!game.scene.object_drawn(0x55));
        game.scene.frame[usize::try_from(actor + 0x1E).unwrap()] = 9;
        game.clock.ticks = 1144;
        loc23::frame(&mut game).unwrap();
        assert_eq!((game.flags[0x55], game.room.deadlines[1]), (5, 1194));
        assert_eq!(game.scene.frame[usize::try_from(actor + 0x1E).unwrap()], 0);
        for object in [0x50, 0x5E] {
            assert!(!game.scene.object_drawn(object));
        }
        assert!(game.scene.object_drawn(0x51));
    }
}

#[test]
fn fade_callbacks_resume_after_the_call_and_do_not_repeat_frame_head() {
    for state in [5, 6] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.clock.ticks = 1500;
        game.flags[0x55] = state;
        game.flags[0xCC] = 1;
        game.room.deadlines[0] = 1;
        game.room.deadlines[1] = 0;
        game.room.scene_deadline = 1;
        game.room.viktor_deadline = 1;
        game.scene.objects[23][0x56].drawn = 0;
        game.scene.show_object(0x48);
        game.scene.show_object(0x64);
        game.scene.show_object(0x1E);
        if state == 5 {
            loc23::frame_after_fade_out(&mut game).unwrap();
        } else {
            loc23::frame_after_fade_in(&mut game).unwrap();
        }
        assert_eq!(
            (game.flags[0x55], game.room.deadlines[1]),
            (state + 1, 1515)
        );
        assert_eq!(
            (
                game.flags[0xCC],
                game.room.deadlines[0],
                game.room.scene_deadline
            ),
            (1, 1, 1)
        );
        assert!(game.scene.object_drawn(0x48));
        assert!(game.scene.object_drawn(0x64));
        assert_eq!(
            (game.room.viktor_deadline, game.room.blink_phase),
            (1520, 1)
        );
        if state == 5 {
            assert!(!game.scene.object_drawn(0x1E));
            for object in [0x5A, 0x61, 0x53] {
                assert!(game.scene.object_drawn(object));
            }
            assert_eq!(game.scene.hotspots[23][2].enabled, 1);
            assert!(!game.scene.object_drawn(0x51));
        }
    }
}

#[test]
fn both_palette_calls_block_state_changes_until_their_last_retrace_wait() {
    for (state, edges) in [(5, 64), (6, 68)] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.flags[0x55] = state;
        game.room.deadlines[1] = 999;
        game.room.viktor_deadline = 999;
        game.scene.objects[23][0x56].drawn = 0;
        loc23::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        assert_eq!(
            (
                game.room.deadlines[1],
                game.flags[0x55],
                game.room.viktor_deadline
            ),
            (0, state, 999)
        );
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
                assert_eq!(
                    (
                        game.room.deadlines[1],
                        game.flags[0x55],
                        game.room.viktor_deadline
                    ),
                    (0, state, 999)
                );
            }
        }
        assert!(!game.is_blocked());
        assert!(
            game.clock.ticks > 1000,
            "game IRQs continue inside the fade"
        );
        assert_eq!(
            (game.flags[0x55], game.room.deadlines[1]),
            (state + 1, game.clock.ticks + 15)
        );
        assert_eq!(
            (game.room.blink_phase, game.room.viktor_deadline),
            (1, game.clock.ticks + 20)
        );
    }
}

#[test]
fn final_states_start_original_scene_then_clean_up_without_new_puzzle_writes() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.flags[0x55] = 7;
    game.room.deadlines[1] = 999;
    game.scene.show_object(0x58);
    loc23::frame(&mut game).unwrap();
    assert_eq!((game.flags[0x55], game.room.deadlines[1]), (8, 1010));
    assert_eq!(game.dialogue.item, 0x54);
    game.clock.ticks = 1011;
    loc23::frame(&mut game).unwrap();
    assert_eq!((game.flags[0x55], game.room.deadlines[1]), (0, 0));
    assert!(!game.scene.object_drawn(0x58));
    assert_eq!(game.flags[0xA3], 0);
    for invalid in [0, 9, 255] {
        game.flags[0x55] = invalid;
        game.room.deadlines[1] = 1;
        loc23::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x55], invalid);
        assert_eq!(game.room.deadlines[1], 0);
        assert_eq!(game.actors.idle_deadline, 1111);
    }
}

#[test]
fn blink_timer_is_strict_signed_and_consumed_when_raw_object_is_nonzero() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.viktor_deadline = 1000;
    loc23::frame(&mut game).unwrap();
    assert_eq!(
        (game.room.viktor_deadline, game.room.blink_phase),
        (1000, 0)
    );
    game.clock.ticks = 1001;
    loc23::frame(&mut game).unwrap();
    assert_eq!(
        (game.room.viktor_deadline, game.room.blink_phase),
        (1021, 1)
    );
    assert!(game.scene.object_drawn(0x55));
    assert!(!game.scene.object_drawn(0x54));
    game.clock.ticks = 1022;
    loc23::frame(&mut game).unwrap();
    assert_eq!(
        (game.room.viktor_deadline, game.room.blink_phase),
        (1072, 0)
    );
    assert!(game.scene.object_drawn(0x54));
    assert!(!game.scene.object_drawn(0x55));
    game.scene.objects[23][0x56].drawn = 2;
    game.clock.ticks = 1073;
    loc23::frame(&mut game).unwrap();
    assert_eq!((game.room.viktor_deadline, game.room.blink_phase), (0, 0));
    game.scene.objects[23][0x56].drawn = 0;
    game.room.viktor_deadline = 0x8000_0001;
    game.clock.ticks = 1;
    loc23::frame(&mut game).unwrap();
    assert_eq!(
        game.room.viktor_deadline, 21,
        "JNL uses a signed DWORD comparison"
    );
}

#[test]
fn narrator_lines_and_all_room_voice_resources_are_original() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (2, 0x4E904),
        (3, 0x4E894),
        (4, 0x4E5C8),
        (5, 0x4E658),
        (8, 0x4E7FC),
        (9, 0x4E82C),
        (10, 0x4E84C),
        (11, 0x4E878),
    ] {
        loc23::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for (drawn, text) in [(0, 0x4E748), (2, 0x4E770)] {
        game.scene.objects[23][0x56].drawn = drawn;
        loc23::handle(&mut game, 7, 7).unwrap();
        assert_line(&game, text);
    }
    for displacement in [
        0x4B330, 0x4E564, 0x4E58C, 0x4E5BC, 0x4E5E0, 0x4E604, 0x4E620, 0x4E64C, 0x4E670, 0x4E73C,
        0x4E764, 0x4E790, 0x4E7A4, 0x4E7F0, 0x4E820, 0x4E840, 0x4E86C, 0x4E888, 0x4E8CC, 0x4E8F8,
        0x4E920, 0x4E964, 0x4E990,
    ] {
        let name = game.data.exe.data_disp_string(displacement).unwrap();
        VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap();
    }
    game.subtitles.channel_clear(0);
    for (slot, cursor) in [(0, 7), (1, 7), (4, 0x11), (-1, 7)] {
        loc23::handle(&mut game, cursor, slot).unwrap();
    }
    assert!(game.subtitles.channels[0].text.is_empty());
}

#[test]
fn all_six_scripts_match_original_records_voice_alias_and_absolute_heads() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        for (id, prefix, table, count) in [
            (0x51, "pa", 0x84998, 6),
            (0xDE, "pa", 0x849D4, 6),
            (0x52, "sa", 0x84A10, 3),
            (0x53, "sa", 0x84A30, 13),
            (0x54, "sa", 0x84AB4, 10),
            (0x99, "ot", 0x863D8, 4),
        ] {
            assert_eq!(dialogue::dialogue_def(id, actor), Some((prefix, table)));
            assert_eq!(dialogue::item_setup(id).unwrap().lines, count);
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(
                (game.dialogue.player_talk, game.dialogue.player_listen),
                if id == 0x53 {
                    if actor == 0 {
                        (0x66, 0x65)
                    } else {
                        (0x68, 0x67)
                    }
                } else {
                    (actor + 9, actor + 2)
                }
            );
            for (index, line) in game.dialogue.lines.iter().enumerate() {
                let bytes = &raw[index * 10..index * 10 + 10];
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(bytes[0..4].try_into().unwrap())
                );
                assert_eq!(line.npc, bytes[4] == 1);
                let text = u32::from_le_bytes(bytes[6..10].try_into().unwrap());
                let original: Vec<u8> = game
                    .data
                    .exe
                    .data_disp_string(text)
                    .unwrap()
                    .chars()
                    .map(|ch| u8::try_from(ch).unwrap())
                    .collect();
                assert_eq!(
                    line.text
                        .chars()
                        .map(crate::video::to_cp437)
                        .collect::<Vec<_>>(),
                    original
                );
                if line.voc_no != 99 {
                    let speaker = if line.npc {
                        prefix
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    let voice_scene = if id == 0x99 { 0x9A } else { id };
                    assert_eq!(dialogue::voice_id(id), voice_scene);
                    let name = format!("{speaker}{voice_scene}_{}.voc", line.voc_no);
                    VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap();
                }
            }
            game.end_dialogue();
            assert_eq!(game.flags[0x11], 0);
        }
    }
}

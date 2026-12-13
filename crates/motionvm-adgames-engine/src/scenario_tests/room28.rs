//! The clowns' lower room (room 28), held to its handler in the disassembly, on
//! the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc28};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 28, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 28;
    game.actors.walk[28].cur_actor = game.actors.walk[28].actor;
    game.flags[0x10] = 1;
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
    let actual: Vec<_> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, expected);
}

fn assert_pose(game: &Game, object: i32, coordinates: (i16, i16)) {
    let typ = game.scene.objects[28][usize::try_from(object).unwrap()].typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
    assert_eq!((x, y), coordinates);
}

fn finish_transition(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("room entry exceeded 100 callback intervals");
}

fn wait_for_room(game: &mut Game, room: u32) {
    for _ in 0..400 {
        game.tick().unwrap();
        if game.scene.location == room && !game.is_blocked() && !game.actors.busy() {
            return;
        }
    }
    panic!("animation did not reach room {room}");
}

fn finish_busy(game: &mut Game) {
    for _ in 0..100 {
        if !game.actors.busy() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("walk or reach did not finish within 100 callback intervals");
}

#[test]
fn exact_bounds_dispatch_busy_table_and_resources_match() {
    let Some(mut game) = fixture(0) else { return };
    for (table, target) in [(0x3F968, 0x2FBE5_u32), (0x3FCF4, 0x2FE75_u32)] {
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
        assert_eq!(indices, [28]);
    }
    for address in [0x30D4A, 0x30EEC] {
        assert_eq!(game.data.exe.va_slice(address, 1).unwrap(), [0xC3]);
    }
    let busy: Vec<_> = game
        .data
        .exe
        .va_slice(0x866AC, 28)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    assert_eq!(busy, [0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 6]);
    assert_eq!(game.scene.overlay.palettes[28], (29, "loc25.pal".into()));
    assert_eq!(
        (
            game.actors.walk[28].selector,
            game.actors.walk[28].x,
            game.actors.walk[28].y
        ),
        (1, 188, 81)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E80, 4).unwrap(),
        [0x80, 0x85, 4, 0]
    );
    assert!(XmiSong::parse(game.data.files_bytes("ZOFF26.XMI").unwrap()).is_ok());
    for n in 549..=562 {
        assert!(
            !VocSample::parse(game.data.voc_bytes(&format!("SP{n}.VOC")).unwrap())
                .unwrap()
                .pcm
                .is_empty()
        );
    }
    for name in [
        "SP902.VOC",
        "BOING3.VOC",
        "KUCKUK.VOC",
        "DOOR2.VOC",
        "DOOR.VOC",
        "FXHUB.VOC",
    ] {
        assert!(
            !VocSample::parse(game.data.voc_bytes(name).unwrap())
                .unwrap()
                .pcm
                .is_empty(),
            "{name}"
        );
    }
    locations::dispatch(&mut game, -1, -1).unwrap();
    for (slot, x, y) in [(1, 210, 70), (7, 200, 135)] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(game.hit_test(), slot);
        assert_eq!(
            game.scene.hotspots[28][usize::try_from(slot).unwrap()].polygon,
            294 + i16::try_from(slot).unwrap()
        );
    }
}

#[test]
fn entry_enables_floor_unconditionally_without_resetting_persistent_room_state() {
    for actor in [0, 0x24] {
        for flag in [0, 1, 2, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0xD6] = flag;
            game.flags[0x70] = 7;
            game.input.cursor = 0x38;
            game.items.cursors[2] = 0;
            game.room.deadlines = [999; 9];
            game.room.rental.inspection_deadline = 777;
            for object in &mut game.scene.objects[28][0x50..=0x5B] {
                object.drawn = 2;
            }
            for frame in &mut game.scene.frame[0x50..=0x5B] {
                *frame = 23;
            }
            for hotspot in &mut game.scene.hotspots[28][..8] {
                hotspot.enabled = 7;
            }
            game.scene.hotspots[28][7].enabled = 0;
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.scene.hotspots[28][7].enabled, 1);
            assert!(game.scene.hotspots[28][..7].iter().all(|h| h.enabled == 7));
            assert!(
                game.scene.objects[28][0x50..=0x5B]
                    .iter()
                    .all(|o| o.drawn == 2)
            );
            assert!(game.scene.frame[0x50..=0x5B].iter().all(|&f| f == 23));
            assert_eq!(game.flags[0xD6], flag);
            assert_eq!(game.flags[0x70], 7);
            assert_eq!(game.input.cursor, 0x38);
            assert!(game.items.cursors[2] == 0);
            assert_eq!(game.room.deadlines, [999; 9]);
            assert_eq!(game.room.rental.inspection_deadline, 777);
            assert_eq!(game.actors.walk[28].cur_actor, actor + 1);
        }
    }
}

#[test]
fn six_absolute_poses_and_shared_deadlines_block_before_channel_colors() {
    for actor in [0, 0x24] {
        for object in 0x51..=0x56 {
            for drawn in [0, 1, 2, -1] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.scene.objects[28][object].drawn = drawn;
                game.subtitles.channels[0].color = 7;
                locations::dispatch(&mut game, 6, 3).unwrap();
                assert_eq!(game.flags[0x70], u8::from(drawn != 1));
                assert_eq!(
                    game.subtitles.channels[0].color,
                    if drawn == 1 { 7 } else { 0xE0 }
                );
            }
        }
    }
    for timer in 0..3 {
        let Some(mut game) = fixture(0) else { return };
        game.subtitles.channels[0].color = 7;
        match timer {
            0 => game.actors.walk_deadline = 1,
            1 => game.actors.arrival_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        loc28::handle(&mut game, 6, 3).unwrap();
        assert_eq!(game.flags[0x70], 0);
        assert_eq!(game.subtitles.channels[0].color, 7);
    }
}

#[test]
fn lever_uses_nonzero_drawn_predicate_and_original_effect_without_trusting_flag() {
    for drawn in [0, 1, 2, -1] {
        for old_flag in [0, 1, 2, 255] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[2] = 1;
            game.flags[0x70] = old_flag;
            game.scene.objects[28][0x59].drawn = drawn;
            loc28::handle(&mut game, 6, 3).unwrap();
            assert_eq!(game.flags[0x70], u8::from(drawn == 0));
            assert_eq!(game.scene.objects[28][0x59].drawn, i16::from(drawn == 0));
            let mut actual = [0.0; 128];
            game.mixer.lock().unwrap().fill(&mut actual);
            let mut mixer = Mixer::new(22_050);
            mixer.play_voc(VocSample::parse(game.data.voc_bytes("FXHUB.VOC").unwrap()).unwrap());
            let mut expected = [0.0; 128];
            mixer.fill(&mut expected);
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn cabinet_requires_flag_one_and_uses_distinct_exact_one_drawn_test() {
    for flag in [0, 1, 2, 255] {
        for drawn in [0, 1, 2, -1] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0x70] = flag;
            game.scene.objects[28][0x5B].drawn = drawn;
            game.scene.show_object(0x5A);
            game.scene.hotspots[28][0].enabled = 7;
            loc28::handle(&mut game, 6, 2).unwrap();
            if flag != 1 {
                assert_eq!(game.scene.objects[28][0x5B].drawn, drawn);
                assert!(game.scene.object_drawn(0x5A));
                assert_eq!(game.scene.hotspots[28][0].enabled, 7);
                assert_line(&game, 0x4F6C0);
            } else {
                assert_eq!(game.scene.object_drawn(0x5B), drawn != 1);
                assert_eq!(game.scene.object_drawn(0x5A), drawn != 1);
                assert_eq!(game.scene.hotspots[28][0].enabled, i16::from(drawn != 1));
            }
        }
    }
}

#[test]
fn owning_sugar_leaves_prior_content_state_when_cabinet_opens() {
    for (content, enabled) in [(0, 0), (1, 1), (2, 7)] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0x70] = 1;
        game.items.cursors[0x25] = 1;
        game.scene.objects[28][0x5A].drawn = content;
        game.scene.hotspots[28][0].enabled = enabled;
        loc28::handle(&mut game, 6, 2).unwrap();
        assert!(game.scene.object_drawn(0x5B));
        assert_eq!(game.scene.objects[28][0x5A].drawn, content);
        assert_eq!(game.scene.hotspots[28][0].enabled, enabled);
    }
}

#[test]
fn sugar_pickup_applies_exact_offsets_and_shared_inventory_byte() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.actors.walk[28].cur_x = 207;
        game.actors.walk[28].cur_y = 93;
        game.scene.show_object(0x5A);
        game.scene.enable_slot(0);
        let flags = game.flags;
        loc28::handle(&mut game, 6, 0).unwrap();
        assert!(game.items.cursors[0x25] != 0);
        assert_eq!(
            game.items.cursors[2], 0,
            "17D4B skips cursor2 below FIRST_ITEM10"
        );
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.flags, flags);
        assert!(!game.scene.object_drawn(0x5A));
        assert_eq!(game.scene.hotspots[28][0].enabled, 0);
        assert_eq!(game.actors.walk[28].cur_actor, actor + 0x0D);
        assert_eq!(game.actors.swap_actor, actor + 0x1A);
        assert_pose(&game, actor + 0x0D, (192, 73));
        assert_pose(&game, actor + 0x1A, (192, 73));
        assert_eq!(
            (game.actors.actor_swap_deadline, game.actors.idle_deadline),
            (1010, 1150)
        );
        assert_line(&game, 0x4F8B0);
    }
}

#[test]
fn both_frog_pickups_require_drawn_one_and_keep_their_distinct_reach_coordinates() {
    for actor in [0, 0x24] {
        for (slot, object, pose, coordinates, text) in [
            (6, 0x57, 0x0D, (147, 78), 0x4F760),
            (7, 0x58, 0x0C, (207, 93), 0x4F798),
        ] {
            for drawn in [0, 1, 2, -1] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.actors.walk[28].cur_x = 207;
                game.actors.walk[28].cur_y = 93;
                game.scene.objects[28][object].drawn = drawn;
                game.scene.hotspots[28][slot].enabled = 7;
                loc28::handle(&mut game, 6, i32::try_from(slot).unwrap()).unwrap();
                assert_eq!(game.items.cursors[0x4C] != 0, drawn == 1);
                assert_eq!(game.scene.hotspots[28][slot].enabled, 7);
                if drawn == 1 {
                    assert_eq!(game.scene.objects[28][object].drawn, 0);
                    assert_eq!(game.actors.walk[28].cur_actor, actor + pose);
                    assert_pose(&game, actor + pose, coordinates);
                    assert_pose(&game, actor + 0x1A, coordinates);
                    assert_eq!(game.input.cursor, 2);
                    assert_eq!(game.actors.actor_swap_deadline, 1010);
                    assert_line(&game, text);
                } else {
                    assert_eq!(game.scene.objects[28][object].drawn, drawn);
                    assert_eq!(game.actors.actor_swap_deadline, 0);
                }
            }
        }
    }
}

#[test]
fn frog_placement_is_unconditional_consumes_only_frog_and_preserves_busy_audio() {
    for drawn in [0, 1, 2, -1] {
        let Some(mut game) = fixture(0) else { return };
        game.scene.objects[28][0x58].drawn = drawn;
        game.items.cursors[0x4C] = 1;
        game.items.cursors[0x38] = 1;
        game.input.cursor = 0x4C;
        game.flags[2] = 1;
        let sample = VocSample {
            rate: 22_050,
            pcm: vec![240; 1000],
        };
        game.mixer.lock().unwrap().play_voc(sample.clone());
        let mut expected_mixer = Mixer::new(22_050);
        expected_mixer.play_voc(sample);
        loc28::handle(&mut game, 0x4C, 7).unwrap();
        assert!(game.scene.object_drawn(0x58));
        assert!(game.items.cursors[0x4C] == 0);
        assert!(game.items.cursors[0x38] != 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.room.deadlines, [0; 9]);
        assert_eq!(game.actors.actor_swap_deadline, 0);
        let mut actual = [0.0; 128];
        game.mixer.lock().unwrap().fill(&mut actual);
        let mut expected = [0.0; 128];
        expected_mixer.fill(&mut expected);
        assert_eq!(actual, expected, "ordinary sound1 is idle-only");
    }
}

#[test]
fn bouncing_requires_exact_placed_frog_and_forcibly_replaces_audio_even_when_muted() {
    for actor in [0, 0x24] {
        for drawn in [0, 1, 2, -1] {
            for mode in [0, 1] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.flags[2] = mode;
                game.scene.objects[28][0x58].drawn = drawn;
                let walker = game.actors.walk[28].cur_actor;
                game.scene.show_object(walker);
                let sample = VocSample {
                    rate: 22_050,
                    pcm: vec![240; 1000],
                };
                game.mixer.lock().unwrap().play_voc(sample.clone());
                loc28::handle(&mut game, 4, 7).unwrap();
                assert_eq!(game.scene.object_drawn(walker), drawn != 1);
                assert_eq!(
                    game.scene
                        .object_drawn(if actor == 0 { 0x55 } else { 0x56 }),
                    drawn == 1
                );
                assert_eq!(game.scene.objects[28][0x58].drawn, drawn);
                assert_eq!(game.actors.idle_deadline, if drawn == 1 { 1500 } else { 0 });
                assert_eq!(game.room.deadlines, [0; 9]);
                let mut expected_mixer = Mixer::new(22_050);
                if drawn != 1 {
                    expected_mixer.play_voc(sample);
                } else if mode != 0 {
                    expected_mixer.play_voc(
                        VocSample::parse(game.data.voc_bytes("BOING3.VOC").unwrap()).unwrap(),
                    );
                }
                let mut expected = [0.0; 128];
                expected_mixer.fill(&mut expected);
                let mut actual = [0.0; 128];
                game.mixer.lock().unwrap().fill(&mut actual);
                assert_eq!(actual, expected);
            }
        }
    }
}

#[test]
fn glove_climb_retains_item_cursor_and_has_no_added_room_deadline() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.items.cursors[0x38] = 1;
        game.input.cursor = 0x38;
        let walker = game.actors.walk[28].cur_actor;
        game.scene.show_object(walker);
        loc28::handle(&mut game, 0x38, 1).unwrap();
        assert!(game.items.cursors[0x38] != 0);
        assert_eq!(game.input.cursor, 0x38);
        assert!(!game.scene.object_drawn(walker));
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x51 } else { 0x53 })
        );
        assert_eq!(game.actors.idle_deadline, 1500);
        assert_eq!(game.room.deadlines, [0; 9]);
        assert_eq!(game.actors.actor_swap_deadline, 0);
        assert_eq!(game.actors.walk[28].cur_actor, walker);
    }
}

#[test]
fn all_fixed_and_conditional_lines_read_original_text_and_unhandled_verbs_stay_silent() {
    let Some(mut game) = fixture(0) else { return };
    for (slot, text) in [
        0x4F86C, 0x4F630, 0x4F68C, 0x4F6F4, 0x4F350, 0x4F70C, 0x4F734,
    ]
    .into_iter()
    .enumerate()
    {
        loc28::handle(&mut game, 7, i32::try_from(slot).unwrap()).unwrap();
        assert_line(&game, text);
    }
    for drawn in [0, 1, 2, -1] {
        game.scene.objects[28][0x58].drawn = drawn;
        loc28::handle(&mut game, 7, 7).unwrap();
        assert_line(&game, if drawn == 1 { 0x4F7C8 } else { 0x4F800 });
    }
    for (cursor, slot, text) in [(6, 1, 0x4F664), (4, 4, 0x4F830), (6, 2, 0x4F6C0)] {
        loc28::handle(&mut game, cursor, slot).unwrap();
        assert_line(&game, text);
    }
    let line = game.subtitles.channels[0].text.clone();
    for (cursor, slot) in [(5, 4), (5, 6), (5, 7), (4, 1), (4, 2), (0x38, 4), (0x25, 7)] {
        loc28::handle(&mut game, cursor, slot).unwrap();
        assert_eq!(game.subtitles.channels[0].text, line);
        assert!(!game.is_blocked());
    }
}

#[test]
fn helper_cleanup_precedes_all_frame_gates_without_touching_neighbor_objects() {
    for gate in [0, 1, 2, 255] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0xCC] = gate;
        for object in &mut game.scene.objects[28][0x47..=0x4F] {
            object.drawn = 2;
        }
        game.scene.show_object(0x55);
        game.scene.frame[0x55] = 0;
        loc28::frame(&mut game).unwrap();
        assert_eq!(game.flags[0xCC], 0);
        assert_eq!(game.scene.objects[28][0x47].drawn, 2);
        assert_eq!(game.scene.objects[28][0x4F].drawn, 2);
        for object in &game.scene.objects[28][0x48..=0x4E] {
            assert_eq!(object.drawn, if gate == 0 { 2 } else { 0 });
        }
        assert!(game.scene.object_drawn(0x55));
        assert!(!game.is_blocked());
    }
}

#[test]
fn all_six_frame_thresholds_use_signed_values_and_terminal_loads_return() {
    for actor in [0, 0x24] {
        for (object, threshold, next) in [
            (0x55, 16, None),
            (0x56, 16, None),
            (0x51, 16, Some(0x52)),
            (0x53, 14, Some(0x54)),
            (0x52, 17, None),
            (0x54, 19, None),
        ] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.scene.show_object(object);
            for below in [threshold - 1, 0xFFFF] {
                game.scene.frame[usize::try_from(object).unwrap()] = below;
                loc28::frame(&mut game).unwrap();
                assert!(game.scene.object_drawn(object));
                assert!(!game.is_blocked());
            }
            game.scene.frame[usize::try_from(object).unwrap()] = threshold;
            if let Some(next) = next {
                game.scene.frame[usize::try_from(next).unwrap()] = 100;
            }
            loc28::frame(&mut game).unwrap();
            assert_eq!(
                game.scene.objects[28][usize::try_from(object).unwrap()].drawn,
                0
            );
            if let Some(next) = next {
                assert!(game.scene.object_drawn(next));
                assert!(!game.is_blocked());
                assert_eq!(game.scene.location, 28);
            } else {
                assert!(game.is_blocked());
                finish_transition(&mut game);
                assert_eq!(game.scene.location, 26);
                assert!(!game.is_blocked());
            }
        }
    }
}

#[test]
fn first_exact_one_pose_stops_the_chain_even_when_later_frames_are_ready() {
    let order = [
        (0x55, 16),
        (0x56, 16),
        (0x51, 16),
        (0x53, 14),
        (0x52, 17),
        (0x54, 19),
    ];
    for selected in 0..order.len() {
        let Some(mut game) = fixture(0) else { return };
        for (index, &(object, threshold)) in order.iter().enumerate() {
            game.scene.objects[28][object].drawn = if index < selected { 2 } else { 1 };
            game.scene.frame[object] = if index == selected {
                threshold - 1
            } else {
                threshold
            };
        }
        loc28::frame(&mut game).unwrap();
        assert!(!game.is_blocked());
        assert_eq!(game.scene.location, 28);
        for (index, &(object, _)) in order.iter().enumerate() {
            assert_eq!(
                game.scene.objects[28][object].drawn,
                if index < selected { 2 } else { 1 }
            );
        }
    }
}

#[test]
fn actual_middle_lower_middle_routes_use_gloves_or_frog_for_both_protagonists() {
    for actor in [0, 0x24] {
        for use_frog in [false, true] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.enter_location(26).unwrap();
            finish_transition(&mut game);
            finish_busy(&mut game);
            locations::dispatch(&mut game, 6, 5).unwrap();
            wait_for_room(&mut game, 28);
            assert_eq!(game.scene.hotspots[28][7].enabled, 1);
            if use_frog {
                locations::dispatch(&mut game, 6, 6).unwrap();
                assert!(game.items.cursors[0x4C] != 0);
                finish_busy(&mut game);
                locations::dispatch(&mut game, 0x4C, 7).unwrap();
                assert!(game.items.cursors[0x4C] == 0);
                assert!(game.scene.object_drawn(0x58));
                locations::dispatch(&mut game, 4, 7).unwrap();
            } else {
                game.items.cursors[0x38] = 1;
                locations::dispatch(&mut game, 0x38, 1).unwrap();
                assert!(game.items.cursors[0x38] != 0);
            }
            wait_for_room(&mut game, 26);
            assert!(!game.is_blocked());
            assert_eq!(game.flags[0x6D], 0);
            assert_eq!(game.scene.objects[28][0x58].drawn, i16::from(use_frog));
            assert_eq!(game.scene.objects[28][0x57].drawn, i16::from(!use_frog));
        }
    }
}

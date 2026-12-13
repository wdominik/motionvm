//! Room 21, held to its handler in the disassembly.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc21};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game resources");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 21, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 21;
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
    game.actors.walk_destination = None;
    game.actors.walk_deadline = 0;
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
}

fn finish_transition(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("blocking transition exceeded 100 callback intervals");
}

fn position(game: &Game, object: i32) -> (i16, i16) {
    let typ = game.scene.objects[usize::try_from(game.scene.location).unwrap()]
        [usize::try_from(object).unwrap()]
    .typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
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
fn dispatch_resources_state_table_and_door_polygon_are_exact() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FB83_u32), (0x3FCF4, 0x2FE44_u32)] {
        let selected: Vec<usize> = game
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
        assert_eq!(selected, [21]);
    }
    let table: Vec<u32> = game
        .data
        .exe
        .va_slice(0x2B308, 32)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(
        table,
        [
            0x2B44D, 0x2B463, 0x2B479, 0x2B49C, 0x2B4B2, 0x2B4C8, 0x2B4DE, 0x2B4F4
        ]
    );
    assert_eq!(game.scene.overlay.palettes[21], (22, "loc18.pal".into()));
    assert_eq!(
        (
            game.actors.walk[21].selector,
            game.actors.walk[21].x,
            game.actors.walk[21].y
        ),
        (2, 29, 58)
    );
    assert_eq!(
        game.data.exe.va_slice(0x8664C, 12).unwrap(),
        &[29, 0, 0, 0, 30, 0, 0, 0, 2, 0, 0, 0]
    );
    game.input.mouse_x = 155;
    game.input.mouse_y = 60;
    assert_eq!(game.hit_test(), 11);
}

#[test]
fn entry_hides_exact_range_and_preserves_rose_hotspot_omissions() {
    for (chapter, taken, enabled) in [
        (1, false, true),
        (2, false, false),
        (2, true, true),
        (3, false, true),
        (4, false, true),
        (5, false, true),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        for object in 0x50..=0x65 {
            game.scene.show_object(object);
        }
        game.flags[0x61] = 1;
        game.flags[0xD7] = u8::from(taken);
        if enabled {
            game.scene.enable_slot(12);
        } else {
            game.scene.disable_slot(12);
        }
        enter(&mut game);
        assert_eq!(game.flags[0x61], 0);
        for object in 0x50..=0x5E {
            let expected = object == 0x54
                || (chapter == 1 && object == 0x53)
                || (chapter == 2 && !taken && object == 0x5D);
            assert_eq!(
                game.scene.object_drawn(object),
                expected,
                "chapter {chapter}, object {object:#x}"
            );
        }
        for object in 0x5F..=0x65 {
            assert!(game.scene.object_drawn(object));
        }
        let rose_enabled = if chapter == 2 && !taken {
            true
        } else if chapter == 3 || chapter == 4 {
            false
        } else {
            enabled
        };
        assert_eq!(game.scene.hotspots[21][12].enabled, i16::from(rose_enabled));
    }
}

#[test]
fn ordinary_first_chapter_entry_has_no_scene_and_round_trips_through_room_ten() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.location = 10;
        locations::dispatch(&mut game, -1, -1).unwrap();
        clear_walk(&mut game);
        locations::dispatch(&mut game, 6, 4).unwrap();
        locations::dispatch(&mut game, 4, 4).unwrap();
        assert_eq!(game.actors.walk_destination, Some(21));
        game.clock.ticks = game.actors.walk_deadline;
        game.frame_step().unwrap();
        assert_eq!(game.scene.location, 21);
        assert!(game.is_blocked());
        finish_transition(&mut game);
        clear_walk(&mut game);
        assert_eq!(game.flags[0x99], 3);
        assert_eq!(game.flags[0x11], 0);
        assert_eq!(game.room.deadlines, [0; 9]);
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x53 } else { 0x52 })
        );
        loc21::handle(&mut game, 4, 11).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        loc21::handle(&mut game, 6, 11).unwrap();
        assert_eq!(game.flags[0x61], 1);
        assert!(game.scene.object_drawn(0x5C));
        loc21::handle(&mut game, 4, 11).unwrap();
        assert_eq!(game.actors.walk_destination, Some(10));
        assert_eq!(game.actors.companion, actor + 0x13);
        game.clock.ticks = game.actors.walk_deadline;
        game.frame_step().unwrap();
        finish_transition(&mut game);
        assert_eq!(game.scene.location, 10);
    }
}

#[test]
fn scene_entry_48_hides_the_protagonist_and_defers_state_two_until_its_deadline() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flags[0x60] = 0x40;
        enter(&mut game);
        assert_eq!(game.flags[0x60], 0x48);
        assert_eq!(game.room.deadlines[3], 1035);
        assert_eq!(game.actors.walk[21].cur_actor, actor + 1);
        assert_eq!(
            (game.actors.walk[21].cur_x, game.actors.walk[21].cur_y),
            (218, 48)
        );
        assert_eq!(position(&game, actor + 1), (218, 48));
        assert!(!game.scene.object_drawn(actor + 1));
        assert_eq!(game.actors.idle_deadline, 0, "special entry omits walk-in");
        game.clock.ticks = 1035;
        loc21::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x60], 0x48);
        game.clock.ticks = 1036;
        loc21::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x60], 2);
        assert_eq!(
            game.dialogue.item, 0x3F,
            "state table precedes this timer in the same frame"
        );
    }
}

#[test]
fn rose_pickup_keeps_the_underlying_hotspot_and_uses_current_reach_coordinates() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        enter(&mut game);
        clear_walk(&mut game);
        game.input.mouse_x = 112;
        game.input.mouse_y = 80;
        assert_eq!(game.hit_test(), 12);
        game.actors.walk[21].cur_x = 178;
        game.actors.walk[21].cur_y = 96;
        loc21::handle(&mut game, 6, 12).unwrap();
        assert_eq!(game.flags[0xD7], 1);
        assert!(!game.scene.object_drawn(0x5D));
        assert_eq!(game.scene.hotspots[21][12].enabled, 0);
        assert_eq!(game.scene.hotspots[21][13].enabled, 1);
        assert_eq!(game.hit_test(), 13);
        assert!(game.items.cursors[0x34] != 0);
        assert_eq!(
            game.items.cursors[2], 0,
            "17D4B skips cursor2 below FIRST_ITEM10"
        );
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.actors.swap_actor, actor + 0x19);
        assert_eq!(game.actors.actor_swap_deadline, 1010);
        assert_eq!(position(&game, actor + 0x0F), (178, 96));
        assert_eq!(position(&game, actor + 0x19), (178, 96));
        assert_original_line(&game, 0x4DFCC);
    }
}

#[test]
fn busy_photo_objects_are_protagonist_relative_and_require_drawn_one() {
    for actor in [0, 0x24] {
        for offset in [0x1D, 0x1E] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.subtitles.channels[0].color = 17;
            game.scene.objects[21][usize::try_from(actor + offset).unwrap()].drawn = 1;
            loc21::handle(&mut game, 6, 11).unwrap();
            assert_eq!(game.flags[0x61], 0);
            assert_eq!(game.subtitles.channels[0].color, 17);
            game.scene.objects[21][usize::try_from(actor + offset).unwrap()].drawn = 2;
            loc21::handle(&mut game, 6, 11).unwrap();
            assert_eq!(game.flags[0x61], 1);
            assert_eq!(game.subtitles.channels[0].color, 0xE0);
        }
    }
}

#[test]
fn exits_and_door_closing_match_the_original_sides_and_state() {
    for (slot, destination, side) in [(9, 22, 2), (10, 23, 2), (11, 10, 1)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        if slot == 11 {
            loc21::handle(&mut game, 6, 11).unwrap();
            loc21::handle(&mut game, 6, 11).unwrap();
            assert!(!game.scene.object_drawn(0x5C));
            assert_eq!(game.flags[0x61], 0);
            loc21::handle(&mut game, 6, 11).unwrap();
        }
        loc21::handle(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(destination));
        assert_eq!(game.actors.walk_deadline, 1035);
        assert_eq!(game.actors.companion, if side == 1 { 0x13 } else { 0x14 });
    }
}

#[test]
fn conversation_state_table_preserves_the_conditional_line_and_one_stage_per_call() {
    for gate in [0, 1, 2] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x251] = gate;
        for (state, scene) in [
            (2, 0x40),
            (3, 0x41),
            (4, 0x42),
            (5, 0x43),
            (6, 0x44),
            (7, 0x45),
            (8, 0x46),
        ] {
            game.flags[0x60] = state;
            game.dialogue.item = 0;
            loc21::frame(&mut game).unwrap();
            assert_eq!(game.flags[0x60], state + 1);
            assert_eq!(
                game.dialogue.item,
                if state == 4 && gate != 1 { 0 } else { scene }
            );
        }
    }
}

#[test]
fn photograph_loads_office_at_its_strict_deadline_before_the_loader_wait() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flags[0x60] = 9;
        game.actors.walk[21].cur_actor = actor + 1;
        game.scene.show_object(actor + 1);
        loc21::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x60], 0x3A);
        assert_eq!(game.flags[0x251], 1);
        assert_eq!(game.flags[0x25D], 1);
        assert!(game.scene.object_drawn(actor + 0x1D));
        assert!(!game.scene.object_drawn(actor + 1));
        assert_eq!(position(&game, actor + 0x1D), (218, 48));
        assert_eq!(game.room.rental.greeting_deadline, 1050);
        assert_original_line(&game, if actor == 0 { 0x4E16C } else { 0x4E19C });
        game.clock.ticks = 1050;
        loc21::frame(&mut game).unwrap();
        assert!(!game.is_blocked());
        game.clock.ticks = 1051;
        loc21::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        assert_eq!(
            game.scene.location, 19,
            "0x40342 does not defer room loading"
        );
        assert_eq!(game.clock.ticks, 1051);
        assert_eq!(
            game.scene.objects[21][usize::try_from(actor + 0x1D).unwrap()].drawn,
            0
        );
        assert_eq!(
            game.scene.objects[21][usize::try_from(actor + 1).unwrap()].drawn,
            1
        );
        for object in [0x65, 0x50, 0x57, 0x56] {
            assert_eq!(game.scene.objects[21][object].drawn, 0);
        }
        assert_eq!(game.flags[0x60], 10, "office entry runs before the wait");
        assert_eq!(game.dialogue.item, 0x31);
        finish_transition(&mut game);
        assert_eq!(game.scene.location, 19);
        assert_eq!(game.flags[0x60], 10);
        assert_eq!(game.dialogue.item, 0x31);
    }
}

#[test]
fn pig_scene_restores_actor_id_without_showing_it_and_overrides_no_later_timers() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x65] = 3;
    enter(&mut game);
    assert_eq!(game.room.deadlines[2], 1050);
    game.actors.walk[21].cur_actor = 0x11;
    game.scene.show_object(0x11);
    game.scene.hide_object(game.actors.walk[21].actor);
    game.clock.ticks = 1051;
    loc21::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x65], 4);
    assert!(!game.scene.object_drawn(0x11));
    assert_eq!(game.actors.walk[21].cur_actor, game.actors.walk[21].actor);
    assert!(!game.scene.object_drawn(game.actors.walk[21].actor));
    assert_eq!(game.dialogue.item, 0x47);
}

#[test]
fn final_entry_uses_absolute_ten_and_loads_bank_without_an_extra_fade() {
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    game.flags[0x9E] = 10;
    enter(&mut game);
    assert_eq!(game.dialogue.item, 0x23);
    assert_eq!(game.room.deadlines[5], 10);
    assert_eq!(game.actors.idle_deadline, 0);
    assert_eq!(
        (game.actors.walk[21].cur_x, game.actors.walk[21].cur_y),
        (218, 48)
    );
    loc21::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x25);
    assert_eq!(game.actors.companion_departure_deadline, 1030);
    game.clock.ticks = 1031;
    loc21::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x4A);
    assert_eq!(game.room.deadlines[6], 1061);
    game.clock.ticks = 1062;
    loc21::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x49);
    assert_eq!(game.room.deadlines[4], 1092);
    game.clock.ticks = 1092;
    loc21::frame(&mut game).unwrap();
    assert!(!game.is_blocked());
    game.clock.ticks = 1093;
    game.room.deadlines[6] = 1;
    game.flags[0x60] = 2;
    loc21::frame(&mut game).unwrap();
    assert!(game.is_blocked());
    assert_eq!(
        game.scene.location, 0,
        "the mouse poll introduces no fade wait"
    );
    assert_eq!(game.clock.ticks, 1093);
    assert_eq!(
        game.room.deadlines[6], 0,
        "the room loader resets its local deadlines"
    );
    assert_eq!(
        game.flags[0x60], 2,
        "first branch returns before the state table"
    );
    finish_transition(&mut game);
    assert_eq!(game.scene.location, 0);
}

#[test]
fn signed_deadline_semantics_match_jge_at_the_clock_sign_boundary() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[4] = 1;
    game.clock.ticks = 0x8000_0000;
    loc21::frame(&mut game).unwrap();
    assert!(!game.is_blocked());
    game.room.deadlines[4] = 0x8000_0000;
    game.clock.ticks = 1;
    loc21::frame(&mut game).unwrap();
    assert!(game.is_blocked());
}

#[test]
fn all_look_lines_match_original_cp437_text_including_shared_strings() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4DF48),
        (1, 0x4DF68),
        (2, 0x4E004),
        (3, 0x4E028),
        (4, 0x4E054),
        (5, 0x4E084),
        (6, 0x4E0A8),
        (7, 0x4A040),
        (8, 0x4E0C8),
        (9, 0x4E0E4),
        (10, 0x4E10C),
        (11, 0x4A434),
        (12, 0x4DF8C),
        (13, 0x4E138),
    ] {
        loc21::handle(&mut game, 7, slot).unwrap();
        assert_original_line(&game, text);
    }
}

#[test]
fn every_required_scene_reads_valid_original_text_and_voice_variants() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (id, table, count, prefix) in [
            (0x23, 0x83850, 9, "va"),
            (0x25, 0x838AC, 6, "va"),
            (0x3F, 0x842A8, 6, "se"),
            (0x40, 0x842E4, 6, "sa"),
            (0x41, 0x84320, 7, "se"),
            (0x42, 0x84368, 4, "sa"),
            (0x43, 0x84390, 4, "sa"),
            (0x44, 0x843B8, 5, "se"),
            (0x45, 0x843EC, 3, "sa"),
            (0x46, 0x8440C, 5, "se"),
            (0x47, 0x84440, 8, "sa"),
            (0x49, 0x844C4, 24, "ge"),
            (0x4A, 0x845B4, 8, "va"),
        ] {
            assert_eq!(dialogue::item_setup(id).unwrap().lines, count);
            assert_eq!(dialogue::dialogue_def(id, actor), Some((prefix, table)));
            let lines = dialogue::read_script(&game.data.exe, table, count).unwrap();
            for line in lines {
                assert!(!line.text.is_empty());
                if line.voc_no == 99 {
                    continue;
                }
                let npc_prefixes: &[&str] = if id == 0x49 {
                    &["ge", "al", "vl"]
                } else {
                    &[prefix]
                };
                let speakers: &[&str] = if line.npc {
                    npc_prefixes
                } else if actor == 0 {
                    &["fr"]
                } else {
                    &["je"]
                };
                for speaker in speakers {
                    let name = format!("{speaker}{id}_{}.VOC", line.voc_no);
                    VocSample::parse(
                        game.data
                            .voc_bytes(&name)
                            .unwrap_or_else(|error| panic!("{name}: {error}")),
                    )
                    .unwrap();
                }
            }
            game.start_item(id);
            assert_eq!(
                game.dialogue.player_talk,
                actor + if id == 0x47 { 9 } else { 8 }
            );
            assert_eq!(
                game.dialogue.player_listen,
                actor + if id == 0x47 { 2 } else { 1 }
            );
            assert_eq!(game.dialogue.npc_color, 0xD0);
        }
    }
}

#[test]
fn scene_49_setup_fallback_and_per_frame_prefix_have_distinct_rules() {
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    for (choice, listening, talking) in [
        (0, 0x61, 0x60),
        (1, 0x5F, 0x5E),
        (2, 0x63, 0x62),
        (3, 0x63, 0x62),
        (255, 0x63, 0x62),
    ] {
        game.flags[0x25] = choice;
        game.start_item(0x49);
        assert_eq!(game.dialogue.npc_idle_a, 0x64);
        assert_eq!(game.dialogue.npc_talk_a, 0x64);
        assert_eq!(game.dialogue.npc_listen_a, 0x64);
        assert_eq!(game.dialogue.npc_idle_b, listening);
        assert_eq!(game.dialogue.npc_listen_b, listening);
        assert_eq!(game.dialogue.npc_talk_b, talking);
        if choice > 2 {
            let line = game.dialogue.line_cursor;
            game.frame_step().unwrap();
            assert_eq!(game.dialogue.line_cursor, line);
            assert!(
                game.dialogue.walker_visible,
                "invalid runner choice returns before actor processing"
            );
        }
    }
    game.flags[0x25] = 0;
    game.start_item(0x49);
    for (choice, prefix) in [(0, "ge"), (1, "al"), (2, "vl")] {
        game.flags[0x25] = choice;
        game.frame_step().unwrap();
        assert_eq!(
            game.dialogue.prefix, prefix,
            "runner rereads the flag without a new scene start"
        );
    }
}

fn track_control(game: &Game, name: &str) -> Vec<f32> {
    let source = game.mixer.lock().unwrap();
    let mut mixer = Mixer::new(source.sample_rate);
    mixer.fm_setup = source.fm_setup.clone();
    drop(source);
    mixer.play_xmi(XmiSong::parse(game.data.files_bytes(name).unwrap()).unwrap());
    let mut samples = vec![0.0; 44_100];
    mixer.fill(&mut samples);
    samples
}

#[test]
fn special_entry_music_survives_room_loading_and_state_48_overrides_it() {
    for (chapter, special, state, expected) in [
        (1, false, 0, "ZOFF22.XMI"),
        (5, true, 0, "ZOFF30.XMI"),
        (5, true, 0x40, "ZOFF22.XMI"),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[2] = 2;
        game.flags[0x9E] = if special { 10 } else { 0 };
        game.flags[0x60] = state;
        let normal = track_control(&game, "ZOFF22.XMI");
        let special_track = track_control(&game, "ZOFF30.XMI");
        assert_ne!(
            normal, special_track,
            "controls must distinguish the two source tracks"
        );
        game.enter_location(21).unwrap();
        let mut actual = vec![0.0; 44_100];
        game.mixer.lock().unwrap().fill(&mut actual);
        assert_eq!(
            actual,
            if expected == "ZOFF22.XMI" {
                normal
            } else {
                special_track
            }
        );
    }
}

#[test]
fn ordinary_entry_stops_previous_music_before_sound_gate_without_stopping_voice() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    let song = XmiSong::parse(game.data.files_bytes("ZOFF30.XMI").unwrap()).unwrap();
    {
        let mut mixer = game.mixer.lock().unwrap();
        mixer.play_xmi(song);
        mixer.play_voc(VocSample {
            rate: 22_050,
            pcm: vec![128; 22_050],
        });
        assert!(mixer.music_playing());
        assert!(mixer.voc_playing());
    }
    game.flags[2] = 1;
    enter(&mut game);
    let mixer = game.mixer.lock().unwrap();
    assert!(!mixer.music_playing());
    assert!(mixer.voc_playing());
}

//! The spider and clock workshop (room 30), held to its handler in the
//! disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc30};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 30, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 30;
    game.actors.walk[30].cur_actor = game.actors.walk[30].actor;
    game.flags[0x10] = 1;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

fn assert_line(game: &Game, address: u32) {
    let expected: Vec<_> = game
        .data
        .exe
        .data_disp_string(address)
        .unwrap()
        .chars()
        .map(|c| u8::try_from(c).unwrap())
        .collect();
    let actual: Vec<_> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, expected);
}

fn assert_pose(game: &Game, object: i32, coordinates: (i16, i16)) {
    let typ = game.scene.objects[30][usize::try_from(object).unwrap()].typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
    assert_eq!((x, y), coordinates);
}

fn wait_ready(game: &mut Game, room: u32) {
    for _ in 0..150 {
        if game.scene.location == room && !game.is_blocked() && !game.actors.busy() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("movement did not finish in room {room}");
}

fn assert_sample(game: &Game, name: Option<&str>) {
    let mut actual = [0.0; 128];
    game.mixer.lock().unwrap().fill(&mut actual);
    let mut expected = [0.0; 128];
    let mut mixer = Mixer::new(22_050);
    if let Some(name) = name {
        mixer.play_voc(VocSample::parse(game.data.voc_bytes(name).unwrap()).unwrap());
    }
    mixer.fill(&mut expected);
    assert_eq!(actual, expected);
}

#[test]
fn bounds_dispatch_busy_and_resource_graph_match_original() {
    let Some(mut game) = fixture(0) else { return };
    for (table, target) in [(0x3F968, 0x2FC01_u32), (0x3FCF4, 0x2FE83_u32)] {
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
        assert_eq!(selected, [30]);
    }
    for address in [0x329B4, 0x32C82] {
        assert_eq!(game.data.exe.va_slice(address, 1).unwrap(), [0xC3]);
    }
    let busy: Vec<_> = game
        .data
        .exe
        .va_slice(0x866E8, 12)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    assert_eq!(busy, [0x5C, 0x51, 2]);
    assert_eq!(game.scene.overlay.palettes[30], (31, "loc27.pal".into()));
    assert_eq!(
        (
            game.actors.walk[30].selector,
            game.actors.walk[30].x,
            game.actors.walk[30].y
        ),
        (2, 78, 78)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E88, 4).unwrap(),
        [0x98, 0x85, 4, 0]
    );
    assert!(XmiSong::parse(game.data.files_bytes("ZOFF28.XMI").unwrap()).is_ok());
    for (slot, x, y) in [(6, 280, 120), (8, 55, 50), (9, 280, 80)] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(game.hit_test(), slot);
        assert_eq!(
            game.scene.hotspots[30][usize::try_from(slot).unwrap()].polygon,
            315 + i16::try_from(slot).unwrap()
        );
    }
}

#[test]
fn entry_only_resets_spider_state_when_distraction_flag_is_zero() {
    for actor in [0, 0x24] {
        for flag in [0, 1, 2, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x76] = flag;
            game.flags[0x77] = 7;
            game.input.cursor = 0x25;
            game.room.deadlines = [777; 9];
            game.scene.hotspots[30][0].enabled = 7;
            for object in &mut game.scene.objects[30][0x50..=0x5C] {
                object.drawn = 2;
            }
            game.scene.frame[0x53] = 23;
            game.scene.frame[0x54] = 24;
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.flags[0x76], flag);
            assert_eq!(game.flags[0x77], if flag == 0 { 0 } else { 7 });
            assert_eq!(
                game.scene.hotspots[30][0].enabled,
                if flag == 0 { 0 } else { 7 }
            );
            for object in [0x53, 0x54, 0x57] {
                assert_eq!(
                    game.scene.objects[30][object].drawn,
                    if flag == 0 { 0 } else { 2 }
                );
            }
            assert_eq!(
                game.scene.objects[30][0x52].drawn,
                if flag == 0 { 1 } else { 2 }
            );
            for object in [0x50, 0x51, 0x55, 0x56, 0x58, 0x59, 0x5A, 0x5B, 0x5C] {
                assert_eq!(game.scene.objects[30][object].drawn, 2);
            }
            assert_eq!(game.scene.frame[0x53], if flag == 0 { 0 } else { 23 });
            assert_eq!(game.scene.frame[0x54], 24);
            assert_eq!(game.input.cursor, 0x25);
            assert_eq!(game.room.deadlines, [777; 9]);
        }
    }
}

#[test]
fn only_two_absolute_objects_and_shared_timers_reject_clicks_before_colors() {
    for actor in [0, 0x24] {
        for object in [0x51, 0x5C, 0x53, 0x5B] {
            for drawn in [0, 1, 2, -1] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.subtitles.channels[0].color = 7;
                game.scene.objects[30][object].drawn = drawn;
                locations::dispatch(&mut game, 0x25, 0).unwrap();
                let blocked = matches!(object, 0x51 | 0x5C) && drawn == 1;
                assert_eq!(game.flags[0x76], u8::from(!blocked));
                assert_eq!(
                    game.subtitles.channels[0].color,
                    if blocked { 7 } else { 0xE0 }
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
        loc30::handle(&mut game, 0x25, 0).unwrap();
        assert_eq!(game.flags[0x76], 0);
        assert_eq!(game.subtitles.channels[0].color, 7);
    }
}

#[test]
fn sugar_distraction_consumes_only_sugar_and_retains_pending_alarm_deadlines() {
    let Some(mut game) = fixture(0) else { return };
    game.items.cursors[0x25] = 1;
    game.items.cursors[0x20] = 1;
    game.room.deadlines[1] = 1001;
    game.room.deadlines[7] = 1002;
    game.flags[0x77] = 7;
    game.scene.hotspots[30][0].enabled = 7;
    game.scene.show_object(0x53);
    game.scene.show_object(0x54);
    loc30::handle(&mut game, 0x25, 0).unwrap();
    assert_eq!(game.flags[0x76], 1);
    assert_eq!(game.flags[0x77], 7);
    assert_eq!(game.input.cursor, 0);
    assert!(game.items.cursors[0x25] == 0);
    assert!(game.items.cursors[0x20] != 0);
    assert!(!game.scene.object_drawn(0x53));
    assert!(!game.scene.object_drawn(0x54));
    assert!(game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x57));
    assert_eq!(
        (game.room.deadlines[1], game.room.deadlines[7]),
        (1001, 1002)
    );
    assert_eq!(game.scene.hotspots[30][0].enabled, 7);
}

#[test]
fn ingredient_byte_wrap_and_each_original_first_line_preserve_literal_branching() {
    for item in [0x20, 0x24, 0x34] {
        for before in [0_u8, 1, 2, 3, 254, 255] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0x75] = before;
            for offered in [0x20, 0x24, 0x34] {
                game.items.cursors[offered] = 1;
            }
            loc30::handle(&mut game, i32::try_from(item).unwrap(), 0).unwrap();
            let after = before.wrapping_add(1);
            assert_eq!(game.flags[0x75], after);
            assert_eq!(game.input.cursor, 0);
            for offered in [0x20, 0x24, 0x34] {
                assert_eq!(game.items.cursors[offered] != 0, offered != item);
            }
            let text = match after {
                1 => match item {
                    0x20 => 0x4FD0C,
                    0x24 => 0x4FD8C,
                    _ => 0x4FDC4,
                },
                2 => 0x4FD50,
                _ => 0x4FD70,
            };
            assert_line(&game, text);
            assert_eq!(
                game.room.deadlines[2],
                if after == 1 || after == 2 { 0 } else { 1025 }
            );
        }
    }
}

#[test]
fn hut_and_both_stair_branches_respect_awake_and_distraction_priority() {
    for (slot, cursor) in [(5, 6), (6, 4), (9, 4)] {
        for distracted in [0, 1, 2] {
            for awake in [0, 1, 2] {
                let Some(mut game) = fixture(0) else { return };
                game.flags[0x76] = distracted;
                game.flags[0x77] = awake;
                game.scene.frame[0x53] = 23;
                loc30::handle(&mut game, cursor, slot).unwrap();
                if distracted == 0 && awake == 0 {
                    assert_eq!(game.flags[0x77], 1);
                    assert_eq!(game.scene.hotspots[30][0].enabled, 1);
                    assert!(!game.scene.object_drawn(0x52));
                    assert!(game.scene.object_drawn(0x51));
                    assert_eq!(game.scene.frame[0x53], 0);
                    assert_eq!(game.room.deadlines[1], 1030);
                    assert_eq!(game.actors.walk_destination, None);
                } else if slot != 5 && distracted != 0 {
                    assert_eq!(game.actors.walk_destination, Some(31));
                    assert_eq!(game.actors.walk_deadline, 1035);
                    assert_eq!(game.actors.companion, 0x14);
                } else {
                    assert_eq!(game.room.deadlines[1], 0);
                    assert_eq!(game.actors.walk_destination, None);
                    if slot != 5 {
                        assert_line(&game, if slot == 6 { 0x4FFC8 } else { 0x5005C });
                    }
                }
            }
        }
    }
}

#[test]
fn clock_refusals_prioritize_exact_removed_state_over_any_nonzero_debris() {
    for removed in [0, 1, 2, -1] {
        for debris in [0, 1, 2, -1] {
            let Some(mut game) = fixture(0) else { return };
            game.scene.objects[30][0x58].drawn = removed;
            game.scene.objects[30][0x5B].drawn = debris;
            loc30::handle(&mut game, 6, 1).unwrap();
            if removed == 1 {
                assert_line(&game, 0x4FE68);
                assert_eq!(game.room.deadlines[3], 0);
            } else if debris != 0 {
                assert_line(&game, 0x4FF04);
                assert_eq!(game.room.deadlines[3], 0);
            } else {
                assert_eq!(game.room.deadlines[3], 1020);
            }
        }
    }
}

#[test]
fn clock_action_keeps_stored_and_visible_actors_distinct_until_the_tail() {
    for actor in [0, 0x24] {
        for container in [0, 1, 2, -1] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.scene.objects[30][0x59].drawn = container;
            game.scene.hotspots[30][2].enabled = 7;
            game.scene.hotspots[30][4].enabled = 0;
            let old = actor + 0x1A;
            game.actors.walk[30].cur_actor = old;
            game.scene.show_object(old);
            loc30::handle(&mut game, 6, 1).unwrap();
            assert!(!game.scene.object_drawn(old));
            assert_eq!(game.actors.walk[30].cur_actor, actor + 2);
            assert!(game.scene.object_drawn(actor + 1));
            assert!(!game.scene.object_drawn(actor + 2));
            assert_eq!(game.actors.idle_deadline, 1050);
            assert_eq!(game.room.deadlines[3], 1020);
            assert_eq!(game.scene.object_drawn(0x5B), container == 1);
            assert_eq!(game.scene.object_drawn(0x5C), container != 1);
            assert_eq!(
                game.scene.hotspots[30][2].enabled,
                if container == 1 { 0 } else { 7 }
            );
            assert_eq!(
                game.scene.objects[30][0x59].drawn,
                if container == 1 { 0 } else { container }
            );
            assert_line(&game, if container == 1 { 0x4FE94 } else { 0x4FEBC });
            game.clock.ticks = 1020;
            loc30::frame(&mut game).unwrap();
            assert_eq!(game.room.deadlines[3], 1020);
            game.clock.ticks = 1021;
            loc30::frame(&mut game).unwrap();
            assert_eq!(game.room.deadlines[3], 0);
            assert!(game.scene.object_drawn(actor + 2));
            assert!(!game.scene.object_drawn(actor + 1));
            assert_eq!(
                game.scene.hotspots[30][4].enabled,
                i16::from(container == 1)
            );
            assert_eq!(game.scene.object_drawn(0x5A), container != 1);
            assert!(!game.scene.object_drawn(0x5C));
        }
    }
}

#[test]
fn clock_speech_replaces_the_preceding_crash_sample_in_original_call_order() {
    for container in [false, true] {
        for speech in [0, 1] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[2] = 1;
            game.flags[6] = speech;
            game.scene.objects[30][0x59].drawn = i16::from(container);
            game.mixer.lock().unwrap().play_voc(VocSample {
                rate: 22_050,
                pcm: vec![255; 1000],
            });
            loc30::handle(&mut game, 6, 1).unwrap();
            let voice = game
                .data
                .exe
                .data_disp_string(if container { 0x4FE88 } else { 0x4FEB0 })
                .unwrap();
            assert_sample(&game, if speech == 0 { None } else { Some(&voice) });
        }
    }
}

#[test]
fn placing_clock_container_does_not_clear_hotspot_or_require_empty_floor() {
    for drawn in [0, 1, 2, -1] {
        let Some(mut game) = fixture(0) else { return };
        game.scene.objects[30][0x59].drawn = drawn;
        game.scene.hotspots[30][2].enabled = 7;
        game.items.cursors[0x0E] = 1;
        game.items.cursors[0x48] = 1;
        loc30::handle(&mut game, 0x0E, 2).unwrap();
        assert!(game.items.cursors[0x0E] == 0);
        assert!(game.items.cursors[0x48] != 0);
        assert_eq!(game.input.cursor, 0);
        assert!(game.scene.object_drawn(0x59));
        assert_eq!(game.scene.hotspots[30][2].enabled, 7);
        assert_eq!(game.room.deadlines, [0; 9]);
    }
}

#[test]
fn pill_pickup_sets_shared_story_byte_and_uses_direction_two_side_one_with_offset() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.actors.walk[30].cur_x = 80;
        game.actors.walk[30].cur_y = 91;
        game.scene.show_object(0x50);
        game.scene.enable_slot(3);
        game.flags[0xA1] = 255;
        loc30::handle(&mut game, 6, 3).unwrap();
        assert!(game.items.cursors[0x31] != 0);
        assert_eq!(game.flags[0xA1], 8);
        assert_eq!(game.input.cursor, 2);
        assert!(!game.scene.object_drawn(0x50));
        assert_eq!(game.scene.hotspots[30][3].enabled, 0);
        assert_eq!(game.actors.walk[30].cur_actor, actor + 0x0E);
        assert_eq!(game.actors.swap_actor, actor + 0x19);
        assert_pose(&game, actor + 0x0E, (130, 91));
        assert_pose(&game, actor + 0x19, (130, 91));
        assert_eq!(game.room.deadlines[4], 1055);
    }
}

#[test]
fn gear_pickup_marks_clock_removed_and_uses_direction_one_side_one() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.actors.walk[30].cur_x = 80;
        game.actors.walk[30].cur_y = 91;
        game.scene.show_object(0x5B);
        game.scene.enable_slot(4);
        loc30::handle(&mut game, 6, 4).unwrap();
        assert!(game.items.cursors[0x48] != 0);
        assert_eq!(game.input.cursor, 2);
        assert!(game.scene.object_drawn(0x58));
        assert!(!game.scene.object_drawn(0x5B));
        assert_eq!(game.scene.hotspots[30][4].enabled, 0);
        assert_eq!(game.actors.walk[30].cur_actor, actor + 0x0C);
        assert_pose(&game, actor + 0x0C, (80, 91));
        assert_pose(&game, actor + 0x1A, (80, 91));
        assert_line(&game, 0x500D8);
    }
}

#[test]
fn all_six_deadlines_are_strict_signed_and_simultaneous_expiry_keeps_original_order() {
    let Some(mut game) = fixture(0) else { return };
    for timer in [7, 1, 4, 6, 2, 3] {
        game.room.deadlines[timer] = 1000;
    }
    loc30::frame(&mut game).unwrap();
    for timer in [7, 1, 4, 6, 2, 3] {
        assert_eq!(game.room.deadlines[timer], 1000);
    }
    game.clock.ticks = 1001;
    loc30::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[7], 1036);
    assert_eq!(game.room.deadlines[6], 1026);
    for timer in [1, 4, 2, 3] {
        assert_eq!(game.room.deadlines[timer], 0);
    }
    assert!(game.scene.object_drawn(0x53));
    assert!(game.scene.object_drawn(0x54));
    assert!(game.scene.object_drawn(0x57));
    assert!(game.scene.object_drawn(0x56));
    assert!(!game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x50));
    assert_eq!(game.scene.hotspots[30][3].enabled, 1);
    assert_eq!(game.dialogue.item, 0x65);
    assert_line(&game, 0x50100);
    let Some(mut game) = fixture(0) else { return };
    game.room.deadlines[1] = 0x8000_0001;
    game.clock.ticks = 1;
    loc30::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[1], 0);
    assert_eq!(game.room.deadlines[7], 36);
}

#[test]
fn alarm_replaces_voc_and_uses_thirty_then_thirty_five_tick_deadlines() {
    for mode in [0, 1] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[2] = mode;
        loc30::handle(&mut game, 6, 5).unwrap();
        assert_eq!(game.room.deadlines[1], 1030);
        game.clock.ticks = 1030;
        loc30::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x51));
        game.mixer.lock().unwrap().play_voc(VocSample {
            rate: 22_050,
            pcm: vec![255; 1000],
        });
        game.clock.ticks = 1031;
        loc30::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[7], 1066);
        assert!(!game.scene.object_drawn(0x51));
        assert!(game.scene.object_drawn(0x53));
        assert_sample(
            &game,
            if mode == 0 {
                None
            } else {
                Some("MONSCRTH.VOC")
            },
        );
        game.clock.ticks = 1066;
        loc30::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[7], 1066);
        game.clock.ticks = 1067;
        loc30::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[7], 0);
        assert!(!game.scene.object_drawn(0x53));
        assert!(game.scene.object_drawn(0x54));
        assert!(game.scene.object_drawn(0x57));
        assert_line(&game, 0x50100);
    }
}

#[test]
fn pill_production_runs_two_distinct_strict_stages_before_exposing_pickup() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x75] = 2;
    loc30::handle(&mut game, 0x34, 0).unwrap();
    assert_eq!(game.room.deadlines[2], 1025);
    game.clock.ticks = 1025;
    loc30::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[2], 1025);
    game.clock.ticks = 1026;
    loc30::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[6], 1051);
    assert!(!game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x56));
    assert_eq!(game.scene.hotspots[30][3].enabled, 0);
    game.clock.ticks = 1051;
    loc30::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[6], 1051);
    game.clock.ticks = 1052;
    loc30::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[6], 0);
    assert!(!game.scene.object_drawn(0x56));
    assert!(game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x50));
    assert_eq!(game.scene.hotspots[30][3].enabled, 1);
}

#[test]
fn scene65_keeps_zero_player_offset_and_five_text_only_continuations() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.room.deadlines[4] = 999;
        loc30::frame(&mut game).unwrap();
        assert_eq!(dialogue::dialogue_def(0x65, actor), Some(("fr", 0x850A8)));
        assert_eq!(game.dialogue.line_count, 6);
        assert_eq!(game.dialogue.lines.len(), 6);
        assert_eq!(game.dialogue.trailing_speaker, 0);
        assert_eq!(
            (game.dialogue.player_talk, game.dialogue.player_listen),
            (actor + 7, actor)
        );
        assert_eq!(
            (game.dialogue.player_color, game.dialogue.npc_color),
            (0xA7, 0xD0)
        );
        assert_eq!(
            [
                game.dialogue.npc_idle_a,
                game.dialogue.npc_idle_b,
                game.dialogue.npc_talk_a,
                game.dialogue.npc_talk_b,
                game.dialogue.npc_listen_a,
                game.dialogue.npc_listen_b
            ],
            [0; 6]
        );
        assert!(game.dialogue.lines.iter().all(|line| !line.npc));
        assert_eq!(game.dialogue.lines[0].voc_no, 1);
        assert!(
            game.dialogue.lines[1..]
                .iter()
                .all(|line| line.voc_no == 99)
        );
        let voice = if actor == 0 {
            "FR101_1.VOC"
        } else {
            "JE101_1.VOC"
        };
        assert!(
            !VocSample::parse(game.data.voc_bytes(voice).unwrap())
                .unwrap()
                .pcm
                .is_empty()
        );
        game.end_dialogue();
        assert_eq!(game.flags[0x11], 0);
    }
}

#[test]
fn original_look_and_distinct_spider_responses_are_not_rewritten() {
    let Some(mut game) = fixture(0) else { return };
    for (slot, text) in [
        (0, 0x4FCAC),
        (1, 0x4FE08),
        (3, 0x4FF84),
        (4, 0x500B4),
        (5, 0x4FFAC),
        (6, 0x4FFF4),
        (7, 0x5001C),
        (8, 0x50040),
        (9, 0x50088),
    ] {
        loc30::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for drawn in [0, 1, 2, -1] {
        game.scene.objects[30][0x59].drawn = drawn;
        loc30::handle(&mut game, 7, 2).unwrap();
        assert_line(&game, if drawn == 1 { 0x4FF28 } else { 0x4FF48 });
    }
    for (cursor, slot, text) in [(5, 0, 0x4FC94), (6, 0, 0x4FCF0), (0x0E, 1, 0x4FE2C)] {
        loc30::handle(&mut game, cursor, slot).unwrap();
        assert_line(&game, text);
    }
}

#[test]
fn real_workshop_wagon_round_trip_uses_both_room_handlers() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.enter_location(30).unwrap();
        wait_ready(&mut game, 30);
        locations::dispatch(&mut game, 4, 8).unwrap();
        assert_eq!(game.actors.walk_destination, Some(11));
        assert_eq!(game.actors.companion, actor + 0x13);
        wait_ready(&mut game, 11);
        locations::dispatch(&mut game, 4, 10).unwrap();
        assert_eq!(game.actors.walk_destination, Some(30));
        wait_ready(&mut game, 30);
        assert_eq!(game.flags[0x77], 0);
        assert!(game.scene.object_drawn(0x52));
        assert_eq!(game.scene.hotspots[30][0].enabled, 0);
    }
}

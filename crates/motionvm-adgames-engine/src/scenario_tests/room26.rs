//! The clowns' middle room (room 26), held to its handler in the disassembly,
//! on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc26};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 26, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 26;
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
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

fn finish_transition(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("room entry exceeded 100 callback intervals");
}

#[test]
fn exact_bounds_dispatch_tables_busy_data_and_resources_match() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FBC9_u32), (0x3FCF4, 0x2FE67_u32)] {
        let indices: Vec<_> = game
            .data
            .exe
            .va_slice(table, 192)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, bytes)| (u32::from_le_bytes(*bytes) == target).then_some(i))
            .collect();
        assert_eq!(indices, [26]);
    }
    for ret in [0x2FDD1, 0x3006D] {
        assert_eq!(game.data.exe.va_slice(ret, 1).unwrap(), [0xC3]);
    }
    let busy: Vec<_> = game
        .data
        .exe
        .va_slice(0x86688, 28)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    assert_eq!(busy, [0x60, 0x5D, 0x5B, 0x5C, 0x5E, 0x5F, 6]);
    assert_eq!(game.scene.overlay.palettes[26], (27, "loc23.pal".into()));
    assert_eq!(
        (
            game.actors.walk[26].selector,
            game.actors.walk[26].x,
            game.actors.walk[26].y
        ),
        (1, 105, 63)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E78, 4).unwrap(),
        [0x80, 0x85, 4, 0]
    );
    assert!(XmiSong::parse(game.data.files_bytes("ZOFF26.XMI").unwrap()).is_ok());
    assert_eq!(game.scene.objects[26][0x50].typ, 453);
    assert_eq!(game.scene.objects[26][0x66].typ, 475);
    // Door polygon285 overlaps earlier slot6 above y80; choose its exposed part.
    for (slot, point) in [(5, (209, 70)), (10, (65, 90))] {
        game.input.mouse_x = point.0;
        game.input.mouse_y = point.1;
        assert_eq!(game.hit_test(), slot);
        assert_eq!(
            game.scene.hotspots[26][usize::try_from(slot).unwrap()].polygon,
            275 + i16::try_from(slot).unwrap()
        );
    }
}

#[test]
fn entry_preserves_objects_outside_exact_hide_range_and_chapter_gates() {
    for chapter in [0, 1, 2, 3, 4, 5, 255] {
        for stage in [0, 4, 5, 8, 9, 255] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            for object in &mut game.scene.objects[26][0x50..=0x66] {
                object.drawn = 1;
            }
            game.flags[0x6D] = 7;
            game.flags[0xA1] = stage;
            game.items.cursors[2] = 0;
            game.scene.hotspots[26][2].enabled = 7;
            game.scene.hotspots[26][4].enabled = 0;
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.input.cursor, 2);
            assert!(game.items.cursors[2] == 0);
            assert_eq!(game.flags[0x6D], 0);
            for object in [0x50, 0x61, 0x63, 0x64, 0x65, 0x66] {
                assert!(game.scene.object_drawn(object));
            }
            assert!(!game.scene.object_drawn(0x62));
            for object in &game.scene.objects[26][0x52..=0x60] {
                assert_eq!(object.drawn, 0);
            }
            let active = (2..=4).contains(&chapter);
            assert_eq!(
                game.scene.object_drawn(0x51),
                active && !(5..9).contains(&stage)
            );
            assert_eq!(game.scene.hotspots[26][0].enabled, i16::from(active));
            assert_eq!(game.scene.hotspots[26][1].enabled, i16::from(active));
            assert_eq!(game.scene.hotspots[26][2].enabled, 7);
            assert_eq!(game.scene.hotspots[26][4].enabled, 1);
            assert_eq!(game.room.deadlines, [0; 9]);
        }
    }
}

#[test]
fn chapter_two_arrival_requires_exact_stage_one_and_overrides_clown_visibility() {
    for chapter in [1, 2, 3, 4, 5] {
        for stage in [0, 1, 2, 255] {
            let Some(mut game) = fixture(chapter, 0x24) else {
                return;
            };
            game.flags[0x26] = stage;
            game.flags[0xA1] = 0;
            loc26::handle(&mut game, -1, -1).unwrap();
            let fires = chapter == 2 && stage == 1;
            assert_eq!(game.flags[0x26], if fires { 2 } else { stage });
            assert_eq!(game.room.deadlines[4], if fires { 1020 } else { 0 });
            assert_eq!(
                game.scene.object_drawn(0x51),
                (2..=4).contains(&chapter) && !fires
            );
        }
    }
}

#[test]
fn busy_objects_are_absolute_exact_one_and_precede_color_writes() {
    for actor in [0, 0x24] {
        for object in [0x60, 0x5D, 0x5B, 0x5C, 0x5E, 0x5F] {
            for drawn in [0, 1, 2, -1] {
                let Some(mut game) = fixture(2, actor) else {
                    return;
                };
                game.subtitles.channels[0].color = 7;
                game.scene.objects[26][object].drawn = drawn;
                locations::dispatch(&mut game, 6, 10).unwrap();
                assert_eq!(game.flags[0x6D], u8::from(drawn != 1));
                assert_eq!(
                    game.subtitles.channels[0].color,
                    if drawn == 1 { 7 } else { 0xE0 }
                );
            }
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
        game.subtitles.channels[0].color = 7;
        loc26::handle(&mut game, 6, 10).unwrap();
        assert_eq!((game.flags[0x6D], game.subtitles.channels[0].color), (0, 7));
    }
}

#[test]
fn clown_talk_priorities_and_tooth_completion_preserve_distinct_animation_paths() {
    for actor in [0, 0x24] {
        for stage in [0, 2, 3] {
            for story in [0, 10, 11, 12, 255] {
                let Some(mut game) = fixture(2, actor) else {
                    return;
                };
                game.flags[0x26] = stage;
                game.flags[0xA2] = story;
                game.items.cursors[0x17] = 1;
                loc26::handle(&mut game, 5, 0).unwrap();
                let expected = if stage == 2 && story < 11 {
                    0x5F
                } else if story == 11 {
                    0x60
                } else {
                    0x5D
                };
                assert_eq!(game.dialogue.item, expected);
                assert_eq!(game.flags[0x26], if expected == 0x5F { 3 } else { stage });
                assert_eq!(game.flags[0xA2], if story == 11 { 12 } else { story });
                assert_eq!(game.items.cursors[0x17] != 0, story != 11);
                assert_eq!(
                    game.room.deadlines[3], 0,
                    "Talk tooth branch omits reach animation"
                );
                assert!(game.scene.object_drawn(0x51));
            }
        }
    }
}

#[test]
fn toaster_is_not_consumed_and_shared_flag_blocks_repetition() {
    for gate in [0, 1, 2, 255] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.flags[0x29] = gate;
        game.items.cursors[0x22] = 1;
        game.input.cursor = 0x22;
        loc26::handle(&mut game, 0x22, 1).unwrap();
        assert!(game.items.cursors[0x22] != 0);
        assert_eq!(game.input.cursor, 0x22);
        assert_eq!(game.flags[0x29], if gate == 0 { 1 } else { gate });
        assert_eq!(game.dialogue.item, if gate == 0 { 0x8D } else { 0 });
        assert_eq!(game.room.deadlines[3], if gate == 0 { 1020 } else { 0 });
        assert_eq!(game.scene.object_drawn(0x51), gate != 0);
        assert_eq!(game.scene.object_drawn(0x52), gate == 0);
        assert_eq!(game.scene.object_drawn(0x5A), gate == 0);
    }
}

#[test]
fn explicit_tooth_item_always_consumes_and_arms_clown_cleanup() {
    for actor in [0, 0x24] {
        for slot in [0, 1] {
            let Some(mut game) = fixture(3, actor) else {
                return;
            };
            game.flags[0xA2] = 255;
            game.items.cursors[0x17] = 1;
            game.items.cursors[0x22] = 1;
            loc26::handle(&mut game, 0x17, slot).unwrap();
            assert_eq!(game.flags[0xA2], 12);
            assert!(game.items.cursors[0x17] == 0);
            assert!(game.items.cursors[0x22] != 0);
            assert_eq!(game.input.cursor, 0);
            assert_eq!(game.dialogue.item, 0x60);
            assert_eq!(game.room.deadlines[3], 1020);
            assert!(!game.scene.object_drawn(0x51));
            assert!(game.scene.object_drawn(0x52));
            assert!(game.scene.object_drawn(0x5A));
        }
    }
}

#[test]
fn sliding_replaces_voc_and_uses_exact_actor_sprites_and_deadlines() {
    for (slot, cursor) in [(4, 4), (4, 6), (5, 6)] {
        for actor in [0, 0x24] {
            for mode in [0, 1] {
                let Some(mut game) = fixture(2, actor) else {
                    return;
                };
                game.flags[2] = mode;
                let walker = game.actors.walk[26].cur_actor;
                game.scene.show_object(walker);
                game.mixer.lock().unwrap().play_voc(VocSample {
                    rate: 22_050,
                    pcm: vec![255; 1000],
                });
                loc26::handle(&mut game, cursor, slot).unwrap();
                assert!(!game.scene.object_drawn(walker));
                assert!(
                    game.scene
                        .object_drawn(if actor == 0 { 0x5D } else { 0x60 })
                );
                assert_eq!(
                    (game.actors.idle_deadline, game.room.deadlines[5]),
                    (1500, 1018)
                );
                let mut actual = [0.0; 128];
                game.mixer.lock().unwrap().fill(&mut actual);
                let mut expected = [0.0; 128];
                if mode != 0 {
                    let mut mixer = Mixer::new(22_050);
                    mixer.play_voc(
                        VocSample::parse(game.data.voc_bytes("SLIDDOWN.VOC").unwrap()).unwrap(),
                    );
                    mixer.fill(&mut expected);
                }
                assert_eq!(actual, expected);
            }
        }
    }
}

#[test]
fn glove_climb_preserves_inventory_and_advances_one_animation_stage_per_call() {
    for (actor, first, second, threshold) in [(0, 0x5B, 0x5C, 22), (0x24, 0x5E, 0x5F, 26)] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.items.cursors[0x38] = 1;
        game.input.cursor = 0x38;
        loc26::handle(&mut game, 0x38, 5).unwrap();
        assert!(game.items.cursors[0x38] != 0);
        assert_eq!(game.input.cursor, 0x38);
        assert_eq!(game.actors.idle_deadline, 1500);
        assert_eq!(game.room.deadlines, [0; 9]);
        game.scene.frame[first] = threshold - 1;
        loc26::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(i32::try_from(first).unwrap()));
        game.scene.frame[first] = 0xFFFF;
        loc26::frame(&mut game).unwrap();
        assert!(
            game.scene.object_drawn(i32::try_from(first).unwrap()),
            "frame comparison is signed"
        );
        game.scene.frame[first] = threshold;
        game.scene.frame[second] = 15;
        loc26::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(i32::try_from(first).unwrap()));
        assert!(game.scene.object_drawn(i32::try_from(second).unwrap()));
        assert!(
            !game.is_blocked(),
            "the later stage is not tested in this invocation"
        );
    }
}

#[test]
fn drawer_predicates_and_taken_car_branch_preserve_original_omissions() {
    for slot in 7..=9 {
        for drawn in [0, 1, 2, -1] {
            for taken in [0, 1, 255] {
                let Some(mut game) = fixture(2, 0) else {
                    return;
                };
                for object in &mut game.scene.objects[26][0x63..=0x66] {
                    object.drawn = 1;
                }
                game.scene.hotspots[26][2].enabled = 7;
                let object = usize::try_from(slot + 0x5D).unwrap();
                game.scene.objects[26][object].drawn = drawn;
                game.flags[0xCA] = taken;
                loc26::handle(&mut game, 6, slot).unwrap();
                assert_eq!(game.scene.objects[26][object].drawn, i16::from(drawn != 1));
                if drawn == 1 && slot != 9 {
                    assert!(game.scene.object_drawn(0x63));
                    assert_eq!(game.scene.hotspots[26][2].enabled, 7);
                } else if drawn != 1 && slot == 9 && taken != 0 {
                    assert!(
                        game.scene.object_drawn(0x63),
                        "taken branch does not clear stale content"
                    );
                    assert_eq!(game.scene.hotspots[26][2].enabled, 7);
                } else {
                    let reveals = drawn != 1 && slot == 9 && taken == 0;
                    assert_eq!(game.scene.object_drawn(0x63), reveals);
                    assert_eq!(game.scene.hotspots[26][2].enabled, i16::from(reveals));
                }
                if drawn != 1 {
                    for (offset, drawer) in game.scene.objects[26][0x64..=0x66].iter().enumerate() {
                        if offset + 0x64 != object {
                            assert_eq!(drawer.drawn, 0);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn toy_car_pickup_uses_the_original_coordinates_and_item_alias() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.actors.walk[26].cur_x = 117;
        game.actors.walk[26].cur_y = 83;
        game.scene.show_object(0x63);
        game.scene.enable_slot(2);
        loc26::handle(&mut game, 6, 2).unwrap();
        assert_line(&game, 0x4F3C4);
        assert!(game.items.cursors[0x49] != 0);
        assert_eq!(
            game.items.cursors[2], 0,
            "17D4B skips cursor2 below FIRST_ITEM10"
        );
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.flags[0xCA], 1);
        assert_eq!(game.scene.hotspots[26][2].enabled, 0);
        assert!(!game.scene.object_drawn(0x63));
        assert_eq!(game.actors.walk[26].cur_actor, actor + 0x0D);
        for sprite in [actor + 0x0D, actor + 0x1A] {
            let typ = game.scene.objects[26][usize::try_from(sprite).unwrap()].typ;
            let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
            assert_eq!((x, y), (117, 83));
        }
    }
}

#[test]
fn every_look_and_slippery_walk_read_original_text() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    for (slot, text) in [
        0x4F20C, 0x4F20C, 0x4F3A4, 0x4F350, 0x4F374, 0x4F230, 0x4F268, 0x4F2A4, 0x4F2C0, 0x4F2E4,
        0x4A434,
    ]
    .into_iter()
    .enumerate()
    {
        loc26::handle(&mut game, 7, i32::try_from(slot).unwrap()).unwrap();
        assert_line(&game, text);
    }
    loc26::handle(&mut game, 4, 3).unwrap();
    assert_line(&game, 0x4F30C);
    assert_eq!(game.actors.walk_destination, None);
    assert!(!game.is_blocked());
}

#[test]
fn direct_upper_entry_continues_after_loader_resets_deadlines() {
    for (actor, object) in [(0, 0x5C), (0x24, 0x5F)] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.scene.show_object(object);
        game.scene.frame[usize::try_from(object).unwrap()] = 14;
        loc26::frame(&mut game).unwrap();
        assert!(!game.is_blocked());
        game.scene.frame[usize::try_from(object).unwrap()] = 15;
        game.room.deadlines[5] = 999;
        game.room.deadlines[2] = 999;
        game.room.deadlines[3] = 999;
        game.room.deadlines[4] = 999;
        loc26::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        finish_transition(&mut game);
        assert_eq!(game.scene.location, 27);
        assert_eq!(game.room.deadlines, [0; 9]);
        assert_eq!(
            game.flags[0x263], 0,
            "post-load tail must not use old room deadlines"
        );
        assert_eq!(
            game.scene.objects[26][usize::try_from(object).unwrap()].drawn,
            0
        );
    }
}

#[test]
fn downward_timer_is_strict_and_resumes_remaining_checks_after_load() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.scene.show_object(0x5D);
    game.scene.show_object(0x60);
    game.room.deadlines[5] = 1000;
    loc26::frame(&mut game).unwrap();
    assert!(!game.is_blocked());
    assert_eq!(game.room.deadlines[5], 1000);
    game.room.deadlines[2] = 1000;
    game.room.deadlines[3] = 1000;
    game.room.deadlines[4] = 1000;
    game.clock.ticks = 1001;
    loc26::frame(&mut game).unwrap();
    assert!(game.is_blocked());
    finish_transition(&mut game);
    assert_eq!(game.scene.location, 28);
    assert_eq!(game.room.deadlines, [0; 9]);
    assert_eq!(game.flags[0x263], 0);
    assert_eq!(game.scene.objects[26][0x5D].drawn, 0);
    assert_eq!(game.scene.objects[26][0x60].drawn, 0);
}

#[test]
fn frame_cleanup_precedes_arrival_scene_without_hiding_previous_actor() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        let previous = actor + 0x1A;
        game.actors.walk[26].cur_actor = previous;
        game.scene.show_object(previous);
        for object in [0x52, 0x53, 0x56, 0x57, 0x59, 0x5A] {
            game.scene.show_object(object);
        }
        game.room.deadlines[3] = 1000;
        game.room.deadlines[4] = 1000;
        loc26::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks = 1001;
        loc26::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[3], 0);
        assert_eq!(game.room.deadlines[4], 0);
        assert_eq!(game.room.deadlines[2], 1021);
        assert_eq!(game.dialogue.item, 0x5E);
        assert_eq!(game.actors.walk[26].cur_actor, game.actors.walk[26].actor);
        assert!(
            game.scene.object_drawn(previous),
            "the rt4 branch leaves the old actor visible"
        );
        assert!(!game.scene.object_drawn(0x51));
        assert!(game.scene.object_drawn(0x52));
        assert!(game.scene.object_drawn(0x5A));
        for object in [0x53, 0x56, 0x57, 0x59] {
            assert!(!game.scene.object_drawn(object));
        }
    }
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.room.deadlines[3] = 0x8000_0001;
    game.clock.ticks = 1;
    loc26::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[3], 0);
}

#[test]
fn chapter_interlude_preserves_the_flag_write_and_returns_before_later_checks() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.room.deadlines[2] = 1000;
    loc26::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x263], 0);
    game.clock.ticks = 1001;
    game.room.deadlines[3] = 1000;
    game.room.deadlines[4] = 1000;
    loc26::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x263], 1);
    assert_eq!(game.room.deadlines[2], 0);
    assert_eq!(
        (game.room.deadlines[3], game.room.deadlines[4]),
        (0, 0),
        "room48 loader clears timers"
    );
    assert_eq!(game.flags[0x10], 3);
    assert_eq!(game.scene.location, 48);
    assert_eq!(game.input.cursor, 0x54);
    assert!(game.is_blocked());
}

#[test]
fn five_scenes_preserve_original_counts_sprite_sets_and_missing_audio_records() {
    for actor in [0, 0x24] {
        for (scene, table, count, talk) in [
            (0x5D, 0x84E00, 11, 0),
            (0x5E, 0x84F30, 8, 0x58),
            (0x5F, 0x84F80, 4, 0x58),
            (0x60, 0x84FA8, 3, 0x57),
            (0x8D, 0x84E70, 19, 0x58),
        ] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            game.start_item(scene);
            assert_eq!(dialogue::dialogue_def(scene, actor), Some(("cl", table)));
            assert_eq!(game.dialogue.item, scene);
            assert_eq!(game.dialogue.line_count, count);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(
                game.dialogue.trailing_speaker,
                game.data
                    .exe
                    .va_slice(table + u32::try_from(count).unwrap() * 10 + 4, 1)
                    .unwrap()[0]
            );
            assert_eq!(
                (game.dialogue.player_talk, game.dialogue.player_listen),
                (actor + 8, actor + 1)
            );
            assert_eq!(
                (game.dialogue.player_color, game.dialogue.npc_color),
                (0xA7, 0xD0)
            );
            let expected = if scene == 0x5D {
                [0; 6]
            } else {
                [0x5A, 0x56, talk, 0x5A, 0x5A, 0x56]
            };
            assert_eq!(
                [
                    game.dialogue.npc_idle_a,
                    game.dialogue.npc_idle_b,
                    game.dialogue.npc_talk_a,
                    game.dialogue.npc_talk_b,
                    game.dialogue.npc_listen_a,
                    game.dialogue.npc_listen_b
                ],
                expected
            );
            for line in &game.dialogue.lines {
                if line.voc_no == 99 {
                    continue;
                }
                let prefix = if line.npc {
                    "cl"
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let name = format!("{prefix}{scene}_{}.voc", line.voc_no);
                let missing = (scene == 0x5D && line.npc && line.voc_no == 0)
                    || (scene == 0x5E && !line.npc && line.voc_no == 4);
                if missing {
                    assert!(game.data.voc_bytes(&name).is_err(), "{name}");
                } else {
                    assert!(
                        !VocSample::parse(game.data.voc_bytes(&name).unwrap())
                            .unwrap()
                            .pcm
                            .is_empty(),
                        "{name}"
                    );
                }
            }
            if scene == 0x5D {
                for index in [1, 3, 5, 7, 9] {
                    assert_eq!(game.dialogue.lines[index].voc_no, 0);
                    assert_eq!(game.dialogue.lines[index].text, "...");
                }
            }
            game.end_dialogue();
            assert_eq!(game.flags[0x11], 0);
        }
    }
}

#[test]
fn wagon_door_round_trip_uses_walks_and_entry_reset() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.enter_location(26).unwrap();
        finish_transition(&mut game);
        while game.actors.busy() {
            game.tick().unwrap();
        }
        locations::dispatch(&mut game, 4, 10).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, 10).unwrap();
        assert_eq!(game.flags[0x6D], 1);
        locations::dispatch(&mut game, 4, 10).unwrap();
        assert_eq!(game.actors.walk_destination, Some(9));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 9 && !game.is_blocked() && !game.actors.busy() {
                break;
            }
        }
        assert_eq!(game.scene.location, 9);
        assert!(!game.is_blocked());
        assert!(!game.actors.busy());
        locations::dispatch(&mut game, 6, 8).unwrap();
        locations::dispatch(&mut game, 4, 8).unwrap();
        assert_eq!(game.actors.walk_destination, Some(26));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 26 && !game.is_blocked() && !game.actors.busy() {
                break;
            }
        }
        assert_eq!(game.scene.location, 26);
        assert!(!game.is_blocked());
        assert!(!game.actors.busy());
        assert_eq!(game.flags[0x6D], 0);
        assert!(!game.scene.object_drawn(0x62));
    }
}

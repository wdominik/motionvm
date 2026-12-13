//! Vanessa's room (room 34), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc34};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 34, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 34;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[34].cur_actor = game.actors.walk[34].actor;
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

fn assert_sample(game: &Game, name: &str) {
    let mut actual = [0.0; 128];
    game.mixer.lock().unwrap().fill(&mut actual);
    let sample = VocSample::parse(game.data.voc_bytes(name).unwrap()).unwrap();
    let mut mixer = Mixer::new(22_050);
    mixer.play_voc(sample);
    let mut expected = [0.0; 128];
    mixer.fill(&mut expected);
    assert_eq!(actual, expected, "{name}");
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

#[test]
fn dispatch_busy_table_and_both_sequence_tables_match_original_bytes() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FC39_u32), (0x3FCF4, 0x2FEC9_u32)] {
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
        assert_eq!(selected, [34]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x86718, 16).unwrap(),
        [0x1D, 0, 0, 0, 0x60, 0, 0, 0, 0x5F, 0, 0, 0, 3, 0, 0, 0]
    );
    for (address, targets) in [
        (0x35778, &[0x25BF2_u32, 0x25C0B, 0x25C44, 0x25CA4][..]),
        (
            0x35788,
            &[
                0x25D21_u32,
                0x25DA7,
                0x25DE1,
                0x25E06,
                0x25E1F,
                0x25E67,
                0x25EA1,
            ][..],
        ),
    ] {
        let actual: Vec<_> = game
            .data
            .exe
            .va_slice(address, targets.len() * 4)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| u32::from_le_bytes(*bytes))
            .collect();
        assert_eq!(actual, targets);
    }
    assert_eq!(game.scene.overlay.palettes[34], (35, "loc31.pal".into()));
    assert_eq!(
        (
            game.actors.walk[34].selector,
            game.actors.walk[34].x,
            game.actors.walk[34].y
        ),
        (1, 192, 38)
    );
    assert_eq!(
        game.data.exe.va_slice(0x34B60, 5).unwrap(),
        [0xE8, 0xF3, 0x48, 0xFE, 0xFF]
    );
}

#[test]
fn entry_hides_exact_ranges_and_keeps_other_state_and_existing_music() {
    for chapter in 0..=6 {
        for actor in [0, 0x24] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.flags[0x81] = 2;
            game.room.blink_phase = 7;
            game.actors.companion_departure_deadline = 777;
            game.room.deadlines[3] = 888;
            for object in &mut game.scene.objects[34][0x50..=0x6D] {
                object.drawn = 2;
            }
            game.scene.hotspots[34][3].enabled = 2;
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.room.deadlines[0], 1010);
            assert_eq!(
                (
                    game.room.deadlines[3],
                    game.actors.companion_departure_deadline,
                    game.flags[0x81],
                    game.room.blink_phase
                ),
                (888, 777, 2, 0)
            );
            for (object, state) in game.scene.objects[34]
                .iter()
                .enumerate()
                .take(0x6E)
                .skip(0x50)
            {
                let expected = if (object == 0x51 && chapter == 3) || object == 0x66 {
                    1
                } else if (0x50..=0x55).contains(&object) || (0x5A..=0x5E).contains(&object) {
                    0
                } else {
                    2
                };
                assert_eq!(
                    state.drawn, expected,
                    "chapter {chapter}, object {object:#x}"
                );
            }
            assert_eq!(game.scene.hotspots[34][3].enabled, i16::from(chapter == 3));
        }
    }
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.flags[2] = 2;
    assert!(!game.mixer.lock().unwrap().music_playing());
    loc34::handle(&mut game, -1, -1).unwrap();
    assert!(
        !game.mixer.lock().unwrap().music_playing(),
        "entry has no music call"
    );
    let song = XmiSong::parse(game.data.files_bytes("zoff01.xmi").unwrap()).unwrap();
    game.mixer.lock().unwrap().play_xmi(song);
    assert!(game.mixer.lock().unwrap().music_playing());
    loc34::handle(&mut game, -1, -1).unwrap();
    assert!(game.mixer.lock().unwrap().music_playing());
}

#[test]
fn busy_objects_use_exact_words_and_gate_before_colors() {
    for actor in [0, 0x24] {
        for id in [actor + 0x1D, 0x60, 0x5F] {
            for value in [0, 1, 2, -1] {
                let Some(mut game) = fixture(3, actor) else {
                    return;
                };
                game.subtitles.channels[0].color = 17;
                game.scene.objects[34][usize::try_from(id).unwrap()].drawn = value;
                locations::dispatch(&mut game, 7, 1).unwrap();
                assert_eq!(
                    game.subtitles.channels[0].color,
                    if value == 1 { 17 } else { 0xE0 }
                );
                if value != 1 {
                    assert_line(&game, 0x50AE0);
                }
            }
        }
        for timer in 0..3 {
            let Some(mut game) = fixture(3, actor) else {
                return;
            };
            game.subtitles.channels[0].color = 17;
            match timer {
                0 => game.actors.walk_deadline = 1,
                1 => game.actors.arrival_deadline = 1,
                _ => game.actors.actor_swap_deadline = 1,
            }
            locations::dispatch(&mut game, 7, 1).unwrap();
            assert_eq!(game.subtitles.channels[0].color, 17);
        }
    }
}

#[test]
fn all_look_lines_keep_original_filenames_including_missing_and_unprefixed_voice() {
    for (slot, text, voice) in [
        (1, 0x50AE0, Some("SP664.VOC")),
        (2, 0x50B34, Some("SP666.VOC")),
        (3, 0x50BCC, Some("SP668.VOC")),
        (5, 0x50C1C, Some("SP669.VOC")),
        (6, 0x50E70, Some("683.VOC")),
        (8, 0x50D1C, Some("SP675.VOC")),
        (9, 0x50D04, Some("SP674.VOC")),
        (10, 0x50CE8, Some("SP673.VOC")),
        (11, 0x50D34, Some("SP676.VOC")),
        (12, 0x50E50, Some("SP682.VOC")),
        (13, 0x50DC4, Some("SP679.VOC")),
        (14, 0x50DF8, None),
        (15, 0x50E34, Some("SP681.VOC")),
    ] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[2] = 2;
        game.flags[6] = 1;
        loc34::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
        if let Some(name) = voice {
            assert_sample(&game, name);
        } else {
            assert!(game.data.voc_bytes("SP680.VOC").is_err());
            assert!(!game.mixer.lock().unwrap().voc_playing());
        }
    }
}

#[test]
fn conversation_selection_preserves_out_of_range_bytes_and_chapter_key_gates() {
    for (state, scene, next) in [
        (0, Some(0x6D), 1),
        (1, Some(0x6E), 2),
        (2, Some(0x6F), 0),
        (3, None, 3),
        (255, None, 255),
    ] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x82] = state;
        loc34::handle(&mut game, 5, 3).unwrap();
        assert_eq!(game.flags[0x82], next);
        assert_eq!(game.room.blink_phase, u8::from(scene.is_some()));
        assert_eq!(game.flag(0x11), scene.is_some());
        if let Some(scene) = scene {
            assert_eq!(game.dialogue.item, scene);
        }
    }
    for chapter in [0, 1, 2, 4, 5, 255] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc34::handle(&mut game, 5, 3).unwrap();
        assert!(!game.flag(0x11));
        assert_eq!(game.room.blink_phase, 0);
    }
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.items.cursors[0x1B] = 1;
    loc34::handle(&mut game, 5, 3).unwrap();
    assert_line(&game, 0x50BA4);
    assert_eq!(game.room.blink_phase, 0);
}

#[test]
fn drawer_opening_checks_exact_drawn_word_and_unsigned_progress() {
    for state in [0, 1, 2, 3, 255] {
        for held in [false, true] {
            let Some(mut game) = fixture(3, 0) else {
                return;
            };
            game.flags[0x80] = state;
            game.items.cursors[0x16] = u8::from(held);
            game.scene.hotspots[34][6].enabled = 7;
            loc34::handle(&mut game, 6, 7).unwrap();
            if state > 1 {
                assert!(game.scene.object_drawn(0x65));
                assert_eq!(game.scene.objects[34][0x61].drawn, i16::from(!held));
                assert_eq!(game.scene.hotspots[34][6].enabled, if held { 7 } else { 1 });
                loc34::handle(&mut game, 6, 7).unwrap();
                assert!(!game.scene.object_drawn(0x65));
                assert!(!game.scene.object_drawn(0x61));
                assert_eq!(game.scene.hotspots[34][6].enabled, 0);
            } else {
                assert_line(&game, 0x50C74);
            }
        }
    }
    for (slot, object) in [(8, 0x62), (9, 0x64), (10, 0x63)] {
        for raw in [0, 1, 2, -1] {
            let Some(mut game) = fixture(3, 0) else {
                return;
            };
            game.scene.objects[34][object].drawn = raw;
            loc34::handle(&mut game, 6, slot).unwrap();
            assert_eq!(
                game.scene.objects[34][object].drawn,
                if raw == 1 { 0 } else { 1 }
            );
        }
    }
}

#[test]
fn key_unlock_is_exact_one_and_retains_key_and_disabled_cursor_two() {
    for state in [0, 1, 2, 3, 255] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x80] = state;
        game.items.cursors[0x1B] = 1;
        game.items.cursors[2] = 0;
        loc34::handle(&mut game, 0x1B, 7).unwrap();
        assert!(game.items.cursors[0x1B] != 0);
        assert!(game.items.cursors[2] == 0);
        if state == 1 {
            assert_eq!(
                (
                    game.flags[0x80],
                    game.flags[0xA2],
                    game.flags[0x266],
                    game.input.cursor
                ),
                (3, 13, 1, 2)
            );
            assert_eq!(game.dialogue.item, 0x70);
            assert!(game.scene.object_drawn(0x61));
            assert!(game.scene.object_drawn(0x65));
            assert_eq!(game.scene.hotspots[34][6].enabled, 1);
        } else {
            assert_eq!(game.flags[0x80], state);
            assert_line(&game, 0x50C98);
        }
    }
}

#[test]
fn monster_key_gate_runs_before_progress_and_consumption_replaces_voice() {
    for (chapter, progress) in [(3, 0), (4, 5), (4, 6), (4, 255), (5, 0)] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xA3] = progress;
        game.flags[0x81] = 7;
        game.items.cursors[0x1B] = 1;
        game.items.cursors[2] = 0;
        game.scene.hotspots[34][2].enabled = 7;
        game.scene.hotspots[34][11].enabled = 7;
        game.scene.show_object(0x66);
        loc34::handle(&mut game, 0x1B, 11).unwrap();
        assert!(game.items.cursors[0x1B] != 0);
        assert!(game.items.cursors[2] == 0);
        if chapter != 4 {
            assert_line(&game, 0x50D80);
            continue;
        }
        assert_eq!((game.flags[0x81], game.input.cursor), (0, 2));
        assert!(!game.scene.object_drawn(0x66));
        assert!(game.scene.object_drawn(0x6D));
        assert_eq!(game.room.deadlines[2], if progress < 6 { 1020 } else { 0 });
        assert_eq!(
            game.scene.hotspots[34][2].enabled,
            if progress < 6 { 1 } else { 7 }
        );
        assert_eq!(
            game.scene.hotspots[34][11].enabled,
            if progress < 6 { 0 } else { 7 }
        );
    }
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.flags[2] = 2;
    game.flags[6] = 1;
    loc34::handle(&mut game, 0x1B, 11).unwrap();
    assert_sample(&game, "SHLOSAUF.VOC");
    game.items.cursors[0x3E] = 1;
    loc34::handle(&mut game, 0x3E, 2).unwrap();
    assert_eq!(
        (game.input.cursor, game.flags[0xA3], game.room.deadlines[3]),
        (0, 6, 1020)
    );
    assert!(game.items.cursors[0x3E] == 0);
    assert!(!game.scene.object_drawn(0x6B));
    assert!(game.scene.object_drawn(0x6C));
    assert_sample(&game, "GLUCGLUC.VOC");
}

#[test]
fn wax_and_shoe_polish_pickups_use_the_original_coordinates_and_do_not_invent_gates() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.items.cursors[0x0C] = 1;
        loc34::handle(&mut game, 0x0C, 13).unwrap();
        assert!(game.items.cursors[0x0C] == 0);
        assert_eq!(game.input.cursor, 0);
        assert!(game.scene.object_drawn(0x56));
        assert_eq!(game.scene.hotspots[34][4].enabled, 1);
        game.actors.walk[34].cur_x = 150;
        game.actors.walk[34].cur_y = 90;
        loc34::handle(&mut game, 6, 6).unwrap();
        assert!(game.items.cursors[0x16] != 0);
        assert_eq!(game.flags[0x80], 2);
        let typ =
            usize::try_from(game.scene.objects[34][usize::try_from(actor + 0x0C).unwrap()].typ)
                .unwrap();
        assert_eq!(
            (
                game.scene.types[typ].slots[0].1,
                game.scene.types[typ].slots[0].2
            ),
            (120, 90)
        );
        assert_eq!(game.scene.hotspots[34][6].enabled, 0);
        assert!(!game.scene.object_drawn(0x61));
    }
}

#[test]
fn imprint_pickup_requires_nonzero_state_and_npc_not_exactly_drawn_one() {
    for state in [0, 1, 2, 255] {
        for npc in [0, 1, 2, -1] {
            let Some(mut game) = fixture(3, 0) else {
                return;
            };
            game.flags[0x83] = state;
            game.scene.objects[34][0x51].drawn = npc;
            loc34::handle(&mut game, 6, 4).unwrap();
            assert_eq!(game.items.cursors[0x37] != 0, state != 0 && npc != 1);
            if state == 0 {
                assert_line(&game, 0x50F68);
            }
            if state != 0 && npc != 1 {
                assert_eq!(game.flags[0x83], 2);
                assert_eq!(game.scene.hotspots[34][4].enabled, 0);
            }
        }
    }
}

#[test]
fn entry_door_uses_inclusive_signed_expiration_and_exit_resets_monster_hotspots() {
    for (deadline, ticks, fires) in [
        (0, 1000, false),
        (1000, 1000, true),
        (1001, 1000, false),
        (u32::MAX, 0, true),
        (1, u32::MAX, false),
    ] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.room.deadlines[0] = deadline;
        game.clock.ticks = ticks;
        game.flags[0x81] = 2;
        game.scene.show_object(0x66);
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], if fires { 0 } else { deadline });
        assert_eq!(game.flags[0x81], if fires { 0 } else { 2 });
        assert_eq!(game.scene.object_drawn(0x66), !fires);
    }
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.scene.show_object(0x6D);
    game.scene.show_object(0x6B);
    loc34::handle(&mut game, 6, 12).unwrap();
    assert!(!game.scene.object_drawn(0x6D));
    assert!(!game.scene.object_drawn(0x6B));
    assert_eq!(
        (
            game.scene.hotspots[34][2].enabled,
            game.scene.hotspots[34][11].enabled
        ),
        (0, 1)
    );
    assert_eq!(game.flags[0x81], 1);
    loc34::handle(&mut game, 6, 12).unwrap();
    assert_eq!(game.flags[0x81], 0);
}

#[test]
fn photograph_timer_is_consumed_even_when_already_seen_and_cleanup_preserves_order() {
    for actor in [0, 0x24] {
        for seen in [0, 1, 2] {
            let Some(mut game) = fixture(4, actor) else {
                return;
            };
            game.flags[0x25A] = seen;
            game.room.deadlines[2] = 999;
            loc34::frame(&mut game).unwrap();
            assert_eq!(game.room.deadlines[2], 0);
            if seen != 0 {
                assert_eq!(game.room.rental.greeting_deadline, 0);
                continue;
            }
            assert_eq!(
                (
                    game.flags[0x25A],
                    game.actors.idle_deadline,
                    game.room.rental.greeting_deadline
                ),
                (1, 1400, 1040)
            );
            assert!(game.scene.object_drawn(actor + 0x1D));
            game.clock.ticks = 1040;
            loc34::frame(&mut game).unwrap();
            assert!(game.scene.object_drawn(actor + 0x1D));
            game.clock.ticks = 1041;
            loc34::frame(&mut game).unwrap();
            assert!(!game.scene.object_drawn(actor + 0x1D));
            assert!(game.scene.object_drawn(0x50));
            assert_eq!(game.room.deadlines[7], 1191);
            game.clock.ticks = 1191;
            loc34::frame(&mut game).unwrap();
            assert!(game.scene.object_drawn(0x50));
            game.clock.ticks = 1192;
            loc34::frame(&mut game).unwrap();
            assert!(!game.scene.object_drawn(0x50));
        }
    }
}

#[test]
fn monster_timers_replace_samples_and_preserve_delayed_sequence_order() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.flags[2] = 2;
    game.room.deadlines[3] = 999;
    game.scene.show_object(0x6C);
    loc34::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x6C));
    assert!(game.scene.object_drawn(0x67));
    assert_eq!(game.room.deadlines[4], 1020);
    assert_sample(&game, "SHOT.VOC");
    game.clock.ticks = 1020;
    loc34::frame(&mut game).unwrap();
    assert!(game.scene.object_drawn(0x67));
    game.clock.ticks = 1021;
    loc34::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x67));
    assert!(game.scene.object_drawn(0x68));
    assert!(game.scene.object_drawn(0x6A));
    assert_eq!(
        (game.dialogue.item, game.room.viktor_deadline),
        (0x71, 1041)
    );
    assert_sample(&game, "ARROW.VOC");
    game.clock.ticks = 1042;
    loc34::frame(&mut game).unwrap();
    for object in [0x68, 0x6A, 0x6D, 0x6B] {
        assert!(!game.scene.object_drawn(object));
    }
    assert_eq!(
        (
            game.scene.hotspots[34][2].enabled,
            game.scene.hotspots[34][11].enabled
        ),
        (0, 1)
    );
    assert_sample(&game, "SHOT.VOC");
}

#[test]
fn dialogue_dispatch_defers_monster_cleanup_and_vanessa_animation_until_return() {
    for scene in [0x6D, 0x6E, 0x6F, 0x70, 0x71] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.start_item(scene);
        game.room.blink_phase = 1;
        game.room.viktor_deadline = 999;
        game.scene.show_object(0x6D);
        game.frame_step().unwrap();
        assert_eq!((game.room.blink_phase, game.room.viktor_deadline), (1, 999));
        assert!(game.scene.object_drawn(0x6D));
        game.end_dialogue();
        game.frame_step().unwrap();
        assert_eq!((game.room.blink_phase, game.room.viktor_deadline), (2, 0));
        assert!(!game.scene.object_drawn(0x6D));
        assert_eq!(game.scene.hotspots[34][3].enabled, 0);
    }
}

#[test]
fn coffin_sequence_uses_only_chapter_two_and_strict_rearming_for_each_phase() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        loc34::handle(&mut game, 6, 13).unwrap();
        assert_eq!(
            (
                game.actors.idle_deadline,
                game.room.deadlines[1],
                game.flags[0x55]
            ),
            (1360, 1100, 0)
        );
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x5F } else { 0x60 })
        );
        game.clock.ticks = 1100;
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x55], 0);
        game.clock.ticks = 1101;
        loc34::frame(&mut game).unwrap();
        assert_eq!((game.room.deadlines[1], game.flags[0x55]), (1111, 1));
        game.scene.frame[0x5F] = 7;
        game.scene.frame[0x60] = 7;
        game.clock.ticks = 1112;
        loc34::frame(&mut game).unwrap();
        assert_eq!((game.room.deadlines[1], game.flags[0x55]), (1147, 2));
        assert_eq!(game.scene.frame[if actor == 0 { 0x5F } else { 0x60 }], 0);
        game.clock.ticks = 1148;
        loc34::frame(&mut game).unwrap();
        assert_eq!((game.room.deadlines[1], game.flags[0x55]), (1148, 3));
        assert!(!game.scene.object_drawn(0x5F));
        assert!(!game.scene.object_drawn(0x60));
        assert!(game.scene.object_drawn(0x58));
        assert!(game.scene.object_drawn(0x59));
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x55], 3);
        game.clock.ticks = 1149;
        loc34::frame(&mut game).unwrap();
        assert_eq!((game.room.deadlines[1], game.flags[0x55]), (0, 0));
        assert_line(&game, 0x50FC8);
    }
    for chapter in [0, 1, 3, 4, 5, 255] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc34::handle(&mut game, 6, 13).unwrap();
        assert_eq!(game.room.deadlines[1], 0);
    }
}

#[test]
fn vanessa_sequence_keeps_signed_frame_thresholds_and_terminal_phase_eight() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        game.room.blink_phase = 1;
        game.scene.show_object(0x56);
        loc34::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.blink_phase,
                game.actors.walk[34].cur_x,
                game.actors.walk[34].cur_y
            ),
            (2, 260, 117)
        );
        assert!(!game.scene.object_drawn(0x51));
        assert!(game.scene.object_drawn(0x5A));
        assert_eq!(game.scene.hotspots[34][3].enabled, 0);
        for frame in [15, 0x8000, 0xFFFF] {
            game.scene.frame[0x5A] = frame;
            loc34::frame(&mut game).unwrap();
            assert_eq!(game.room.blink_phase, 2);
        }
        game.scene.frame[0x5A] = 16;
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.room.blink_phase, 3);
        assert!(!game.scene.object_drawn(0x5A));
        game.subtitles.channels[0].set_text("old line");
        game.scene.frame[0x5B] = 17;
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.room.blink_phase, 4);
        assert!(game.subtitles.channels[0].text.is_empty());
        loc34::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.blink_phase,
                game.actors.companion_departure_deadline
            ),
            (5, 1100)
        );
        game.clock.ticks = 1100;
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.room.blink_phase, 5);
        game.clock.ticks = 1101;
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.room.blink_phase, 6);
        game.scene.frame[0x5C] = 10;
        loc34::frame(&mut game).unwrap();
        assert_eq!(game.room.blink_phase, 7);
        game.scene.frame[0x5D] = 24;
        game.actors.idle_step = 4;
        loc34::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.blink_phase,
                game.actors.idle_step,
                game.flags[0x83]
            ),
            (8, 0, 1)
        );
        assert_eq!(
            (game.actors.walk[34].cur_x, game.actors.walk[34].cur_y),
            (192, 38)
        );
        assert!(game.scene.object_drawn(0x51));
        assert!(!game.scene.object_drawn(0x56));
        assert!(game.scene.object_drawn(0x57));
        assert_eq!(
            (
                game.scene.hotspots[34][3].enabled,
                game.scene.hotspots[34][4].enabled
            ),
            (1, 1)
        );
        game.clock.ticks = 5000;
        loc34::frame(&mut game).unwrap();
        assert_eq!(
            (game.room.blink_phase, game.actors.idle_deadline),
            (8, 5200)
        );
    }
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.room.blink_phase = 5;
    game.actors.companion_departure_deadline = 0;
    loc34::frame(&mut game).unwrap();
    assert_eq!(game.room.blink_phase, 6, "phase five has no zero guard");
}

#[test]
fn all_five_dialogue_tables_preserve_records_setups_and_speaker_resources() {
    for actor in [0, 0x24] {
        for (scene, table, count, prefix) in [
            (0x6D, 0x85530, 10, "va"),
            (0x6E, 0x85594, 6, "va"),
            (0x6F, 0x855D0, 6, "va"),
            (0x70, 0x8560C, 27, "va"),
            (0x71, 0x8571C, 16, "mo"),
        ] {
            let Some(mut game) = fixture(3, actor) else {
                return;
            };
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            let current = game.actors.walk[34].cur_actor;
            game.start_item(scene);
            assert_eq!((game.dialogue.item, game.dialogue.actor), (scene, current));
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(game.dialogue.prefix, prefix);
            assert_eq!(dialogue::voice_id(scene), scene);
            let offset = if scene == 0x71 { 8 } else { 9 };
            assert_eq!(
                (
                    game.dialogue.player_talk,
                    game.dialogue.player_listen,
                    game.dialogue.player_color
                ),
                (actor + offset, actor + offset - 7, 0xA7)
            );
            let expected = if scene == 0x71 {
                (0x68, 0x6A, 0x69, 0x6A, 0x68, 0x6A, 0xD0)
            } else {
                (0x51, 0, 0x55, 0x52, 0x51, 0, 0xD0)
            };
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
                expected
            );
            for (line, row) in game.dialogue.lines.iter().zip(raw.as_chunks::<10>().0) {
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(row[..4].try_into().unwrap())
                );
                assert_eq!(line.npc, row[4] == 1);
                let text = game
                    .data
                    .exe
                    .data_disp_string(u32::from_le_bytes(row[6..].try_into().unwrap()))
                    .unwrap();
                assert_eq!(
                    line.text
                        .chars()
                        .map(crate::video::to_cp437)
                        .collect::<Vec<_>>(),
                    text.chars()
                        .map(|ch| u8::try_from(ch).unwrap())
                        .collect::<Vec<_>>()
                );
                if line.voc_no != 99 {
                    let speaker = if line.npc {
                        prefix
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    VocSample::parse(
                        game.data
                            .voc_bytes(&format!("{speaker}{scene}_{}.voc", line.voc_no))
                            .unwrap(),
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn ordinary_hall_round_trip_runs_real_walk_timers_and_automatic_door_for_both_actors() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        game.flags[0xA2] = 12;
        game.enter_location(31).unwrap();
        wait_ready(&mut game, 31);
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_eq!(game.flags[0x78], 1);
        locations::dispatch(&mut game, 4, 4).unwrap();
        assert_eq!(game.actors.walk_destination, Some(34));
        wait_ready(&mut game, 34);
        assert_eq!((game.flags[0x81], game.room.deadlines[0]), (0, 0));
        locations::dispatch(&mut game, 4, 12).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, 12).unwrap();
        assert_eq!(game.flags[0x81], 1);
        locations::dispatch(&mut game, 4, 12).unwrap();
        assert_eq!(game.actors.walk_destination, Some(31));
        assert_eq!(game.actors.companion, actor + 0x14);
        wait_ready(&mut game, 31);
        assert_eq!(game.flags[0x78], 0);
    }
}

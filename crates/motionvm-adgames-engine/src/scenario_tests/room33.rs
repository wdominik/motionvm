//! Vladimir's room (room 33) and its six dialogue tables, held to its handler
//! in the disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc33};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 33, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 33;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[33].cur_actor = game.actors.walk[33].actor;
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

fn position(game: &Game, object: i32) -> (i16, i16) {
    let typ =
        usize::try_from(game.scene.objects[33][usize::try_from(object).unwrap()].typ).unwrap();
    (
        game.scene.types[typ].slots[0].1,
        game.scene.types[typ].slots[0].2,
    )
}

#[test]
fn dispatch_busy_table_and_room_metadata_are_exact() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FC2B_u32), (0x3FCF4, 0x2FEC2_u32)] {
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
        assert_eq!(selected, [33]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x86710, 8).unwrap(),
        &[255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[33], (34, "loc30.pal".into()));
    assert_eq!(
        (
            game.actors.walk[33].selector,
            game.actors.walk[33].x,
            game.actors.walk[33].y
        ),
        (1, 138, 44)
    );
    for (slot, hotspot) in game.scene.hotspots[33][..13].iter().enumerate() {
        assert_eq!(hotspot.polygon, 346 + i16::try_from(slot).unwrap());
    }
    assert_eq!(game.scene.hotspots[33][17].polygon, 485);
}

#[test]
fn entry_hides_exact_range_and_preserves_unspecified_flags_and_slots() {
    for chapter in 0..=6 {
        for actor in [0, 0x24] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.flags[0x7D] = 2;
            game.flags[0x7E] = 2;
            game.room.deadlines[4] = 777;
            for object in &mut game.scene.objects[33][0x50..=0x62] {
                object.drawn = 2;
            }
            for slot in [1, 2, 3, 11] {
                game.scene.hotspots[33][slot].enabled = 2;
            }
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(
                (game.room.deadlines[0], game.room.deadlines[4]),
                (1010, 777)
            );
            assert_eq!((game.flags[0x7D], game.flags[0x7E]), (2, 2));
            assert_eq!(game.scene.objects[33][0x50].drawn, 2);
            assert_eq!(game.scene.objects[33][0x5B].drawn, 2);
            for object in 0x51..=0x5A {
                let shown = matches!(
                    (chapter, object),
                    (2 | 3, 0x51) | (3, 0x57 | 0x5A) | (4 | 5, 0x55)
                );
                assert_eq!(
                    game.scene.object_drawn(object),
                    shown,
                    "chapter {chapter}, object {object:#x}"
                );
            }
            assert_eq!(game.scene.objects[33][0x62].drawn, 0);
            assert!(game.scene.object_drawn(0x61));
            assert!(game.scene.object_drawn(0x5F));
            let slots = [1, 2, 3, 11].map(|slot| game.scene.hotspots[33][slot].enabled);
            assert_eq!(
                slots,
                match chapter {
                    2 => [1, 2, 2, 2],
                    3 => [1, 2, 1, 2],
                    4 | 5 => [0, 1, 0, 0],
                    _ => [2, 2, 2, 2],
                }
            );
            assert_eq!(game.actors.walk[33].cur_actor, actor + 1);
        }
    }
}

#[test]
fn entry_enables_item_slot_only_when_inventory_item_is_absent() {
    for (owned, enabled, expected) in [(false, 0, 1), (true, 0, 0), (true, 2, 2)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.items.cursors[0x21] = u8::from(owned);
        game.scene.hotspots[33][7].enabled = enabled;
        loc33::handle(&mut game, -1, -1).unwrap();
        assert_eq!(game.scene.hotspots[33][7].enabled, expected);
    }
}

#[test]
fn busy_guard_precedes_colors_and_has_no_extra_object_lock() {
    for timer in 0..3 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        match timer {
            0 => game.actors.arrival_deadline = 1,
            1 => game.actors.walk_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        game.subtitles.channels[0].color = 12;
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_eq!(
            (game.flags[0x7D], game.subtitles.channels[0].color),
            (0, 12)
        );
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for object in &mut game.scene.objects[33][0x50..=0x62] {
        object.drawn = 1;
    }
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert_eq!(
        (game.flags[0x7D], game.subtitles.channels[0].color),
        (1, 0xE0)
    );
}

#[test]
fn every_look_preserves_original_text_and_unhandled_slots_do_nothing() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x50700),
        (1, 0x50734),
        (2, 0x507F8),
        (3, 0x50894),
        (4, 0x50A0C),
        (5, 0x50A3C),
        (6, 0x508C4),
        (7, 0x50AA4),
        (8, 0x508E8),
        (9, 0x50920),
        (10, 0x50944),
        (11, 0x5099C),
        (12, 0x509CC),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for slot in [-1, 13, 16] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, 0x509CC);
    }
}

#[test]
fn conditional_extra_look_sets_seen_flag_then_general_line_replaces_it() {
    for (owned, seen, expected) in [(false, 0, 0), (true, 0, 1), (true, 2, 2)] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.items.cursors[0x47] = u8::from(owned);
        game.flags[0x265] = seen;
        loc33::handle(&mut game, 7, 2).unwrap();
        assert_eq!(game.flags[0x265], expected);
        assert_line(&game, 0x507F8);
    }
}

#[test]
fn vladimir_talk_and_first_item_use_have_different_chapter_gates() {
    for chapter in 0..=6 {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc33::handle(&mut game, 5, 2).unwrap();
        assert_eq!(game.dialogue.item == 0x6A, chapter == 4);
        if chapter != 4 {
            assert_line(&game, 0x50768);
        }
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.input.cursor = 0x44;
        game.items.cursors[0x44] = 1;
        loc33::handle(&mut game, 0x44, 2).unwrap();
        assert_eq!(game.flag(0xCB), chapter == 5);
        assert_eq!(game.items.cursors[0x44] != 0, chapter != 5);
        assert_eq!(game.input.cursor, if chapter == 5 { 0 } else { 0x44 });
        assert_eq!(game.dialogue.item == 0x6B, chapter == 5);
    }
}

#[test]
fn second_item_is_not_consumed_and_cursor_two_is_not_granted() {
    for accepted in [0, 2] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0xCB] = accepted;
        game.input.cursor = 0x3F;
        game.items.cursors[0x3F] = 1;
        game.items.cursors[2] = 0;
        loc33::handle(&mut game, 0x3F, 2).unwrap();
        assert!(game.items.cursors[0x3F] != 0);
        assert!(game.items.cursors[2] == 0);
        assert_eq!(game.input.cursor, if accepted == 0 { 0x3F } else { 2 });
        assert_eq!(game.room.deadlines[4], if accepted == 0 { 0 } else { 1010 });
        assert_eq!(game.dialogue.item == 0x6C, accepted != 0);
        if accepted == 0 {
            assert_line(&game, 0x5082C);
        }
    }
}

#[test]
fn helper_story_gate_and_exact_companion_value_choose_alternate_scene() {
    for (stage, helper, scene) in [
        (8, 2, 0),
        (9, 0, 0x69),
        (9, 1, 0x69),
        (9, 2, 0xEA),
        (255, 3, 0x69),
    ] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0xA2] = stage;
        game.flags[0x25] = helper;
        loc33::handle(&mut game, 5, 3).unwrap();
        assert_eq!(game.dialogue.item, scene);
        assert_eq!(game.room.deadlines[2], if scene == 0 { 0 } else { 1020 });
        if scene == 0 {
            assert_line(&game, 0x50850);
        }
    }
}

#[test]
fn chapter_two_trap_uses_absolute_one_and_global_dialogue_defers_exit() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.scene.show_object(0x51);
    game.flags[0x7E] = 0;
    game.items.cursors[0x2C] = 0;
    locations::dispatch(&mut game, 6, 5).unwrap();
    assert_eq!((game.room.deadlines[1], game.dialogue.item), (1, 0x68));
    assert!(!game.scene.object_drawn(0x51));
    assert!(game.items.cursors[0x2C] == 0);
    game.frame_step().unwrap();
    assert_eq!(game.room.deadlines[1], 1);
    assert_eq!(game.actors.walk_destination, None);
    game.end_dialogue();
    game.frame_step().unwrap();
    assert_eq!(game.room.deadlines[1], 0);
    assert_eq!(game.actors.walk_destination, Some(31));
}

#[test]
fn pickups_require_drawn_word_exactly_one() {
    for slot in [5, 7] {
        for drawn in [0, 2, -1] {
            let Some(mut game) = fixture(3, 0) else {
                return;
            };
            game.scene.objects[33][0x51].drawn = drawn;
            game.items.cursors[0x2C] = 0;
            game.items.cursors[0x21] = 0;
            loc33::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[0x2C] == 0);
            assert!(game.items.cursors[0x21] == 0);
            assert_eq!(
                (game.actors.actor_swap_deadline, game.room.deadlines[1]),
                (0, 0)
            );
            assert!(game.subtitles.channels[0].text.is_empty());
        }
    }
}

#[test]
fn pickup_coordinates_directions_and_flags_match_all_three_paths() {
    for actor in [0, 0x24] {
        for (slot, chapter, book, item, x, object, text) in [
            (5, 3, 0, 0x2C, 64, 0x5D, 0x50A54),
            (5, 2, 2, 0x2C, 144, 0x5D, 0x50A7C),
            (7, 2, 0, 0x21, 44, 0x60, 0x50AC4),
        ] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.scene.show_object(0x51);
            game.flags[0x7E] = book;
            game.actors.walk[33].cur_x = 144;
            game.actors.walk[33].cur_y = 53;
            locations::dispatch(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.walk[33].cur_actor, actor + 0xD);
            assert_eq!(game.actors.swap_actor, actor + 0x1A);
            assert_eq!(
                (game.actors.actor_swap_deadline, game.actors.idle_deadline),
                (1010, 1150)
            );
            assert_eq!(position(&game, actor + 0xD), (x, 53));
            assert_eq!(position(&game, actor + 0x1A), (x, 53));
            assert_eq!(
                game.scene.hotspots[33][usize::try_from(slot).unwrap()].enabled,
                0
            );
            assert!(!game.scene.object_drawn(object));
            assert!(game.scene.object_drawn(0x51));
            assert_eq!(game.flags[0x7E], book);
            assert_line(&game, text);
        }
    }
}

#[test]
fn book_action_has_no_extra_gate_and_resets_animation_before_showing() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x7E] = 2;
    game.scene.objects[33][0x62].drawn = 1;
    game.scene.frame[0x62] = 17;
    locations::dispatch(&mut game, 6, 10).unwrap();
    assert_eq!(game.flags[0x7E], 1);
    assert!(!game.scene.object_drawn(0x61));
    assert_eq!(
        (game.scene.objects[33][0x62].drawn, game.scene.frame[0x62]),
        (1, 0)
    );
    assert_line(&game, 0x50978);
}

#[test]
fn exit_requires_flag_and_preserves_side_one_without_chapter_gate() {
    for chapter in [1, 3, 5] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.scene.show_object(0x50);
        locations::dispatch(&mut game, 4, 4).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        assert!(game.scene.object_drawn(0x50));
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_eq!(game.flags[0x7D], 1);
        assert!(game.scene.object_drawn(0x5F));
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_eq!(game.flags[0x7D], 0);
        assert!(!game.scene.object_drawn(0x5F));
        game.flags[0x7D] = 2;
        locations::dispatch(&mut game, 4, 4).unwrap();
        assert_eq!(game.actors.walk_destination, Some(31));
        assert_eq!(game.actors.companion, game.actors.player_object_base + 0x13);
        assert!(!game.scene.object_drawn(0x50));
    }
}

#[test]
fn door_timer_is_inclusive_signed_and_uses_full_dword_sample_gate() {
    for (deadline, ticks, fires) in [
        (0, 1000, false),
        (1001, 1000, false),
        (1000, 1000, true),
        (u32::MAX, 0, true),
        (1, u32::MAX, false),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.room.deadlines[0] = deadline;
        game.clock.ticks = ticks;
        game.flags[0x7D] = 2;
        game.scene.show_object(0x5F);
        loc33::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], if fires { 0 } else { deadline });
        assert_eq!(game.flags[0x7D], if fires { 0 } else { 2 });
        assert_eq!(game.scene.object_drawn(0x5F), !fires);
    }
    for mode in [0_u32, 1, 256] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
        game.mixer.lock().unwrap().play_voc(VocSample {
            rate: 22_050,
            pcm: vec![255; 1000],
        });
        game.room.deadlines[0] = 1000;
        loc33::frame(&mut game).unwrap();
        assert_eq!(game.mixer.lock().unwrap().voc_playing(), mode != 0);
    }
}

#[test]
fn remaining_timers_are_strict_signed_and_continue_after_walk_scheduling() {
    for (deadline, ticks, fires) in [
        (0, 1000, false),
        (1000, 1000, false),
        (999, 1000, true),
        (u32::MAX, 0, true),
        (1, u32::MAX, false),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        for timer in [1, 2, 4] {
            game.room.deadlines[timer] = deadline;
        }
        game.clock.ticks = ticks;
        game.flags[0x9F] = 255;
        game.scene.show_object(0x50);
        loc33::frame(&mut game).unwrap();
        for timer in [1, 2, 4] {
            assert_eq!(game.room.deadlines[timer], if fires { 0 } else { deadline });
        }
        assert_eq!(
            game.actors.walk_destination,
            if fires { Some(31) } else { None }
        );
        assert_eq!(game.scene.object_drawn(0x50), !fires);
        assert_eq!(game.flags[0x9F], if fires { 0 } else { 255 });
    }
}

#[test]
fn dialogue_tables_match_original_records_setups_and_every_voice_resource() {
    for actor in [0, 0x24] {
        for (scene, table, count, prefix, voice, idle, talk_a, talk_b) in [
            (0x68, 0x85160, 11, "vl", 104, 0x55, 0x54, 0x56),
            (0x69, 0x851D0, 34, "ot", 105, 0x5A, 0x5B, 0x5C),
            (0xEA, 0x85324, 27, "ot", 105, 0x5A, 0x5B, 0x5C),
            (0x6A, 0x85434, 6, "vl", 106, 0x55, 0x54, 0x56),
            (0x6B, 0x85470, 8, "vl", 107, 0x55, 0x54, 0x56),
            (0x6C, 0x854C0, 11, "vl", 108, 0x55, 0x54, 0x56),
        ] {
            let Some(mut game) = fixture(4, actor) else {
                return;
            };
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            let current_actor = game.actors.walk[33].cur_actor;
            game.start_item(scene);
            assert_eq!(
                (game.dialogue.item, game.dialogue.actor),
                (scene, current_actor)
            );
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(game.dialogue.prefix, prefix);
            assert_eq!(dialogue::voice_id(scene), voice);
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
                (idle, 0, talk_a, talk_b, idle, 0, 0xD0)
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
                    let speaker = if line.npc {
                        prefix
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    VocSample::parse(
                        game.data
                            .voc_bytes(&format!("{speaker}{voice}_{}.voc", line.voc_no))
                            .unwrap(),
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn scene_69_line_twelve_side_effect_does_not_follow_alternate_voice_alias() {
    for scene in [0x69, 0xEA] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.start_item(scene);
        game.scene.hide_object(0x50);
        game.flags[0x25B] = 0;
        game.dialogue.line_cursor = 12;
        game.dialogue.line_deadline = 999;
        game.dialogue.mouth_deadline = 1001;
        game.frame_step().unwrap();
        assert_eq!(game.flags[0x25B], u8::from(scene == 0x69));
        assert_eq!(game.scene.object_drawn(0x50), scene == 0x69);
        assert_eq!(game.dialogue.line_cursor, 13);
    }
}

#[test]
fn ordinary_hall_roundtrip_uses_real_entry_waits_and_first_match_doors() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.location = 31;
    game.actors.walk[31].cur_actor = game.actors.walk[31].actor;
    game.input.mouse_x = 205;
    game.input.mouse_y = 75;
    assert_eq!(game.hit_test(), 6);
    locations::dispatch(&mut game, 6, 6).unwrap();
    locations::dispatch(&mut game, 4, 6).unwrap();
    assert_eq!(game.actors.walk_destination, Some(33));
    game.clock.ticks = game.actors.walk_deadline;
    game.frame_step().unwrap();
    assert_eq!(game.scene.location, 33);
    assert!(game.is_blocked());
    assert_eq!(game.actors.walk[33].cur_actor, 0x13);
    let mut beam = VgaClock::default();
    finish_room_entry(&mut game, &mut beam);
    // The ten-tick door deadline expires during the entry waits.
    assert_eq!(game.room.deadlines[0], 0);
    assert!(!game.scene.object_drawn(0x5F));
    game.input.mouse_x = 245;
    game.input.mouse_y = 35;
    assert_eq!(game.hit_test(), 4);
    locations::dispatch(&mut game, 6, 4).unwrap();
    locations::dispatch(&mut game, 4, 4).unwrap();
    assert_eq!(game.actors.walk_destination, Some(31));
    game.clock.ticks = game.actors.walk_deadline;
    game.frame_step().unwrap();
    assert_eq!(game.scene.location, 31);
    assert_eq!(game.actors.walk[31].cur_actor, 0x13);
    finish_room_entry(&mut game, &mut beam);
    assert_eq!(game.flags[0x79], 0);
    assert_eq!(game.actors.walk_destination, None);
}

fn finish_room_entry(game: &mut Game, beam: &mut VgaClock) {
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
}

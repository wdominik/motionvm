//! The fore-tent (room 12), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc12};
use motionvm_adgames_formats::voc::VocSample;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game assets");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 12, true).unwrap();
    game.boot.phase = Phase::Play;
    game.boot_state_post();
    game.scene.location = 12;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
}

fn assert_line(game: &Game, displacement: u32) {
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

fn position(game: &Game, object: usize) -> (i16, i16) {
    let sprite = &game.scene.types[usize::try_from(game.scene.objects[12][object].typ).unwrap()];
    (sprite.slots[0].1, sprite.slots[0].2)
}

#[test]
fn dispatch_tables_empty_polygon_and_duplicate_exit_match_original_bytes() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FB05_u32), (0x3FCF4, 0x2FE05_u32)] {
        let matches: Vec<usize> = game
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
        assert_eq!(matches, [12]);
    }
    let exits: Vec<u32> = game
        .data
        .exe
        .va_slice(0x220FC, 20)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(exits, [0x22D3B, 0x22D47, 0x22D53, 0x22D5F, 0x22D6B]);
    assert_eq!(
        game.data.exe.va_slice(0x86600, 8).unwrap(),
        &[255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[12], (13, "loc09.pal".into()));
    assert_eq!((game.actors.walk[12].x, game.actors.walk[12].y), (58, 57));
    assert_eq!(game.scene.hotspots[12][2].polygon, 100);
    assert_eq!(game.scene.overlay.polygons[100].n, 0);
    assert!(game.scene.overlay.polygons[100].verts.is_empty());
    assert_eq!(game.scene.hotspots[12][12].polygon, 110);
    assert_eq!(game.scene.hotspots[12][16].polygon, 114);
    assert_eq!(
        game.scene.overlay.polygons[110].verts,
        game.scene.overlay.polygons[114].verts
    );
    game.input.mouse_x = 30;
    game.input.mouse_y = 25;
    assert_eq!(game.hit_test(), 12);
    game.scene.disable_slot(12);
    assert_eq!(game.hit_test(), 16);
}

#[test]
fn entry_changes_only_the_original_objects_slots_and_timer() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    for object in 0x50..=0x65 {
        game.scene.show_object(object);
    }
    for slot in 0..=16 {
        game.scene.enable_slot(slot);
    }
    game.room.scene_deadline = 999;
    game.room.deadlines[1] = 777;
    game.room.deadlines[3] = 778;
    game.room.deadlines[4] = 779;
    game.scene.frame[0x63] = 7;
    enter(&mut game);
    for object in [0x50, 0x54, 0x57] {
        assert!(!game.scene.object_drawn(object));
    }
    for object in (0x50..=0x65).filter(|id| ![0x50, 0x54, 0x57].contains(id)) {
        assert!(
            game.scene.object_drawn(object),
            "preserved object {object:#x}"
        );
    }
    assert_eq!(game.scene.hotspots[12][0].enabled, 0);
    for hotspot in &game.scene.hotspots[12][1..=16] {
        assert_eq!(hotspot.enabled, 1);
    }
    assert_eq!(game.room.scene_deadline, 999);
    assert_eq!(
        (
            game.room.deadlines[1],
            game.room.deadlines[3],
            game.room.deadlines[4],
            game.room.deadlines[5]
        ),
        (777, 778, 779, 1100)
    );
    assert_eq!(game.scene.frame[0x63], 7);
    assert_eq!(game.actors.idle_deadline, 1150);
}

#[test]
fn alfred_entry_requires_all_three_conditions() {
    for actor in [0, 0x24] {
        for chapter in [1, 2] {
            for companion in [0, 2] {
                for departed in [0, 2] {
                    let Some(mut game) = fixture(chapter, actor) else {
                        return;
                    };
                    game.flags[0x60] = companion;
                    game.flags[0x4A] = departed;
                    enter(&mut game);
                    let visible = chapter == 1 && companion != 0 && departed == 0;
                    assert_eq!(game.scene.object_drawn(0x54), visible);
                    assert_eq!(game.scene.object_drawn(0x57), visible);
                    assert_eq!(game.scene.hotspots[12][0].enabled, i16::from(visible));
                    assert_eq!(game.flags[0x4A], departed);
                }
            }
        }
    }
}

#[test]
fn scheduled_hint_gate_preserves_dword_width_and_wrapping_deadline() {
    for (chapter, stage, plug, candle, wick, scheduled) in [
        (2, 7, true, true, false, true),
        (1, 7, true, true, false, false),
        (2, 6, true, true, false, false),
        (2, 8, true, true, false, false),
        (2, 7, false, true, false, false),
        (2, 7, true, false, false, false),
        (2, 7, true, true, true, false),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xA1] = stage;
        game.items.cursors[0x22] = u8::from(plug);
        game.items.cursors[0x0B] = u8::from(candle);
        game.items.cursors[0x24] = u8::from(wick);
        game.flags[0xB4..0xBC].fill(0xAA);
        game.set_scheduled_scene(7);
        game.room.scene_deadline = 333;
        game.clock.ticks = u32::MAX - 10;
        enter(&mut game);
        if scheduled {
            assert_eq!(game.scheduled_scene(), 0x9D);
            assert_eq!(&game.flags[0xB4..0xB8], &0x9D_u32.to_le_bytes());
            assert_eq!(&game.flags[0xB8..0xBC], &12_u32.to_le_bytes());
            assert_eq!(game.room.scene_deadline, 489);
        } else {
            assert_eq!(game.scheduled_scene(), 7);
            assert_eq!(game.room.scene_deadline, 333);
            assert_eq!(&game.flags[0xB4..0xB8], &7_u32.to_le_bytes());
            assert_eq!(&game.flags[0xB8..0xBC], &[0xAA; 4]);
        }
        assert_eq!(game.room.deadlines[5], 89);
    }
}

#[test]
fn busy_timers_precede_colors_and_noop_verbs_remain_silent() {
    for gate in 0..3 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.subtitles.channels[0].color = 3;
        match gate {
            0 => game.actors.arrival_deadline = 1,
            1 => game.actors.walk_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        locations::dispatch(&mut game, 7, 0).unwrap();
        assert_eq!(game.subtitles.channels[0].color, 3);
        assert!(game.subtitles.channels[0].text.is_empty());
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, cursor) in [(2, 6), (13, 6), (8, 5), (5, 6), (3, 0x21)] {
        game.scene.hide_object(0x5B);
        game.scene.hide_object(0x5D);
        game.subtitles.channel_clear(0);
        loc12::handle(&mut game, cursor, slot).unwrap();
        assert!(
            game.subtitles.channels[0].text.is_empty(),
            "slot{slot}, cursor{cursor}"
        );
    }
}

#[test]
fn all_fixed_look_lines_are_read_from_original_cp437() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, displacement) in [
        (0, 0x4BCC0),
        (1, 0x4BCF4),
        (2, 0x4BD38),
        (3, 0x4BD50),
        (4, 0x4BE30),
        (5, 0x4BE7C),
        (6, 0x4BEE4),
        (7, 0x4BF08),
        (9, 0x4C070),
        (10, 0x4C0A0),
        (11, 0x4C0FC),
        (12, 0x4A434),
        (13, 0x4C12C),
        (15, 0x4C240),
        (16, 0x4A434),
    ] {
        loc12::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, displacement);
    }
    for raw in [0, 1, 2] {
        game.scene.objects[12][0x5A].drawn = raw;
        loc12::handle(&mut game, 7, 14).unwrap();
        assert_line(&game, if raw == 1 { 0x4C1D0 } else { 0x4C1FC });
    }
}

#[test]
fn alfred_talk_retains_the_coin_and_departure_has_strict_and_signed_frame_gates() {
    for coin in [false, true] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.items.cursors[0x28] = u8::from(coin);
        loc12::handle(&mut game, 5, 0).unwrap();
        assert_eq!(game.dialogue.item, if coin { 0x16 } else { 0x15 });
        assert_eq!(game.flags[0x4A], u8::from(coin));
        assert_eq!(game.flags[0x96], u8::from(coin));
        assert_eq!(game.items.cursors[0x28] != 0, coin);
        assert_eq!(game.room.deadlines[3], if coin { 1030 } else { 0 });
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.show_object(0x54);
    game.scene.show_object(0x57);
    game.room.deadlines[3] = 1000;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[3], 1000);
    game.clock.ticks = 1001;
    loc12::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x54));
    assert!(!game.scene.object_drawn(0x57));
    assert_eq!(game.scene.hotspots[12][0].enabled, 0);
    for frame in [0xFFFF, 17] {
        game.scene.frame[0x56] = frame;
        loc12::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x56));
        assert!(game.scene.object_drawn(0x53));
    }
    game.scene.frame[0x56] = 18;
    loc12::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x56));
    assert!(!game.scene.object_drawn(0x53));
}

#[test]
fn outlet_priority_and_plug_reinsertion_preserve_items_hotspots_and_hint_cancel() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.scene.objects[12][0x5B].drawn = 2;
    game.scene.objects[12][0x5A].drawn = 2;
    loc12::handle(&mut game, 6, 3).unwrap();
    assert_line(&game, 0x4BDDC);
    assert_eq!(game.scene.objects[12][0x5A].drawn, 1);
    loc12::handle(&mut game, 6, 3).unwrap();
    assert_line(&game, 0x4BDBC);
    assert!(!game.scene.object_drawn(0x5A));
    game.scene.show_object(0x5A);
    game.scene.show_object(0x5B);
    game.scene.enable_slot(5);
    loc12::handle(&mut game, 6, 3).unwrap();
    assert_line(&game, 0x4BD94);
    assert!(!game.scene.object_drawn(0x5B));
    assert!(
        game.scene.object_drawn(0x5A),
        "plug branch precedes fortune-teller toggle"
    );
    assert!(game.items.cursors[0x22] != 0);
    assert_eq!(game.scene.hotspots[12][5].enabled, 0);
    assert_eq!(game.actors.walk[12].cur_actor, 0x0F);
    game.actors.actor_swap_deadline = 0;
    game.room.scene_deadline = 1500;
    game.input.cursor = 0x22;
    loc12::handle(&mut game, 0x22, 3).unwrap();
    assert_line(&game, 0x4BE04);
    assert_eq!(game.room.scene_deadline, 0);
    assert!(game.items.cursors[0x22] == 0);
    assert_eq!(game.input.cursor, 0);
    assert!(game.scene.object_drawn(0x5B));
    assert_eq!(game.scene.hotspots[12][5].enabled, 1);
}

#[test]
fn toaster_branches_and_completion_keep_raw_tests_and_strict_expiry() {
    for candle in [false, true] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.scene.show_object(0x5B);
        if candle {
            game.items.cursors[0x0B] = 1;
            game.input.cursor = 0x0B;
            loc12::handle(&mut game, 0x0B, 5).unwrap();
            assert_line(&game, 0x4BEC0);
            assert!(game.items.cursors[0x0B] == 0);
            assert_eq!(game.input.cursor, 0);
            assert!(game.scene.object_drawn(0x5D));
        }
        loc12::handle(&mut game, 6, 5).unwrap();
        assert_line(&game, 0x4BEA8);
        assert_eq!(game.room.deadlines[1], 1030);
        assert!(!game.scene.object_drawn(0x5B));
        assert_eq!(game.scene.object_drawn(0x5E), candle);
        assert_eq!(game.scene.object_drawn(0x5C), !candle);
        game.clock.ticks = 1030;
        loc12::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], 1030);
        game.clock.ticks = 1031;
        loc12::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], 0);
        assert!(game.scene.object_drawn(0x5B));
        assert!(!game.scene.object_drawn(0x5C));
        assert_eq!(game.scene.object_drawn(0x5F), candle);
        assert_eq!(game.scene.hotspots[12][4].enabled, i16::from(candle));
        if candle {
            assert!(
                game.scene.object_drawn(0x5E),
                "completion does not hide molten candle"
            );
            assert_line(&game, 0x4C28C);
        }
    }
}

#[test]
fn product_pickup_preserves_cross_room_alias_both_grants_and_forced_audio() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.flags[2] = 1;
    game.scene.enable_slot(4);
    game.scene.disable_slot(5);
    game.scene.hotspots[17][1].enabled = 0;
    for object in 0x5C..=0x5F {
        game.scene.show_object(object);
    }
    game.mixer.lock().unwrap().play_voc(VocSample {
        rate: 22_050,
        pcm: vec![255; 1000],
    });
    loc12::handle(&mut game, 6, 4).unwrap();
    assert_eq!(game.scene.hotspots[12][4].enabled, 0);
    assert_eq!(
        game.scene.hotspots[12][5].enabled, 0,
        "the write leaves local slot 5 unchanged"
    );
    assert_eq!(game.scene.hotspots[17][1].enabled, 1);
    assert!(game.items.cursors[0x0C] != 0);
    assert!(game.items.cursors[0x24] != 0);
    assert_eq!(game.input.cursor, 0x24);
    assert_eq!(game.actors.walk[12].cur_actor, 0x0F);
    assert_eq!(game.actors.swap_actor, 0x19);
    for object in 0x5C..=0x5F {
        assert!(!game.scene.object_drawn(object));
    }
    assert!(game.scene.object_drawn(0x5B));
    let alias_offset = 0x550F0 + 12 * 72 + 91 * 4 + 2;
    assert_eq!(alias_offset, 0x550F0 + 17 * 72 + 4 + 2);
    let mut expected_mixer = Mixer::new(22_050);
    expected_mixer.play_voc(VocSample::parse(game.data.voc_bytes("PONG.VOC").unwrap()).unwrap());
    let mut expected = [0.0; 128];
    let mut actual = [0.0; 128];
    expected_mixer.fill(&mut expected);
    game.mixer.lock().unwrap().fill(&mut actual);
    assert_eq!(actual, expected);
}

#[test]
fn pending_toaster_timer_blocks_product_pickup_without_consuming_or_mutating_slots() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.room.deadlines[1] = 1;
    game.scene.enable_slot(4);
    game.scene.hotspots[17][1].enabled = 0;
    loc12::handle(&mut game, 6, 4).unwrap();
    assert!(!game.subtitles.channels[0].text.is_empty());
    assert!(game.items.cursors[0x0C] == 0);
    assert!(game.items.cursors[0x24] == 0);
    assert_eq!(game.scene.hotspots[12][4].enabled, 1);
    assert_eq!(game.scene.hotspots[17][1].enabled, 0);
}

#[test]
fn pickups_use_the_original_reach_offsets_and_sides_for_both_protagonists() {
    for actor in [0, 0x24] {
        for (slot, item, pose, still, x, y, hidden) in [
            (1, 0x47, 0x0F, 0x19, 68, 87, 0x58),
            (6, 0x29, 0x0C, 0x1A, 58, 57, 0x51),
            (7, 0x28, 0x0C, 0x1A, 58, 57, 0x52),
        ] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            loc12::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.walk[12].cur_actor, actor + pose);
            assert_eq!(game.actors.swap_actor, actor + still);
            assert_eq!(
                position(&game, usize::try_from(actor + pose).unwrap()),
                (x, y)
            );
            assert_eq!(
                position(&game, usize::try_from(actor + still).unwrap()),
                (x, y)
            );
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert!(!game.scene.object_drawn(hidden));
            assert_eq!(
                game.scene.hotspots[12][usize::try_from(slot).unwrap()].enabled,
                0
            );
        }
    }
}

#[test]
fn termite_dialogue_look_priority_and_sugar_use_follow_chapter_gate() {
    for verb in 5..=7 {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        loc12::handle(&mut game, verb, 8).unwrap();
        assert_eq!(game.dialogue.item, 0x17);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (home, termites, text) in [(1, 1, 0x4BF64), (2, 1, 0x4BFB4), (2, 2, 0x4BFEC)] {
        game.scene.objects[12][0x65].drawn = home;
        game.scene.objects[12][0x60].drawn = termites;
        loc12::handle(&mut game, 7, 8).unwrap();
        assert_line(&game, text);
    }
    for chapter in [1, 2, 3] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.items.cursors[0x30] = 1;
        game.input.cursor = 0x30;
        game.scene.show_object(0x65);
        loc12::handle(&mut game, 0x30, 8).unwrap();
        if chapter == 2 {
            assert!(game.items.cursors[0x30] == 0);
            assert_eq!(game.input.cursor, 0);
            assert!(game.scene.object_drawn(0x59));
            assert!(game.scene.object_drawn(0x63));
            assert!(!game.scene.object_drawn(0x65));
            assert_eq!(game.room.deadlines[4], 1010);
        } else {
            assert!(game.items.cursors[0x30] != 0);
            assert_eq!(game.input.cursor, 0x30);
            assert_eq!(game.room.deadlines[4], 0);
            assert_line(&game, 0x4C034);
        }
    }
}

#[test]
fn feeding_waits_for_animation_then_uses_inclusive_deadline_and_explicit_frame_reset() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.items.cursors[0x30] = 1;
    loc12::handle(&mut game, 0x30, 8).unwrap();
    game.clock.ticks = 1100;
    for frame in [0xFFFF, 3] {
        game.scene.frame[0x63] = frame;
        loc12::frame(&mut game).unwrap();
        assert_eq!(
            game.room.deadlines[4], 1010,
            "expired clock does not bypass animation"
        );
        assert!(game.scene.object_drawn(0x63));
    }
    game.scene.frame[0x63] = 4;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[4], 1150);
    assert!(!game.scene.object_drawn(0x63));
    assert!(!game.scene.object_drawn(0x59));
    assert!(game.scene.object_drawn(0x60));
    assert!(game.scene.object_drawn(0x61));
    game.scene.show_object(0x64);
    game.scene.frame[0x64] = 9;
    game.clock.ticks = 1149;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.scene.frame[0x64], 9);
    game.clock.ticks = 1150;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[4], 0);
    assert_eq!(game.scene.frame[0x64], 0);
    assert!(game.scene.object_drawn(0x58));
    assert!(!game.scene.object_drawn(0x60));
    assert!(!game.scene.object_drawn(0x61));
    assert_eq!(game.scene.hotspots[12][1].enabled, 1);
}

#[test]
fn termite_idle_timer_runs_before_feeding_and_retains_strict_polling_boundaries() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.scene.show_object(0x60);
    game.scene.show_object(0x61);
    game.room.deadlines[5] = 1000;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 1000);
    game.clock.ticks = 1001;
    game.room.deadlines[4] = 1001;
    loc12::frame(&mut game).unwrap();
    assert!(
        game.scene.object_drawn(0x65),
        "earlier rt5 must run before feeding cleanup"
    );
    assert!(game.scene.object_drawn(0x58));
    assert_eq!(game.room.deadlines[5], 1011);
    assert_eq!(game.room.deadlines[4], 0);
    game.scene.frame[0x64] = 3;
    game.clock.ticks = 1011;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 1011);
    game.clock.ticks = 1012;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 1022);
    game.scene.frame[0x64] = 4;
    game.clock.ticks = 1023;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 0);
    assert!(!game.scene.object_drawn(0x64));
}

#[test]
fn scheduled_helper_restores_actor_sets_flags_and_resumes_the_same_room_frame() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.actors.walk[12].actor = 2;
    game.actors.walk[12].cur_actor = 6;
    game.scene.show_object(6);
    game.set_scheduled_scene(0x9D);
    game.room.scene_deadline = 1000;
    game.room.deadlines[1] = 1000;
    game.scene.show_object(0x5E);
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.scene_deadline, 1000);
    game.clock.ticks = 1001;
    loc12::frame(&mut game).unwrap();
    assert_eq!(game.room.scene_deadline, 0);
    assert_eq!(game.actors.walk[12].cur_actor, 2);
    assert!(!game.scene.object_drawn(6));
    assert!(game.flag(0xCC));
    assert!(game.flag(0xB2));
    assert_eq!(game.dialogue.item, 0x9D);
    assert_eq!(
        game.room.deadlines[1], 0,
        "scheduled helper returns into later frame checks"
    );
    assert!(game.scene.object_drawn(0x5F));
    assert_line(&game, 0x4C28C);
    game.end_dialogue();
    for object in 0x48..=0x4E {
        game.scene.show_object(object);
    }
    loc12::frame(&mut game).unwrap();
    assert!(!game.flag(0xCC));
    for object in 0x48..=0x4E {
        assert!(!game.scene.object_drawn(object));
    }
}

#[test]
fn coin_slot_consumes_coin_before_local_or_external_branch() {
    for stage in [0, 2, 3, 255] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x96] = stage;
        game.flags[0x24C] = 7;
        game.items.cursors[0x28] = 1;
        game.input.cursor = 0x28;
        loc12::handle(&mut game, 0x28, 13).unwrap();
        assert!(game.items.cursors[0x28] == 0);
        assert_eq!(game.input.cursor, 0);
        assert!(game.scene.object_drawn(0x52));
        assert_eq!(game.scene.hotspots[12][7].enabled, 1);
        assert_eq!(game.flags[0x96], stage);
        assert_eq!(
            game.flags[0x24C], 7,
            "local branch does not write launcher status"
        );
        assert_line(&game, 0x4C1AC);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x96] = 1;
    game.items.cursors[0x28] = 1;
    game.input.cursor = 0x28;
    loc12::handle(&mut game, 6, 13).unwrap();
    assert!(game.subtitles.channels[0].text.is_empty());
    loc12::handle(&mut game, 0x28, 13).unwrap();
    assert_eq!(game.flags[0x24C], 1);
    assert_eq!(game.flags[0x96], 1);
    assert_eq!(game.items.cursors[0x28], 0);
    assert_eq!(game.input.cursor, 0);
    assert!(game.is_blocked());
    let items = game.items.cursors;
    game.actors.walk_deadline = 1;
    loc12::handle(&mut game, 0x28, 13).unwrap();
    assert_eq!(game.items.cursors, items, "busy branch does not relaunch");
}

#[test]
fn ring_curtain_and_both_exit_branches_keep_destination_rules() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    loc12::handle(&mut game, 4, 11).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    assert_line(&game, 0x4C0D8);
    loc12::handle(&mut game, 6, 11).unwrap();
    assert!(game.scene.object_drawn(0x50));
    loc12::handle(&mut game, 6, 11).unwrap();
    assert!(!game.scene.object_drawn(0x50));
    game.scene.objects[12][0x50].drawn = 2;
    loc12::handle(&mut game, 4, 11).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    game.scene.objects[12][0x50].drawn = 1;
    loc12::handle(&mut game, 4, 11).unwrap();
    assert_eq!(game.actors.walk_destination, Some(13));
    for chapter in 0..=6 {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc12::handle(&mut game, 4, 12).unwrap();
        assert_eq!(
            game.actors.walk_destination,
            (1..=5).contains(&chapter).then_some(u32::from(chapter) + 3)
        );
        game.actors.walk_deadline = 0;
        game.actors.walk_destination = None;
        loc12::handle(&mut game, 4, 16).unwrap();
        assert_eq!(game.actors.walk_destination, Some(4));
    }
}

#[test]
fn dialogues_match_23_original_records_and_the_scheduled_voice_scene_alias() {
    let mut missing = BTreeSet::new();
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (scene, voice_scene, prefix, table, count, color) in [
            (0x15, 0x15, "al", 0x83630, 3, 0xEF),
            (0x16, 0x16, "al", 0x83650, 9, 0xEF),
            (0x17, 0x17, "xx", 0x836AC, 2, 0xEF),
            (0x9D, 0x9C, "ca", 0x86498, 9, 0xD7),
        ] {
            assert_eq!(dialogue::dialogue_def(scene, actor), Some((prefix, table)));
            assert_eq!(dialogue::voice_id(scene), voice_scene);
            let setup = dialogue::item_setup(scene).unwrap();
            assert_eq!(setup.lines, count);
            assert_eq!(
                (setup.player_talk_offset, setup.player_listen_offset),
                (9, 2)
            );
            assert_eq!(setup.npc_color, color);
            let expected = match scene {
                0x15 | 0x16 => (0x54, 0, 0x55, 0x57, 0x54, 0),
                0x17 => (0, 0, 0, 0, 0, 0),
                _ => (0x49, 0, 0x4C, 0, 0x49, 0),
            };
            assert_eq!(
                (
                    setup.npc_idle_a,
                    setup.npc_idle_b,
                    setup.npc_talk_a,
                    setup.npc_talk_b,
                    setup.npc_listen_a,
                    setup.npc_listen_b
                ),
                expected
            );
            assert_scene_records_and_voices(
                &mut game,
                actor,
                (scene, voice_scene, prefix, table, count),
                &mut missing,
            );
        }
    }
    // Original archive names omit all scene-156 voices and Jenny's scene-21 line.
    assert_eq!(
        missing,
        [
            "ca156_1.voc",
            "ca156_3.voc",
            "ca156_5.voc",
            "ca156_7.voc",
            "ca156_9.voc",
            "fr156_2.voc",
            "fr156_4.voc",
            "fr156_6.voc",
            "fr156_8.voc",
            "je156_2.voc",
            "je156_4.voc",
            "je156_6.voc",
            "je156_8.voc",
            "je21_2.voc",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    );
}

fn assert_scene_records_and_voices(
    game: &mut Game,
    actor: i32,
    (scene, voice_scene, prefix, table, count): (u32, u32, &str, u32, usize),
    missing: &mut BTreeSet<String>,
) {
    let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
    game.start_item(scene);
    assert_eq!(game.dialogue.lines.len(), count);
    assert_eq!(
        (game.dialogue.player_talk, game.dialogue.player_listen),
        (actor + 9, actor + 2)
    );
    for (i, line) in game.dialogue.lines.iter().enumerate() {
        let record = &raw[10 * i..10 * i + 10];
        assert_eq!(
            line.voc_no,
            u32::from_le_bytes(record[..4].try_into().unwrap())
        );
        assert_eq!(line.npc, record[4] == 1);
        let text = u32::from_le_bytes(record[6..].try_into().unwrap());
        let expected: Vec<u8> = game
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
            expected
        );
        if line.voc_no != 99 {
            let speaker = if line.npc {
                prefix
            } else if actor == 0 {
                "fr"
            } else {
                "je"
            };
            let voice = format!("{speaker}{voice_scene}_{}.voc", line.voc_no);
            match game.data.voc_bytes(&voice) {
                Ok(bytes) => {
                    VocSample::parse(bytes).unwrap();
                }
                Err(crate::Error::Missing { name }) => {
                    assert_eq!(name, voice);
                    missing.insert(name);
                }
                Err(error) => panic!("{voice}: {error}"),
            }
        }
    }
    game.end_dialogue();
}

#[test]
fn absent_scheduled_voice_files_use_the_short_fallback_for_every_line() {
    for actor in [0, 0x24] {
        for speech_mode in [1, 2] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            game.flags[6] = speech_mode;
            game.set_scheduled_scene(0x9D);
            game.start_scheduled_helper_scene().unwrap();
            for line in 1..=9 {
                let started_at = game.clock.ticks;
                game.frame_step().unwrap();
                assert_eq!(game.dialogue.line_cursor, line);
                assert_eq!(game.dialogue.voc_started, 0);
                assert!(!game.mixer.lock().unwrap().voc_playing());
                assert_eq!(game.subtitles.channels[1].wrap, 0xE7);
                assert_eq!(game.dialogue.line_deadline, started_at + 0x19);
                // 0x1282E writes 25, not a relative mouth deadline.
                assert_eq!(game.dialogue.mouth_deadline, 0x19);
                game.clock.ticks = game.dialogue.line_deadline;
                game.frame_step().unwrap();
                assert_eq!(
                    game.dialogue.line_cursor, line,
                    "expiry is strictly signed <"
                );
                assert!(game.flag(0x11));
                game.clock.ticks += 1;
            }
            game.frame_step().unwrap();
            assert!(!game.flag(0x11));
        }
    }
}

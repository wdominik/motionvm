//! The service yard (room 11), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc11};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 11, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.scene.location = 11;
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.actors.walk_destination = None;
}

fn original_line(game: &Game, displacement: u32) {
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
fn unique_dispatch_source_tables_and_exit_polygons() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FAF7u32), (0x3FCF4, 0x2FDFEu32)] {
        let raw = game.data.exe.va_slice(table, 48 * 4).unwrap();
        let indices: Vec<usize> = raw
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, b)| (u32::from_le_bytes(*b) == target).then_some(i))
            .collect();
        assert_eq!(indices, [11]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x865F4, 12).unwrap(),
        &[0, 0, 0, 0, 0x59, 0, 0, 0, 1, 0, 0, 0]
    );
    assert_eq!(game.room.room11_action_actor, 0);
    assert_eq!(game.scene.overlay.palettes[11], (12, "loc08.pal".into()));
    assert_eq!((game.actors.walk[11].x, game.actors.walk[11].y), (127, 91));
    enter(&mut game);
    for (slot, x, y) in [(9, 175, 85), (10, 245, 100), (14, 60, 110), (15, 20, 170)] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(game.hit_test(), slot);
    }
}

#[test]
fn entry_preserves_omitted_objects_hotspots_and_shared_blink_phase() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for id in 0x50..=0x62 {
        game.scene.show_object(id);
    }
    game.scene.enable_slot(0);
    game.scene.enable_slot(4);
    game.room.blink_phase = 1;
    game.scene.frame[0x62] = 9;
    enter(&mut game);
    for id in (0x59..=0x5D).chain([0x58, 0x55, 0x56]) {
        assert!(!game.scene.object_drawn(id));
    }
    for id in [0x50, 0x51, 0x52, 0x53, 0x54, 0x57, 0x5E, 0x60, 0x61, 0x62] {
        assert!(game.scene.object_drawn(id), "preserved {id:#x}");
    }
    assert_eq!(game.scene.frame[0x62], 0);
    assert_eq!(game.room.blink_phase, 1);
    assert_eq!(game.room.deadlines[5], 1050);
    assert_eq!(game.scene.hotspots[11][0].enabled, 1);
    assert_eq!(game.scene.hotspots[11][4].enabled, 1);
}

#[test]
fn chapter_two_and_three_entry_gates_are_exact_byte_equalities() {
    for (chapter, flag, good, bad, object, slot) in
        [(2, 0x48, 1, 2, 0x61, 4), (3, 0xA2, 13, 14, 0x5A, 0)]
    {
        for value in [good, bad] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            game.flags[flag] = value;
            game.scene.hide_object(object);
            game.scene.disable_slot(slot);
            enter(&mut game);
            assert_eq!(game.scene.object_drawn(object), value == good);
            assert_eq!(
                game.scene.hotspots[11][slot].enabled,
                i16::from(value == good)
            );
            assert_eq!(game.flags[flag], value);
        }
    }
}

#[test]
fn first_damage_entry_hides_exact_actor_range_and_skips_walk_in() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        for id in 0..=0x62 {
            game.scene.show_object(id);
        }
        game.flags[0x49] = 0;
        game.actors.walk[11].cur_x = 5;
        game.actors.walk[11].cur_y = 6;
        enter(&mut game);
        for id in (0..0x48).chain([0x53, 0x54]) {
            assert!(!game.scene.object_drawn(id));
        }
        assert!(game.scene.object_drawn(0x48));
        assert!(game.scene.object_drawn(0x56));
        assert_eq!(
            (game.actors.walk[11].cur_x, game.actors.walk[11].cur_y),
            (5, 6)
        );
        assert_eq!(game.actors.companion_departure_deadline, 1020);
        assert_eq!(game.actors.idle_deadline, 1300);
        assert_eq!(game.flags[0x49], 1);
    }
}

#[test]
fn repaired_generator_entry_does_not_invent_a_hide_for_old_object_57() {
    for result in [1, 2] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.flags[0x49] = 2;
        game.flags[0x24E] = result;
        game.scene.hide_object(0x57);
        enter(&mut game);
        assert_eq!(game.scene.object_drawn(0x56), result != 2);
        assert_eq!(game.scene.object_drawn(0x57), result != 2);
        game.scene.show_object(0x57);
        enter(&mut game);
        assert!(game.scene.object_drawn(0x57));
    }
}

#[test]
fn busy_sprite_uses_raw_drawn_field_and_precedes_channel_color_writes() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    game.subtitles.channels[0].color = 0x11;
    game.scene.objects[11][0x59].drawn = 1;
    game.scene.objects[11][0x59].typ = 0;
    locations::dispatch(&mut game, 7, 7).unwrap();
    assert_eq!(game.subtitles.channels[0].color, 0x11);
    assert!(game.subtitles.channels[0].text.is_empty());
    game.scene.objects[11][0x59].drawn = 2;
    locations::dispatch(&mut game, 7, 7).unwrap();
    assert_eq!(game.subtitles.channels[0].color, 0xE0);
    original_line(&game, 0x4BA20);
}

#[test]
fn balloon_action_consumes_tool_and_uses_distinct_protagonist_objects() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        enter(&mut game);
        let current = game.actors.walk[11].cur_actor;
        game.items.cursors[0x21] = 1;
        locations::dispatch(&mut game, 0x21, 0).unwrap();
        assert_eq!(
            game.room.room11_action_actor,
            if actor == 0 { 0x5C } else { 0x5D }
        );
        assert!(game.scene.object_drawn(game.room.room11_action_actor));
        assert!(!game.scene.object_drawn(current));
        assert_eq!(game.actors.walk[11].cur_actor, current);
        assert!(game.items.cursors[0x21] == 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.room.deadlines[3], 1015);
    }
}

#[test]
fn balloon_deadlines_include_equality_but_wait_for_signed_animation_frames() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    enter(&mut game);
    locations::dispatch(&mut game, 0x21, 0).unwrap();
    game.clock.ticks = 1015;
    for frame in [6, u16::MAX] {
        game.scene.frame[0x5C] = frame;
        loc11::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[3], 1015);
    }
    game.scene.frame[0x5C] = 7;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.flags[0xA2], 14);
    assert_eq!(game.room.deadlines[3], 0);
    assert_eq!(game.room.deadlines[1], 1025);
    assert!(game.scene.object_drawn(0x59));
    game.clock.ticks = 1025;
    game.scene.frame[0x59] = 7;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[2], 1035);
    assert!(!game.scene.object_drawn(0x59));
    assert!(game.scene.object_drawn(0x5B));
    game.clock.ticks = 1035;
    game.scene.frame[0x5B] = 7;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x47], 1);
    assert_eq!(game.room.deadlines[2], 0);
    assert!(game.scene.object_drawn(0x5E));
    assert_eq!(game.scene.hotspots[11][2].enabled, 1);
}

#[test]
fn pickups_keep_flags_pose_and_earring_transition_timer() {
    for (slot, item, flag, object, line) in [
        (2, 0x27, 0x260, 0x5E, 0x48B40),
        (3, 0x51, 0x264, 0x60, 0x4B8A0),
    ] {
        let Some(mut game) = fixture(3, 0x24) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 1);
        assert!(game.items.cursors[item] != 0);
        assert_eq!(game.actors.swap_actor, 0x24 + 0x1A);
        assert_eq!(game.actors.walk[11].cur_actor, 0x24 + 0x0C);
        assert!(!game.scene.object_drawn(object));
        assert_eq!(
            game.scene.hotspots[11][usize::try_from(slot).unwrap()].enabled,
            0
        );
        assert_eq!(game.room.deadlines[4], if slot == 2 { 1040 } else { 0 });
        if slot == 2 {
            assert_eq!(game.flags[0xA2], 15);
        }
        original_line(&game, line);
    }
}

#[test]
fn manure_scraping_selects_result_without_consuming_scraper_or_pickup_pose() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.flags[0x48] = 1;
    enter(&mut game);
    game.items.cursors[0x23] = 1;
    locations::dispatch(&mut game, 0x23, 4).unwrap();
    assert_eq!(game.flags[0x48], 0);
    assert!(!game.scene.object_drawn(0x61));
    assert_eq!(game.scene.hotspots[11][4].enabled, 0);
    assert!(game.items.cursors[0x20] != 0 && game.items.cursors[0x23] != 0);
    assert_eq!(game.input.cursor, 0x20);
    assert_eq!(game.actors.actor_swap_deadline, 0);
    original_line(&game, 0x4B918);
}

#[test]
fn generator_gate_order_preserves_inventory_until_the_child_returns() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    locations::dispatch(&mut game, 6, 7).unwrap();
    original_line(&game, 0x4B768);
    game.flags[0x10] = 4;
    game.items.cursors[0x52] = 0;
    game.items.cursors[0x0F] = 0;
    locations::dispatch(&mut game, 0x36, 7).unwrap();
    original_line(&game, 0x4B6FC);
    game.items.cursors[0x52] = 1;
    locations::dispatch(&mut game, 0x52, 7).unwrap();
    original_line(&game, 0x4B738);
    game.items.cursors[0x0F] = 1;
    game.items.cursors[0x36] = 1;
    for cursor in [6, 0x0F, 0x52, 0x36] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        enter(&mut game);
        for item in [0x52, 0x0F, 0x36] {
            game.items.cursors[item] = 1;
        }
        let before = game.items.cursors;
        locations::dispatch(&mut game, cursor, 7).unwrap();
        assert!(game.is_blocked());
        assert_eq!(
            game.pending_child(),
            Some(crate::children::session::ChildLaunch::Generator)
        );
        assert_eq!(game.items.cursors, before);
        assert_eq!(game.flags[0x24E], 1);
        assert_eq!(game.scene.location, 11);
    }
}

#[test]
fn exits_preserve_chapter_destinations_sides_and_pig_gate() {
    for (slot, destination, side) in [(9, 29, 1), (10, 30, 2), (14, 10, 1)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(destination));
        assert_eq!(game.actors.companion, if side == 2 { 0x14 } else { 0x13 });
    }
    for chapter in 1..=5 {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 4, 15).unwrap();
        assert_eq!(game.actors.walk_destination, Some(u32::from(chapter) + 3));
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    game.flags[0x65] = 5;
    locations::dispatch(&mut game, 4, 9).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    original_line(&game, 0x4BB3C);
}

#[test]
fn scenery_deadline_is_strict_and_restarts_the_visible_sprite() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    game.room.blink_phase = 1;
    game.clock.ticks = 1050;
    loc11::frame(&mut game).unwrap();
    assert!(game.scene.object_drawn(0x62));
    game.clock.ticks = 1051;
    loc11::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x62));
    assert_eq!(game.room.deadlines[5], 1056);
    game.clock.ticks = 1057;
    game.scene.frame[0x62] = 8;
    loc11::frame(&mut game).unwrap();
    assert!(game.scene.object_drawn(0x62));
    assert_eq!(game.scene.frame[0x62], 0);
    assert_eq!(game.room.deadlines[5], 1107);
}

#[test]
fn damage_sequence_rearms_only_at_exact_frame_twenty() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    enter(&mut game);
    game.clock.ticks = 1020;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.actors.companion_departure_deadline, 1020);
    game.clock.ticks = 1021;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.actors.companion_departure_deadline, 0);
    assert!(game.scene.object_drawn(0x52));
    assert!(game.scene.object_drawn(0x60));
    assert_eq!(game.scene.hotspots[11][3].enabled, 1);
    game.scene.frame[0x52] = 20;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 1051);
    game.clock.ticks = 1022;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 1052);
    game.scene.frame[0x52] = 21;
    game.clock.ticks = 1023;
    loc11::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 1052);
}

#[test]
fn room_change_resumes_after_entry_without_firing_old_room_timers() {
    for destination in [19, 20] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        enter(&mut game);
        if destination == 19 {
            game.room.viktor_deadline = 999;
        } else {
            game.room.deadlines[4] = 999;
        }
        game.room.deadlines[5] = 999;
        loc11::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        assert_eq!(game.scene.location, destination);
        assert_eq!(game.room.deadlines[5], 0);
        for _ in 0..40 {
            if !game.is_blocked() {
                break;
            }
            game.tick().unwrap();
        }
        assert!(!game.is_blocked());
        assert_eq!(game.scene.location, destination);
        assert_eq!(
            game.room.deadlines[5], 0,
            "the old deadline must not be restored"
        );
    }
}

#[test]
fn narrator_text_matches_original_bytes_and_all_referenced_voices_decode() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    for (slot, text) in [
        (0, 0x4B790),
        (1, 0x4B7C4),
        (2, 0x4B7EC),
        (3, 0x4B878),
        (4, 0x444F4),
        (5, 0x4B958),
        (6, 0x4B99C),
        (7, 0x4BA20),
        (8, 0x4BA94),
        (9, 0x4BB64),
        (10, 0x4BBD0),
        (11, 0x4BB9C),
        (12, 0x4BC04),
        (13, 0x4BC40),
        (14, 0x4BC88),
        (15, 0x4BC88),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        original_line(&game, text);
    }
    game.scene.show_object(0x57);
    for (slot, cursor, text) in [(5, 7, 0x4B938), (6, 7, 0x4B980), (8, 6, 0x4BACC)] {
        locations::dispatch(&mut game, cursor, slot).unwrap();
        original_line(&game, text);
    }
    game.flags[0x10] = 4;
    for (result, text) in [(0, 0x4B9C0), (2, 0x4B9F4)] {
        game.flags[0x24E] = result;
        locations::dispatch(&mut game, 7, 7).unwrap();
        original_line(&game, text);
    }
    for number in (218..=247).filter(|n| *n != 228).chain([54]) {
        let name = format!("SP{number}.VOC");
        VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap();
    }
    for name in ["DAMAGE2.VOC", "BALLON.VOC", "ABSTURZ.VOC"] {
        VocSample::parse(game.data.voc_bytes(name).unwrap()).unwrap();
    }
}

//! Room 27, held to its handler in the disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc27};
use crate::timing::{VgaClock, VgaEvent};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 27, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 27;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[27].cur_actor = game.actors.walk[27].actor;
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

#[test]
fn dispatch_relative_busy_table_resources_and_route_polygons_match() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FBD7_u32), (0x3FCF4, 0x2FE6E_u32)] {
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
        assert_eq!(selected, [27]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x866A4, 8).unwrap(),
        [32, 0, 0, 0, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[27], (28, "loc24.pal".into()));
    assert_eq!(
        (
            game.actors.walk[27].selector,
            game.actors.walk[27].x,
            game.actors.walk[27].y
        ),
        (1, 88, 58)
    );
    for (room, slot, poly, x, y) in [
        (26, 5, 280, 209, 70),
        (27, 2, 288, 115, 106),
        (27, 6, 292, 109, 50),
    ] {
        assert_eq!(game.scene.hotspots[room][slot].polygon, poly);
        assert!(crate::overlay::hit_polygon(
            &game.scene.overlay.polygons[usize::try_from(poly).unwrap()],
            x,
            y
        ));
    }
}

#[test]
fn entry_selects_cursor_two_without_grant_and_preserves_race_and_shared_timer() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.items.cursors[2] = 0;
        game.input.cursor = 0x49;
        game.flags[0x6F] = 2;
        game.scene.frame[0x52] = 17;
        game.scene.objects[27][0x52].drawn = 2;
        game.scene.objects[27][0x53].drawn = 2;
        game.scene.hotspots[27][3].enabled = 2;
        game.room.deadlines[1] = 999;
        game.room.rental.inspection_deadline = 777;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.input.cursor, 2);
        assert!(game.items.cursors[2] == 0);
        assert_eq!(game.scene.objects[27][0x52].drawn, 0);
        assert_eq!(game.scene.frame[0x52], 17);
        assert_eq!(game.flags[0x6F], 2);
        assert_eq!(game.scene.objects[27][0x53].drawn, 2);
        assert_eq!(game.scene.hotspots[27][3].enabled, 2);
        assert_eq!(game.room.deadlines[1], 999);
        assert_eq!(game.room.rental.inspection_deadline, 777);
        assert_eq!(game.actors.walk[27].cur_actor, actor + 1);
    }
}

#[test]
fn relative_inspection_pose_and_common_deadlines_block_before_colors() {
    for actor in [0, 0x24] {
        for which in 0..4 {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            match which {
                0 => game.actors.arrival_deadline = 1,
                1 => game.actors.walk_deadline = 1,
                2 => game.actors.actor_swap_deadline = 1,
                _ => game.scene.objects[27][usize::try_from(actor + 0x20).unwrap()].drawn = 1,
            }
            game.subtitles.channels[0].color = 11;
            game.subtitles.channels[0].cardinal_outline = 12;
            game.subtitles.channels[0].diagonal_outline = 13;
            locations::dispatch(&mut game, 0x49, 0).unwrap();
            assert_eq!(game.flags[0x6F], 0);
            assert_eq!(
                (
                    game.subtitles.channels[0].color,
                    game.subtitles.channels[0].cardinal_outline,
                    game.subtitles.channels[0].diagonal_outline
                ),
                (11, 12, 13)
            );
        }
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.objects[27][usize::try_from(actor + 0x20).unwrap()].drawn = 2;
        game.flags[0xDD] = 1;
        locations::dispatch(&mut game, 0x49, 0).unwrap();
        assert_eq!(game.flags[0x6F], 1);
    }
}

#[test]
fn all_look_lines_and_item_refusal_preserve_the_unusual_voice_pointer_reuse() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4F400),
        (1, 0x4F4D8),
        (2, 0x4F374),
        (3, 0x4F448),
        (4, 0x4F5C0),
        (5, 0x4F548),
        (6, 0x4F56C),
        (7, 0x4F5A0),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    game.items.cursors[0x4C] = 1;
    game.input.cursor = 0x4C;
    locations::dispatch(&mut game, 0x4C, 4).unwrap();
    assert_line(&game, 0x4F5F8);
    assert!(game.items.cursors[0x4C] != 0);
    assert_eq!(game.input.cursor, 0x4C);
    game.subtitles.channels[0].text = "sentinel".into();
    locations::dispatch(&mut game, 5, 3).unwrap();
    assert_eq!(
        game.subtitles.channels[0].text, "sentinel",
        "slot3 has no default-talk branch"
    );
}

#[test]
fn race_item_is_consumed_immediately_and_selects_two_without_granting_it() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.items.cursors[0x49] = 1;
    game.items.cursors[2] = 0;
    game.input.cursor = 0x49;
    game.scene.frame[0x52] = 9;
    locations::dispatch(&mut game, 0x49, 0).unwrap();
    assert!(game.items.cursors[0x49] == 0);
    assert!(game.items.cursors[2] == 0);
    assert_eq!(
        (
            game.input.cursor,
            game.flags[0x6F],
            game.room.deadlines[1],
            game.actors.idle_deadline
        ),
        (2, 1, 1005, 1150)
    );
    assert_eq!(game.scene.frame[0x52], 0);
    assert!(game.scene.object_drawn(0x52));
    assert_line(&game, 0x4F420);
}

#[test]
fn race_gate_waits_for_frame_and_flag_but_expires_at_equal_deadline() {
    for (deadline, ticks, flag, frame, fires) in [
        (0, 1000, 1, 17, false),
        (1001, 1000, 1, 17, false),
        (1000, 1000, 0, 17, false),
        (1000, 1000, 1, 16, false),
        (1000, 1000, 1, 0xFFFF, false),
        (1000, 1000, 2, 17, true),
        (0xFFFF_FFFF, 0, 1, 17, true),
        (1, 0xFFFF_FFFF, 1, 17, false),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.room.deadlines[1] = deadline;
        game.clock.ticks = ticks;
        game.flags[0x6F] = flag;
        game.scene.frame[0x52] = frame;
        game.scene.hide_object(0x53);
        game.scene.hide_object(0x54);
        game.scene.disable_slot(3);
        loc27::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], if fires { 0 } else { deadline });
        assert_eq!(game.scene.object_drawn(0x53), fires);
        assert_eq!(game.scene.object_drawn(0x54), fires);
        assert_eq!(game.scene.hotspots[27][3].enabled, i16::from(fires));
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[1] = 999;
    game.flags[0x6F] = 1;
    game.scene.frame[0x52] = 16;
    loc27::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[1], 999);
    game.scene.frame[0x52] = 17;
    loc27::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[1], 0);
}

#[test]
fn toaster_inspection_grants_item_now_and_restores_actor_only_after_strict_deadline() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        let walker = game.actors.walk[27].cur_actor;
        game.scene.show_object(walker);
        game.scene.show_object(0x53);
        game.scene.show_object(0x54);
        game.scene.enable_slot(3);
        game.actors.walk[27].cur_x = 101;
        game.actors.walk[27].cur_y = 72;
        locations::dispatch(&mut game, 6, 3).unwrap();
        assert_eq!(
            (
                game.input.cursor,
                game.room.rental.inspection_deadline,
                game.actors.idle_deadline
            ),
            (0x22, 1072, 1150)
        );
        assert!(game.items.cursors[0x22] != 0);
        assert_eq!(
            (
                game.actors.arrival_deadline,
                game.actors.actor_swap_deadline
            ),
            (0, 0)
        );
        assert!(!game.scene.object_drawn(walker));
        assert!(game.scene.object_drawn(actor + 0x20));
        assert!(game.scene.object_drawn(0x50));
        assert!(!game.scene.object_drawn(0x53));
        assert!(!game.scene.object_drawn(0x54));
        assert_eq!(game.scene.hotspots[27][3].enabled, 0);
        assert_eq!(game.actors.walk[27].cur_actor, walker);
        let kind =
            usize::try_from(game.scene.objects[27][usize::try_from(actor + 0x20).unwrap()].typ)
                .unwrap();
        assert_eq!(
            (
                game.scene.types[kind].slots[0].1,
                game.scene.types[kind].slots[0].2
            ),
            (101, 72)
        );
        assert_line(&game, 0x4F474);
        game.clock.ticks = 1072;
        loc27::frame(&mut game).unwrap();
        assert_eq!(game.room.rental.inspection_deadline, 1072);
        assert!(!game.scene.object_drawn(walker));
        game.clock.ticks = 1073;
        loc27::frame(&mut game).unwrap();
        assert_eq!(game.room.rental.inspection_deadline, 0);
        assert!(game.scene.object_drawn(walker));
        assert!(!game.scene.object_drawn(actor + 0x20));
        assert!(!game.scene.object_drawn(0x50));
        assert_eq!(game.input.cursor, 0x22);
    }
}

#[test]
fn all_three_slide_triggers_use_actor_specific_pose_and_sample_mode() {
    for actor in [0, 0x24] {
        for (slot, cursor) in [(2, 4), (2, 6), (6, 6)] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            let walker = game.actors.walk[27].cur_actor;
            game.scene.show_object(walker);
            game.flags[2] = 1;
            game.flags[6] = 0;
            locations::dispatch(&mut game, cursor, slot).unwrap();
            assert_eq!(
                (game.room.deadlines[5], game.actors.idle_deadline),
                (1018, 1500)
            );
            assert!(game.mixer.lock().unwrap().voc_playing());
            assert!(!game.scene.object_drawn(walker));
            assert!(
                game.scene
                    .object_drawn(if actor == 0 { 0x55 } else { 0x56 })
            );
            assert_eq!(game.actors.walk[27].cur_actor, walker);
            assert_eq!(game.actors.walk_destination, None);
            game.flags[2] = 0;
            game.flags[6] = 2;
            locations::dispatch(&mut game, cursor, slot).unwrap();
            assert!(!game.mixer.lock().unwrap().voc_playing());
        }
    }
}

#[test]
fn slide_timer_equality_does_not_start_the_blocking_return() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[5] = 1000;
    game.scene.show_object(0x55);
    game.scene.show_object(0x56);
    loc27::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 1000);
    assert!(game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x56));
    assert_eq!(game.scene.location, 27);
    assert!(!game.is_blocked());
}

#[test]
fn return_suspends_then_inspection_tail_uses_destination_row_and_persistent_timer() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[5] = 999;
    game.room.rental.inspection_deadline = 999;
    game.scene.show_object(0x55);
    game.scene.show_object(0x56);
    loc27::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 26);
    assert!(game.is_blocked());
    assert_eq!(game.scene.objects[27][0x55].drawn, 0);
    assert_eq!(game.scene.objects[27][0x56].drawn, 0);
    assert_eq!(game.room.rental.inspection_deadline, 999);
    // The end of the routine addresses the new location, not the old saved row.
    game.scene.objects[26][0x50].drawn = 2;
    game.scene.objects[26][0x20].drawn = 2;
    game.scene.objects[27][0x50].drawn = 2;
    let actor = game.actors.walk[26].cur_actor;
    game.scene.hide_object(actor);
    let mut beam = VgaClock::default();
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
            assert_eq!(game.room.rental.inspection_deadline, 999);
        }
    }
    assert!(!game.is_blocked());
    assert_eq!(game.room.rental.inspection_deadline, 0);
    assert_eq!(game.scene.objects[26][0x50].drawn, 0);
    assert_eq!(game.scene.objects[26][0x20].drawn, 0);
    assert_eq!(game.scene.objects[27][0x50].drawn, 2);
    assert!(game.scene.object_drawn(actor));
}

#[test]
fn continuation_does_not_repeat_race_or_slide_checks() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[1] = 999;
    game.flags[0x6F] = 1;
    game.scene.frame[0x52] = 17;
    game.room.deadlines[5] = 999;
    game.scene.disable_slot(3);
    game.room.rental.inspection_deadline = 999;
    loc27::frame_after_transition(&mut game).unwrap();
    assert_eq!(
        (
            game.room.deadlines[1],
            game.room.deadlines[5],
            game.room.rental.inspection_deadline
        ),
        (999, 999, 0)
    );
    assert_eq!(game.scene.hotspots[27][3].enabled, 0);
    assert_eq!(game.scene.location, 27);
    assert!(!game.is_blocked());
}

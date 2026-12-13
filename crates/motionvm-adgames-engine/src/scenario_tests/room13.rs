//! The circus ring (room 13), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc13};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 13, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 13;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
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
    assert_eq!(
        game.subtitles.channels[0]
            .text
            .chars()
            .map(crate::video::to_cp437)
            .collect::<Vec<_>>(),
        expected
    );
}

fn position(game: &Game, object: i32) -> (i16, i16) {
    let kind = usize::try_from(
        game.scene.objects[usize::try_from(game.scene.location).unwrap()]
            [usize::try_from(object).unwrap()]
        .typ,
    )
    .unwrap();
    let (_, x, y) = game.scene.types[kind].slots[0];
    (x, y)
}

fn show_fixture(chapter: u8, state: u8) -> Option<Game> {
    let mut game = fixture(chapter, 0)?;
    game.flags[0x9A + usize::from(chapter - 1)] = state;
    game.flags[0xA0 + usize::from(chapter - 1)] = [10, 9, 16, 10][usize::from(chapter - 1)];
    game.flags[0x80] = 4;
    game.flags[0xDD] = 1;
    Some(game)
}

#[test]
fn dispatch_jump_tables_and_route_polygons_match_original_bytes() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB13_u32), (0x3FCF4, 0x2FE0C_u32)] {
        let matches: Vec<_> = game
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
        assert_eq!(matches, [13]);
    }
    let targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x242E4, 24)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(
        targets,
        [0x2431A, 0x24363, 0x24387, 0x243EE, 0x243EE, 0x243AC]
    );
    assert_eq!(
        game.data.exe.va_slice(0x86608, 8).unwrap(),
        [0x1E, 0, 0, 0, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[13], (14, "loc10.pal".into()));
    assert_eq!(
        (
            game.actors.walk[13].selector,
            game.actors.walk[13].x,
            game.actors.walk[13].y
        ),
        (2, 35, 99)
    );
    for (room, slot, polygon, x, y) in [(12, 11, 109, 280, 30), (13, 3, 118, 160, 185)] {
        assert_eq!(game.scene.hotspots[room][slot].polygon, polygon);
        assert!(crate::overlay::hit_polygon(
            &game.scene.overlay.polygons[usize::try_from(polygon).unwrap()],
            x,
            y
        ));
    }
}

#[test]
fn ordinary_entry_clears_drawn_words_but_preserves_frames_and_unmentioned_slots() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.actors.walk[13].actor = actor + 2;
        game.actors.walk[13].cur_actor = actor + 6;
        game.scene.frame.fill(17);
        for o in &mut game.scene.objects[13] {
            o.drawn = 2;
        }
        game.scene.hotspots[13][5].enabled = 2;
        game.room.rental.greeting_deadline = 777;
        game.room.deadlines[1] = 888;
        locations::dispatch(&mut game, -1, -1).unwrap();
        let opposite = if actor == 0 { 0x26 } else { 2 };
        for (i, o) in game.scene.objects[13].iter().enumerate() {
            assert_eq!(
                o.drawn,
                i16::from([usize::try_from(actor + 2).unwrap(), opposite, 0x51, 0x57].contains(&i)),
                "object{i}"
            );
        }
        assert_eq!(position(&game, i32::try_from(opposite).unwrap()), (70, 85));
        assert_eq!(game.flags[0x99], 2);
        assert_eq!(
            (
                game.scene.hotspots[13][0].enabled,
                game.scene.hotspots[13][1].enabled,
                game.scene.hotspots[13][2].enabled
            ),
            (1, 1, 0)
        );
        assert_eq!(game.scene.hotspots[13][5].enabled, 2);
        assert_eq!(
            (
                game.room.deadlines[1],
                game.room.deadlines[2],
                game.room.deadlines[5],
                game.room.rental.greeting_deadline
            ),
            (888, 1050, 1080, 777)
        );
        assert_eq!(game.room.blink_phase, 0);
        for (i, frame) in game.scene.frame.iter().enumerate() {
            assert_eq!(
                *frame,
                if [usize::try_from(actor + 2).unwrap(), opposite, 0x51, 0x57].contains(&i) {
                    0
                } else {
                    17
                },
                "show_object resets newly shown sprites;11920 later resets all others"
            );
        }
    }
}

#[test]
fn companion_and_first_arrival_gates_do_not_reset_preexisting_deadlines() {
    for (companion, stage, shown) in [(0, 0, true), (0, 2, true), (0, 3, false), (1, 0, false)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x60] = companion;
        game.flags[0x99] = stage;
        game.flags[0x254] = 2;
        game.room.deadlines[2] = 777;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.scene.object_drawn(0x26), shown);
        assert_eq!(game.room.deadlines[2], 777);
        assert_eq!(game.flags[0x99], if shown { 2 } else { stage });
    }
}

#[test]
fn early_entry_returns_bypass_walk_in_and_keep_chapter_two_terminal_asymmetry() {
    for (chapter, state) in [(1, 0), (2, 0), (2, 8), (3, 0), (4, 0)] {
        let Some(mut game) = show_fixture(chapter, state) else {
            return;
        };
        game.actors.walk[13].cur_actor = 6;
        game.actors.walk[13].cur_x = 123;
        game.actors.idle_deadline = 321;
        game.room.deadlines[2] = 654;
        game.room.deadlines[5] = 987;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert!(game.scene.objects[13].iter().all(|o| o.drawn == 0));
        assert_eq!(
            (game.actors.walk[13].cur_actor, game.actors.walk[13].cur_x),
            (6, 123)
        );
        assert_eq!(
            (
                game.actors.idle_deadline,
                game.room.deadlines[2],
                game.room.deadlines[5]
            ),
            (321, 654, 987)
        );
    }
    for (chapter, state) in [(1, 13), (3, 2), (4, 3)] {
        let Some(mut game) = show_fixture(chapter, state) else {
            return;
        };
        game.flags[0xDD] = 0;
        game.actors.walk[13].cur_actor = 6;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.actors.walk[13].cur_actor, game.actors.walk[13].actor);
        assert!(game.scene.object_drawn(game.actors.walk[13].actor));
    }
}

#[test]
fn final_entry_places_default_actor_without_normal_walk_coordinate_writes() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(5, actor) else {
            return;
        };
        game.flags[0xDB] = 1;
        game.actors.walk[13].actor = actor + 2;
        game.actors.walk[13].cur_actor = 6;
        game.actors.walk[13].cur_x = 123;
        game.actors.idle_deadline = 777;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.actors.walk[13].cur_actor, actor + 2);
        assert_eq!(game.actors.walk[13].cur_x, 123);
        assert_eq!(position(&game, actor + 2), (35, 99));
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x6A } else { 0x6B })
        );
        assert!(game.scene.object_drawn(0x6C));
        assert!(game.flag(0xDD));
        assert_eq!(game.actors.idle_deadline, 777);
    }
}

#[test]
fn click_gates_read_raw_busy_words_and_lock_before_setting_colors() {
    for actor in [0, 0x24] {
        for gate in 0..5 {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.subtitles.channels[0].color = 42;
            match gate {
                0 => game.actors.arrival_deadline = 1,
                1 => game.actors.walk_deadline = 1,
                2 => game.actors.actor_swap_deadline = 1,
                3 => {
                    game.scene.objects[13][usize::try_from(actor + 0x1E).unwrap()].typ = -1;
                    game.scene.objects[13][usize::try_from(actor + 0x1E).unwrap()].drawn = 1;
                }
                _ => game.flags[0xDD] = 2,
            }
            loc13::handle(&mut game, 7, 0).unwrap();
            assert_eq!(game.subtitles.channels[0].color, 42);
            assert!(game.subtitles.channels[0].text.is_empty());
        }
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.objects[13][usize::try_from(actor + 0x1E).unwrap()].drawn = 2;
        loc13::handle(&mut game, 7, 0).unwrap();
        assert_line(&game, 0x4C2BC);
    }
}

#[test]
fn look_lines_noop_verbs_and_both_exit_gates_match_original() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4C2BC),
        (1, 0x4C2D4),
        (2, 0x4C300),
        (3, 0x4C320),
        (4, 0x4C348),
        (5, 0x4C374),
    ] {
        loc13::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    game.subtitles.channel_clear(0);
    for (slot, cursor) in [(0, 4), (2, 4), (5, 4), (0, 0x28), (8, 7)] {
        loc13::handle(&mut game, cursor, slot).unwrap();
    }
    assert!(game.subtitles.channels[0].text.is_empty());
    game.scene.objects[13][0x6D].drawn = 2;
    loc13::handle(&mut game, 4, 4).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    assert_line(&game, 0x4C0D8);
    loc13::handle(&mut game, 6, 4).unwrap();
    assert_eq!(game.scene.objects[13][0x6D].drawn, 1);
    game.scene.show_object(0x50);
    loc13::handle(&mut game, 4, 4).unwrap();
    assert_eq!(game.actors.walk_destination, Some(14));
    assert!(!game.scene.object_drawn(0x50));
    game.actors.walk_deadline = 0;
    game.actors.walk_destination = None;
    loc13::handle(&mut game, 6, 4).unwrap();
    assert!(!game.scene.object_drawn(0x6D));
    loc13::handle(&mut game, 4, 3).unwrap();
    assert_eq!(game.actors.walk_destination, Some(12));
}

#[test]
fn arrival_common_tail_has_strict_expiry_and_ordered_shared_deadlines() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.actors.walk[13].actor = actor + 2;
        game.actors.walk[13].cur_actor = actor + 6;
        game.actors.walk[13].cur_x = 60;
        game.actors.walk[13].cur_y = 80;
        game.scene.show_object(actor + 6);
        game.scene.frame[usize::try_from(actor + 0x1E).unwrap()] = 13;
        game.room.deadlines[2] = 1000;
        game.room.rental.greeting_deadline = 999;
        game.room.deadlines[1] = 999;
        game.clock.ticks = 1000;
        // Equality keeps arrival pending, but later independent timers still run.
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[2], 1000);
        assert_eq!(game.room.deadlines[1], 1150);
        game.room.rental.greeting_deadline = 999;
        game.clock.ticks = 1001;
        loc13::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.deadlines[2],
                game.room.rental.greeting_deadline,
                game.actors.idle_deadline
            ),
            (0, 1051, 1151)
        );
        assert!(game.flag(0x254));
        assert!(game.scene.object_drawn(actor + 0x1E));
        assert_eq!(game.scene.frame[usize::try_from(actor + 0x1E).unwrap()], 0);
        assert_eq!(position(&game, actor + 0x1E), (60, 80));
        game.clock.ticks = 1051;
        loc13::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(actor + 0x1E));
        game.clock.ticks = 1052;
        loc13::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(actor + 0x1E));
        assert!(game.scene.object_drawn(actor + 2));
        assert!(game.scene.object_drawn(0x50));
        assert_eq!(game.room.deadlines[1], 1202);
        game.clock.ticks = 1202;
        loc13::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x50));
        game.clock.ticks = 1203;
        loc13::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x50));
    }
}

#[test]
fn clown_cycle_uses_shared_phase_and_literal_eight_seventy_intervals() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[5] = 1000;
    game.scene.frame[0x57] = 8;
    loc13::frame(&mut game).unwrap();
    assert_eq!((game.room.deadlines[5], game.scene.frame[0x57]), (1000, 8));
    game.clock.ticks = 1001;
    loc13::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.room.blink_phase,
            game.room.deadlines[5],
            game.scene.frame[0x57]
        ),
        (1, 1009, 0)
    );
    game.room.blink_phase = 2;
    game.scene.frame[0x57] = 5;
    game.clock.ticks = 1010;
    loc13::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.room.blink_phase,
            game.room.deadlines[5],
            game.scene.frame[0x57]
        ),
        (0, 1080, 5)
    );
    game.room.deadlines[5] = 0x8000_0001;
    game.clock.ticks = 1;
    loc13::frame(&mut game).unwrap();
    assert_eq!(
        (game.room.blink_phase, game.room.deadlines[5]),
        (1, 9),
        "signed absolute deadline ordering"
    );
}

#[test]
fn all_four_show_introductions_wait_for_signed_frame_twenty_one() {
    for (chapter, scene, text) in [
        (1, 0x19, 0x4C38C),
        (2, 0x1C, 0x4C3E4),
        (3, 0x1E, 0x4C40C),
        (4, 0x1F, 0x4C434),
    ] {
        let Some(mut game) = show_fixture(chapter, 0) else {
            return;
        };
        let state = 0x9A + usize::from(chapter - 1);
        loc13::frame(&mut game).unwrap();
        assert_line(&game, text);
        assert_eq!(game.flags[state], 1);
        assert!(game.flag(0xDD));
        assert!(game.scene.object_drawn(0x6D));
        assert_eq!(game.scene.frame[0x59], 0);
        for frame in [0xFFFF, 20] {
            game.scene.frame[0x59] = frame;
            loc13::frame(&mut game).unwrap();
            assert_eq!(game.flags[state], 1);
        }
        game.scene.frame[0x59] = 21;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[state], 2);
        assert_eq!(game.dialogue.item, scene);
    }
}

#[test]
fn true_show_fades_suspend_then_resume_only_the_tail() {
    for (chapter, state, edges) in [(1, 2, 64), (1, 3, 68), (2, 2, 64), (2, 3, 68)] {
        let Some(mut game) = show_fixture(chapter, state) else {
            return;
        };
        let flag = 0x9A + usize::from(chapter - 1);
        game.room.deadlines[1] = 999;
        game.room.deadlines[5] = 999;
        game.room.blink_phase = 0;
        game.scene.frame[0x57] = 12;
        loc13::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        let suspended_state = if state == 2 { 2 } else { 4 };
        assert_eq!(game.flags[flag], suspended_state);
        assert_eq!(game.room.deadlines[5], 999);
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
                assert_eq!(game.flags[flag], suspended_state);
                assert_eq!(game.room.deadlines[5], 999);
            }
        }
        assert!(!game.is_blocked());
        assert_eq!(game.room.deadlines[5], game.clock.ticks + 8);
        assert_eq!(game.scene.frame[0x57], 0);
        if state == 2 {
            assert_eq!(game.flags[flag], 3);
            assert_eq!(game.room.deadlines[1], game.clock.ticks + 30);
            assert!(!game.scene.object_drawn(0x59));
        } else {
            if chapter == 2 {
                // This test invoked the frame directly, so the debug caller
                // resumes LoopHead after the fade. The common tail has
                // cleared the expired eight-tick timer; the next frame
                // immediately treats zero as due in chapter2 state4.
                assert_eq!(game.flags[flag], 5);
                assert_eq!(
                    game.room.deadlines[1],
                    game.clock.ticks + 50,
                    "the following frame starts state5 after the common tail"
                );
            } else {
                assert_eq!(game.flags[flag], 4);
            }
        }
    }
}

#[test]
fn fade_in_return_clears_expired_shared_timer_before_the_next_sequence_invocation() {
    let Some(mut game) = show_fixture(2, 4) else {
        return;
    };
    game.room.deadlines[1] = 999;
    game.room.deadlines[5] = 999;
    game.actors.idle_deadline = 77;
    game.scene.show_object(0x50);
    loc13::frame_after_sequence(&mut game).unwrap();
    assert_eq!(
        game.flags[0x9B], 4,
        "the callback must not restart chapter selection"
    );
    assert_eq!(game.room.deadlines[1], 0);
    assert!(!game.scene.object_drawn(0x50));
    assert_eq!(game.actors.idle_deadline, 77);
    assert_eq!((game.room.deadlines[5], game.room.blink_phase), (1008, 1));
    loc13::frame(&mut game).unwrap();
    assert_eq!((game.flags[0x9B], game.room.deadlines[1]), (5, 1050));
}

#[test]
fn first_show_animation_gates_preserve_source_show_then_hide_quirk() {
    for (state, object, threshold, next) in [
        (6, 0x5F, 19, 7),
        (7, 0x60, 10, 8),
        (8, 0x5F, 19, 9),
        (9, 0x61, 28, 10),
        (10, 0x5F, 19, 11),
    ] {
        let Some(mut game) = show_fixture(1, state) else {
            return;
        };
        game.scene.show_object(0x61);
        game.scene.frame[object] = threshold - 1;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9A], state);
        game.scene.frame[object] = 0xFFFF;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9A], state);
        game.scene.frame[object] = threshold;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9A], next);
        if state == 9 {
            assert!(!game.scene.object_drawn(0x5E));
            assert!(game.scene.object_drawn(0x61), "0x23E8C hides5E, not61");
            assert_eq!(game.scene.frame[0x5F], 0);
        }
    }
}

#[test]
fn first_show_modal_pages_chain_without_advancing_state_or_world_animation() {
    let Some(mut game) = show_fixture(1, 11) else {
        return;
    };
    game.scene.show_object(0x62);
    game.scene.frame[0x62] = 9;
    game.room.deadlines[5] = 999;
    loc13::frame(&mut game).unwrap();
    assert_eq!(game.modal_page_index(), Some(3));
    let frames = game.scene.frame;
    game.tick().unwrap();
    assert_eq!(game.flags[0x9A], 11);
    assert_eq!(game.scene.frame, frames);
    assert_eq!(game.room.deadlines[5], 999);
    game.queue_key('\u{1B}');
    game.tick().unwrap();
    assert_eq!(game.modal_page_index(), Some(4));
    assert_eq!(game.flags[0x9A], 11);
    assert_eq!(game.room.deadlines[5], 999);
    game.queue_key('\u{1B}');
    game.tick().unwrap();
    assert_eq!(game.modal_page_index(), None);
    assert_eq!(game.flags[0x9A], 12);
    assert!(!game.scene.object_drawn(0x62));
    assert!(game.scene.object_drawn(0x67));
    assert!(game.scene.object_drawn(0x68));
    assert_ne!(
        game.room.deadlines[5], 999,
        "common tail resumes after the second page"
    );
    assert_eq!(
        game.flags[0x31], 0,
        "state12 has not run during either modal call"
    );
}

#[test]
fn first_show_final_state_sets_quest_bytes_actor_and_dialogue() {
    for actor in [0, 0x24] {
        let Some(mut game) = show_fixture(1, 12) else {
            return;
        };
        game.actors.player_object_base = actor;
        game.room.deadlines[1] = 1000;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9A], 12);
        game.clock.ticks = 1001;
        loc13::frame(&mut game).unwrap();
        assert_eq!(
            (game.flags[0x9A], game.flags[0x31], game.flags[0x65]),
            (13, 5, 6)
        );
        assert_eq!(
            (
                game.actors.walk[13].cur_actor,
                game.actors.walk[13].cur_x,
                game.actors.walk[13].cur_y
            ),
            (actor + 1, 45, 90)
        );
        assert_eq!(position(&game, actor + 1), (45, 90));
        assert_eq!(game.dialogue.item, 0x1B);
        assert!(!game.flag(0xDD));
    }
}

#[test]
fn second_show_timers_keep_zero_as_due_and_final_room_return_uses_common_tail() {
    for (state, next, delay) in [(4, 5, 50), (5, 6, 30), (6, 7, 0)] {
        let Some(mut game) = show_fixture(2, state) else {
            return;
        };
        game.room.deadlines[1] = 1000;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9B], state);
        game.room.deadlines[1] = 0;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9B], next);
        assert_eq!(
            game.room.deadlines[1],
            if delay == 0 { 0 } else { 1000 + delay }
        );
        if state == 6 {
            assert_eq!(game.dialogue.item, 0x1D);
        }
    }
    let Some(mut game) = show_fixture(2, 7) else {
        return;
    };
    game.room.deadlines[2] = 999;
    loc13::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.scene.location,
            game.flags[0x9B],
            game.flags[0x26],
            game.flags[0xA1]
        ),
        // Entering room 26 immediately advances the clown from stage 1 to 2.
        (26, 8, 2, 10)
    );
    assert!(game.is_blocked());
    assert!(!game.flag(0xDD));
    assert_eq!(game.room.deadlines[2], 0);
    assert_eq!(game.room.deadlines[4], game.clock.ticks.wrapping_add(20));
}

#[test]
fn chapter_three_jump_table_only_launches_memory_in_state_five() {
    for state in [3, 4, 6, 7, 255] {
        let Some(mut game) = show_fixture(3, state) else {
            return;
        };
        game.room.deadlines[5] = 999;
        loc13::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x9C], state);
        assert_eq!(game.room.deadlines[5], 1008);
    }
    let Some(mut game) = show_fixture(3, 5) else {
        return;
    };
    loc13::frame(&mut game).unwrap();
    assert!(game.is_blocked());
    assert_eq!(
        game.pending_child(),
        Some(crate::children::session::ChildLaunch::MemoryHard)
    );
    assert_eq!(game.flags[0x9C], 5);
    assert!(game.flag(0xDD));
    let Some(mut game) = show_fixture(3, 2) else {
        return;
    };
    loc13::frame(&mut game).unwrap();
    // Room 13 writes state 3, then entry into room 14 advances it to 4
    // and starts scene2A at 0x24A69..0x24AA0.
    assert_eq!((game.scene.location, game.flags[0x9C]), (14, 4));
    assert_eq!(game.dialogue.item, 0x2A);
    assert!(game.is_blocked());
}

#[test]
fn chapter_four_interlude_and_both_endings_enter_their_helpers() {
    let Some(mut game) = show_fixture(3, 8) else {
        return;
    };
    game.items.cursors[0x15] = 1;
    game.input.cursor = 0x15;
    loc13::frame(&mut game).unwrap();
    assert!(game.items.cursors[0x15] == 0);
    assert_eq!(game.input.cursor, 0x54);
    assert_eq!(game.flags[0x10], 4);
    assert_eq!(game.scene.location, 48);
    assert!(game.is_blocked());
    let Some(mut game) = show_fixture(4, 2) else {
        return;
    };
    game.scene.show_object(0x59);
    loc13::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x9D], 2);
    assert_eq!(game.scene.objects[13][0x59].drawn, 0);
    assert!(!game.flag(0xDD));
    assert_eq!(game.scene.location, 44);
    assert_eq!(game.ending_kind(), Some(crate::ending::Kind::Room44));
    assert!(game.is_blocked());
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    game.flags[0xDB] = 1;
    loc13::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[7], 1060);
    assert_line(&game, 0x4C468);
    game.clock.ticks = 1060;
    loc13::frame(&mut game).unwrap();
    game.clock.ticks = 1061;
    loc13::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.scene.location,
            game.room.deadlines[7],
            game.flags[0x9E]
        ),
        (48, 0, 0)
    );
    assert_eq!(game.ending_kind(), Some(crate::ending::Kind::Finale));
    assert!(game.is_blocked());
}

#[test]
fn chapter_three_and_four_early_returns_bypass_the_common_timer_tail() {
    for (chapter, state) in [(3, 2), (3, 5), (4, 3)] {
        let Some(mut game) = show_fixture(chapter, state) else {
            return;
        };
        game.flags[0xDD] = 0;
        game.room.deadlines[5] = 999;
        game.actors.idle_deadline = 77;
        loc13::frame(&mut game).unwrap();
        assert_eq!(
            (game.room.deadlines[5], game.actors.idle_deadline),
            (999, 77)
        );
    }
}

#[test]
fn thirty_dialogue_records_and_all_voice_resources_match_original_tables() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (id, prefix, table, count, talk, listen, color) in [
            (0x18, "cl", 0x836C0, 3, actor + 9, actor + 2, 0xA7),
            (0x19, "se", 0x836E0, 4, 0, 0, 0xA7),
            (0x1A, "ca", 0x83708, 3, 0, 0, 0xA7),
            (0x1B, "ca", 0x83728, 5, actor + 10, actor + 3, 0xA7),
            (0x1C, "se", 0x8375C, 4, 0, 0, 0xA7),
            (0x1D, "cl", 0x83784, 3, 0, 0, 0),
            (0x1E, "se", 0x837A4, 4, 0, 0, 0xA7),
            (0x1F, "se", 0x837CC, 4, 0, 0, 0xA7),
        ] {
            assert_eq!(dialogue::dialogue_def(id, actor), Some((prefix, table)));
            assert_eq!(dialogue::voice_id(id), id);
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(
                (
                    game.dialogue.player_talk,
                    game.dialogue.player_listen,
                    game.dialogue.player_color
                ),
                (talk, listen, color)
            );
            if ![0x18, 0x1B].contains(&id) {
                assert_eq!(game.dialogue.actor, 0);
            }
            for (i, line) in game.dialogue.lines.iter().enumerate() {
                let row = &raw[i * 10..i * 10 + 10];
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(row[..4].try_into().unwrap())
                );
                assert_eq!(line.npc, row[4] == 1);
                let displacement = u32::from_le_bytes(row[6..].try_into().unwrap());
                let original: Vec<_> = game
                    .data
                    .exe
                    .data_disp_string(displacement)
                    .unwrap()
                    .chars()
                    .map(|c| u8::try_from(c).unwrap())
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
                    VocSample::parse(
                        game.data
                            .voc_bytes(&format!("{speaker}{id}_{}.voc", line.voc_no))
                            .unwrap(),
                    )
                    .unwrap();
                }
            }
            game.end_dialogue();
        }
    }
}

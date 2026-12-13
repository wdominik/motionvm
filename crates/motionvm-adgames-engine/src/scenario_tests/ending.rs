//! The ending's animation loops, held to the disassembly.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::ending::{Action, Kind, State};
use crate::game::{Continuation, Phase};
use crate::locations::{self, loc13, loc46};
use motionvm_adgames_formats::xmi::XmiSong;
use std::sync::{Arc, Mutex};

fn fixture(room: u32) -> Option<Game> {
    let data = GameData::load(&motionvm_adgames_testutil::game_data()?).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), room, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = room;
    game.boot_state_post();
    game.flags[2..10].fill(0);
    game.clock.ticks = 1000;
    Some(game)
}

fn drawn(game: &Game, end: usize) -> Vec<usize> {
    game.scene.objects[usize::try_from(game.scene.location).unwrap()][..end]
        .iter()
        .enumerate()
        .filter_map(|(id, object)| (object.drawn == 1).then_some(id))
        .collect()
}

fn run_until(game: &mut Game, predicate: impl Fn(&Game) -> bool) {
    for _ in 0..2000 {
        if predicate(game) {
            return;
        }
        game.tick().unwrap();
    }
    panic!(
        "animation failed to return: location {}, ending {:?}, page {:?}, ticks {}",
        game.scene.location,
        game.ending_kind(),
        game.modal_page_index(),
        game.clock.ticks
    );
}

#[test]
fn original_threshold_jump_and_room_dispatch_tables_match() {
    let Some(game) = fixture(44) else { return };
    assert_eq!(
        game.data.exe.va_slice(0x114B8, 12).unwrap(),
        [26, 0, 0, 0, 26, 0, 0, 0, 29, 0, 0, 0]
    );
    let targets = [
        0x39A09_u32,
        0x39A31,
        0x39A9E,
        0x39AD5,
        0x39B1B,
        0x39B45,
        0x39B6C,
        0x39B80,
        0x39BA0,
        0x39BD6,
        0x39BE0,
        0x39BF6,
        0x39C0A,
        0x39C29,
        0x39C55,
        0x39C7F,
        0x39CA1,
        0x39CB5,
        0x39CC8,
        0x39CD9,
        0x39CEC,
        0x39D1B,
    ];
    for (raw, target) in game
        .data
        .exe
        .va_slice(0x39940, targets.len() * 4)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(targets)
    {
        assert_eq!(u32::from_le_bytes(*raw) + 0x10000, target);
    }
    for (room, click) in [(44, 0x3FCEF_u32), (46, 0x3FCC5)] {
        for (table, target) in [(0x3F968, click), (0x3FCF4, 0x3FF2A)] {
            assert_eq!(
                u32::from_le_bytes(
                    game.data
                        .exe
                        .va_slice(table + room * 4, 4)
                        .unwrap()
                        .try_into()
                        .unwrap()
                ) + 0x10000,
                target
            );
        }
    }
    // Location48 follows the unsigned >47 default-return branch, not a table
    // entry. The next bytes after the 48 table entries are executable code.
    assert_eq!(
        game.data.exe.va_slice(0x3FA84, 9).unwrap(),
        [0x83, 0xF8, 0x2F, 0x0F, 0x87, 0x62, 0x02, 0, 0]
    );
    assert_eq!(
        game.data.exe.data_disp_string(0x52C14).unwrap(),
        "LOC04.PAL"
    );
    assert_eq!(
        game.data.exe.data_disp_string(0x4DF30).unwrap(),
        "ZOFF30.XMI"
    );
}

#[test]
fn room44_uses_signed_frames_and_attempts_object_three_before_teardown() {
    let Some(mut game) = fixture(44) else { return };
    let mut state = State::new(Kind::Room44, &game).unwrap();
    game.clock.ticks = 1050; // Room loading and fades happen after local clock capture.
    assert_eq!(state.start(&mut game), Action::Frame);
    assert_eq!(state.channel_ticks, 1000);
    assert_eq!(drawn(&game, 4), [0]);
    for (object, threshold) in [(0, 26), (1, 26), (2, 29)] {
        for frame in [0, threshold - 1, 0x8000, 0xFFFF] {
            game.scene.frame[object] = frame;
            assert_eq!(state.advance(&mut game), Action::Frame);
            assert_eq!(usize::try_from(state.object).unwrap(), object);
            assert_eq!(game.flags[0x9D], 0);
        }
        if object == 2 {
            // Shipping object3 has type -1. A positive type exposes the source
            // call to show(3), which precedes its final phase/count check.
            game.scene.objects[44][3].typ = 677;
        }
        game.scene.frame[object] = threshold;
        let expected = if object == 2 {
            Action::Finished
        } else {
            Action::Frame
        };
        assert_eq!(state.advance(&mut game), expected);
        assert_eq!(drawn(&game, 4), [object + 1]);
        assert_eq!(game.scene.frame[object + 1], 0);
    }
    assert_eq!(game.flags[0x9D], 3);
    assert_eq!(game.scene.location, 44); // Caller, not local loop, enters room19.
    assert_eq!(game.clock.ticks, 1050);
    assert_eq!(state.channel_ticks, 1000);
    assert!(!state.active);
    assert_eq!(state.advance(&mut game), Action::Finished);
}

#[test]
fn room44_keeps_existing_frame_when_next_object_is_already_shown() {
    let Some(mut game) = fixture(44) else { return };
    let mut state = State::new(Kind::Room44, &game).unwrap();
    state.start(&mut game);
    for (id, frame) in [(0, 26), (1, 26), (2, 29)] {
        game.scene.show_object(id);
        game.scene.frame[usize::try_from(id).unwrap()] = frame;
    }
    assert_eq!(state.advance(&mut game), Action::Finished);
    assert!(drawn(&game, 4).is_empty()); // Shipping object3 cannot be shown.
    assert_eq!(game.flags[0x9D], 3);
}

#[test]
fn finale_has_two_sixty_tick_phases_with_strict_one_tick_gap_and_helper_selection() {
    let Some(mut game) = fixture(48) else { return };
    for helper in [0, 1, 2, 3, u8::MAX] {
        for object in &mut game.scene.objects[48] {
            object.drawn = 0;
        }
        game.scene.show_object(0x5A); // Unrelated object must survive teardown.
        game.flags[0x25] = helper;
        game.clock.ticks = 1000;
        let mut state = State::new(Kind::Finale, &game).unwrap();
        game.clock.ticks = 1010;
        assert_eq!(state.start(&mut game), Action::FadeIn);
        assert_eq!((state.channel_ticks, state.deadline), (1000, 1070));
        assert_eq!(drawn(&game, 96), [0x5A, 0x5B]);
        assert_eq!(game.input.cursor, 0x54);
        assert!(game.items.cursors[0x54] != 0);
        game.clock.ticks = 1070;
        assert_eq!(state.advance(&mut game), Action::Frame);
        assert_eq!(state.phase, 0);
        game.clock.ticks = 1071;
        assert_eq!(state.advance(&mut game), Action::Frame);
        assert_eq!((state.phase, state.deadline), (1, 1072));
        game.clock.ticks = 1072;
        assert_eq!(state.advance(&mut game), Action::Frame);
        assert_eq!(state.phase, 1);
        game.clock.ticks = 1073;
        assert_eq!(state.advance(&mut game), Action::Frame);
        assert_eq!((state.phase, state.deadline), (2, 1133));
        let mut expected = vec![0x5A];
        match helper {
            0 => expected.push(0x5C),
            1 => expected.push(0x5E),
            2 => expected.push(0x5D),
            _ => {}
        }
        expected.push(0x5F);
        assert_eq!(drawn(&game, 96), expected);
        game.clock.ticks = 1133;
        assert_eq!(state.advance(&mut game), Action::Frame);
        game.clock.ticks = 1134;
        assert_eq!(state.advance(&mut game), Action::Finished);
        assert_eq!(drawn(&game, 96), [0x5A]);
        assert_eq!(game.scene.location, 48);
        assert_eq!(game.input.cursor, 0x54);
        assert!(game.items.cursors[0x54] != 0);
        assert_eq!(state.channel_ticks, 1000);
    }
}

#[test]
fn finale_deadline_has_no_zero_guard_and_uses_signed_comparisons() {
    let Some(mut game) = fixture(48) else { return };
    game.clock.ticks = u32::MAX - 59;
    let mut state = State::new(Kind::Finale, &game).unwrap();
    assert_eq!(state.start(&mut game), Action::FadeIn);
    assert_eq!(state.deadline, 0);
    game.clock.ticks = 0;
    assert_eq!(state.advance(&mut game), Action::Frame);
    assert_eq!(state.phase, 0);
    game.clock.ticks = 1;
    assert_eq!(state.advance(&mut game), Action::Frame);
    assert_eq!((state.phase, state.deadline), (1, 2));
    state.deadline = 0x7FFF_FFFF;
    game.clock.ticks = 0x8000_0000;
    assert_eq!(state.advance(&mut game), Action::Frame);
    assert_eq!(state.phase, 1);
    state.deadline = 0x8000_0000;
    game.clock.ticks = 0x7FFF_FFFF;
    // Phase2's ticks+60 wraps to a negative signed deadline, so its next
    // source loop-head comparison immediately expires as well.
    assert_eq!(state.advance(&mut game), Action::Finished);
    assert_eq!(state.phase, 3);
}

#[test]
fn board_initialization_resets_hidden_objects_but_preserves_shown_frames_and_bounds() {
    let Some(mut game) = fixture(46) else { return };
    for frame in &mut game.scene.frame[..34] {
        *frame = 17;
    }
    game.scene.objects[46][1].drawn = 2; // show() only resets a previously hidden object.
    game.scene.objects[46][31].drawn = 2;
    game.scene.objects[46][32].drawn = 2;
    let mut state = State::new(Kind::BoardSuccess, &game).unwrap();
    assert_eq!(state.start(&mut game), Action::Frame);
    assert_eq!(state.phase, 0);
    assert!(
        game.scene.objects[46][..31]
            .iter()
            .all(|object| object.drawn == 0)
    );
    assert_eq!(game.scene.frame[0], 0);
    assert_eq!(game.scene.frame[1], 17);
    assert!(game.scene.frame[2..31].iter().all(|frame| *frame == 0));
    assert_eq!(&game.scene.frame[31..34], &[17, 17, 17]);
    assert_eq!(game.scene.objects[46][31].drawn, 2);
    assert_eq!(game.scene.objects[46][32].drawn, 2);
    assert_eq!(game.input.cursor, 0x54);
    assert!(game.items.cursors[0x54] != 0);
    assert_eq!(state.advance(&mut game), Action::Frame);
    assert_eq!((state.phase, state.object, state.threshold), (1, 0, 19));
    assert_eq!(drawn(&game, 31), [0, 5, 6, 7, 8, 9, 10, 11, 12, 27]);
}

#[test]
fn board_covers_each_jump_table_phase_and_natural_teardown() {
    let Some(mut game) = fixture(46) else { return };
    let mut state = State::new(Kind::BoardSuccess, &game).unwrap();
    state.start(&mut game);
    // Rows identify source-controlled objects, thresholds, and the displayed set
    // after each branch, including persistent sprites from earlier phases.
    let rows: &[(i32, i32, &[usize])] = &[
        (0, 19, &[0, 5, 6, 7, 8, 9, 10, 11, 12, 27]),
        (0, 21, &[0, 5, 6, 7, 8, 9, 10, 12, 13, 15, 27]),
        (0, 29, &[0, 6, 7, 8, 9, 10, 12, 14, 15, 27]),
        (1, 29, &[1, 6, 7, 8, 9, 10, 12, 14, 15, 27]),
        (2, 2, &[2, 6, 7, 8, 9, 10, 12, 14, 15, 27]),
        (2, 5, &[2, 6, 7, 8, 9, 10, 12, 14, 15, 17, 27]),
        (2, 8, &[2, 6, 7, 8, 10, 12, 14, 15, 17, 18, 27]),
        (2, 18, &[2, 7, 8, 10, 12, 14, 15, 17, 18, 19, 20]),
        (2, 23, &[2, 7, 8, 10, 12, 14, 15, 17, 18, 19, 20]),
        (2, 25, &[2, 8, 10, 12, 14, 15, 17, 18, 19, 20]),
        (2, 29, &[2, 8, 10, 12, 14, 15, 17, 18, 19, 20, 21]),
        (3, 1, &[3, 8, 10, 12, 14, 15, 17, 18, 19, 20, 21]),
        (3, 2, &[3, 10, 14, 15, 17, 18, 19, 20, 21, 22]),
        (3, 5, &[3, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24]),
        (3, 7, &[3, 14, 15, 17, 18, 19, 20, 21, 23]),
        (3, 8, &[3, 14, 15, 17, 18, 19, 20, 21, 23, 26]),
        (3, 16, &[3, 14, 15, 17, 18, 19, 20, 21, 23]),
        (3, 20, &[3, 14, 15, 17, 18, 19, 20, 21, 23, 25]),
        (3, 29, &[3, 14, 15, 17, 18, 19, 20, 21, 23]),
        (4, 4, &[4, 9, 14, 15, 17, 19, 20, 21, 23]),
        (4, 99, &[4, 9, 14, 15, 17, 19, 20, 21, 23]),
    ];
    for (index, &(object, threshold, expected)) in rows.iter().enumerate() {
        assert_eq!(state.advance(&mut game), Action::Frame);
        assert_eq!(usize::try_from(state.phase).unwrap(), index + 1);
        assert_eq!((state.object, state.threshold), (object, threshold));
        assert_eq!(drawn(&game, 33), expected, "phase {}", index + 1);
        if threshold != 99 {
            game.scene.frame[usize::try_from(object).unwrap()] =
                u16::try_from(threshold).unwrap() - 1;
            assert_eq!(state.advance(&mut game), Action::Frame);
            assert_eq!(usize::try_from(state.phase).unwrap(), index + 1);
            game.scene.frame[usize::try_from(object).unwrap()] = u16::try_from(threshold).unwrap();
        }
    }
    assert_eq!(state.deadline, 1050);
    game.scene.objects[46][31].drawn = 2;
    game.scene.objects[46][32].drawn = 2;
    game.scene.objects[46][33].drawn = 2;
    for (index, channel) in game.subtitles.channels.iter_mut().enumerate() {
        channel.seed = u32::try_from(index).unwrap() + 7;
        channel.set_text("text");
        channel.countdown = 1;
    }
    game.clock.ticks = 1050;
    assert_eq!(state.advance(&mut game), Action::Frame);
    game.clock.ticks = 1051;
    assert_eq!(state.advance(&mut game), Action::Finished);
    assert_eq!(state.phase, 22);
    assert!(
        game.scene.objects[46][..33]
            .iter()
            .all(|object| object.drawn == 0)
    );
    assert_eq!(game.scene.objects[46][33].drawn, 2);
    for channel in &game.subtitles.channels[..3] {
        assert!(channel.text.is_empty());
        assert_eq!(channel.countdown, channel.seed);
        assert_eq!(channel.raw_text[0], 0);
        assert_eq!(&channel.raw_text[1..5], b"ext\0");
    }
    assert_eq!(game.subtitles.channels[3].text, "text");
    assert_eq!(game.subtitles.channels[3].countdown, 1);
    assert_eq!(game.scene.location, 46);
    assert_eq!(game.input.cursor, 0x54);
}

#[test]
fn board_checks_signed_frames_before_frame_eighteen_side_effect_and_escape() {
    let Some(mut game) = fixture(46) else { return };
    let mut state = State::new(Kind::BoardSuccess, &game).unwrap();
    state.start(&mut game);
    for _ in 0..4 {
        state.advance(&mut game);
        game.scene.frame[usize::try_from(state.object).unwrap()] =
            u16::try_from(state.threshold).unwrap();
    }
    assert_eq!(state.phase, 4);
    for frame in [0x8000, 0xFFFF] {
        game.scene.frame[1] = frame;
        assert_eq!(state.advance(&mut game), Action::Frame);
        assert_eq!(state.phase, 4);
        assert_eq!(game.scene.objects[46][15].drawn, 1);
    }
    game.scene.frame[1] = 18;
    assert_eq!(state.advance(&mut game), Action::Frame);
    assert_eq!(game.scene.objects[46][15].drawn, 0);
    assert_eq!(game.scene.objects[46][16].drawn, 1);
    game.scene.frame[16] = 9;
    assert_eq!(state.advance(&mut game), Action::Frame);
    assert_eq!(game.scene.frame[16], 9); // Repeated show of an already drawn object.
    game.scene.hide_object(16);
    state.advance(&mut game);
    assert_eq!(game.scene.frame[16], 0); // Side effect repeats before every key drain.
    assert!(!state.key(&mut game, 'a'));
    game.scene.objects[46][32].drawn = 2;
    game.scene.objects[46][33].drawn = 2;
    assert!(state.key(&mut game, '\u{1B}'));
    assert!(!state.active);
    assert!(
        game.scene.objects[46][..33]
            .iter()
            .all(|object| object.drawn == 0)
    );
    assert_eq!(game.scene.objects[46][33].drawn, 2);
    assert_eq!(game.clock.ticks, 1000);
    assert_eq!(state.advance(&mut game), Action::Finished);
}

#[test]
fn only_board_animation_accepts_escape_and_terminal_delay_zero_still_expires() {
    let Some(mut game) = fixture(46) else { return };
    for kind in [Kind::Room44, Kind::Finale] {
        let mut state = State::new(kind, &game).unwrap();
        assert!(!state.key(&mut game, '\u{1B}'));
        assert!(state.active);
    }
    let mut state = State::new(Kind::BoardSuccess, &game).unwrap();
    state.start(&mut game);
    game.clock.ticks = u32::MAX - 49;
    while state.phase < 21 {
        state.advance(&mut game);
        game.scene.frame[usize::try_from(state.object).unwrap()] =
            u16::try_from(state.threshold).unwrap();
    }
    assert_eq!(state.deadline, 0);
    game.clock.ticks = 0;
    assert_eq!(state.advance(&mut game), Action::Frame);
    game.clock.ticks = 1;
    assert_eq!(state.advance(&mut game), Action::Finished);
}

#[test]
fn room44_plays_real_frames_and_preserves_keys_until_return_room() {
    let Some(mut game) = fixture(13) else { return };
    game.flags[0x10] = 4;
    game.flags[0xA3] = 10;
    game.flags[0x9D] = 2;
    game.flags[0xDD] = 1;
    game.flags[0x80] = 4;
    loc13::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 44);
    assert_eq!(game.flags[0x9D], 2);
    game.queue_key('s');
    game.queue_key('\u{1B}');
    let mut observed = [false; 3];
    for _ in 0..2000 {
        if game.ending_kind().is_none() {
            break;
        }
        for (object, seen) in observed.iter_mut().enumerate() {
            if game.scene.objects[44][object].drawn == 1 && game.scene.frame[object] > 0 {
                *seen = true;
            }
        }
        assert_eq!(game.flags[2], 0, "unskippable loop must not drain keys");
        game.tick().unwrap();
    }
    assert_eq!(observed, [true; 3]);
    assert!(game.ending_kind().is_none());
    assert_eq!(game.flags[0x9D], 3);
    assert_eq!(game.scene.location, 19);
    assert!(game.is_blocked(), "return room owns its normal fades");
    assert_eq!(game.flags[2], 0);
    run_until(&mut game, |game| !game.is_blocked());
    // The office may start a dialogue during entry; end it so the
    // preserved sound key reaches its normal unlocked world branch.
    game.end_dialogue();
    run_until(&mut game, |game| game.flags[2] == 1);
}

#[test]
fn finale_runs_all_phases_then_both_pages_and_returns_directly_to_room21() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(13) else { return };
        game.actors.player_object_base = actor;
        game.actors.other_player_object_base = 0x24 - actor;
        game.flags[0x10] = 5;
        game.flags[0xDB] = 1;
        game.flags[0x25] = 1;
        game.room.deadlines[7] = 999;
        game.room.deadlines[5] = 999;
        game.room.blink_phase = 0;
        loc13::frame(&mut game).unwrap();
        game.queue_key('s');
        assert_eq!(game.scene.location, 48);
        assert_eq!(game.room.deadlines[7], 0);
        run_until(&mut game, |game| game.scene.objects[48][0x5B].drawn == 1);
        assert!(game.is_blocked(), "second explicit fade follows show(5B)");
        assert_eq!(game.flags[2], 0);
        run_until(&mut game, |game| game.scene.objects[48][0x5F].drawn == 1);
        assert_eq!(game.scene.objects[48][0x5B].drawn, 0);
        assert_eq!(game.scene.objects[48][0x5E].drawn, 1);
        assert_eq!(game.flags[2], 0);
        run_until(&mut game, |game| game.modal_page_index() == Some(5));
        assert_eq!(game.scene.location, 13);
        assert_eq!(game.flags[0x9E], 0);
        assert!(game.ending_kind().is_none());
        for object in [0x5B, 0x5C, 0x5D, 0x5E, 0x5F] {
            assert_eq!(game.scene.objects[48][object].drawn, 0);
        }
        assert_eq!(
            game.room.blink_phase, 0,
            "finale caller bypasses common timer tail"
        );
        game.queue_key('\u{1B}');
        run_until(&mut game, |game| game.modal_page_index() == Some(6));
        assert_eq!(
            game.flags[2], 0,
            "page loop drains sound key without acting on it"
        );
        assert_eq!(game.flags[0x9E], 0);
        game.queue_key('\u{1B}');
        run_until(&mut game, |game| game.scene.location == 21);
        assert!(game.modal_page_index().is_none());
        assert_eq!(game.flags[0x9E], 10);
        assert_eq!(game.room.blink_phase, 0);
        assert!(game.is_blocked());
    }
}

#[test]
fn board_escape_returns_before_any_global_frame_service() {
    let Some(mut game) = fixture(46) else { return };
    game.flags[0x10] = 0;
    game.scene.frame[32] = 9;
    game.scene.objects[46][32].drawn = 1;
    game.start_ending(Kind::BoardSuccess, Continuation::None)
        .unwrap();
    game.queue_help();
    game.queue_inventory();
    game.queue_key('s');
    game.queue_key('\u{1B}');
    // Zero physical time still executes CPU code up to its first wait.
    // Threshold0 advances to phase1, drains keys, and returns before 18590.
    game.advance_hardware(0, |_, _| {}).unwrap();
    assert!(game.ending_kind().is_none());
    assert_eq!(game.scene.location, 13);
    assert_eq!(game.flags[2], 0);
    assert!(
        game.scene.objects[46][..33]
            .iter()
            .all(|object| object.drawn == 0)
    );
    assert_eq!(game.clock.ticks, 1000);
    assert!(game.is_blocked());
    assert!(game.modal_page_index().is_none());
}

#[test]
fn room46_byte_gate_controls_every_cursor_and_keeps_existing_object_frame() {
    let Some(mut game) = fixture(46) else { return };
    for gate in 0..=u8::MAX {
        for (cursor, slot) in [(-1, -1), (0, 0), (5, 7), (6, 3), (84, -1)] {
            game.flags[0xD0] = gate;
            game.scene.objects[46][32].drawn = 0;
            game.scene.frame[32] = 9;
            game.subtitles.channels[0].color = 17;
            locations::dispatch(&mut game, cursor, slot).unwrap();
            assert_eq!(game.scene.objects[46][32].drawn, i16::from(gate != 0));
            assert_eq!(game.scene.frame[32], if gate == 0 { 9 } else { 0 });
            assert_eq!(game.subtitles.channels[0].color, 17);
        }
    }
    game.scene.objects[46][32].drawn = 2;
    game.scene.frame[32] = 17;
    loc46::handle(&mut game, -1, -1).unwrap();
    assert_eq!(
        (game.scene.objects[46][32].drawn, game.scene.frame[32]),
        (1, 17)
    );
    for room in [44, 48] {
        game.scene.location = room;
        for cursor in [-1, 0, 5, 6, 7, 84] {
            game.subtitles.channels[0].color = 17;
            locations::dispatch(&mut game, cursor, 3).unwrap();
            assert_eq!(game.subtitles.channels[0].color, 17);
        }
    }
}

#[test]
fn room46_entry_plays_the_exact_music_resource() {
    let Some(mut game) = fixture(46) else { return };
    assert_eq!(
        game.data.exe.data_disp_string(0x52498).unwrap(),
        "ZOFF13.XMI"
    );
    game.flags[2] = 2;
    game.flags[0xD0] = 1;
    loc46::handle(&mut game, -1, -1).unwrap();
    let song = XmiSong::parse(game.data.files_bytes("ZOFF13.XMI").unwrap()).unwrap();
    let mut expected_mixer = Mixer::new(22_050);
    let mut live = game.mixer.lock().unwrap();
    expected_mixer.fm_setup = live.fm_setup.clone();
    expected_mixer.play_xmi(song);
    let mut expected = vec![0.0; 44_100];
    let mut actual = vec![0.0; 44_100];
    expected_mixer.fill(&mut expected);
    live.fill(&mut actual);
    assert!(actual.iter().any(|sample| *sample != 0.0));
    assert_eq!(actual, expected, "complete first second of ZOFF13.XMI");
}

#[test]
fn room_entry_0x120ec_uses_transition_palette_for_every_nonzero_gate() {
    for room in [44, 46] {
        for gate in [0, 1, 2, 255] {
            let Some(mut game) = fixture(room) else {
                return;
            };
            let override_name = game.data.exe.data_disp_string(0x49960).unwrap();
            assert_eq!(override_name, "LOC01.PAL");
            let palette_name = if gate == 0 {
                game.scene.overlay.palettes[usize::try_from(room).unwrap()]
                    .1
                    .clone()
            } else {
                override_name
            };
            let expected: Vec<u8> = game.data.files_bytes(&palette_name).unwrap()[..768]
                .iter()
                .map(|value| value & 0x3F)
                .collect();
            game.flags[0xD0] = gate;
            game.enter_location(room).unwrap();
            run_until(&mut game, |game| !game.is_blocked());
            assert_eq!(game.presentation.palette.as_slice(), expected);
            assert_eq!(game.flags[0xD0], gate);
        }
    }
}

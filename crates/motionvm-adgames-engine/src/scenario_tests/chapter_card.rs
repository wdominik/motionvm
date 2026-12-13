//! The chapter cards, `0x3BC0C`, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::chapter_card::State;
use crate::data::GameData;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 48, true)
        .expect("original game fixture");
    game.boot.phase = Phase::Play;
    game.scene.location = 48;
    game.flags[0x10] = chapter;
    game.actors.player_object_base = actor;
    game.clock.ticks = 1000;
    Some(game)
}

fn drawn(game: &Game) -> Vec<i32> {
    (0x41..=0x5A)
        .filter(|&id| game.scene.object_drawn(id))
        .collect()
}

fn run_phases(chapter: u8, actor: i32, expected: &[&[i32]], intervals: &[u32]) -> Option<()> {
    let mut game = fixture(chapter, actor)?;
    let mut state = State::begin(&mut game);
    State::after_fade(&mut game).unwrap();
    for (phase, objects) in expected.iter().enumerate() {
        game.clock.ticks = state.deadline;
        let before = drawn(&game);
        state.step(&mut game);
        assert_eq!(drawn(&game), before, "deadline equality, phase {phase}");
        assert_eq!(usize::from(state.phase), phase);
        game.clock.ticks = game.clock.ticks.wrapping_add(1);
        state.step(&mut game);
        assert_eq!(drawn(&game), *objects, "chapter {chapter}, phase {phase}");
        if let Some(&interval) = intervals.get(phase) {
            assert!(state.active);
            assert_eq!(usize::from(state.phase), phase + 1);
            assert_eq!(state.deadline, game.clock.ticks.wrapping_add(interval));
        } else {
            assert!(!state.active);
            assert_eq!(usize::from(state.phase), phase);
            assert_eq!(state.deadline, 0);
        }
    }
    assert!(!state.active);
    State::finish(&mut game);
    assert_eq!(drawn(&game), if chapter == 4 { vec![0x4F] } else { vec![] });
    Some(())
}

#[test]
fn original_jump_tables_resources_and_location_48_types_match() {
    let Some(game) = fixture(2, 0) else { return };
    for (va, targets) in [
        (0x3BBA4, &[0x3BCC7, 0x3BCCE, 0x3BCD5, 0x3BCDC][..]),
        (0x3BBB4, &[0x3BD22, 0x3BE32, 0x3BED3, 0x3BFD3][..]),
        (
            0x3BBC4,
            &[0x3BD61, 0x3BD86, 0x3BDAF, 0x3BDD8, 0x3BDF5, 0x3BE10][..],
        ),
        (
            0x3BBDC,
            &[0x3BF12, 0x3BF37, 0x3BF52, 0x3BF80, 0x3BF9B, 0x3C134][..],
        ),
        (
            0x3BBF4,
            &[0x3C012, 0x3C047, 0x3C08F, 0x3C0D4, 0x3C0FF, 0x3C117][..],
        ),
    ] {
        let actual: Vec<_> = game
            .data
            .exe
            .va_slice(va, targets.len() * 4)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
            .collect();
        assert_eq!(actual, targets, "code table {va:#x}");
    }
    assert_eq!(
        game.data.exe.data_disp_string(0x52BB0).unwrap(),
        "LOC17.PAL"
    );
    crate::content_tests::assert_text(
        &(game.data.exe.data_disp_string(0x52BBC).unwrap()),
        0xA2BBC,
        18,
        0x84793D0A7C47AF23,
    );
    assert_eq!(game.data.files_bytes("LOC17.PAL").unwrap().len(), 768);
    for (id, typ) in (0x41..=0x5A).zip(854..=879) {
        assert_eq!(game.scene.objects[48][id].typ, typ);
    }
}

#[test]
fn entry_clears_exactly_one_hundred_drawn_words_and_preserves_other_state() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    for object in &mut game.scene.objects[48] {
        object.drawn = -7;
    }
    game.scene.frame.fill(9);
    game.subtitles.channels[1].text = "Existing original channel".into();
    game.subtitles.channels[1].countdown = 42;
    let flags = game.flags;
    let other_room = game.scene.objects[47];
    let state = State::begin(&mut game);
    assert_eq!(
        (state.phase, state.deadline, state.channel_ticks),
        (0, 1000, 1000)
    );
    assert!(state.active);
    assert!(
        game.scene.objects[48][..100]
            .iter()
            .all(|object| object.drawn == 0)
    );
    assert!(
        game.scene.objects[48][100..]
            .iter()
            .all(|object| object.drawn == -7)
    );
    assert!(game.scene.frame.iter().all(|&frame| frame == 9));
    assert_eq!(game.flags, flags);
    for (actual, old) in game.scene.objects[47].iter().zip(other_room) {
        assert_eq!((actual.typ, actual.drawn), (old.typ, old.drawn));
    }
    assert_eq!(game.subtitles.channels[1].text, "Existing original channel");
    assert_eq!(game.subtitles.channels[1].countdown, 42);
}

#[test]
fn fade_return_configures_channel_two_and_the_correct_title_only() {
    for (chapter, title) in [(2, 0x46), (3, 0x4B), (4, 0x51), (5, 0x5A)] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        let state = State::begin(&mut game);
        game.clock.ticks += 99;
        game.subtitles.channels[0].countdown = 777;
        State::after_fade(&mut game).unwrap();
        assert_eq!(drawn(&game), [title]);
        assert_eq!(game.scene.frame[usize::try_from(title).unwrap()], 0);
        let channel = &game.subtitles.channels[2];
        assert_eq!(
            (
                channel.color,
                channel.cardinal_outline,
                channel.diagonal_outline
            ),
            (0xE0, 0x99, 0x80)
        );
        assert_eq!(
            (channel.x, channel.y, channel.wrap, channel.centered),
            (0, 180, 319, 1)
        );
        assert_eq!((channel.seed, channel.countdown), (100, 100));
        crate::content_tests::assert_text(&(channel.text), 0xA2BBC, 18, 0x84793D0A7C47AF23);
        assert_eq!(game.subtitles.channels[0].countdown, 777);
        assert_eq!((state.deadline, state.channel_ticks), (1000, 1000));
    }
}

#[test]
fn chapter_two_preserves_the_one_tick_empty_transition_and_terminal_title() {
    let Some(()) = run_phases(
        2,
        0,
        &[
            &[0x41, 0x45, 0x46],
            &[0x42, 0x45, 0x46],
            &[0x43, 0x45, 0x46],
            &[0x45, 0x46],
            &[0x44, 0x45, 0x46],
            &[0x46],
        ],
        &[30, 30, 30, 1, 30],
    ) else {
        return;
    };
}

#[test]
fn chapter_three_uses_three_phases_and_skips_unused_sprite_variants() {
    let Some(()) = run_phases(3, 0, &[&[0x47, 0x4B], &[0x49, 0x4B], &[0x4B]], &[30, 30]) else {
        return;
    };
}

#[test]
fn chapter_four_leaves_object_4f_drawn_after_the_terminal_publication() {
    let Some(()) = run_phases(
        4,
        0,
        &[
            &[0x4D, 0x50, 0x51],
            &[0x4C, 0x4D, 0x50, 0x51],
            &[0x50, 0x51],
            &[0x4E, 0x50, 0x51],
            &[0x4F, 0x51],
            &[0x4F, 0x51],
        ],
        &[30; 5],
    ) else {
        return;
    };
}

#[test]
fn chapter_five_selects_each_protagonist_pose_and_hides_both_variants() {
    for (actor, poses) in [(0, [0x52, 0x53, 0x54]), (0x24, [0x55, 0x56, 0x57])] {
        let Some(()) = run_phases(
            5,
            actor,
            &[
                &[poses[0], 0x59, 0x5A],
                &[poses[1], 0x59, 0x5A],
                &[poses[2], 0x59, 0x5A],
                &[0x59, 0x5A],
                &[0x58, 0x59, 0x5A],
                &[0x5A],
            ],
            &[30; 5],
        ) else {
            return;
        };
        let Some(mut game) = fixture(5, actor) else {
            return;
        };
        let mut state = State::begin(&mut game);
        for (phase, variants) in [(1, [0x52, 0x55]), (2, [0x53, 0x56]), (3, [0x54, 0x57])] {
            for id in variants {
                game.scene.objects[48][usize::try_from(id).unwrap()].drawn = -9;
            }
            state.phase = phase;
            state.deadline = game.clock.ticks - 1;
            state.step(&mut game);
            for id in variants {
                assert_eq!(
                    game.scene.objects[48][usize::try_from(id).unwrap()].drawn,
                    0
                );
            }
        }
    }
}

#[test]
fn deadlines_use_signed_absolute_comparisons_and_preserve_disabled_zero() {
    for (deadline, ticks, expired) in [
        (0, 1000, false),
        (1000, 1000, false),
        (1000, 1001, true),
        (0x7FFF_FFFF, 0x8000_0000, false),
        (0xFFFF_FFFF, 0, true),
    ] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        let mut state = State::begin(&mut game);
        state.deadline = deadline;
        game.clock.ticks = ticks;
        state.step(&mut game);
        assert_eq!(state.phase, u8::from(expired));
        assert_eq!(
            state.deadline,
            if expired {
                ticks.wrapping_add(30)
            } else {
                deadline
            }
        );
    }
}

#[test]
fn unsupported_chapters_do_not_invent_completion_or_consume_the_deadline() {
    for chapter in [0, 1, 6, u8::MAX] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        let mut state = State::begin(&mut game);
        State::after_fade(&mut game).unwrap();
        game.clock.ticks += 1;
        state.step(&mut game);
        assert!(state.active);
        assert_eq!((state.phase, state.deadline), (0, 1000));
        assert!(drawn(&game).is_empty());
    }
}

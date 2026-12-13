//! Verifies Memory records and behavior against the shipped files and the disassembly.

use super::*;

const CENTERS: [(i32, i32); 9] = [
    (84, 64),
    (139, 62),
    (190, 50),
    (80, 109),
    (161, 112),
    (209, 101),
    (88, 155),
    (145, 158),
    (200, 147),
];

fn game(variant: u8, seed: u8) -> Option<Box<Memory>> {
    Some(Box::new(
        Memory::load(&motionvm_adgames_testutil::game_data()?, variant, seed).unwrap(),
    ))
}

fn input(door: usize) -> Input {
    let (mouse_x, mouse_y) = CENTERS[door];
    Input {
        mouse_x,
        mouse_y,
        buttons: 1,
        ..Input::default()
    }
}

fn advance(game: &mut Memory, now: &mut u32, input: Input) -> Option<u8> {
    *now += 1;
    game.frame(*now, input)
}

fn interactive() -> Option<Box<Memory>> {
    // Explicit unit-state fixture at the original question-input phase.
    let mut game = game(0, 0)?;
    game.phase = Phase::Running;
    game.fade_first = false;
    game.begin = false;
    game.visible_objects = 9;
    game.doors_closed = 9;
    game.door_states = [1; 9];
    game.question_active = true;
    game.old_question_time = 1999;
    game.old_animation_time = 1999;
    Some(game)
}

#[test]
fn shipped_data_and_two_shuffle_passes_preserve_identity_and_position_permutations() {
    let Some(game) = game(0, 0) else { return };
    assert_eq!(game.assets.sprites.len(), 108);
    assert_eq!(
        game.assets.initial,
        [0, 9, 0, 0, 0, 0, 0, 15, 0, 0, 8, 0, 0]
    );
    assert_eq!(game.assets.flags, [1, 0, 0, 0, 0, 1]);
    assert_eq!(
        game.assets.transfers[3],
        Transfer {
            doors: [0, 6],
            first: 3,
            count: 3
        }
    );
    let mut identities = game.objects.map(|object| object.identity);
    let mut doors = game.objects.map(|object| object.door);
    identities.sort();
    doors.sort();
    assert_eq!(identities, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(doors, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(
        game.objects.map(|o| [
            o.x,
            o.y,
            i32::try_from(o.identity).unwrap(),
            i32::try_from(o.door).unwrap()
        ]),
        [
            [130, 54, 8, 1],
            [75, 57, 5, 0],
            [135, 150, 4, 7],
            [152, 104, 0, 4],
            [182, 42, 1, 2],
            [71, 101, 7, 3],
            [200, 92, 3, 5],
            [191, 139, 6, 8],
            [78, 147, 2, 6],
        ]
    );
    assert_eq!(game.random_seed, 926_559_617);
    assert_eq!(game.state().question, Some(8));
}

#[test]
fn fade_publishes_seventeen_levels_after_four_waits_and_latches_escape() {
    let Some(mut game) = game(0, 0) else { return };
    game.frame(0, Input::default());
    let pixels = game.framebuffer.pixels;
    for tick in 1..=68 {
        let pressed = KeyState {
            escape: tick == 10,
            ..KeyState::default()
        };
        assert!(
            game.frame(
                tick,
                Input {
                    pressed,
                    ..Input::default()
                }
            )
            .is_none()
        );
        assert_eq!(game.framebuffer.pixels, pixels);
        let level = if tick < 4 {
            0
        } else {
            u16::try_from(tick / 4 - 1).unwrap()
        };
        for (&actual, &source) in game.palette.iter().zip(&game.assets.palette) {
            assert_eq!(u16::from(actual), (u16::from(source & 63) * level) >> 4);
        }
    }
    assert_eq!(game.old_time, 68);
    game.frame(69, Input::default());
    assert_eq!(game.state().phase, MemoryPhase::FadeOut);
    for tick in 70..133 {
        assert!(game.frame(tick, Input::default()).is_none());
    }
    assert_eq!(game.frame(133, Input::default()), Some(2));
    assert!(game.palette.iter().all(|&value| value == 0));
}

#[test]
fn click_boundaries_chords_and_held_buttons_do_not_answer() {
    for (x, y, buttons, previous) in [
        (72, 64, 1, 0),
        (96, 64, 1, 0),
        (84, 54, 1, 0),
        (84, 74, 1, 0),
        (0, 0, 1, 0),
        (84, 64, 3, 0),
        (84, 64, 1, 1),
        (84, 64, 1, 2),
    ] {
        let Some(mut game) = interactive() else {
            return;
        };
        game.previous_buttons = previous;
        game.frame(
            2000,
            Input {
                mouse_x: x,
                mouse_y: y,
                buttons,
                ..Input::default()
            },
        );
        assert_eq!(game.remaining_questions, 9);
        assert_eq!(game.wrong_answers, 0);
        assert_eq!(game.answer, 0);
    }
}

#[test]
fn timeout_uses_strict_signed_delta_and_does_not_remove_a_question() {
    let Some(mut game) = interactive() else {
        return;
    };
    game.old_question_time = 1000;
    game.old_animation_time = 1575;
    game.frame(1576, Input::default());
    assert_eq!(game.wrong_answers, 0);
    game.frame(1577, Input::default());
    assert_eq!(game.wrong_answers, 1);
    assert_eq!(game.answer, 2);
    assert_eq!(game.remaining_questions, 9);
    assert_eq!(game.question_time, 0);
    assert_eq!(game.old_question_time, 1577);
    assert_eq!(elapsed(0x8000_0000, 0), i32::MIN);
    assert_eq!(elapsed(4, u32::MAX - 3), 8);
}

#[test]
fn correct_answer_removes_the_selected_pool_entry_and_preserves_response_clock() {
    let Some(mut game) = interactive() else {
        return;
    };
    let old_question = game.questions[game.question_index];
    let old_last = game.questions[8];
    let old_index = game.question_index;
    let door = game
        .objects
        .iter()
        .find(|object| object.identity == old_question)
        .unwrap()
        .door;
    game.frame(2000, input(door));
    assert_eq!(game.remaining_questions, 8);
    assert_eq!(game.questions[old_index], old_last);
    assert_eq!(game.door_states[door], 0);
    assert_eq!(game.answer, 1);
    assert_eq!(game.old_animation_time, 1999);
    assert_eq!(game.wrong_answers, 0);
    assert!(!game.question_active);
    for tick in 2001..2074 {
        game.frame(tick, input(door));
    }
    assert_eq!(
        game.remaining_questions, 8,
        "a held button must not repeat after response animation"
    );
}

#[test]
fn transfer_compaction_keeps_only_live_door_pairs_in_original_order() {
    let Some(mut game) = interactive() else {
        return;
    };
    game.door_states[0] = 0;
    game.door_states[8] = 0;
    let expected: Vec<_> = game
        .transfers
        .iter()
        .copied()
        .filter(|t| !t.doors.contains(&0) && !t.doors.contains(&8))
        .collect();
    game.eliminate_transfers();
    assert_eq!(&game.transfers[..game.eligible_transfers], expected);
    assert_eq!(game.eligible_transfers, 9);
}

#[test]
fn every_transfer_finishes_with_the_source_forward_then_reverse_states() {
    for selected in 0..14 {
        let Some(mut game) = interactive() else {
            return;
        };
        game.selected_transfer = selected;
        game.swap_forward = true;
        let count = game.transfers[selected].count;
        for _ in 0..count * 4 {
            game.advance_transfer();
        }
        assert!(!game.swap_forward);
        assert!(game.swap_backward);
        assert_eq!((game.swap_segment, game.swap_frame), (count, 4));
        for _ in 0..count * 4 {
            game.draw_transfer();
            assert!(game.fault().is_none());
            game.advance_transfer();
        }
        assert!(!game.swap_forward && !game.swap_backward);
        assert_eq!((game.swap_segment, game.swap_frame), (0, 0));
    }
}

#[test]
fn complete_legal_answers_win_both_original_variants_with_raw_result_one() {
    for variant in [0, 1] {
        let Some(mut game) = game(variant, 79) else {
            return;
        };
        let mut now = 0;
        let mut clicks = 0;
        let mut swaps = 0;
        let mut previous_swap = false;
        let mut result = None;
        while result.is_none() && now < 10_000 {
            let state = game.state();
            let can_answer = state.phase == MemoryPhase::Running
                && state.question_active
                && state.answer == 0
                && !state.swap_forward
                && !state.swap_backward
                && game.previous_buttons == 0
                && state.question_time > 0;
            let event = if can_answer {
                if let Some(question) = state.question {
                    clicks += 1;
                    let door = state
                        .objects
                        .iter()
                        .find(|object| object.identity == question)
                        .unwrap()
                        .door;
                    input(door)
                } else {
                    Input::default()
                }
            } else {
                Input::default()
            };
            result = advance(&mut game, &mut now, event);
            assert!(game.fault().is_none());
            if game.swap_forward && !previous_swap {
                swaps += 1;
            }
            previous_swap = game.swap_forward;
        }
        assert_eq!(
            result,
            Some(1),
            "variant {variant}, state {:?}",
            game.state()
        );
        assert_eq!(clicks, 9);
        assert_eq!(game.wrong_answers, 0);
        assert_eq!(game.remaining_questions, 0);
        assert_eq!(game.door_states, [0; 9]);
        if variant == 0 {
            assert_eq!(swaps, 0);
        } else {
            assert!(swaps > 0);
        }
    }
}

#[test]
fn three_unanswered_questions_return_zero_after_feedback_wait_and_fade() {
    let Some(mut game) = game(0, 1) else { return };
    let mut now = 0;
    let mut result = None;
    while result.is_none() && now < 10_000 {
        result = advance(&mut game, &mut now, Input::default());
        assert!(game.fault().is_none());
    }
    assert_eq!(result, Some(0));
    assert_eq!(game.wrong_answers, 3);
    assert_eq!(game.remaining_questions, 9);
    assert!(game.palette.iter().all(|&value| value == 0));
}

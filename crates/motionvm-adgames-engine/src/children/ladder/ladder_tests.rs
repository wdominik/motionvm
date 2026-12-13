//! Verifies Ladder records and behavior against the shipped files and the disassembly.

use super::*;

fn game() -> Option<Box<Ladder>> {
    Some(Box::new(
        Ladder::load(&motionvm_adgames_testutil::game_data()?).unwrap(),
    ))
}

fn frame(game: &mut Ladder, now: &mut u32, input: Input) -> Option<u8> {
    *now += 1;
    game.frame(*now, input)
}

fn ready() -> Option<(Box<Ladder>, u32)> {
    let mut game = game()?;
    let mut now = 0;
    while game.state().begin || game.state().phase != LadderPhase::Running {
        assert!(frame(&mut game, &mut now, Input::default()).is_none());
        assert!(now < 500);
    }
    Some((game, now))
}

fn insertion(direction: u8, index: i32) -> Input {
    let (mouse_x, mouse_y) = match direction {
        1 => (171 + index * 12, 94),
        2 => (280, 34 + index * 12),
        4 => (171 + index * 12, 20),
        8 => (158, 34 + index * 12),
        _ => panic!("invalid test direction"),
    };
    Input {
        mouse_x,
        mouse_y,
        buttons: 1,
        ..Input::default()
    }
}

#[test]
fn shipped_resources_keep_original_board_tables_and_signed_unlimited_steps() {
    let Some(game) = game() else { return };
    assert_eq!(game.assets.steps, [-1; 5]);
    assert_eq!(game.assets.cursors, [5; 5]);
    assert_eq!(
        &game.assets.boards[0][..9],
        &[15, 12, 15, 14, 15, 6, 15, 11, 15]
    );
    assert_eq!(
        game.assets.rotations,
        [0, 8, 1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15]
    );
    assert_eq!(game.assets.animations[4], [46, 47, 48, 47]);
    assert_eq!(game.assets.random_seed, 1);
    assert_eq!(game.assets.sprites.len(), 49);
    assert_eq!(game.state().phase, LadderPhase::Running);
    assert!(game.palette().iter().all(|&value| value == 0));
}

#[test]
fn fade_keeps_the_published_image_and_waits_four_retraces_per_level() {
    let Some(mut game) = game() else { return };
    assert!(game.frame(0, Input::default()).is_none());
    let published = game.framebuffer().pixels;
    assert_eq!(game.state().phase, LadderPhase::FadeIn);
    for step in 1..=68 {
        game.frame(step, Input::default());
        assert_eq!(game.framebuffer().pixels, published);
        let level = if step < 4 {
            0
        } else {
            u16::try_from(step / 4 - 1).unwrap()
        };
        for (&actual, &source) in game.palette().iter().zip(&game.assets.palette) {
            assert_eq!(u16::from(actual), ((u16::from(source) & 63) * level) >> 4);
        }
    }
    assert_eq!(game.state().phase, LadderPhase::Running);
    assert_eq!(game.old_time, 68);
    assert!(game.state().begin);
}

#[test]
fn released_escape_make_survives_fade_but_released_space_is_not_buffered() {
    let Some(mut game) = game() else { return };
    let mut now = 0;
    game.frame(now, Input::default());
    frame(
        &mut game,
        &mut now,
        Input {
            pressed: KeyState {
                escape: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    while game.state().phase == LadderPhase::FadeIn {
        frame(&mut game, &mut now, Input::default());
    }
    frame(&mut game, &mut now, Input::default());
    assert_eq!(game.state().phase, LadderPhase::FadeOut);
    let frozen = game.framebuffer().pixels;
    for _ in 0..63 {
        assert!(frame(&mut game, &mut now, Input::default()).is_none());
        assert_eq!(game.framebuffer().pixels, frozen);
    }
    assert_eq!(frame(&mut game, &mut now, Input::default()), Some(2));
    assert!(game.palette().iter().all(|&value| value == 0));

    let Some((mut game, mut now)) = ready() else {
        return;
    };
    frame(
        &mut game,
        &mut now,
        Input {
            pressed: KeyState {
                space: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    assert_eq!(game.state().cursor, 5);
}

#[test]
fn held_rotation_latches_once_and_requires_release() {
    let Some((mut game, mut now)) = ready() else {
        return;
    };
    let held = Input {
        held: KeyState {
            space: true,
            ..KeyState::default()
        },
        ..Input::default()
    };
    for _ in 0..20 {
        frame(&mut game, &mut now, held);
    }
    assert_eq!(game.state().cursor, 10);
    frame(&mut game, &mut now, Input::default());
    frame(&mut game, &mut now, held);
    assert_eq!(game.state().cursor, 5);
    frame(
        &mut game,
        &mut now,
        Input {
            buttons: 3,
            ..Input::default()
        },
    );
    assert_eq!(game.state().cursor, 5);
    frame(
        &mut game,
        &mut now,
        Input {
            buttons: 2,
            ..Input::default()
        },
    );
    assert_eq!(game.state().cursor, 10);
}

#[test]
fn insertion_has_three_offset_frames_then_exchanges_the_spare() {
    let Some((mut game, mut now)) = ready() else {
        return;
    };
    let original = game.state().board;
    let input = insertion(2, 1);
    for offset in [-4, -8, -12] {
        frame(&mut game, &mut now, input);
        assert_eq!(game.state().board, original);
        assert_eq!(game.state().horizontal_offset, offset);
        assert_eq!(game.state().steps_made, 1);
        assert_eq!(game.state().remaining_steps, -2);
    }
    frame(&mut game, &mut now, input);
    assert_eq!(game.state().horizontal_offset, 0);
    assert_eq!(game.state().scroll_direction, 0);
    assert_eq!(game.state().cursor, 9);
    assert_eq!(&game.state().board[9..18], &[11, 14, 7, 3, 5, 6, 12, 13, 5]);
    assert!(!game.state().path_found);
}

#[test]
fn interior_even_boundary_and_chord_inputs_do_not_insert() {
    for input in [
        Input {
            mouse_x: 200,
            mouse_y: 140,
            buttons: 1,
            ..Input::default()
        },
        Input {
            mouse_x: 152,
            mouse_y: 46,
            buttons: 1,
            ..Input::default()
        },
        Input {
            mouse_x: 183,
            mouse_y: 16,
            buttons: 1,
            ..Input::default()
        },
        Input {
            mouse_x: 195,
            mouse_y: 20,
            buttons: 1,
            ..Input::default()
        },
        Input {
            mouse_x: 280,
            mouse_y: 46,
            buttons: 3,
            ..Input::default()
        },
    ] {
        let Some((mut game, mut now)) = ready() else {
            return;
        };
        let board = game.state().board;
        frame(&mut game, &mut now, input);
        assert_eq!(game.state().board, board);
        assert_eq!(game.state().steps_made, 0);
        assert_eq!(game.state().scroll_direction, 0);
    }
    let Some(mut game) = game() else { return };
    game.frame(0, insertion(2, 1));
    assert_eq!(game.state().steps_made, 0);
}

#[test]
fn held_restart_restores_level_without_restarting_palette_fade() {
    let Some((mut game, mut now)) = ready() else {
        return;
    };
    for _ in 0..4 {
        frame(&mut game, &mut now, insertion(2, 1));
    }
    assert_eq!(game.state().steps_made, 1);
    let palette = *game.palette();
    frame(
        &mut game,
        &mut now,
        Input {
            held: KeyState {
                restart: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    assert_eq!(game.state().board, game.assets.boards[0]);
    assert_eq!(game.state().cursor, 5);
    assert_eq!(game.state().steps_made, 0);
    assert!(game.state().begin);
    assert_eq!(game.state().phase, LadderPhase::Running);
    assert_eq!(*game.palette(), palette);
}

#[test]
fn legal_inputs_solve_all_five_shipping_levels_before_raw_success_result() {
    // Legal moves that solve each level, played as input rather than forcing
    // the result; the original under DOSBox is solved by the same moves.
    let solutions: &[&[(u8, u8, i32)]] = &[
        &[(0, 2, 1), (1, 4, 7)],
        &[(1, 1, 5), (3, 1, 7), (0, 4, 1)],
        &[(0, 8, 1), (0, 1, 5)],
        &[(1, 4, 1), (3, 1, 7), (1, 2, 3), (1, 2, 3), (1, 1, 3)],
        &[(1, 1, 7), (1, 8, 3), (1, 8, 3), (1, 4, 1), (1, 1, 3)],
    ];
    let Some((mut game, mut now)) = ready() else {
        return;
    };
    for (level, moves) in solutions.iter().enumerate() {
        assert_eq!(game.state().level, level);
        assert!(!game.state().begin);
        for (index, &(rotations, direction, slot)) in moves.iter().enumerate() {
            for _ in 0..rotations {
                frame(
                    &mut game,
                    &mut now,
                    Input {
                        buttons: 2,
                        ..Input::default()
                    },
                );
                frame(&mut game, &mut now, Input::default());
            }
            for _ in 0..4 {
                frame(&mut game, &mut now, insertion(direction, slot));
            }
            frame(&mut game, &mut now, Input::default());
            assert_eq!(game.state().steps_made, i32::try_from(index).unwrap() + 1);
            let solved = index + 1 == moves.len();
            assert_eq!(game.state().path_found || game.state().exit_pending, solved);
        }
        assert_eq!(game.state().animation, level + 1);
        if level < 4 {
            let start = now;
            while game.state().level == level || game.state().begin {
                assert!(frame(&mut game, &mut now, Input::default()).is_none());
                assert!(now - start < 700);
            }
            assert_eq!(game.state().board, game.assets.boards[level + 1]);
        }
    }
    assert!(game.state().exit_pending);
    assert!(!game.state().path_found);
    let start = now;
    loop {
        if let Some(result) = frame(&mut game, &mut now, Input::default()) {
            assert_eq!(result, 0);
            break;
        }
        assert!(now - start < 700);
    }
    assert_eq!(game.state().phase, LadderPhase::Finished(0));
    assert!(game.palette().iter().all(|&value| value == 0));
}

#[test]
fn rapid_invalid_second_click_reports_original_out_of_bounds_without_result() {
    let Some((mut game, mut now)) = ready() else {
        return;
    };
    frame(&mut game, &mut now, insertion(2, 1));
    frame(&mut game, &mut now, Input::default());
    frame(
        &mut game,
        &mut now,
        Input {
            mouse_x: 200,
            mouse_y: 190,
            buttons: 1,
            ..Input::default()
        },
    );
    assert!(frame(&mut game, &mut now, Input::default()).is_none());
    assert_eq!(game.state().phase, LadderPhase::InvalidMemoryAccess);
    assert!(game.fault().is_some());
    assert!(frame(&mut game, &mut now, Input::default()).is_none());
}

#[test]
fn an_exchange_outside_the_board_stops_the_game_instead_of_freezing_it() {
    let Some((mut game, mut now)) = ready() else {
        return;
    };
    frame(&mut game, &mut now, insertion(2, 1));
    frame(&mut game, &mut now, Input::default());
    frame(
        &mut game,
        &mut now,
        Input {
            mouse_x: 200,
            mouse_y: 190,
            buttons: 1,
            ..Input::default()
        },
    );
    let mut session = crate::children::session::Session::Ladder(game);
    let error = (0..4)
        .find_map(|tick| session.frame(now + tick, Default::default()).err())
        .expect("the child's fault reaches the game");
    assert!(error.to_string().contains("outside the original board"));
}

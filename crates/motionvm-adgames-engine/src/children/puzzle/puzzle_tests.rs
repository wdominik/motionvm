//! Verifies Puzzle behavior and tables against SUB2/PUZZLE.EXE.

use super::*;
use crate::data::le::load_le;
use motionvm_adgames_testutil::game_data;

fn fixture(board: Option<&[u8]>) -> Option<Box<Puzzle>> {
    Some(Box::new(
        Puzzle::load(&game_data()?, true, 0, board).expect("original SUB2 files"),
    ))
}

fn ready(board: Option<&[u8]>) -> Option<Box<Puzzle>> {
    let mut game = fixture(board)?;
    game.frame(0, Input::default());
    for tick in 1..=68 {
        game.frame(tick, Input::default());
    }
    assert_eq!(game.state().phase, PuzzlePhase::Running);
    Some(game)
}

fn at(index: u8, buttons: u16) -> Input {
    Input {
        mouse_x: 58 + i32::from(index % 4) * 40,
        mouse_y: 39 + i32::from(index / 4) * 40,
        buttons,
        ..Input::default()
    }
}

fn finish_move(game: &mut Puzzle, cell: u8, ticks: u32) {
    game.frame(ticks, at(cell, 1));
    assert!(game.animation);
    for _ in 0..8 {
        game.frame(ticks, at(cell, 0));
    }
    assert!(!game.animation);
}

#[test]
fn all_bios_seed_bytes_select_the_shipped_table_range() {
    for value in 0..=255 {
        let state = u64::from(value) * 0x41C6_4E6D;
        let expected = ((((state + 0x3039) & 0xffff_ffff) >> 16) & 0x7fff) % 5;
        assert_eq!(initial_level(value), i32::try_from(expected).unwrap());
    }
    assert_eq!(initial_level(0), 0);
}

#[test]
fn original_entry_results_timer_tables_and_all_sprites_are_verified() {
    let Some(root) = game_data() else { return };
    let Some(game) = fixture(None) else { return };
    let exe = load_le(&root.join("SUB2/PUZZLE.EXE")).unwrap();
    assert_eq!(
        exe.va_slice(0x13B16, 5).unwrap(),
        [0xe8, 0xcd, 0xd7, 0xff, 0xff]
    );
    for (address, value) in [
        (0x11314, 3),
        (0x113C7, 10),
        (0x113F4, 11),
        (0x11431, 12),
        (0x1179D, 1),
        (0x11818, 2),
    ] {
        assert_eq!(exe.va_slice(address, 5).unwrap(), [0xb8, value, 0, 0, 0]);
    }
    assert_eq!(
        exe.va_slice(0x11951, 6).unwrap(),
        [0x30, 0xc0, 0xee, 0xb0, 0x40, 0xee]
    );
    assert_eq!(game.assets.sprites.len(), 18);
    for (index, sprite) in game.assets.sprites.iter().enumerate() {
        let image = sprite.image();
        let expected = match index {
            0..=15 => (40, 40),
            16 => (22, 22),
            17 => (320, 200),
            _ => unreachable!(),
        };
        assert_eq!((image.header.width, image.header.height), expected);
        assert_eq!(
            image.pixels.len(),
            usize::from(image.header.width) * usize::from(image.header.height)
        );
    }
    assert_eq!(
        game.board,
        [1, 0, 13, 7, 5, 15, 9, 2, 12, 11, 14, 3, 6, 4, 8, 10]
    );
    assert_eq!(game.blank, [1, 1]);
    assert_eq!(
        game.board,
        std::fs::read(root.join("SUB2/OLD.PUZ")).unwrap().as_slice()
    );
    assert!(game.palette.iter().all(|&value| value == 0));
}

#[test]
fn resume_short_reads_extra_bytes_and_duplicate_blank_scan_match_source() {
    let Some(root) = game_data() else { return };
    let Some(game) = fixture(Some(&[15, 15, 2, 3, 15])) else {
        return;
    };
    assert_eq!(&game.board[..5], &[15, 15, 2, 3, 15]);
    assert_eq!(&game.board[5..], &[0; 11]);
    assert_eq!(game.blank, [1, 0]); // Column-first scan, unlike row-first Init_.
    let bytes = [0u8; 20];
    let Some(long_board) = fixture(Some(&bytes)) else {
        return;
    };
    assert_eq!(long_board.board, [0; 16]);
    let Some(empty_board) = fixture(Some(&[])) else {
        return;
    };
    assert_eq!(empty_board.blank, [0; 2]);
    let Some(default_board) = fixture(None) else {
        return;
    };
    assert_eq!(
        Puzzle::load(&root, false, 0, Some(&bytes)).unwrap().board,
        default_board.board
    );
    assert!(Puzzle::load(&root, true, 0, Some(&[18])).is_err());
    let Some(extra_tiles) = fixture(Some(&[16, 17])) else {
        return;
    };
    assert_eq!(extra_tiles.board[..2], [16, 17]);
}

#[test]
fn every_shipped_board_completes_through_real_animated_mouse_moves() {
    let Some(root) = game_data() else { return };
    let assets = Assets::load(&root).unwrap();
    let routes: [&[u8]; 5] = [
        include_bytes!("solutions/solution-0.moves"),
        include_bytes!("solutions/solution-1.moves"),
        include_bytes!("solutions/solution-2.moves"),
        include_bytes!("solutions/solution-3.moves"),
        include_bytes!("solutions/solution-4.moves"),
    ];
    for (board, route) in assets.boards.iter().zip(routes) {
        let Some(mut game) = ready(Some(board)) else {
            return;
        };
        for (index, &cell) in route.iter().enumerate() {
            let previous = game.board;
            finish_move(&mut game, cell, 100 + u32::try_from(index).unwrap());
            assert_ne!(game.board, previous);
        }
        assert_eq!(
            game.board,
            std::array::from_fn(|index| u8::try_from(index).unwrap())
        );
        assert!(game.solved);
        assert_eq!(game.state().phase, PuzzlePhase::ResultDelay);
        assert_eq!(game.take_saved_board(), None);
    }
}

#[test]
fn animation_draw_precedes_offset_increment_and_commit() {
    let Some(mut game) = ready(None) else { return };
    let original = game.board;
    let cursor = at(1, 0);
    game.frame(100, cursor);
    let before = game.framebuffer.pixels;
    game.frame(100, at(1, 1));
    assert_eq!(game.offset, [0, 5]);
    assert_eq!(game.framebuffer.pixels, before);
    for step in 2..=8 {
        game.frame(100, cursor);
        assert_eq!(game.offset, [0, step * 5]);
        assert_eq!(game.board, original);
        assert!(game.animation);
    }
    game.frame(100, cursor);
    assert!(!game.animation);
    assert_eq!(game.blank, [1, 0]);
    assert_eq!((game.board[1], game.board[5]), (15, 0));
}

#[test]
fn click_on_commit_frame_can_begin_the_next_move() {
    let Some(mut game) = ready(None) else { return };
    game.frame(100, at(1, 1));
    for _ in 0..7 {
        game.frame(100, at(1, 0));
    }
    assert_eq!(game.offset, [0, 40]);
    game.frame(100, at(0, 1));
    assert_eq!(game.blank, [1, 0]);
    assert_eq!(game.clicked, [0, 0]);
    assert_eq!(game.offset, [5, 0]);
    assert!(game.animation);
}

#[test]
fn truncated_division_accepts_cell_zero_outside_the_board_visual_bounds() {
    let mut board: [u8; 16] = std::array::from_fn(|index| u8::try_from(index).unwrap());
    board.swap(1, 15);
    let Some(mut game) = ready(Some(&board)) else {
        return;
    };
    game.frame(
        100,
        Input {
            mouse_x: 0,
            mouse_y: 0,
            buttons: 1,
            ..Input::default()
        },
    );
    assert_eq!(game.clicked, [0, 0]);
    assert_eq!(game.delta, [1, 0]);
    assert!(game.animation);
}

#[test]
fn rejected_clicks_write_deltas_and_advance_offsets_without_moving_tiles() {
    let Some(mut game) = ready(None) else { return };
    let original = game.board;
    game.frame(
        100,
        Input {
            mouse_x: 198,
            mouse_y: 179,
            buttons: 1,
            ..Input::default()
        },
    );
    assert_eq!(game.clicked, [4, 4]);
    assert_eq!(game.delta, [-3, -3]);
    assert_eq!(game.offset, [-5, -5]);
    assert!(!game.animation);
    for _ in 0..12 {
        game.frame(100, Input::default());
    }
    assert_eq!(game.offset, [-40, -40]);
    assert_eq!(game.board, original);
    game.frame(100, at(0, 1)); // Diagonal from blank (1,1).
    assert!(!game.animation);
    assert_eq!(game.delta, [1, 1]);
    game.frame(100, at(5, 0));
    game.frame(100, at(5, 1)); // Clicking the blank resets both offsets through delta zero.
    assert_eq!(game.offset, [0, 0]);
    assert!(!game.animation);
}

#[test]
fn exact_button_word_and_previous_low_byte_control_retriggering() {
    let Some(mut game) = ready(None) else { return };
    game.frame(100, at(1, 3));
    assert!(!game.animation);
    game.frame(100, at(1, 1));
    assert!(!game.animation);
    game.frame(100, at(1, 0x100));
    assert_eq!(game.previous_buttons, 0);
    game.frame(100, at(1, 1));
    assert!(game.animation);
    game.frame(100, at(0, 0));
    game.frame(100, at(0, 1));
    assert_eq!(game.clicked, [1, 0]); // Active animation rejects a new click.
    assert_eq!(game.previous_buttons, 1);
}

#[test]
fn cancel_saves_before_pending_commit_and_before_fade_completion() {
    let Some(mut game) = ready(None) else { return };
    let original = game.board;
    game.frame(100, at(1, 1));
    for _ in 0..7 {
        game.frame(100, at(1, 0));
    }
    assert_eq!(game.offset, [0, 40]);
    game.frame(
        100,
        Input {
            pressed: KeyState {
                escape: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    assert_eq!(game.board, original);
    assert_eq!(game.take_saved_board(), Some(original));
    assert_eq!(game.take_saved_board(), None);
    assert_eq!(game.state().phase, PuzzlePhase::FadeOut(2));
    for _ in 0..63 {
        assert_eq!(game.frame(100, Input::default()), None);
    }
    assert_eq!(game.frame(100, Input::default()), Some(2));
    assert_eq!(game.frame(100, Input::default()), Some(2));
    assert!(game.palette.iter().all(|&value| value == 0));
}

#[test]
fn cancel_preserves_committed_board_and_latched_alt_x() {
    let Some(mut game) = ready(None) else { return };
    finish_move(&mut game, 1, 100);
    let moved = game.board;
    game.frame(
        100,
        Input {
            held: KeyState {
                alt: true,
                x: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    assert_eq!(game.state().phase, PuzzlePhase::Running);
    game.frame(100, Input::default());
    assert_eq!(game.take_saved_board(), Some(moved));
    assert_eq!(game.state().phase, PuzzlePhase::FadeOut(2));
}

#[test]
fn loaded_solved_board_waits_for_a_real_commit_and_winning_click_order_is_preserved() {
    let sorted: [u8; 16] = std::array::from_fn(|index| u8::try_from(index).unwrap());
    let Some(mut game) = ready(Some(&sorted)) else {
        return;
    };
    for _ in 0..100 {
        game.frame(1_000_000, Input::default());
    }
    assert!(!game.solved);
    assert_eq!(game.state().phase, PuzzlePhase::Running);
    finish_move(&mut game, 14, 100);
    game.frame(100, at(15, 1));
    for _ in 0..7 {
        game.frame(100, at(15, 0));
    }
    game.frame(100, at(11, 1)); // Commit winning move, then start another before solved check.
    assert_eq!(game.board, sorted);
    assert!(game.animation);
    assert_eq!(game.clicked, [3, 2]);
    assert_eq!(game.offset, [0, 5]);
    assert!(game.solved);
    assert_eq!(game.state().phase, PuzzlePhase::ResultDelay);
}

#[test]
fn solved_delay_uses_signed_wrapping_ticks_and_exact_216_boundary() {
    let mut board: [u8; 16] = std::array::from_fn(|index| u8::try_from(index).unwrap());
    board.swap(14, 15);
    let Some(mut game) = ready(Some(&board)) else {
        return;
    };
    let start = u32::MAX - 100;
    finish_move(&mut game, 15, start);
    game.frame(start.wrapping_sub(1), Input::default());
    assert_eq!(game.elapsed, -1);
    assert_eq!(game.state().phase, PuzzlePhase::ResultDelay);
    game.frame(start.wrapping_add(215), Input::default());
    assert_eq!(game.state().phase, PuzzlePhase::ResultDelay);
    game.frame(start.wrapping_add(216), Input::default());
    assert_eq!(game.state().phase, PuzzlePhase::FadeOut(1));
    for _ in 0..63 {
        assert_eq!(game.frame(0, Input::default()), None);
    }
    assert_eq!(game.frame(0, Input::default()), Some(1));
    assert_eq!(game.take_saved_board(), None);
}

#[test]
fn fade_levels_wait_four_retraces_and_preserve_irq_key_events() {
    let Some(mut game) = fixture(None) else {
        return;
    };
    game.frame(0, Input::default());
    for level in 0..=16u8 {
        let previous = game.palette;
        for wait in 0..4 {
            let input = if level == 7 && wait == 0 {
                Input {
                    pressed: KeyState {
                        escape: true,
                        ..KeyState::default()
                    },
                    ..Input::default()
                }
            } else {
                Input::default()
            };
            game.frame(900, input);
            if wait < 3 {
                assert_eq!(game.palette, previous);
            }
        }
        assert_eq!(
            game.palette,
            std::array::from_fn(|index| u8::try_from(
                (u16::from(game.assets.palette[index] & 63) * u16::from(level)) >> 4
            )
            .unwrap())
        );
    }
    assert_eq!(game.timer_origin, 900);
    assert_eq!(game.state().phase, PuzzlePhase::Running);
    game.frame(900, Input::default());
    assert_eq!(game.state().phase, PuzzlePhase::FadeOut(2));
}

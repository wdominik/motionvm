//! Verifies Mastermind behavior and tables against SUB7/MMIND.EXE.

use super::*;
use crate::data::le::load_le;
use motionvm_adgames_testutil::game_data;

fn fixture() -> Option<Box<Mastermind>> {
    Some(Box::new(
        Mastermind::load(&game_data()?, 118).expect("original SUB7 files"),
    ))
}

#[test]
fn observed_bios_seeds_produce_the_original_live_secret_vectors() {
    let pool = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    // Read-only live DOSBox state, independently inverted from four RNG draws.
    assert_eq!(secret(pool, 81), [5, 3, 4, 1]);
    assert_eq!(secret(pool, 248), [4, 8, 2, 6]);
    for bios_tick_low in 0..=255 {
        let values = secret(pool, bios_tick_low);
        assert!(values.iter().all(|value| (0..=9).contains(value)));
        let mut distinct = values;
        distinct.sort_unstable();
        assert!(distinct.array_windows::<2>().all(|pair| pair[0] != pair[1]));
    }
}

fn ready() -> Option<Box<Mastermind>> {
    let mut game = fixture()?;
    game.frame(0, Input::default());
    for tick in 1..=68 {
        game.frame(tick, Input::default());
    }
    assert_eq!(game.state().phase, MastermindPhase::Running);
    Some(game)
}

fn click(game: &mut Mastermind, ticks: u32, x: i32, y: i32) {
    let input = Input {
        mouse_x: x,
        mouse_y: y,
        ..Input::default()
    };
    game.frame(ticks, input);
    game.frame(
        ticks + 1,
        Input {
            buttons: 1,
            ..input
        },
    );
    game.frame(ticks + 2, input);
}

#[test]
fn original_entry_timer_returns_assets_and_seeded_secret_are_verified() {
    let Some(root) = game_data() else { return };
    let Some(game) = fixture() else { return };
    let exe = load_le(&root.join("SUB7/MMIND.EXE")).unwrap();
    assert_eq!(
        exe.va_slice(0x135EF, 5).unwrap(),
        [0xE8, 0xB8, 0xDF, 0xFF, 0xFF]
    );
    for (address, result) in [
        (0x11BC2, 1),
        (0x117FB, 2),
        (0x11C08, 3),
        (0x11C9D, 4),
        (0x115E0, 10),
        (0x1160C, 11),
        (0x1164A, 12),
    ] {
        assert_eq!(exe.va_slice(address, 5).unwrap(), [0xB8, result, 0, 0, 0]);
    }
    assert_eq!(
        exe.va_slice(0x11DE1, 6).unwrap(),
        [0x30, 0xC0, 0xEE, 0xB0, 0x40, 0xEE]
    );
    assert_eq!(exe.va_slice(0x2046C, 8).unwrap(), b"vga.pal\0");
    assert_eq!(game.secret, [0, 4, 1, 8]);
    assert_eq!(game.guess, [0; 4]);
    assert_eq!(game.assets.sprites.len(), 61);
    for (index, sprite) in game.assets.sprites.iter().enumerate() {
        let expected = match index {
            0..=9 => (8, 13),
            10..=19 | 53 | 54 => (6, 7),
            20..=52 => (37, 35),
            55 => (22, 22),
            56..=58 => (81, 75),
            59 => (19, 19),
            60 => (320, 200),
            _ => unreachable!(),
        };
        let image = sprite.image();
        assert_eq!((image.header.width, image.header.height), expected);
        assert_eq!(
            image.pixels.len(),
            usize::from(image.header.width) * usize::from(image.header.height)
        );
    }
    assert_eq!(game.history, [[0; 8]; 16]);
}

#[test]
fn fade_in_publishes_each_level_after_four_retraces_and_resets_timer_origin() {
    let Some(mut game) = fixture() else { return };
    game.frame(0, Input::default());
    let pixels = game.framebuffer.pixels;
    for level in 0..=16 {
        for wait in 1..=4 {
            let tick = level * 4 + wait;
            game.frame(
                tick,
                Input {
                    mouse_x: 40,
                    mouse_y: 80,
                    buttons: 1,
                    ..Input::default()
                },
            );
            let expected = if wait == 4 {
                level
            } else {
                level.saturating_sub(1)
            };
            for (&actual, &source) in game.palette.iter().zip(&game.assets.palette) {
                assert_eq!(
                    actual,
                    u8::try_from((u32::from(source & 63) * expected) >> 4).unwrap()
                );
            }
            assert_eq!(game.framebuffer.pixels, pixels);
        }
    }
    assert_eq!(game.state().phase, MastermindPhase::Running);
    assert_eq!(game.timer_origin, 68);
    assert_eq!(game.guess, [0; 4]);
    assert_eq!(game.previous_buttons, 0);
}

#[test]
fn mouse_uses_prior_hover_strict_bounds_exact_buttons_and_low_byte_previous_state() {
    let Some(mut game) = ready() else { return };
    let input = Input {
        mouse_x: 40,
        mouse_y: 80,
        buttons: 1,
        ..Input::default()
    };
    game.frame(70, input);
    assert_eq!(
        game.guess, [0; 4],
        "moving and clicking together does not use new hover"
    );
    game.frame(
        71,
        Input {
            buttons: 0,
            ..input
        },
    );
    game.frame(72, input);
    assert_eq!(game.guess, [1, 0, 0, 0]);
    game.frame(73, input);
    assert_eq!(game.guess, [1, 0, 0, 0], "held click does not repeat");
    for (x, y, expected) in [
        (33, 80, false),
        (34, 80, true),
        (66, 80, true),
        (67, 80, false),
        (40, 65, false),
        (40, 66, true),
        (40, 93, true),
        (40, 94, false),
    ] {
        game.frame(
            74,
            Input {
                mouse_x: x,
                mouse_y: y,
                ..Input::default()
            },
        );
        assert_eq!(game.hover[0], expected);
    }
    game.frame(
        75,
        Input {
            buttons: 0,
            ..input
        },
    );
    for buttons in [2, 3, 0x101] {
        game.frame(76, Input { buttons, ..input });
        assert_eq!(game.guess, [1, 0, 0, 0]);
        game.frame(
            77,
            Input {
                buttons: 0,
                ..input
            },
        );
    }
    game.frame(
        78,
        Input {
            buttons: 0x100,
            ..input
        },
    );
    assert_eq!(game.previous_buttons, 0);
    game.frame(79, input);
    assert_eq!(game.guess, [2, 0, 0, 0]);
}

#[test]
fn all_four_digit_hotspots_cycle_to_zero_and_submit_is_a_distinct_region() {
    let Some(mut game) = ready() else { return };
    for (column, (x, y)) in [(40, 80), (90, 80), (135, 80), (180, 80)]
        .into_iter()
        .enumerate()
    {
        for n in 1..=10 {
            click(&mut game, 70, x, y);
            assert_eq!(game.guess[column], n % 10);
        }
    }
    assert_eq!(game.row, 0);
    for (x, y) in [(62, 135), (80, 135), (70, 127), (70, 145)] {
        click(&mut game, 70, x, y);
        assert_eq!(game.row, 0);
    }
    click(&mut game, 70, 70, 135);
    assert_eq!(game.row, 1);
    assert_eq!(game.history[0], [0, 0, 0, 0, 53, 0, 0, 0]);
}

#[test]
fn every_guess_matches_distinct_digit_feedback_and_exact_hits_precede_misplaced() {
    let Some(mut game) = ready() else { return };
    for value in 0..10_000 {
        game.guess = [
            value / 1000,
            (value / 100) % 10,
            (value / 10) % 10,
            value % 10,
        ];
        game.history[0].fill(0);
        game.evaluate();
        let exact = game
            .guess
            .iter()
            .zip(game.secret)
            .filter(|(a, b)| **a == *b)
            .count();
        let present = game
            .secret
            .iter()
            .filter(|digit| game.guess.contains(digit))
            .count();
        let expected: Vec<_> = std::iter::repeat_n(53, exact)
            .chain(std::iter::repeat_n(54, present - exact))
            .chain(std::iter::repeat_n(0, 4 - present))
            .collect();
        assert_eq!(
            &game.history[0][4..],
            expected.as_slice(),
            "guess {:?}",
            game.guess
        );
        assert_eq!(game.solved, exact == 4);
    }
}

#[test]
fn submitted_rows_persist_with_original_small_digit_and_feedback_pixels() {
    let Some(mut game) = ready() else { return };
    game.guess = [4, 0, 8, 1];
    click(&mut game, 70, 70, 135);
    assert_eq!(game.history[0], [4, 0, 8, 1, 54, 54, 54, 54]);
    game.guess = [2, 3, 5, 6];
    click(&mut game, 80, 70, 135);
    assert_eq!(game.history[1], [2, 3, 5, 6, 0, 0, 0, 0]);
    for row in 0..2 {
        for column in 0..4 {
            let sprite = game.assets.sprites
                [10 + usize::try_from(game.history[row][column]).unwrap()]
            .image();
            for x in 0..usize::from(sprite.header.width) {
                for y in 0..usize::from(sprite.header.height) {
                    let color = sprite.pixels[x * usize::from(sprite.header.height) + y];
                    if color != 0 {
                        assert_eq!(
                            game.background.pixels[(227 + column * 7 + x) * 200 + 47 + row * 8 + y],
                            color
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn timer_advances_once_after_strict_signed_254_and_draws_the_previous_stage() {
    let Some(mut game) = ready() else { return };
    game.frame(68 + 254, Input::default());
    assert_eq!(game.stage, 0);
    game.frame(68 + 255, Input::default());
    assert_eq!(game.stage, 1);
    assert_eq!(game.timer_origin, 323);
    let previous = game.framebuffer.pixels;
    game.frame(324, Input::default());
    assert_ne!(game.framebuffer.pixels, previous);
    game.frame(10000, Input::default());
    assert_eq!(
        game.stage, 2,
        "large elapsed time is not caught up in a loop"
    );
    game.timer_origin = u32::MAX - 100;
    game.frame(153, Input::default());
    assert_eq!(game.stage, 2);
    game.frame(154, Input::default());
    assert_eq!(game.stage, 3);
    game.timer_origin = 0;
    game.frame(0x8000_0000, Input::default());
    assert_eq!(game.stage, 3, "negative signed elapsed does not advance");
}

#[test]
fn timeout_precedes_click_and_preserves_last_published_image_during_delay() {
    let Some(mut game) = ready() else { return };
    game.frame(
        70,
        Input {
            mouse_x: 40,
            mouse_y: 80,
            ..Input::default()
        },
    );
    game.stage = 32;
    let pixels = game.framebuffer.pixels;
    game.frame(
        71,
        Input {
            mouse_x: 40,
            mouse_y: 80,
            buttons: 1,
            ..Input::default()
        },
    );
    assert_eq!(game.state().phase, MastermindPhase::ResultDelay(2));
    assert_eq!(game.guess, [0; 4]);
    assert_eq!(game.framebuffer.pixels, pixels);
    game.frame(
        286,
        Input {
            pressed: KeyState {
                escape: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    assert_eq!(game.state().phase, MastermindPhase::ResultDelay(2));
    game.frame(287, Input::default());
    assert_eq!(game.state().phase, MastermindPhase::FadeOut(2));
    for tick in 0..63 {
        assert_eq!(game.frame(288 + tick, Input::default()), None);
        assert_eq!(game.framebuffer.pixels, pixels);
    }
    assert_eq!(game.frame(351, Input::default()), Some(2));
    assert_eq!(game.palette, [0; 768]);
}

#[test]
fn sixteenth_wrong_submission_is_saved_in_backing_pixels_but_not_published() {
    let Some(mut game) = ready() else { return };
    for row in 0..15 {
        click(&mut game, 70, 70, 135);
        assert_eq!(game.row, row + 1);
    }
    game.frame(
        80,
        Input {
            mouse_x: 70,
            mouse_y: 135,
            ..Input::default()
        },
    );
    let previous = game.framebuffer.pixels;
    game.frame(
        81,
        Input {
            mouse_x: 70,
            mouse_y: 135,
            buttons: 1,
            ..Input::default()
        },
    );
    assert_eq!(game.state().phase, MastermindPhase::ResultDelay(3));
    assert_eq!(game.row, 16);
    assert_eq!(game.history[15], [0, 0, 0, 0, 53, 0, 0, 0]);
    assert_eq!(game.framebuffer.pixels, previous);
    assert_ne!(game.background.pixels, previous);
    game.frame(297, Input::default());
    for tick in 0..64 {
        game.frame(298 + tick, Input::default());
    }
    assert_eq!(game.frame(362, Input::default()), Some(3));
}

#[test]
fn solved_result_is_reached_by_real_mouse_digit_clicks_and_keeps_final_guess_visible() {
    let Some(mut game) = ready() else { return };
    for (column, (x, y)) in [(40, 80), (90, 80), (135, 80), (180, 80)]
        .into_iter()
        .enumerate()
    {
        for _ in 0..game.secret[column] {
            click(&mut game, 70, x, y);
        }
    }
    assert_eq!(game.guess, [0, 4, 1, 8]);
    click(&mut game, 80, 70, 135);
    assert_eq!(game.state().phase, MastermindPhase::ResultDelay(1));
    assert_eq!(game.row, 0);
    assert_eq!(game.history[0], [0, 4, 1, 8, 53, 53, 53, 53]);
    assert!(game.solved);
    let pixels = game.framebuffer.pixels;
    game.frame(297, Input::default());
    assert_eq!(game.state().phase, MastermindPhase::FadeOut(1));
    for tick in 0..64 {
        game.frame(298 + tick, Input::default());
        assert_eq!(game.framebuffer.pixels, pixels);
    }
    assert_eq!(game.frame(362, Input::default()), Some(1));
}

#[test]
fn irq_latched_escape_and_alt_x_cancel_after_fade_with_original_result_four() {
    for keys in [
        KeyState {
            escape: true,
            ..KeyState::default()
        },
        KeyState {
            alt: true,
            x: true,
            ..KeyState::default()
        },
    ] {
        let Some(mut game) = ready() else { return };
        let pixels = game.framebuffer.pixels;
        game.frame(
            70,
            Input {
                pressed: keys,
                ..Input::default()
            },
        );
        assert_eq!(game.state().phase, MastermindPhase::FadeOut(4));
        for tick in 0..63 {
            assert_eq!(game.frame(71 + tick, Input::default()), None);
        }
        assert_eq!(game.frame(134, Input::default()), Some(4));
        assert_eq!(game.framebuffer.pixels, pixels);
    }
    let Some(mut game) = ready() else { return };
    game.frame(
        70,
        Input {
            held: KeyState {
                escape: true,
                ..KeyState::default()
            },
            ..Input::default()
        },
    );
    assert_eq!(
        game.state().phase,
        MastermindPhase::Running,
        "held copy follows cancellation check"
    );
    game.frame(71, Input::default());
    assert_eq!(game.state().phase, MastermindPhase::FadeOut(4));
}

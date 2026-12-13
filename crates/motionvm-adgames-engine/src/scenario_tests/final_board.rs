//! The final evidence board and the modal loop that calls it, held to the
//! disassembly.

use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::loc47;
use crate::{Game, Result, final_board};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let mut game = Game::new(
        GameData::load(&root).unwrap(),
        Arc::new(Mutex::new(Mixer::new(22050))),
        47,
        true,
    )
    .unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 47;
    game.clock.ticks = 1000;
    game.flags[2..10].fill(0);
    game.flags[0xD1] = 1;
    loc47::handle(&mut game, -1, -1).unwrap();
    final_board::State::start(&mut game);
    Some(game)
}

fn take(game: &mut Game, index: usize) {
    let card = game.room.board.cards[index];
    game.input.mouse_x = card.bounds[0];
    game.input.mouse_y = card.bounds[1];
    assert_eq!(final_board::click(game, game.input.cursor, -1).unwrap(), 1);
}

fn place(game: &mut Game, index: usize) {
    let slot = game.room.board.cards[index].slot;
    assert_eq!(
        final_board::click(game, game.input.cursor, slot).unwrap(),
        1
    );
}

#[test]
fn actual_jump_table_has_distinct_exclusion_entries() {
    let Some(game) = fixture(0) else { return };
    let targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x3B564, 76)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
        .collect();
    assert_eq!(
        targets,
        [
            0x3B710, 0x3B717, 0x3B717, 0x3B717, 0x3B717, 0x3B717, 0x3B717, 0x3B5D3, 0x3B5CD,
            0x3B5EE, 0x3B6B4, 0x3B6B4, 0x3B6B4, 0x3B6B4, 0x3B6B4, 0x3B64F, 0x3B6B4, 0x3B6B4,
            0x3B6B4
        ]
    );
    assert_eq!(
        game.room
            .board
            .cards
            .iter()
            .map(|card| card.weight)
            .sum::<i32>(),
        5
    );
}

#[test]
fn all_five_positive_cards_solve_only_after_the_fifth_placement() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        for (count, index) in [0, 5, 7, 8, 10].into_iter().enumerate() {
            take(&mut game, index);
            assert!(!game.scene.object_drawn(game.room.board.cards[index].object));
            place(&mut game, index);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.room.board.score, i32::try_from(count).unwrap() + 1);
            assert_eq!(
                final_board::click(&mut game, 2, 6).unwrap(),
                if count == 4 { 99 } else { 1 }
            );
        }
        game.input.cursor = 6;
        let slot = game.room.board.cards[0].slot;
        final_board::click(&mut game, 6, slot).unwrap();
        assert_eq!(game.room.board.cards[0].available, 1);
        assert_eq!(game.room.board.score, 4);
        assert_eq!(final_board::click(&mut game, 6, 6).unwrap(), 1);
    }
}

#[test]
fn both_shared_slots_reject_a_second_held_card_without_changing_score() {
    for (first, second) in [(1, 5), (2, 6), (5, 1), (6, 2)] {
        let Some(mut game) = fixture(0) else { return };
        take(&mut game, first);
        place(&mut game, first);
        let score = game.room.board.score;
        take(&mut game, second);
        place(&mut game, second);
        assert_eq!(game.room.board.score, score);
        assert_eq!(game.input.cursor, game.room.board.cards[second].cursor);
        assert_eq!(game.subtitles.channels[0].color, 0xA7);
        assert!(!game.subtitles.channels[0].text.is_empty());
        assert!(
            !game
                .scene
                .object_drawn(game.room.board.cards[second].object)
        );
    }
}

#[test]
fn switching_and_returning_held_cards_preserves_inventory_and_score() {
    let Some(mut game) = fixture(0) else { return };
    take(&mut game, 0);
    let first_cursor = usize::try_from(game.room.board.cards[0].cursor).unwrap();
    assert!(game.items.cursors[first_cursor] != 0);
    take(&mut game, 1);
    assert_eq!(game.room.board.cards[0].available, 1);
    assert!(game.scene.object_drawn(game.room.board.cards[0].object));
    take(&mut game, 1);
    assert_eq!(game.input.cursor, 2);
    assert_eq!(game.room.board.cards[1].available, 1);
    assert!(
        game.items.cursors[first_cursor] != 0,
        "selection grants item cursors without revoking previous ones"
    );
    assert_eq!(game.room.board.score, 0);
}

#[test]
fn feedback_uses_inclusive_deadlines_and_distinct_talking_heads() -> Result<()> {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return Ok(());
        };
        let mut state = final_board::State::new(&game)?;
        final_board::click(&mut game, 2, 6)?;
        let (talk, idle) = if actor == 0 {
            (0x3A, 0x39)
        } else {
            (0x38, 0x37)
        };
        assert_eq!(game.room.deadlines[5], 1100);
        assert!(game.scene.object_drawn(talk));
        game.clock.ticks = 1049;
        state.poll(&mut game, 0, 0)?;
        assert!(game.scene.object_drawn(talk));
        game.clock.ticks = 1050;
        state.poll(&mut game, 0, 0)?;
        assert!(!game.scene.object_drawn(talk));
        assert_eq!(
            game.scene.object_drawn(idle),
            game.scene.objects[47][usize::try_from(idle).unwrap()].typ > 0,
            "ShowObject preserves the source type-zero sentinel"
        );
        game.clock.ticks = 1100;
        state.poll(&mut game, 0, 0)?;
        assert!(!game.scene.object_drawn(idle));
        assert_eq!(game.room.deadlines[5], 0);
    }
    Ok(())
}

#[test]
fn incorrect_five_card_score_uses_original_format_even_in_speech_only_mode() {
    let Some(mut game) = fixture(0) else { return };
    for index in [0, 1, 2, 3, 4] {
        take(&mut game, index);
        place(&mut game, index);
    }
    game.flags[6] = 2;
    assert_eq!(final_board::click(&mut game, 2, 6).unwrap(), 1);
    let raw = game.data.exe.data_disp_string(0x52A3C).unwrap();
    let text: String = raw
        .chars()
        .map(|ch| motionvm_adgames_formats::text::decode_byte(u8::try_from(ch).unwrap()))
        .collect();
    assert!(text.contains("%d"));
    assert_eq!(game.subtitles.channels[0].text, text.replace("%d", "1"));
    assert_eq!(game.subtitles.channels[0].seed, 100);
    assert_eq!(
        (
            game.subtitles.channels[0].x,
            game.subtitles.channels[0].y,
            game.subtitles.channels[0].wrap
        ),
        (35, 25, 285)
    );
}

#[test]
fn mouse_edges_and_inclusive_hover_bounds_follow_the_modal_loop() {
    let Some(mut game) = fixture(0) else { return };
    let mut state = final_board::State::new(&game).unwrap();
    let card = game.room.board.cards[0];
    game.input.mouse_x = card.bounds[2];
    game.input.mouse_y = card.bounds[3];
    state.poll(&mut game, 0, 0).unwrap();
    assert_eq!(game.input.cursor, 6);
    state.poll(&mut game, 1, 1).unwrap();
    assert_eq!(game.room.board.cards[0].available, 1);
    state.poll(&mut game, 1, 0).unwrap();
    assert_eq!(game.room.board.cards[0].available, 0);
    assert_eq!(game.input.cursor, card.cursor);
    game.input.mouse_x = 31;
    state.poll(&mut game, 0, 1).unwrap();
    assert_eq!(game.flags[0xC8], 0);
    state.escape(&mut game);
    assert!(!state.active);
    assert!(!state.finish(&mut game));
    assert_eq!(game.input.cursor, 2);
}

#[test]
fn escape_drains_modal_keys_and_returns_through_real_room_loader() {
    let Some(mut game) = fixture(0) else { return };
    game.scene.location = 19;
    game.flags[0x10] = 5;
    game.start_final_board().unwrap();
    assert!(game.final_board_active());
    while game.is_blocked() {
        game.tick().unwrap();
    }
    assert_eq!(game.scene.location, 47);
    assert_eq!(game.flags[0xD1], 0);
    game.queue_key('\u{1b}');
    game.queue_key('q');
    for _ in 0..100 {
        game.tick().unwrap();
        if !game.final_board_active() {
            break;
        }
    }
    assert!(!game.final_board_active());
    assert_eq!(game.scene.location, 19);
    assert!(!game.exit.quit);
    assert_eq!(game.flags[0xDB], 0);
}

#[test]
fn winning_mouse_click_runs_the_success_animation_and_returns_to_the_story() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.scene.location = 19;
        game.flags[0x10] = 5;
        game.start_final_board().unwrap();
        while game.is_blocked() {
            game.tick().unwrap();
        }
        for index in [0, 5, 7, 8, 10] {
            take(&mut game, index);
            place(&mut game, index);
        }
        let mut button = None;
        'search: for y in 0..200 {
            for x in 0..320 {
                game.input.mouse_x = x;
                game.input.mouse_y = y;
                if game.hit_test() == 6 {
                    button = Some((x, y));
                    break 'search;
                }
            }
        }
        let (x, y) = button.expect("original evaluate hotspot");
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        game.input.set_mouse_button(1, true);
        for _ in 0..100 {
            game.tick().unwrap();
            if game.ending_kind().is_some() {
                break;
            }
        }
        assert_eq!(game.flags[0xDB], 1);
        assert_eq!(game.scene.location, 46);
        assert_eq!(game.ending_kind(), Some(crate::ending::Kind::BoardSuccess));
        game.input.set_mouse_button(1, false);
        // This source helper permits Escape; the final arrangement already
        // succeeded. The continuation must still load room13 before returning.
        game.queue_key('\u{1b}');
        for _ in 0..100 {
            game.tick().unwrap();
            if !game.final_board_active() {
                break;
            }
        }
        assert!(!game.final_board_active());
        assert_eq!(game.ending_kind(), None);
        assert_eq!(game.scene.location, 13);
        assert_eq!(game.flags[0xD0], 0);
        assert_eq!(game.flags[0xDB], 1);
    }
}

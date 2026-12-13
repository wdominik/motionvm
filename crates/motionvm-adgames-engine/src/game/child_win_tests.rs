//! Actual child input routes through the game's clock and caller continuations.
//! Fixtures provide caller prerequisites, never child results or solved state.

use super::*;
use crate::audio::Mixer;
use crate::children::Child;
use crate::children::ladder::{LadderPhase, LadderState};
use crate::children::mastermind::{MastermindPhase, MastermindState};
use crate::children::memory::{MemoryPhase, MemoryState};
use crate::children::mplay::{MplayState, Variant};
use crate::children::puzzle::{PuzzlePhase, PuzzleState};
use crate::data::GameData;
use crate::game::Phase;
use crate::timing::PIT_INPUT_HZ;
use std::sync::{Arc, Mutex};

// One complete mode-13 VGA scan, in the engine's rational hardware units.
// These input intervals are test cadence, not a production timing correction.
const FRAME_UNITS: u64 = PIT_INPUT_HZ * 800 * 449;
type Point = (i32, i32);
type Connection = (Point, Point);

fn frames(game: &mut Game, count: usize) {
    for _ in 0..count {
        game.advance_hardware(FRAME_UNITS, |_, _| {}).unwrap();
    }
}

fn wait_until(game: &mut Game, bound: usize, ready: impl Fn(&Game) -> bool) {
    for _ in 0..bound {
        if ready(game) {
            return;
        }
        frames(game, 1);
    }
    assert!(
        ready(game),
        "the game's boundary did not complete within {bound} frames"
    );
}

fn fixture(location: u32, chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(
        data,
        Arc::new(Mutex::new(Mixer::new(22_050))),
        location,
        true,
    )
    .unwrap();
    game.boot.phase = Phase::Play;
    game.boot_state_post();
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.flags[2..10].fill(0);
    game.flags[0x10] = chapter;
    game.flags[0x49] = 2; // Generator damage sequence already completed.
    game.flags[0x92] = 1; // Entrance greeting already completed.
    game.flags[0x94] = 1;
    game.enter_location(location).unwrap();
    wait_until(&mut game, 400, |game| !game.is_blocked());
    game.flags[0x11] = 0;
    game.room.deadlines.fill(0);
    game.actors.walk_deadline = 0;
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.input.mouse_x = 300;
    game.input.mouse_y = 180;
    Some(game)
}

fn wait_for_child(game: &mut Game, kind: ChildLaunch) {
    assert_eq!(game.pending_child(), Some(kind));
    assert_eq!(game.active_child(), None, "parent fade precedes child load");
    let parent_ticks = game.clock.ticks;
    wait_until(game, 100, |game| game.active_child().is_some());
    assert_eq!(game.active_child(), Some(kind));
    assert!(
        game.clock.ticks > parent_ticks,
        "the parent clock runs during fade"
    );
    assert_eq!(game.clock.pit_clock.divisor(), 0x4000);
    assert!(game.input.keyboard.is_empty());
}

fn mouse_click(game: &mut Game, x: i32, y: i32) {
    game.input.mouse_x = x;
    game.input.mouse_y = y;
    game.input.set_mouse_button(1, true);
    frames(game, 3);
    game.input.set_mouse_button(1, false);
    frames(game, 3);
}

fn mplay_state(game: &Game) -> MplayState {
    let Some(Session::Mplay(child)) = game.child.call.as_ref().unwrap().session.as_ref() else {
        panic!("expected an active MPLAY session");
    };
    child.state()
}

fn solve_mplay(game: &mut Game, variant: Variant) {
    // The logical coordinates a run of the original under DOSBox solves it
    // with. The shipped TOK conditions decide the result.
    let (placements, connections): (&[Point], &[Connection]) = match variant {
        Variant::Generator => (
            &[(170, 90), (180, 130)],
            &[
                ((156, 96), (121, 101)),
                ((116, 96), (126, 66)),
                ((81, 141), (85, 95)),
            ],
        ),
        Variant::Popcorn => (
            &[(60, 100), (80, 60), (70, 40)],
            &[((81, 67), (65, 105)), ((73, 58), (70, 66))],
        ),
        Variant::Strudel => (
            &[(50, 50), (160, 100), (110, 150), (50, 70)],
            &[
                ((50, 80), (100, 50)),
                ((95, 45), (120, 60)),
                ((115, 55), (115, 155)),
                ((180, 150), (165, 105)),
                ((190, 100), (205, 85)),
            ],
        ),
        Variant::MiniJenny | Variant::MiniFrank => (
            &[
                (150, 140),
                (130, 120),
                (120, 100),
                (180, 90),
                (90, 120),
                (70, 30),
            ],
            &[],
        ),
    };
    for &(x, y) in placements {
        mouse_click(game, 242, 32);
        let component = usize::try_from(mplay_state(game).held_component)
            .expect("tray click must select a component");
        mouse_click(game, x, y);
        let placed = mplay_state(game);
        assert_eq!(placed.held_component, -1);
        assert_eq!(placed.machine.positions[component], [x, y]);
    }
    for &(start, end) in connections {
        mouse_click(game, 242, 32);
        mouse_click(game, start.0, start.1);
        mouse_click(game, end.0, end.1);
    }
    let constructed = mplay_state(game);
    assert!(!constructed.running);
    assert_eq!(constructed.machine.success, 0);
    assert_eq!(constructed.machine.failure, 0);
    assert!(game.child_ticks().unwrap() > 0);
    mouse_click(game, 255, 155);
    // The miniature TOK programs contain a longer sequence of seven-child-
    // tick simulation waits. This is a test timeout, never an inserted delay.
    for _ in 0..7000 {
        if game.active_child().is_none() {
            break;
        }
        frames(game, 1);
    }
    assert!(
        game.active_child().is_none(),
        "{variant:?} did not return; phase {:?}, child ticks {:?}",
        mplay_state(game).phase,
        game.child_ticks()
    );
    assert_eq!(game.child.call.as_ref().unwrap().result, 11);
    assert_eq!(
        game.input.mouse_buttons, 0,
        "the run-button release reached the game"
    );
    assert!(game.input.keyboard.is_empty());
    wait_until(game, 200, |game| game.pending_child().is_none());
    assert_eq!(game.last_child_result(), Some(11));
    assert_eq!(
        game.clock.pit_clock.divisor(),
        u32::try_from(AIL_PIT_DIVISOR).unwrap()
    );
}

#[test]
fn popcorn_mouse_solution_returns_through_coin_caller_and_exposes_the_product() {
    let Some(mut game) = fixture(12, 2, 0) else {
        return;
    };
    game.flags[0x96] = 1;
    game.items.cursors[0x28] = 1;
    locations::dispatch(&mut game, 0x28, 13).unwrap();
    assert_eq!(
        game.items.cursors[0x28], 0,
        "caller consumes the coin before launch"
    );
    wait_for_child(&mut game, ChildLaunch::Popcorn);
    solve_mplay(&mut game, Variant::Popcorn);
    assert_eq!(game.scene.location, 12);
    assert_eq!((game.flags[0x96], game.flags[0x24C]), (3, 1));
    assert!(game.scene.object_drawn(0x51));
    assert_eq!(game.scene.hotspots[12][6].enabled, 1);
    assert_eq!(game.items.cursors[0x28], 0);
    assert_eq!(
        game.items.cursors[0x29], 0,
        "winning exposes the product before pickup"
    );
    assert!(!game.is_blocked());
    locations::dispatch(&mut game, 6, 6).unwrap();
    assert_eq!(game.items.cursors[0x29], 1);
    assert_eq!(
        game.input.cursor, 2,
        "the pickup helper first selects the wait cursor"
    );
    assert!(!game.scene.object_drawn(0x51));
    assert_eq!(game.scene.hotspots[12][6].enabled, 0);
    wait_until(&mut game, 100, |game| !game.actors.busy());
    assert_eq!(
        game.input.cursor, 6,
        "the shared pickup deadline restores Use"
    );
}

#[test]
fn generator_mouse_solution_consumes_parts_and_enters_the_arena() {
    let Some(mut game) = fixture(11, 4, 0) else {
        return;
    };
    game.flags[0xA3] = 9;
    for item in [0x0F, 0x52, 0x36] {
        game.items.cursors[item] = 1;
    }
    locations::dispatch(&mut game, 6, 7).unwrap();
    wait_for_child(&mut game, ChildLaunch::Generator);
    solve_mplay(&mut game, Variant::Generator);
    assert_eq!((game.flags[0x24E], game.flags[0xA3]), (2, 10));
    for item in [0x0F, 0x52, 0x36] {
        assert_eq!(game.items.cursors[item], 0);
    }
    assert_eq!(game.scene.location, 13);
    wait_until(&mut game, 300, |game| !game.is_blocked());
}

#[test]
fn strudel_mouse_solution_opens_page_and_arms_delay_only_after_escape_return() {
    let Some(mut game) = fixture(20, 2, 0) else {
        return;
    };
    game.flags[0xA1] = 8;
    game.flags[0xC4] = 1;
    game.items.cursors[0x2F] = 1;
    game.items.cursors[0x31] = 1;
    locations::dispatch(&mut game, 0x31, 9).unwrap();
    wait_for_child(&mut game, ChildLaunch::Strudel);
    solve_mplay(&mut game, Variant::Strudel);
    assert_eq!((game.flags[0x24D], game.flags[0xA1]), (2, 9));
    assert_eq!(game.items.cursors[0x31], 0);
    assert_eq!(game.modal_page_index(), Some(1));
    assert_eq!(game.room.deadlines[5], 0);
    game.queue_key('\u{1b}');
    wait_until(&mut game, 20, |game| game.modal_page_index().is_none());
    assert_eq!(game.room.deadlines[5], game.clock.ticks.wrapping_add(20));
    assert_eq!(game.scene.location, 20);
}

#[test]
fn both_miniature_mouse_solutions_return_after_the_real_instruction_page() {
    for (actor, variant) in [(0, Variant::MiniFrank), (0x24, Variant::MiniJenny)] {
        let Some(mut game) = fixture(17, 3, actor) else {
            return;
        };
        game.flags[0xA2] = 8;
        game.items.cursors[0x21] = 1;
        game.scene.show_object(0x61);
        locations::dispatch(&mut game, 6, 3).unwrap();
        assert_eq!(game.modal_page_index(), Some(2));
        assert_eq!(game.pending_child(), None);
        game.queue_key('\u{1b}');
        wait_until(&mut game, 20, |game| game.pending_child().is_some());
        assert_eq!(game.modal_page_index(), None);
        wait_for_child(&mut game, ChildLaunch::Miniature);
        assert!(
            game.input.keyboard.is_empty(),
            "page Escape must not cancel the child"
        );
        solve_mplay(&mut game, variant);
        assert_eq!(game.scene.location, 17);
        assert_eq!(game.actors.player_object_base, actor);
        assert_eq!((game.flags[0x250], game.flags[0xA2]), (2, 9));
        assert!(!game.is_blocked());
    }
}

fn puzzle_state(game: &Game) -> PuzzleState {
    let Some(Session::Puzzle(child)) = game.child.call.as_ref().unwrap().session.as_ref() else {
        panic!("expected an active PUZZLE session");
    };
    child.state()
}

#[test]
fn puzzle_fresh_launch_mouse_solution_returns_to_city_without_writing_old_board() {
    let Some(mut game) = fixture(5, 2, 0) else {
        return;
    };
    game.flags[0xA1] = 4;
    game.flags[0x4C] = 1;
    game.flags[0x249] = 0;
    let original_board = std::fs::read(game.data.root.join("SUB2/OLD.PUZ")).unwrap();
    assert_eq!(
        game.persistence.storage.read("OLD.PUZ").unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    locations::dispatch(&mut game, 4, 5).unwrap();
    wait_for_child(&mut game, ChildLaunch::Puzzle);
    wait_until(&mut game, 100, |game| {
        puzzle_state(game).phase == PuzzlePhase::Running && game.child_ticks().unwrap() > 68
    });
    assert_eq!(puzzle_state(&game).board.as_slice(), original_board);

    // The same 42 legal clicks solve the shipped OLD.PUZ in the original
    // running under DOSBox. No child board or success field is written here.
    for &cell in include_bytes!("../children/puzzle/solutions/solution-0.moves") {
        let before = puzzle_state(&game).board;
        let blank = before.iter().position(|&tile| tile == 15).unwrap();
        let mut expected = before;
        expected.swap(blank, usize::from(cell));
        mouse_click(
            &mut game,
            58 + i32::from(cell % 4) * 40,
            39 + i32::from(cell / 4) * 40,
        );
        wait_until(&mut game, 20, |game| !puzzle_state(game).animation);
        assert_eq!(puzzle_state(&game).board, expected);
    }
    let solved = puzzle_state(&game);
    assert!(solved.solved);
    assert_eq!(
        solved.board,
        std::array::from_fn(|index| u8::try_from(index).unwrap())
    );
    assert_eq!(solved.phase, PuzzlePhase::ResultDelay);
    wait_until(&mut game, 1000, |game| game.active_child().is_none());
    assert_eq!(game.child.call.as_ref().unwrap().result, 1);
    wait_until(&mut game, 200, |game| game.pending_child().is_none());
    assert_eq!(game.last_child_result(), Some(1));
    assert_eq!((game.flags[0xA1], game.flags[0x249]), (5, 1));
    assert_eq!(game.scene.location, 35);
    wait_until(&mut game, 200, |game| !game.is_blocked());
    assert_eq!(
        game.persistence.storage.read("OLD.PUZ").unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    assert_eq!(
        std::fs::read(game.data.root.join("SUB2/OLD.PUZ")).unwrap(),
        original_board
    );
    assert_eq!(
        game.clock.pit_clock.divisor(),
        u32::try_from(AIL_PIT_DIVISOR).unwrap()
    );
    assert_eq!(game.input.mouse_buttons, 0);
}

fn ladder_state(game: &Game) -> LadderState {
    let Some(Session::Ladder(child)) = game.child.call.as_ref().unwrap().session.as_ref() else {
        panic!("expected an active VLADDER session");
    };
    assert_eq!(child.fault(), None);
    child.state()
}

#[test]
fn ladder_five_level_mouse_solution_and_physical_space_release_start_chapter_five() {
    let Some(mut game) = fixture(19, 4, 0) else {
        return;
    };
    game.flags[0x41] = 9;
    // 0x29359..0x29388 observes this deadline after the preceding dialogue. The
    // test provides that caller prerequisite, then uses the real frame loop.
    game.room.rental.blink_deadline = game.clock.ticks.wrapping_add(1);
    wait_until(&mut game, 50, |game| game.pending_child().is_some());
    wait_for_child(&mut game, ChildLaunch::Ladder);
    // 0x120B8..0x120C4 releases the opening board after >292 child ticks,
    // in addition to the original 68-retrace fade.
    wait_until(&mut game, 500, |game| {
        let state = ladder_state(game);
        !state.begin && state.phase == LadderPhase::Running
    });

    // Legal moves that solve each of the five shipped levels.
    let solutions: &[&[(u8, u8, i32)]] = &[
        &[(0, 2, 1), (1, 4, 7)],
        &[(1, 1, 5), (3, 1, 7), (0, 4, 1)],
        &[(0, 8, 1), (0, 1, 5)],
        &[(1, 4, 1), (3, 1, 7), (1, 2, 3), (1, 2, 3), (1, 1, 3)],
        &[(1, 1, 7), (1, 8, 3), (1, 8, 3), (1, 4, 1), (1, 1, 3)],
    ];
    for (level, moves) in solutions.iter().enumerate() {
        assert_eq!(ladder_state(&game).level, level);
        for (index, &(rotations, direction, slot)) in moves.iter().enumerate() {
            for _ in 0..rotations {
                // IRQ1 make stays held for several physical frames. The
                // rotation latch must prevent repeats until the break.
                game.set_child_key(ChildKey::Space, true);
                frames(&mut game, 1);
                let rotated = ladder_state(&game).cursor;
                frames(&mut game, 2);
                assert_eq!(ladder_state(&game).cursor, rotated);
                game.set_child_key(ChildKey::Space, false);
                frames(&mut game, 2);
                assert!(!game.child.call.as_ref().unwrap().held.space);
                assert!(game.input.keyboard.is_empty());
            }
            let (x, y) = match direction {
                1 => (171 + slot * 12, 94),
                2 => (280, 34 + slot * 12),
                4 => (171 + slot * 12, 20),
                8 => (158, 34 + slot * 12),
                _ => unreachable!("source-derived move direction"),
            };
            mouse_click(&mut game, x, y);
            let state = ladder_state(&game);
            assert_eq!(state.steps_made, i32::try_from(index).unwrap() + 1);
            assert_eq!(
                state.path_found || state.exit_pending,
                index + 1 == moves.len()
            );
        }
        if level < 4 {
            wait_until(&mut game, 1000, |game| {
                let state = ladder_state(game);
                state.level == level + 1 && !state.begin
            });
        }
    }
    assert!(ladder_state(&game).exit_pending);
    wait_until(&mut game, 1000, |game| game.active_child().is_none());
    assert_eq!(game.child.call.as_ref().unwrap().result, 0);
    assert_eq!(
        game.flags[0x248], 2,
        "launcher promotes raw zero immediately"
    );
    wait_until(&mut game, 200, |game| game.pending_child().is_none());
    assert_eq!(game.last_child_result(), Some(0));
    assert_eq!(game.flags[0x10], 5);
    assert_eq!(game.flags[0x41], 0);
    assert_eq!(
        game.scene.location, 48,
        "caller enters the real chapter sequence"
    );
    assert!(game.is_blocked());
    assert_eq!(
        game.clock.pit_clock.divisor(),
        u32::try_from(AIL_PIT_DIVISOR).unwrap()
    );
    assert_eq!(game.input.mouse_buttons, 0);
    let mut saw_chapter_card = false;
    for _ in 0..6000 {
        if let Some(call) = &game.modals.chapter {
            saw_chapter_card |= call.card.is_some();
        } else {
            break;
        }
        frames(&mut game, 1);
    }
    assert!(saw_chapter_card);
    assert!(game.modals.chapter.is_none());
    assert_eq!(game.scene.location, 19);
    assert_eq!(game.flags[0x10], 5);
    assert_eq!(game.items.cursors[0x54], 0);
    assert_eq!(game.input.cursor, 0);
    assert!(!game.is_blocked());
}

fn memory_state(game: &Game) -> MemoryState {
    let Some(Session::Memory(child)) = game.child.call.as_ref().unwrap().session.as_ref() else {
        panic!("expected an active MEMORY session");
    };
    assert_eq!(child.fault(), None);
    child.state()
}

fn solve_memory(game: &mut Game, hard: bool) {
    // The read-only diagnostic state identifies the shuffled object and its
    // current door. The only mutations after launch are physical mouse input
    // and elapsed hardware time, including every original transfer animation.
    const CENTERS: [Point; 9] = [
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
    let mut answers = 0;
    let mut saw_transfer = false;
    for _ in 0..10_000 {
        if game.active_child().is_none() {
            break;
        }
        let state = memory_state(game);
        assert_eq!(state.hard, hard);
        assert_eq!(state.wrong_answers, 0);
        saw_transfer |= state.swap_forward || state.swap_backward;
        if state.phase == MemoryPhase::Running
            && state.question_active
            && state.answer == 0
            && state.question_time > 0
            && !state.swap_forward
            && !state.swap_backward
        {
            let question = state.question.expect("active question identity");
            let door = state
                .objects
                .iter()
                .find(|object| object.identity == question)
                .unwrap()
                .door;
            let (x, y) = CENTERS[door];
            mouse_click(game, x, y);
            let answered = memory_state(game);
            assert_eq!(answered.remaining_questions, state.remaining_questions - 1);
            assert_eq!(answered.wrong_answers, 0);
            answers += 1;
        } else {
            frames(game, 1);
        }
    }
    assert_eq!(answers, 9);
    assert_eq!(saw_transfer, hard);
    assert_eq!(game.active_child(), None);
    assert_eq!(game.child.call.as_ref().unwrap().result, 1);
    wait_until(game, 200, |game| game.pending_child().is_none());
    assert_eq!(game.last_child_result(), Some(1));
    assert_eq!(
        game.clock.pit_clock.divisor(),
        u32::try_from(AIL_PIT_DIVISOR).unwrap()
    );
    assert_eq!(game.input.mouse_buttons, 0);
    assert!(game.input.keyboard.is_empty());
}

#[test]
fn memory_practice_real_nine_answer_win_returns_without_inventing_a_parent_reward() {
    let Some(mut game) = fixture(14, 2, 0) else {
        return;
    };
    let inventory = game.items.cursors;
    // The post-conversation deadline invokes argument 0 from room 14.
    game.room.deadlines[1] = game.clock.ticks.wrapping_add(1);
    wait_until(&mut game, 50, |game| game.pending_child().is_some());
    wait_for_child(&mut game, ChildLaunch::Memory);
    solve_memory(&mut game, false);
    assert_eq!(game.scene.location, 14);
    assert_eq!(game.flags[0x24A], 1, "practice discards raw result1");
    assert_eq!(game.items.cursors, inventory);
    assert!(!game.is_blocked());
}

#[test]
fn hard_memory_real_transfers_and_nine_answers_advance_the_arena_show() {
    let Some(mut game) = fixture(13, 3, 0x24) else {
        return;
    };
    game.flags[0xA2] = 16;
    game.flags[0x80] = 4;
    game.flags[0x9C] = 5;
    game.flags[0xDD] = 1;
    game.items.cursors[0x15] = 1;
    wait_until(&mut game, 20, |game| game.pending_child().is_some());
    wait_for_child(&mut game, ChildLaunch::MemoryHard);
    solve_memory(&mut game, true);
    assert_eq!(game.flags[0x9C], 8);
    assert_eq!(game.flags[0xDD], 0);
    assert_eq!(game.flags[0x24B], 1, "the launcher promotes only raw zero");
    // The following ordinary arena frame consumes the show item and enters
    // chapter4. No test writes a completion flag or calls its return handler.
    wait_until(&mut game, 20, |game| game.modals.chapter.is_some());
    assert_eq!(game.flags[0x10], 4);
    assert_eq!(game.items.cursors[0x15], 0);
    let mut saw_card = false;
    for _ in 0..6000 {
        if let Some(call) = &game.modals.chapter {
            saw_card |= call.card.is_some();
        } else {
            break;
        }
        frames(&mut game, 1);
    }
    assert!(saw_card);
    assert!(game.modals.chapter.is_none());
    assert_eq!(game.scene.location, 11);
    assert!(!game.is_blocked());
}

fn mastermind_state(game: &Game) -> MastermindState {
    let Some(Session::Mastermind(child)) = game.child.call.as_ref().unwrap().session.as_ref()
    else {
        panic!("expected an active MMIND session");
    };
    child.state()
}

#[test]
fn mastermind_real_digit_clicks_unlock_the_selected_locker_and_its_item() {
    let Some(mut game) = fixture(42, 5, 0) else {
        return;
    };
    game.flags[0xA7] = 0;
    locations::dispatch(&mut game, 6, 7).unwrap();
    wait_for_child(&mut game, ChildLaunch::Mastermind);
    wait_until(&mut game, 100, |game| {
        mastermind_state(game).phase == MastermindPhase::Running && game.child_ticks().unwrap() > 68
    });
    // Read-only adaptation to the BIOS-seeded secret, as a player of the
    // original adapts to it. The test never changes the secret, RNG, or guess fields.
    let secret = mastermind_state(&game).secret;
    for (column, x) in [40, 90, 135, 180].into_iter().enumerate() {
        game.input.mouse_x = x;
        game.input.mouse_y = 80;
        frames(&mut game, 1); // Source hover state is sampled before the click.
        for digit in 1..=secret[column] {
            mouse_click(&mut game, x, 80);
            assert_eq!(mastermind_state(&game).guess[column], digit);
        }
    }
    assert_eq!(mastermind_state(&game).guess, secret);
    game.input.mouse_x = 70;
    game.input.mouse_y = 135;
    frames(&mut game, 1);
    mouse_click(&mut game, 70, 135);
    let solved = mastermind_state(&game);
    assert!(solved.solved);
    assert_eq!(solved.phase, MastermindPhase::ResultDelay(1));
    assert_eq!(&solved.history[0][..4], &secret);
    assert_eq!(solved.history[0][4..], [53; 4]);
    wait_until(&mut game, 500, |game| game.active_child().is_none());
    assert_eq!(game.child.call.as_ref().unwrap().result, 1);
    wait_until(&mut game, 200, |game| game.pending_child().is_none());
    assert_eq!(game.last_child_result(), Some(1));
    assert_eq!(game.scene.location, 42);
    assert_eq!(game.flags[0xA7], 1);
    assert_eq!(game.flags[0x24F], 1);
    assert!(game.scene.object_drawn(0x5F));
    assert!(game.scene.object_drawn(0x5C));
    assert_eq!(game.scene.hotspots[42][3].enabled, 1);
    locations::dispatch(&mut game, 6, 3).unwrap();
    assert_eq!(game.items.cursors[0x3D], 1);
    assert!(!game.scene.object_drawn(0x5F));
    assert!(!game.scene.object_drawn(0x5C));
    assert_eq!(game.scene.hotspots[42][3].enabled, 0);
    wait_until(&mut game, 100, |game| !game.actors.busy());
    assert_eq!(
        game.clock.pit_clock.divisor(),
        u32::try_from(AIL_PIT_DIVISOR).unwrap()
    );
}

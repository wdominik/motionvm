use super::*;
use crate::audio::Mixer;
use crate::children::Child;
use crate::data::GameData;
use crate::game::Phase;
use crate::timing::{AIL_LEGACY_PERIOD_US, AIL_MINIMUM_PERIOD_US, VGA_DOT_CLOCK_HZ};
use std::sync::{Arc, Mutex};

fn fixture(location: u32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(
        data,
        Arc::new(Mutex::new(Mixer::new(22050))),
        location,
        true,
    )
    .unwrap();
    game.boot.phase = Phase::Play;
    game.flags[2..10].fill(0);
    game.flags[0x10] = 2;
    game.enter_location(location).unwrap();
    for _ in 0..133 {
        game.retrace().unwrap();
    }
    game.flags[0x11] = 0;
    game.room.deadlines.fill(0);
    Some(game)
}

#[test]
fn launcher_fades_before_child_and_does_not_reset_parent_clocks() {
    let Some(mut game) = fixture(14) else { return };
    game.clock.ail_clock.service_irq();
    game.clock.ail_clock.service_irq();
    let accumulator = game.clock.ail_clock.accumulator_us();
    game.clock.ticks = 700;
    game.set_bios_ticks(12345);
    game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
        .unwrap();
    assert_eq!(game.flags[0x24A], 1);
    for edge in 0..64 {
        assert_eq!(
            game.active_child(),
            None,
            "child started before fade edge {edge}"
        );
        game.retrace().unwrap();
    }
    assert_eq!(game.active_child(), Some(ChildLaunch::Memory));
    assert_eq!(game.child_ticks(), Some(0));
    assert_eq!(game.clock.ticks, 700);
    assert_eq!(game.bios_ticks(), 12345);
    assert_eq!(game.clock.ail_clock.accumulator_us(), accumulator);
    assert_eq!(game.clock.pit_clock.divisor(), 0x4000);
}

#[test]
fn each_child_resets_driver_after_fade_without_clearing_parent_button_history() {
    for kind in [
        ChildLaunch::Ladder,
        ChildLaunch::Puzzle,
        ChildLaunch::Memory,
        ChildLaunch::Mastermind,
        ChildLaunch::Popcorn,
    ] {
        let Some(mut game) = fixture(14) else { return };
        game.input.set_mouse_position(32, 90);
        game.input.mouse_buttons = 3;
        game.input.previous_buttons = 2;
        game.input.opening_buttons = 1;
        game.input.manual_buttons = 3;
        game.start_child(kind, ChildReturn::MemoryPractice).unwrap();
        for _ in 0..63 {
            game.retrace().unwrap();
        }
        assert_eq!(
            (
                game.input.mouse_x,
                game.input.mouse_y,
                game.input.mouse_buttons
            ),
            (32, 90, 3)
        );
        assert_eq!(game.take_mouse_position_request(), None);
        game.retrace().unwrap();
        assert_eq!(game.active_child(), Some(kind));
        assert_eq!(
            (
                game.input.mouse_x,
                game.input.mouse_y,
                game.input.mouse_buttons
            ),
            (160, 100, 0)
        );
        assert_eq!(game.take_mouse_position_request(), Some((160, 100)));
        assert_eq!(game.take_mouse_position_request(), None);
        assert_eq!(game.input.previous_buttons, 2);
        assert_eq!(game.input.opening_buttons, 1);
        assert_eq!(game.input.manual_buttons, 3);
    }
}

#[test]
fn movement_supersedes_reset_request_and_parent_mode_switch_preserves_driver_state() {
    let Some(mut game) = fixture(14) else { return };
    game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
        .unwrap();
    for _ in 0..64 {
        game.retrace().unwrap();
    }
    crate::input::Action::Move { x: 51, y: 73 }.apply(&mut game);
    assert_eq!(game.take_mouse_position_request(), None);
    game.input.set_mouse_button(2, true);
    game.input.previous_buttons = 1;
    game.return_from_child(2).unwrap();
    assert_eq!(
        (
            game.input.mouse_x,
            game.input.mouse_y,
            game.input.mouse_buttons
        ),
        (51, 73, 2)
    );
    assert_eq!(game.input.previous_buttons, 1);
    assert_eq!(game.take_mouse_position_request(), None);
    game.restore_child_room().unwrap();
    assert_eq!(
        (
            game.input.mouse_x,
            game.input.mouse_y,
            game.input.mouse_buttons
        ),
        (51, 73, 2)
    );
    assert_eq!(game.input.previous_buttons, 1);
    assert_eq!(game.take_mouse_position_request(), None);
}

#[test]
fn child_mouse_reset_precedes_resource_load_failure() {
    let Some(mut game) = fixture(14) else { return };
    game.input.set_mouse_position(32, 90);
    game.input.mouse_buttons = 1;
    game.start_child(ChildLaunch::Popcorn, ChildReturn::Popcorn)
        .unwrap();
    for _ in 0..63 {
        game.retrace().unwrap();
    }
    game.data.root = game.data.root.join("SUB4/MPLAY.EXE"); // A file cannot be a data directory.
    assert!(game.retrace().is_err());
    assert_eq!(
        (
            game.input.mouse_x,
            game.input.mouse_y,
            game.input.mouse_buttons
        ),
        (160, 100, 0)
    );
    assert_eq!(game.take_mouse_position_request(), Some((160, 100)));
    assert_eq!(game.active_child(), None);
}

#[test]
fn timed_input_applies_current_and_queued_moves_before_consuming_reset_request() {
    use crate::input::{Action, TimedInputQueue};
    const RETRACE: u64 = 1_193_182 * 800 * 449;
    for (catch_up, move_after_reset) in [(false, false), (false, true), (true, true)] {
        let Some(mut game) = fixture(14) else { return };
        game.input.set_mouse_position(32, 90);
        game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
            .unwrap();
        let mut input = TimedInputQueue::default();
        let at = u128::from(66 * RETRACE);
        let budget = if catch_up { 64 } else { 66 } * RETRACE;
        input.advance_to(&mut game, at, budget).unwrap();
        assert_eq!(game.active_child(), Some(ChildLaunch::Memory));
        assert_eq!((game.input.mouse_x, game.input.mouse_y), (160, 100));
        if move_after_reset {
            input.enqueue(at, Action::Move { x: 71, y: 83 }).unwrap();
        }
        if catch_up {
            assert!(game.elapsed_time_units() < at);
            input.advance_to(&mut game, at, 0).unwrap();
            assert_eq!((game.input.mouse_x, game.input.mouse_y), (160, 100));
            assert_eq!(game.input.mouse_position_request, Some((160, 100)));
            input.advance_to(&mut game, at, 2 * RETRACE).unwrap();
        }
        assert_eq!(game.elapsed_time_units(), at);
        // The window finishes its current callback with this zero-time
        // drain before taking a positioning request. It performs no
        // extra frame or retroactive application of later input.
        input.advance_to(&mut game, at, 0).unwrap();
        if move_after_reset {
            assert_eq!((game.input.mouse_x, game.input.mouse_y), (71, 83));
            assert_eq!(game.take_mouse_position_request(), None);
        } else {
            assert_eq!(game.take_mouse_position_request(), Some((160, 100)));
        }
    }
}

#[test]
fn child_irq_chains_every_fourth_and_preserves_ail_remainder() {
    let Some(mut game) = fixture(14) else { return };
    game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
        .unwrap();
    for _ in 0..64 {
        game.retrace().unwrap();
    }
    let before = game.clock.ticks;
    let bios = game.bios_ticks();
    let initial = game.clock.ail_clock.accumulator_us();
    for child in 1..=100_u32 {
        game.clock
            .pit_clock
            .advance_units(0x4000 * VGA_DOT_CLOCK_HZ);
        let _ = game.service_pit_irq();
        assert_eq!(game.child_ticks(), Some(child));
        let total = initial + (child / 4) * AIL_MINIMUM_PERIOD_US;
        assert_eq!(game.clock.ticks - before, total / AIL_LEGACY_PERIOD_US);
        assert_eq!(game.bios_ticks() - bios, total / AIL_LEGACY_PERIOD_US);
        assert_eq!(
            game.clock.ail_clock.accumulator_us(),
            total % AIL_LEGACY_PERIOD_US
        );
    }
}

#[test]
fn physical_escape_cancels_memory_and_returns_through_room_fades() {
    let Some(mut game) = fixture(14) else { return };
    game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
        .unwrap();
    let mut seen_child = false;
    for _ in 0..120 {
        if game.active_child().is_some() {
            seen_child = true;
            game.queue_key('\u{1b}');
        }
        game.tick().unwrap();
        if seen_child && game.pending_child().is_none() {
            break;
        }
    }
    assert!(seen_child);
    assert_eq!(game.pending_child(), None);
    assert_eq!(game.scene.location, 14);
    assert_eq!(
        game.flags[0x24A], 1,
        "raw cancel2 must not become launcher success0"
    );
    assert!(!game.is_blocked());
    assert_eq!(
        game.clock.pit_clock.divisor(),
        u32::try_from(AIL_PIT_DIVISOR).unwrap()
    );
}

#[test]
fn pending_return_irq_is_delivered_before_room_setup() {
    let Some(mut game) = fixture(14) else { return };
    game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
        .unwrap();
    for _ in 0..64 {
        game.retrace().unwrap();
    }
    // Place the old counter in its low half so the completed count creates
    // a new PIC request; this is a hardware initial condition, not a delay.
    game.clock
        .pit_clock
        .advance_units(0x3000 * VGA_DOT_CLOCK_HZ);
    game.return_from_child(2).unwrap();
    assert!(game.clock.pit_clock.irq_pending());
    assert!(!game.is_blocked());
    let accumulator = game.clock.ail_clock.accumulator_us();
    game.advance_hardware(0, |_, _| {}).unwrap();
    assert!(!game.clock.pit_clock.irq_pending());
    assert!(game.is_blocked());
    assert_eq!(
        game.clock.ail_clock.accumulator_us(),
        (accumulator + AIL_MINIMUM_PERIOD_US) % AIL_LEGACY_PERIOD_US
    );
}

#[test]
fn child_irq_keyboard_does_not_append_parent_bios_actions() {
    let Some(mut game) = fixture(14) else { return };
    game.queue_key('p');
    game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
        .unwrap();
    for _ in 0..64 {
        game.retrace().unwrap();
    }
    assert_eq!(game.active_child(), Some(ChildLaunch::Memory));
    assert_eq!(game.input.keyboard.len(), 1);
    assert!(matches!(
        game.input.keyboard.front(),
        Some(crate::game::BufferedKey::Character('p'))
    ));

    // The child's IRQ1 consumes these scan codes without BIOS chaining.
    // Its parent buffer still contains the key queued before installation.
    game.queue_help();
    game.queue_inventory();
    game.queue_save_menu();
    game.queue_quit();
    for key in ['a', '1', '\r', '\u{8}'] {
        game.queue_key(key);
    }
    assert_eq!(game.input.keyboard.len(), 1);
    assert!(matches!(
        game.input.keyboard.front(),
        Some(crate::game::BufferedKey::Character('p'))
    ));
    assert!(!game.child.call.as_ref().unwrap().pressed.escape);

    game.set_child_key(ChildKey::Escape, true);
    game.set_child_key(ChildKey::Escape, false);
    let child = game.child.call.as_ref().unwrap();
    assert!(!child.held.escape, "the physical break clears held state");
    assert!(
        child.pressed.escape,
        "the make remains latched for the child"
    );
    assert_eq!(
        game.input.keyboard.len(),
        1,
        "Escape is not queued in the parent"
    );
}

#[test]
fn mplay_variants_select_original_assets_and_cancel_through_the_caller() {
    use crate::children::mplay::{Mplay, Variant};
    for (kind, location, actor, variant, continuation) in [
        (
            ChildLaunch::Popcorn,
            12,
            0,
            Variant::Popcorn,
            ChildReturn::Popcorn,
        ),
        (
            ChildLaunch::Strudel,
            20,
            0,
            Variant::Strudel,
            ChildReturn::Strudel,
        ),
        (
            ChildLaunch::Generator,
            11,
            0,
            Variant::Generator,
            ChildReturn::Generator,
        ),
        (
            ChildLaunch::Miniature,
            17,
            0,
            Variant::MiniFrank,
            ChildReturn::Miniature,
        ),
        (
            ChildLaunch::Miniature,
            17,
            0x24,
            Variant::MiniJenny,
            ChildReturn::Miniature,
        ),
    ] {
        let Some(mut game) = fixture(location) else {
            return;
        };
        game.actors.player_object_base = actor;
        game.start_child(kind, continuation).unwrap();
        for _ in 0..64 {
            game.retrace().unwrap();
        }
        assert_eq!(game.active_child(), Some(kind));
        let expected = Mplay::load(&game.data.root, variant).unwrap();
        let Some(Session::Mplay(actual)) = game.child.call.as_ref().unwrap().session.as_ref()
        else {
            panic!("launcher did not construct MPLAY for {kind:?}");
        };
        assert_eq!(
            actual.state().machine,
            expected.state().machine,
            "{variant:?}"
        );
        assert_eq!(actual.palette(), expected.palette(), "{variant:?}");

        // Actual module input produces raw 13, without injecting a
        // launcher result or changing a TOK success/failure condition.
        game.set_child_key(ChildKey::Escape, true);
        game.poll_child().unwrap();
        assert_eq!(
            game.active_child(),
            Some(kind),
            "publication still waits for retrace"
        );
        game.child_retrace().unwrap();
        assert_eq!(game.active_child(), None);
        assert_eq!(game.child.call.as_ref().unwrap().result, 13);
        assert_eq!(game.flags[0x248 + usize::from(kind)], 1);
        for _ in 0..80 {
            game.tick().unwrap();
            if game.pending_child().is_none() {
                break;
            }
        }
        assert_eq!(game.pending_child(), None, "{variant:?}");
        assert_eq!(game.scene.location, location);
        assert!(!game.is_blocked());
        assert_eq!(
            game.clock.pit_clock.divisor(),
            u32::try_from(AIL_PIT_DIVISOR).unwrap()
        );
        assert_eq!(
            game.flags[0x248 + usize::from(kind)],
            u8::from(kind != ChildLaunch::Popcorn)
        );
    }
}

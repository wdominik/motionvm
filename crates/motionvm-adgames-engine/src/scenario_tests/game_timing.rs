//! The original's blocking calls and the processing their callers own, held
//! to the order the disassembly shows.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game resources");
    let mixer = Arc::new(Mutex::new(Mixer::new(22_050)));
    let mut game = Game::new(data, mixer, 0, true).expect("game initialization");
    game.boot.phase = Phase::Play;
    Some(game)
}

// Independent aggregate of AIL's integer accumulator, not a call to
// the scheduler under test. The epoch is the engine's documented reset origin;
// these assertions do not establish the original DOS startup phase.
const FRAME_UNITS: u128 = 1_193_182 * 800 * 449;
const COMPLETE_UNITS: u128 = 1_193_182 * (800 * 449 - (800 * 412 - (399 * 800 + 200)));

fn irq_units(callbacks: u32) -> u128 {
    let fast_irqs = (u128::from(callbacks) * 54_925).div_ceil(8_333);
    fast_irqs * 9_943 * 25_175_000
}

fn capture_units(callbacks: u32) -> u128 {
    if callbacks == 0 {
        return 0;
    }
    COMPLETE_UNITS
        + irq_units(callbacks)
            .saturating_sub(COMPLETE_UNITS)
            .div_ceil(FRAME_UNITS)
            * FRAME_UNITS
}

fn retraces_after_callbacks(callbacks: u32) -> u128 {
    capture_units(callbacks) / FRAME_UNITS
}

fn callback_containing_retrace(retrace: u128) -> u32 {
    let mut callbacks = 0;
    while retraces_after_callbacks(callbacks) < retrace {
        callbacks += 1;
    }
    callbacks
}

fn next_retrace(game: &mut Game) {
    let until_retrace = FRAME_UNITS - game.elapsed_time_units() % FRAME_UNITS;
    game.advance_hardware(u64::try_from(until_retrace).unwrap(), |_, _| {})
        .unwrap();
}

fn finish_transition(game: &mut Game) -> u32 {
    let start = game.clock.ticks;
    for _ in 0..128 {
        if !game.is_blocked() {
            return game.clock.ticks - start;
        }
        game.tick().expect("transition");
    }
    panic!("transition did not finish within 128 game ticks");
}

fn atm() -> Option<Game> {
    let mut game = fixture()?;
    game.enter_location(45).unwrap();
    finish_transition(&mut game);
    Some(game)
}

#[test]
fn the_legacy_irq_follows_physical_time_and_does_not_dispatch_room_logic() {
    let Some(mut game) = fixture() else { return };
    game.scene.location = 45;
    game.scene.show_object(0x60);
    game.room.deadlines[2] = 1;
    let first_irq = u64::try_from(irq_units(1)).unwrap();
    game.advance_hardware(first_irq - 1, |game, _| {
        assert_eq!(game.clock.ticks, 0, "no early legacy callback");
    })
    .unwrap();
    assert_eq!(game.clock.ticks, 0);
    assert_eq!(game.next_tick_units(), 1);
    game.advance_hardware(1, |_, _| {}).unwrap();
    assert_eq!(game.clock.ticks, 1);
    assert_eq!(game.elapsed_time_units(), irq_units(1));
    assert_eq!(game.room.deadlines[2], 1);
    game.advance_hardware(game.next_tick_units(), |_, _| {})
        .unwrap();
    assert_eq!(game.clock.ticks, 2);
    assert_eq!(game.elapsed_time_units(), irq_units(2));
    assert_eq!(
        game.room.deadlines[2], 1,
        "ISR 0x401B0 does not call the room frame"
    );
    let until_retrace = FRAME_UNITS - game.elapsed_time_units() % FRAME_UNITS;
    game.advance_hardware(u64::try_from(until_retrace).unwrap(), |_, _| {})
        .unwrap();
    assert_eq!(
        game.room.deadlines[2], 0,
        "the resumed main loop consumes the deadline"
    );
    assert!(game.scene.object_drawn(0x61));
}

#[test]
fn replay_input_runs_in_the_irq_and_capture_returns_at_source_completion() {
    let Some(mut game) = fixture() else { return };
    game.scene.location = 45;
    game.account.atm_input = "/0".into();
    let mut audio_units = 0_u128;
    game.tick_with_input(
        |game| {
            assert_eq!(game.clock.ticks, 1);
            assert_eq!(game.elapsed_time_units(), irq_units(1));
            game.queue_key('1');
            Ok(())
        },
        |game| {
            assert_eq!(game.clock.ticks, 1);
            assert_eq!(game.elapsed_time_units(), capture_units(1));
            assert_eq!(
                game.account.atm_input, "/0",
                "this source completion precedes the first post-IRQ retrace"
            );
        },
        |_, units| audio_units += u128::from(units),
    )
    .unwrap();
    assert_eq!(audio_units, capture_units(1));
    assert_eq!(game.elapsed_time_units(), capture_units(1));
    assert_eq!(
        u128::from(game.next_tick_units()),
        irq_units(2) - capture_units(1)
    );
    let until_retrace = FRAME_UNITS - game.elapsed_time_units() % FRAME_UNITS;
    game.advance_hardware(u64::try_from(until_retrace).unwrap(), |_, _| {})
        .unwrap();
    assert_eq!(game.clock.ticks, 1);
    assert_eq!(game.account.atm_input, "/01");
}

#[test]
fn splitting_hardware_advancement_preserves_clocks_fades_and_cpu_state() {
    let Some(mut whole) = fixture() else { return };
    let Some(mut split) = fixture() else { return };
    for game in [&mut whole, &mut split] {
        game.scene.location = 45;
        game.scene.show_object(0x60);
        game.room.deadlines[2] = 20;
        game.presentation.palette.fill(63);
        game.fade_in();
    }
    let total = u64::try_from(capture_units(40)).unwrap();
    whole.advance_hardware(total, |_, _| {}).unwrap();
    let mut remaining = total;
    while remaining != 0 {
        // Deliberately stop between beam and IRQ boundaries, as GUI callbacks
        // do. Partitioning time must not itself run another frame.
        let part = remaining.min(u64::try_from(FRAME_UNITS).unwrap() / 3 + 17);
        split.advance_hardware(part, |_, _| {}).unwrap();
        remaining -= part;
    }
    assert_eq!(whole.clock.ticks, 40);
    assert_eq!(split.clock.ticks, whole.clock.ticks);
    assert_eq!(split.elapsed_time_units(), whole.elapsed_time_units());
    assert_eq!(split.next_tick_units(), whole.next_tick_units());
    assert_eq!(
        split.presentation.display_palette,
        whole.presentation.display_palette
    );
    assert_eq!(
        split.presentation.displayed_framebuffer.pixels,
        whole.presentation.displayed_framebuffer.pixels
    );
    assert_eq!(
        split.presentation.framebuffer.pixels,
        whole.presentation.framebuffer.pixels
    );
    assert_eq!(split.scene.frame, whole.scene.frame);
    assert_eq!(split.room.deadlines, whole.room.deadlines);
    assert_eq!(
        split.scene.last_animation_tick,
        whole.scene.last_animation_tick
    );
    assert_eq!(split.is_blocked(), whole.is_blocked());
    assert_eq!(
        split.room.deadlines[2], 0,
        "room callback ran after the fade returned"
    );
}

#[test]
fn wrapping_the_tick_counter_does_not_reset_the_physical_clocks() {
    let Some(mut game) = fixture() else { return };
    game.fade_in();
    game.clock.ticks = u32::MAX;
    game.tick_with_input(
        |game| {
            assert_eq!(game.clock.ticks, 0);
            assert_eq!(game.elapsed_time_units(), irq_units(1));
            Ok(())
        },
        |_| {},
        |_, _| {},
    )
    .unwrap();
    assert_eq!(game.clock.ticks, 0);
    assert_eq!(game.elapsed_time_units(), capture_units(1));
    assert_eq!(
        u128::from(game.next_tick_units()),
        irq_units(2) - capture_units(1)
    );
}

#[test]
fn account_time_reads_include_partial_irq_intervals_and_blocking_waits() {
    use crate::dos_clock::{DosClock, DosTime};
    let Some(mut game) = fixture() else { return };
    game.clock.dos_clock = DosClock::starting_at(DosTime {
        hour: 12,
        minute: 4,
        second: 59,
        centisecond: 99,
    });
    game.fade_in();
    let centisecond = 1_193_182 * 25_175_000 / 100;
    game.advance_hardware(centisecond - 1, |_, _| {}).unwrap();
    game.reveal_pin();
    assert_eq!(game.account.pin, *b"5904");
    game.advance_hardware(1, |_, _| {}).unwrap();
    game.reveal_pin();
    assert_eq!(game.account.pin, *b"0005");
    assert_eq!(game.clock.ticks, 0, "the first legacy IRQ has not occurred");
    assert!(game.is_blocked(), "civil time also passes inside a fade");
}

#[test]
fn direct_fade_waits_before_dac_writes_and_preserves_display_and_world() {
    let Some(mut game) = fixture() else { return };
    game.scene.location = 45;
    game.scene.show_object(0x60);
    game.presentation.palette.fill(63);
    game.presentation.display_palette.fill(17);
    game.presentation.displayed_framebuffer.clear(42);
    game.presentation.framebuffer.clear(13);
    game.subtitles.channels[2].countdown = 500;
    game.room.deadlines[2] = 5;
    let frames = game.scene.frame;
    game.fade_in();
    assert_eq!(
        game.presentation.display_palette, [17; 768],
        "arming does not write the DAC"
    );

    game.tick().unwrap();
    assert_eq!(retraces_after_callbacks(1), 4);
    assert_eq!(game.presentation.display_palette, [0; 768]);
    assert_eq!(game.clock.ticks, 1);
    assert_eq!(
        game.presentation.palette, [63; 768],
        "the source palette is retained"
    );

    while game.is_blocked() {
        assert_eq!(game.scene.frame, frames);
        assert_eq!(game.subtitles.channels[2].countdown, 500);
        assert_eq!(
            game.room.deadlines[2], 5,
            "the expired room deadline is not dispatched inside the fade"
        );
        assert!(
            game.presentation
                .displayed_framebuffer
                .pixels
                .iter()
                .all(|&pixel| pixel == 42)
        );
        assert!(
            game.presentation
                .framebuffer
                .pixels
                .iter()
                .all(|&pixel| pixel == 13)
        );
        game.tick().unwrap();
        let retraces = retraces_after_callbacks(game.clock.ticks);
        let level = u8::try_from((retraces / 4 - 1).min(16)).unwrap();
        assert_eq!(
            game.presentation.display_palette,
            [u8::try_from((u16::from(level) * 63) / 16).unwrap(); 768],
            "each DAC level follows exactly four more retraces"
        );
        assert_eq!(game.is_blocked(), retraces < 68);
    }
    assert_eq!(game.clock.ticks, callback_containing_retrace(68));
    assert_eq!(game.presentation.display_palette, [63; 768]);
    game.tick().unwrap();
    next_retrace(&mut game);
    assert_eq!(
        game.room.deadlines[2], 0,
        "the expired welcome timer runs after return"
    );
    assert!(game.scene.object_drawn(0x61));
    assert_eq!(game.subtitles.channels[2].countdown, 500 - game.clock.ticks);
}

#[test]
fn room_entry_publishes_between_ramps_and_restarts_animation_after_133_edges() {
    let Some(mut game) = fixture() else { return };
    game.presentation.palette.fill(63);
    game.presentation.display_palette.fill(63);
    game.presentation.displayed_framebuffer.clear(42);
    game.enter_location(45).unwrap();
    assert_eq!(
        game.room.deadlines[2], 100,
        "ATM deadline is armed before either fade"
    );
    assert_eq!(
        game.presentation.palette, [63; 768],
        "fade-out uses the preceding palette"
    );

    let mut new_room = None;
    for callback in 1..=callback_containing_retrace(133) {
        game.tick().unwrap();
        let retraces = retraces_after_callbacks(callback);
        assert_eq!(game.is_blocked(), retraces < 133);
        assert_eq!(game.scene.frame[0x60], 0);
        assert_eq!(game.room.deadlines[2], 100);
        if retraces < 65 {
            assert!(
                game.presentation
                    .displayed_framebuffer
                    .pixels
                    .iter()
                    .all(|&pixel| pixel == 42)
            );
            assert_eq!(game.presentation.palette, [63; 768]);
        } else if game.is_blocked() {
            assert_ne!(game.presentation.palette, [63; 768]);
            if let Some(pixels) = new_room {
                assert_eq!(game.presentation.displayed_framebuffer.pixels, pixels);
            } else {
                assert!(
                    game.presentation
                        .displayed_framebuffer
                        .pixels
                        .iter()
                        .any(|&pixel| pixel != 42)
                );
                assert_eq!(game.presentation.display_palette, [0; 768]);
                new_room = Some(game.presentation.displayed_framebuffer.pixels);
            }
        }
    }
    assert!(new_room.is_some(), "edge 65 publishes the new room");
    assert_eq!(game.clock.ticks, callback_containing_retrace(64 + 1 + 68));
    assert_eq!(game.presentation.display_palette, game.presentation.palette);
    assert_eq!(
        game.room.deadlines[2], 100,
        "fade completion must not rearm the deadline"
    );
    assert_eq!(
        game.scene.frame[0x60], 0,
        "room return resets the animation timestamp"
    );
    game.tick().unwrap();
    next_retrace(&mut game);
    assert_eq!(game.scene.frame[0x60], 1);
}

#[test]
fn boot_initialization_and_opening_wait_for_bank_entry_to_return() {
    let Some(mut game) = fixture() else { return };
    game.boot.skip_manual_check = true;
    game.boot().unwrap();
    assert_eq!(game.scene.location, 0);
    assert!(game.is_blocked());
    assert_eq!(game.boot.opening, 0);
    assert!(game.items.cursors[0x35] == 0);
    while game.is_blocked() {
        assert!(
            game.items.cursors[0x35] == 0,
            "camera grant follows manual-check return"
        );
        assert_eq!(game.flags[0x11], 0);
        game.tick().unwrap();
        assert!(game.clock.ticks <= callback_containing_retrace(133));
    }
    assert_eq!(game.clock.ticks, callback_containing_retrace(133));
    assert!(game.items.cursors[0x35] != 0);
    assert_eq!(game.flags[0x10], 1);
    assert_eq!(game.boot.opening, 1);
    assert_eq!(game.dialogue.item, 0);
    assert_eq!(game.flags[0x11], 1);
}

#[test]
fn keyboard_is_buffered_but_a_transient_mouse_press_during_fade_is_missed() {
    let Some(mut game) = atm() else { return };
    game.input.cursor = 6;
    game.input.mouse_x = 168;
    game.input.mouse_y = 156; // ATM zero polygon.
    game.fade_in();
    game.queue_key('1');
    game.input.set_mouse_button(1, true);
    for _ in 0..4 {
        game.tick().unwrap();
        assert!(game.is_blocked());
        assert_eq!(game.account.atm_input, "/0");
    }
    game.input.set_mouse_button(1, false);
    finish_transition(&mut game);
    game.tick().unwrap();
    assert_eq!(
        game.account.atm_input, "/01",
        "only the buffered key survives the blocked interval"
    );

    // A held button remains visible to the next INT 33h poll and acts once.
    game.fade_in();
    game.input.set_mouse_button(1, true);
    finish_transition(&mut game);
    for _ in 0..3 {
        game.tick().unwrap();
    }
    assert_eq!(
        game.account.atm_input, "/010",
        "held button is one sampled press, not repeated clicks"
    );
    game.input.set_mouse_button(1, false);
    game.tick().unwrap();
    assert_eq!(
        game.account.atm_input, "/010",
        "release does not activate an ordinary hotspot"
    );
}

#[test]
fn repeated_frame_calls_run_room_logic_without_advancing_animation_twice() {
    let Some(mut game) = atm() else { return };
    game.clock.ticks += 1;
    game.frame_step().unwrap();
    let frame = game.scene.frame[0x60];
    assert_eq!(frame, 1);
    for _ in 0..2 {
        game.scene.show_object(0x50);
        game.room.deadlines[1] = game.clock.ticks - 1;
        game.frame_step().unwrap();
        assert!(
            !game.scene.object_drawn(0x50),
            "room logic runs on every 0x18590 call"
        );
        assert_eq!(game.room.deadlines[1], 0);
        assert_eq!(
            game.scene.frame[0x60], frame,
            "animation advances once per even-clock change"
        );
    }
}

#[test]
fn natural_intro_completion_fades_out_but_escape_enters_the_next_room_directly() {
    let Some(mut natural) = fixture() else { return };
    natural.boot.phase = Phase::Intro;
    natural.scene.location = 48;
    natural.boot.skip_manual_check = true;
    natural.boot.intro.case = 55;
    natural.boot.intro.wait_kind = 0x63;
    natural.boot.intro.deadline = 0;
    natural.tick().unwrap();
    assert!(
        !natural.is_blocked(),
        "the IRQ itself does not check expiry"
    );
    next_retrace(&mut natural);
    assert!(natural.is_blocked());
    assert_eq!(
        natural.scene.location, 48,
        "natural completion first fades the intro picture out"
    );
    finish_transition(&mut natural);
    // Equality at tick zero is not expiry. The first retrace after the actual
    // IRQ observes tick one, then starts the 64+133-wait transition sequence.
    let first_expiry_retrace = irq_units(1) / FRAME_UNITS + 1;
    assert_eq!(
        natural.clock.ticks,
        callback_containing_retrace(first_expiry_retrace + 64 + 133)
    );
    assert_eq!(natural.scene.location, 0);
    assert_eq!(natural.boot.opening, 1);

    let Some(mut escape) = fixture() else { return };
    escape.boot.phase = Phase::Intro;
    escape.scene.location = 48;
    escape.boot.skip_manual_check = true;
    escape.key('\u{1b}').unwrap();
    assert!(escape.is_blocked());
    assert_eq!(
        escape.scene.location, 0,
        "Escape bypasses the intro's own final fade-out"
    );
    finish_transition(&mut escape);
    assert_eq!(escape.clock.ticks, callback_containing_retrace(133));
    assert_eq!(escape.boot.opening, 1);
}

#[test]
fn expired_intro_cases_chain_into_the_next_fade_without_publishing_a_world_frame() {
    let Some(mut game) = fixture() else { return };
    game.boot.phase = Phase::Intro;
    game.scene.location = 48;
    for object in 0x1D..=0x40 {
        game.scene.hide_object(object);
    }
    game.presentation.displayed_framebuffer.clear(42);
    game.presentation.framebuffer.clear(13);
    game.boot.intro.wait_kind = 0x63;
    game.boot.intro.deadline = 10; // Case 13's wait expires during case 14's ramp.
    crate::intro::run_case(&mut game, 14).unwrap();
    for _ in 1..callback_containing_retrace(68) {
        game.tick().unwrap();
        assert!(game.is_blocked());
        assert_eq!(game.boot.intro.case, 14);
    }
    game.tick().unwrap();
    assert_eq!(
        game.boot.intro.case, 16,
        "expired cases 14 and 15 have no intervening wait"
    );
    assert!(
        game.is_blocked(),
        "case 16's second fade begins immediately"
    );
    assert!(game.scene.object_drawn(0x28));
    assert!(game.scene.object_drawn(0x40));
    assert_eq!(game.scene.frame[0x28], 0);
    assert_eq!(game.scene.frame[0x40], 0);
    assert!(
        game.presentation
            .displayed_framebuffer
            .pixels
            .iter()
            .all(|&pixel| pixel == 42)
    );
    assert!(
        game.presentation
            .framebuffer
            .pixels
            .iter()
            .all(|&pixel| pixel == 13)
    );
}

#[test]
fn showing_an_already_drawn_object_preserves_its_animation_frame() {
    let Some(mut game) = atm() else { return };
    game.tick().unwrap();
    next_retrace(&mut game);
    assert_eq!(game.scene.frame[0x60], 1);
    game.scene.show_object(0x60);
    assert_eq!(
        game.scene.frame[0x60], 1,
        "0x13355 branches around the frame reset when already drawn"
    );
    game.scene.hide_object(0x60);
    game.scene.show_object(0x60);
    assert_eq!(
        game.scene.frame[0x60], 0,
        "a hidden-to-drawn transition resets animation"
    );
}

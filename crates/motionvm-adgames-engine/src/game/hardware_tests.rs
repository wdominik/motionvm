//! Cursor regressions around CRAZY 0x401B0/0x10010 and launcher 0x1B217.
use super::{Game, HardwareBoundary, HardwarePhase, HardwareRun, TickYield};
use crate::audio::Mixer;
use crate::children::ChildKey;
use crate::children::session::{ChildLaunch, ChildReturn};
use crate::data::GameData;
use crate::game::Phase;
use crate::timing::{PIT_INTERVAL_UNITS, VGA_DOT_CLOCK_HZ};
use std::sync::{Arc, Mutex};

pub(super) fn fixture() -> Option<Game> {
    let data = GameData::load(&motionvm_adgames_testutil::game_data()?).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 14, true).unwrap();
    game.boot.phase = Phase::Play;
    Some(game)
}

fn pending_legacy_irq(game: &mut Game) {
    while game.clock.ail_clock.accumulator_us() + crate::timing::AIL_MINIMUM_PERIOD_US
        < crate::timing::AIL_LEGACY_PERIOD_US
    {
        assert!(!game.clock.ail_clock.service_irq());
    }
    let period = game.clock.pit_clock.next_period_units().unwrap();
    game.clock.pit_clock.advance_units(period);
}

#[test]
fn crazy_401b0_zero_time_input_resumes_before_poll_without_repeating_cpu_or_irq() {
    let Some(mut game) = fixture() else { return };
    pending_legacy_irq(&mut game);
    let mut run = HardwareRun::new(0);
    let yielded = game
        .resume_hardware(&mut run, |_, _| panic!("zero time audio"))
        .unwrap();
    assert_eq!(yielded.boundary, HardwareBoundary::LegacyInput);
    assert_eq!(yielded.elapsed_units, 0);
    assert_eq!(run.phase, HardwarePhase::LoopPoll);
    assert_eq!(
        run.trace.iter().map(|e| e.0).collect::<Vec<_>>(),
        ["cpu", "irq", "input"]
    );
    assert_eq!(game.clock.ticks, 1);
    assert_eq!(run.remaining_units(), 0);
    let done = game
        .resume_hardware(&mut run, |_, _| panic!("zero time audio"))
        .unwrap();
    assert_eq!(done.boundary, HardwareBoundary::TimeLimit);
    assert_eq!(done.elapsed_units, 0);
    let trace = run.trace.clone();
    assert_eq!(
        game.resume_hardware(&mut run, |_, _| panic!("completed audio"))
            .unwrap(),
        done
    );
    assert_eq!(run.trace, trace);
    assert_eq!(run.trace.last().unwrap().0, "poll");
    assert_eq!(game.clock.ticks, 1);
}

#[test]
fn crazy_10010_yields_each_vga_edge_and_mixes_before_the_boundary() {
    let Some(mut game) = fixture() else { return };
    let mut run = HardwareRun::new(4 * PIT_INTERVAL_UNITS);
    let total = run.remaining_units();
    let mut mixed = 0;
    let mut elapsed = 0;
    let mut events = Vec::new();
    loop {
        let at = game.elapsed_time_units();
        let yielded = game
            .resume_hardware(&mut run, |game, units| {
                assert_eq!(game.elapsed_time_units(), u128::from(mixed));
                assert!(units > 0);
                mixed += units;
            })
            .unwrap();
        elapsed += yielded.elapsed_units;
        assert_eq!(
            game.elapsed_time_units() - at,
            u128::from(yielded.elapsed_units)
        );
        assert_eq!(mixed, elapsed);
        if yielded.boundary == HardwareBoundary::TimeLimit {
            break;
        }
        if yielded.boundary != HardwareBoundary::LegacyInput {
            events.push(yielded.boundary);
        }
    }
    assert_eq!(elapsed, total);
    assert!(events.len() > 20);
    for (index, event) in events.iter().enumerate() {
        assert_eq!(
            *event,
            if index % 2 == 0 {
                HardwareBoundary::FrameComplete
            } else {
                HardwareBoundary::Retrace
            }
        );
    }
    assert_eq!(run.trace.iter().filter(|e| e.0 == "cpu").count(), 1);
}

fn coincident(game: &mut Game) -> u64 {
    pending_legacy_irq(game);
    assert!(game.clock.pit_clock.take_pending_irq());
    // Select a synthetic beam phase to exercise equality, not a DOS phase claim.
    let until_irq = game.clock.pit_clock.next_period_units().unwrap();
    let until_complete = game.clock.vga_clock.next_event().0;
    assert!(until_complete > until_irq);
    assert!(
        game.clock
            .vga_clock
            .events_for(until_complete - until_irq)
            .is_empty()
    );
    until_irq
}

#[test]
fn crazy_401b0_coincident_frame_complete_follows_input_at_zero_additional_time() {
    let Some(mut game) = fixture() else { return };
    let duration = coincident(&mut game);
    let mut run = HardwareRun::new(duration);
    let first = game
        .resume_hardware(&mut run, |_, units| assert_eq!(units, duration))
        .unwrap();
    assert_eq!(first.boundary, HardwareBoundary::LegacyInput);
    assert_eq!(first.elapsed_units, duration);
    assert_eq!(run.phase, HardwarePhase::SegmentPoll);
    let next_capture = game.clock.vga_clock.frame_complete_at_or_after(0);
    assert!(next_capture > 0);
    let second = game
        .resume_hardware(&mut run, |_, _| panic!("duplicate audio"))
        .unwrap();
    assert_eq!(second.boundary, HardwareBoundary::FrameComplete);
    assert_eq!(second.elapsed_units, 0);
    assert_eq!(run.trace.last().unwrap().0, "frame_complete");
    assert_eq!(
        game.resume_hardware(&mut run, |_, _| panic!("duplicate audio"))
            .unwrap()
            .boundary,
        HardwareBoundary::TimeLimit
    );
    assert_eq!(
        game.clock.vga_clock.frame_complete_at_or_after(0),
        next_capture
    );
}

#[test]
fn crazy_401b0_tick_capture_selects_following_completion_when_irq_coincides() {
    let Some(mut game) = fixture() else { return };
    let duration = coincident(&mut game);
    let frame = crate::timing::TIME_UNITS_PER_SECOND / VGA_DOT_CLOCK_HZ * 800 * 449;
    game.tick_with_input(
        |game| {
            assert_eq!(game.elapsed_time_units(), u128::from(duration));
            Ok(())
        },
        |game| assert_eq!(game.elapsed_time_units(), u128::from(duration + frame)),
        |_, _| {},
    )
    .unwrap();
    assert_eq!(game.clock.ticks, 1);
}

#[test]
fn crazy_1b217_child_rate_and_restore_match_uninterrupted_reference() {
    let Some(mut old) = fixture() else { return };
    let Some(mut new) = fixture() else { return };
    for game in [&mut old, &mut new] {
        game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
            .unwrap();
    }
    let mut saw_child = false;
    let mut saw_restore = false;
    for _ in 0..250 {
        let mut reference = Vec::new();
        old.advance_uninterrupted(
            PIT_INTERVAL_UNITS,
            &mut reference,
            |game| {
                if game.active_child().is_some() {
                    game.set_child_key(ChildKey::Escape, true);
                }
                Ok(())
            },
            |_, _| {},
        )
        .unwrap();
        let mut run = HardwareRun::new(PIT_INTERVAL_UNITS);
        loop {
            let yielded = new.resume_hardware(&mut run, |_, _| {}).unwrap();
            if new.active_child().is_some() {
                saw_child = true;
                assert_eq!(new.clock.pit_clock.divisor(), 0x4000);
            }
            if saw_child && new.active_child().is_none() {
                saw_restore = true;
                assert_eq!(new.clock.pit_clock.divisor(), 9943);
            }
            match yielded.boundary {
                HardwareBoundary::LegacyInput => {
                    if new.active_child().is_some() {
                        new.set_child_key(ChildKey::Escape, true);
                    }
                }
                HardwareBoundary::TimeLimit => break,
                _ => {}
            }
        }
        assert_eq!(run.trace, reference);
        assert_eq!(
            format!("{:?}", old.inspect()),
            format!("{:?}", new.inspect())
        );
        assert_eq!(old.clock.pit_clock, new.clock.pit_clock);
        if saw_restore && new.child.call.is_none() {
            break;
        }
    }
    assert!(saw_child && saw_restore);
    assert!(
        new.child.call.is_none(),
        "restore fade must return to the parent caller"
    );
}

/// What one captured tick shows: its state, its picture, its palette and
/// the sound mixed for it.
fn captured_tick(game: &Game, sound: &[f32]) -> (String, Vec<u8>, Vec<u8>, Vec<u32>) {
    let frame = game.displayed_frame();
    (
        format!("{:?}", game.inspect()),
        frame.pixels.to_vec(),
        frame.palette.to_vec(),
        sound.iter().map(|s| s.to_bits()).collect(),
    )
}

/// Mixes `units` of `game`'s sound at the headless rate onto `sound`.
fn mix(
    game: &Game,
    budget: &mut crate::timing::SubTickAudioBudget,
    sound: &mut Vec<f32>,
    units: u64,
) {
    let frames = budget.frames(22050, units);
    let start = sound.len();
    sound.resize(start + frames * 2, 0.0);
    game.mixer().lock().unwrap().fill(&mut sound[start..]);
}

/// The replay's input for tick `t`: a walk across the room with a click.
fn room_input(game: &mut Game, t: u32) {
    match t {
        20 => game.input.set_mouse_position(200, 120),
        24 => game.input.set_mouse_button(1, true),
        26 => game.input.set_mouse_button(1, false),
        60 => game.input.set_mouse_position(40, 150),
        62 => game.input.set_mouse_button(2, true),
        64 => game.input.set_mouse_button(2, false),
        _ => {}
    }
}

/// The replay's input for tick `t` of a MEMORY practice: Escape held
/// from tick 120 on, which leaves the child and fades back to the parent.
fn child_input(game: &mut Game, t: u32) {
    if t == 120 {
        game.set_child_key(ChildKey::Escape, true);
    }
}

/// Runs `ticks` ticks of the replay schedule twice, once whole through
/// [`Game::tick_with_input`] and once resumed with limits that fall
/// anywhere, and holds every captured tick of the one to the other.
fn paused_anywhere(setup: impl Fn(&mut Game), input: fn(&mut Game, u32), ticks: u32) -> usize {
    let (Some(mut whole), Some(mut paused)) = (fixture(), fixture()) else {
        return 0;
    };
    setup(&mut whole);
    setup(&mut paused);
    let mut expected = Vec::new();
    let mut budget = crate::timing::SubTickAudioBudget::default();
    for t in 0..ticks {
        let sound = std::cell::RefCell::new(Vec::new());
        let mut captured = None;
        whole
            .tick_with_input(
                |game| {
                    input(game, t);
                    Ok(())
                },
                |game| captured = Some(captured_tick(game, &sound.borrow())),
                |game, units| mix(game, &mut budget, &mut sound.borrow_mut(), units),
            )
            .unwrap();
        expected.push(captured.unwrap());
    }
    // Limits that fall anywhere: a prime count of units, a sample's worth,
    // nothing at all, and more than a whole tick.
    let limits = [7_919, 1_362_247_164, 0, 10_000_000_000_000];
    let mut budget = crate::timing::SubTickAudioBudget::default();
    let mut tick = paused.begin_tick();
    let mut sound = Vec::new();
    let mut seen = Vec::new();
    let mut pauses = 0;
    let mut t = 0;
    for call in 0.. {
        if t == ticks {
            break;
        }
        let mut limit = limits[call % limits.len()];
        match paused
            .resume_tick(&mut tick, &mut limit, |game, units| {
                mix(game, &mut budget, &mut sound, units);
            })
            .unwrap()
        {
            TickYield::Input => input(&mut paused, t),
            TickYield::Paused => pauses += 1,
            TickYield::Captured => {
                seen.push(captured_tick(&paused, &sound));
                sound.clear();
                t += 1;
            }
        }
    }
    for (t, (seen, expected)) in seen.iter().zip(&expected).enumerate() {
        assert_eq!(seen.0, expected.0, "the state at tick {t}");
        assert!(seen.1 == expected.1, "the picture at tick {t}");
        assert!(seen.2 == expected.2, "the palette at tick {t}");
        assert!(seen.3 == expected.3, "the sound of tick {t}");
    }
    pauses
}

#[test]
fn the_tick_schedule_paused_anywhere_is_the_tick_schedule() {
    let pauses = paused_anywhere(|_| {}, room_input, 240);
    assert!(
        pauses == 0 || pauses > 500,
        "the limits paused the room: {pauses}"
    );
    let pauses = paused_anywhere(
        |game| {
            game.start_child(ChildLaunch::Memory, ChildReturn::MemoryPractice)
                .unwrap();
        },
        child_input,
        240,
    );
    assert!(
        pauses == 0 || pauses > 500,
        "the limits paused the child: {pauses}"
    );
}

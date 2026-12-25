//! The game through the contract, the way a window drives it.
//!
//! The game this file drives is Crazy Circus (adgames).

use motionvm_adgames::Front;
use motionvm_adgames_engine::input::Action;
use motionvm_playable::{
    Audible, AudioConfig, Button, Key, KeyPress, PcmSink, Playable, StartConfig,
};
use std::num::NonZeroU32;

/// The game opened straight into a room, past the intro and the question
/// from the manual, rendering its sound in steps of at most `quantum` frames.
fn front(quantum: u32) -> Option<Front> {
    front_heard(quantum, Audible::default())
}

/// The same with only `audible` of its sound to be heard.
fn front_heard(quantum: u32, audible: Audible) -> Option<Front> {
    let dir = motionvm_adgames_testutil::game_data()?;
    let data = motionvm_adgames_engine::data::GameData::load(&dir).unwrap();
    let mixer = std::sync::Arc::new(std::sync::Mutex::new(
        motionvm_adgames_engine::audio::Mixer::new(22_050),
    ));
    let mut front = Front::new(motionvm_adgames_engine::Game::new(data, mixer, 14, true).unwrap());
    let mut config = StartConfig::new(
        Default::default(),
        front.launch_switches(),
        [("wahnsinn", true)],
    )
    .unwrap();
    config.audio = AudioConfig {
        render_rate: NonZeroU32::new(22_050).unwrap(),
        quantum_frames: NonZeroU32::new(quantum).unwrap(),
    };
    config.audible = audible;
    front.start(&config, &mut ()).unwrap();
    Some(front)
}

/// Keeps what the game renders.
#[derive(Default)]
struct Recorded(Vec<[i16; 2]>);

impl PcmSink for Recorded {
    fn write(&mut self, frames: &[[i16; 2]]) {
        self.0.extend_from_slice(frames);
    }
}

/// Steps on to the next captured tick, rendering into `pcm`.
fn next_capture(front: &mut Front, pcm: &mut dyn PcmSink) {
    loop {
        front.step(pcm).unwrap();
        if front.captured() {
            return;
        }
    }
}

/// The cursor verb, `captures` ticks on.
fn cursor_after(front: &mut Front, captures: u32) -> i32 {
    for _ in 0..captures {
        next_capture(front, &mut ());
    }
    front.game().inspect().cursor
}

#[test]
fn a_tap_between_two_steps_is_seen_by_the_game() {
    let Some(mut front) = front(u32::MAX) else {
        return;
    };
    let before = cursor_after(&mut front, 50);
    front.button(Button::Right, true);
    front.button(Button::Right, false);
    assert_ne!(
        cursor_after(&mut front, 10),
        before,
        "a right click cycles the cursor even when it is over before the game polls"
    );
    // The same tap handed over at once, as a replay hands it over, is over
    // before the game polls and is never seen: the release waits for that.
    let Some(mut front) = self::front(u32::MAX) else {
        return;
    };
    let before = cursor_after(&mut front, 50);
    front.input(Action::RightClick);
    front.input(Action::RightRelease);
    assert_eq!(
        cursor_after(&mut front, 10),
        before,
        "a tap inside one tick is lost"
    );
}

#[test]
fn the_steps_the_sound_comes_in_change_nothing_the_game_does() {
    let run = |quantum| {
        let mut front = front(quantum)?;
        let mut ticks = Vec::new();
        for n in 0..300 {
            match n {
                40 => front.pointer(200, 120),
                50 => {
                    front.button(Button::Left, true);
                    front.button(Button::Left, false);
                }
                90 => front.pointer(40, 150),
                100 => {
                    front.button(Button::Right, true);
                    front.button(Button::Right, false);
                }
                150 => front.key_down(&KeyPress {
                    key: Key::Function(4),
                    text: None,
                    shift: false,
                    ctrl: false,
                    alt: false,
                }),
                _ => {}
            }
            let mut pcm = Recorded::default();
            next_capture(&mut front, &mut pcm);
            let state = format!("{:?}", front.game().inspect());
            let frame = front.frame();
            ticks.push((state, frame.pixels.pixels.clone(), frame.palette.raw, pcm.0));
        }
        Some(ticks)
    };
    let (Some(whole), Some(pieces)) = (run(u32::MAX), run(7)) else {
        return;
    };
    for (n, (whole, pieces)) in whole.iter().zip(&pieces).enumerate() {
        assert_eq!(whole.0, pieces.0, "the state at tick {n}");
        assert!(whole.1 == pieces.1, "the picture at tick {n}");
        assert!(whole.2 == pieces.2, "the palette at tick {n}");
        assert!(whole.3 == pieces.3, "the sound of tick {n}");
    }
    assert!(
        whole.iter().any(|tick| tick.3.iter().any(|&s| s != [0, 0])),
        "the comparison covers sound"
    );
}

/// What is heard is not what the game does: it waits for a voice that is
/// turned off as long as for one that sounds.
#[test]
fn what_is_heard_changes_nothing_the_game_does() {
    let run = |music, effects| {
        let mut front = front_heard(u32::MAX, Audible { music, effects })?;
        let mut pcm = Recorded::default();
        let mut states = Vec::new();
        for n in 0..300 {
            if n == 50 {
                front.pointer(200, 120);
                front.button(Button::Left, true);
                front.button(Button::Left, false);
            }
            next_capture(&mut front, &mut pcm);
            states.push(format!("{:?}", front.game().inspect()));
        }
        Some((states, pcm.0))
    };
    let Some(all) = run(true, true) else { return };
    for (music, effects) in [(false, true), (true, false), (false, false)] {
        let part = run(music, effects).unwrap();
        assert!(all.0 == part.0, "music {music}, effects {effects}");
        assert_eq!(all.1.len(), part.1.len());
        let silent = part.1.iter().all(|&s| s == [0, 0]);
        assert!(silent || music || effects, "nothing is heard");
    }
    assert!(all.1.iter().any(|&s| s != [0, 0]), "the run has sound");
}

#[test]
fn a_rate_other_than_the_games_own_is_refused() {
    let Some(dir) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    let mut front = Front::open(&dir).unwrap();
    assert_eq!(front.preferred_audio_rate(), NonZeroU32::new(22_050));
    let error = front.start(&StartConfig::default(), &mut ()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Crazy Circus renders its sound at 22050 Hz only, not 44100"
    );
}

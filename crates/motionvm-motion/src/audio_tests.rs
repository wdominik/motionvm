//! The front door held against the engine driven directly. The reference
//! runs each native step and renders each wait's sound whole, in one fill;
//! the front door cuts the same waits into quanta. Pictures, finished state,
//! diagnostics and every sample must come out the same, and the extra steps
//! must not show as native ones.

use super::*;
use motionvm_playable::{AudioConfig, ExactDuration, StartConfig};
use std::num::NonZeroU32;

#[derive(Default)]
struct Recording(Vec<[i16; 2]>);
impl PcmSink for Recording {
    fn write(&mut self, frames: &[[i16; 2]]) {
        self.0.extend_from_slice(frames);
    }
}

fn picture(game: &mut dyn Playable) -> (Vec<u8>, motionvm_playable::Palette) {
    let frame = game.frame();
    (frame.pixels.pixels.clone(), frame.palette.clone())
}

fn reference(dir: &Path, rate: u32) -> (Box<dyn Driven>, Box<dyn music::Renderer>) {
    let mut game = titles::open(dir).unwrap();
    let (audio, sink) =
        music::open_music(dir, game.generation(), rate, Default::default()).unwrap();
    game.set_music(sink);
    game.set_start_time(Default::default());
    game.start().unwrap();
    (game, audio)
}

#[test]
fn native_steps_and_pcm_match_on_both_music_stacks() {
    for dir in [
        motionvm_motion_testutil::gamedata_enviro(),
        motionvm_motion_testutil::gamedata_ds2(),
    ] {
        let Some(dir) = dir else {
            eprintln!("skipping: no Enviro or Dunkle Schatten 2 gamedata");
            continue;
        };
        compare(&dir);
    }
}

/// The reference takes each wait's commands and sound in one piece at the
/// wait's boundary; the front door may cut only the intervals between those
/// boundaries, at three quanta from far below a native wait to above it.
fn compare(dir: &Path) {
    let rate = 44_100u32;
    for quantum in [17, 441, 2048] {
        let (mut native, mut whole_audio) = reference(dir, rate);
        let mut front = MOTION.open(dir).unwrap();
        let mut config = StartConfig::default();
        config.audio = AudioConfig {
            render_rate: NonZeroU32::new(rate).unwrap(),
            quantum_frames: NonZeroU32::new(quantum).unwrap(),
        };
        let mut actual = Recording::default();
        front.start(&config, &mut actual).unwrap();
        assert!(actual.0.is_empty(), "startup invents no wait");
        let mut expected = Vec::new();
        let mut remainder = 0u128;
        let mut previous: Option<ExactDuration> = None;
        let mut steps = 0;
        for ordinal in 0..180 {
            // A quick click must survive the sound-only steps in between.
            if ordinal == 30 {
                native.button(motionvm_playable::Button::Left, true);
                native.button(motionvm_playable::Button::Left, false);
                front.button(motionvm_playable::Button::Left, true);
                front.button(motionvm_playable::Button::Left, false);
            }
            if ordinal == 80 {
                let press = motionvm_playable::KeyPress {
                    key: motionvm_playable::Key::Enter,
                    text: Some('\r'),
                    shift: false,
                    ctrl: false,
                    alt: false,
                };
                native.key_down(&press);
                front.key_down(&press);
            }
            // Compared as seconds: the front door's slices over its own
            // denominator, the native wait over the game's.
            let (target, native_den) = previous.map_or((0, 1), |w| {
                (
                    u128::from(w.units()),
                    u128::from(w.units_per_second().get()),
                )
            });
            let (mut covered, mut front_den) = (0u128, 1u128);
            let before = picture(front.as_mut());
            loop {
                if let Some(w) = front.frame_duration() {
                    covered += u128::from(w.units());
                    front_den = u128::from(w.units_per_second().get());
                }
                front.step(&mut actual).unwrap();
                steps += 1;
                assert!(covered * native_den <= target * front_den);
                if covered * native_den == target * front_den {
                    break;
                }
                assert_eq!(
                    picture(front.as_mut()),
                    before,
                    "audio yield advanced the native picture"
                );
            }
            let frames = previous.map_or(0, |wait| {
                let scaled = remainder + u128::from(wait.units()) * u128::from(rate);
                let base = u128::from(wait.units_per_second().get());
                remainder = scaled % base;
                usize::try_from(scaled / base).unwrap()
            });
            let mut block = vec![0; frames * 2];
            whole_audio.fill(&mut block);
            expected.extend_from_slice(block.as_chunks::<2>().0);
            native.step().unwrap();
            previous = native.frame_duration();
            let native_frame = native.frame();
            assert_eq!(
                picture(front.as_mut()),
                (
                    native_frame.pixels.pixels.clone(),
                    native_frame.palette.clone()
                ),
                "native step {ordinal}, quantum {quantum}"
            );
            assert_eq!(front.finished(), native.finished());
            assert_eq!(front.diagnostics(), native.diagnostics());
            assert_eq!(actual.0.len(), expected.len());
            if native.finished() {
                break;
            }
        }
        assert!(
            quantum != 17 || steps > 180,
            "the plan must take steps that only render sound"
        );
        assert_eq!(actual.0, expected, "PCM at quantum {quantum}");
    }
}

#[test]
fn a_missing_optional_audio_driver_is_diagnosed_without_stopping_play() {
    let Some(dir) = motionvm_motion_testutil::gamedata_ds2() else {
        eprintln!("skipping: no Dunkle Schatten 2 gamedata directory");
        return;
    };
    let mut front = Front {
        game: titles::open(&dir).unwrap(),
        dir: dir.join("nonexistent-audio-directory"),
        audio: None,
        clock: PcmClock::new(Default::default()),
        audio_error: None,
    };
    front.start(&StartConfig::default(), &mut ()).unwrap();
    front.step(&mut ()).unwrap();
    assert!(!front.finished());
    assert!(
        front
            .diagnostics()
            .iter()
            .any(|d| d.subject == "sound is off" && d.detail.contains("HMIMDRV.386"))
    );
}

//! Synthetic game proofs for the actual host helpers, without game files or
//! a window server. These test host ordering, not any original's behavior.

use crate::{cli, input, pacing, scale::PointerMap};
use motionvm_playable::{
    Button, ExactDuration, Frame, Framebuffer, Key, KeyPress, LaunchSwitch, LocalDateTime, Palette,
    PixelAspect, Playable, PointerPosition, Result, Size, StartConfig,
};
use std::collections::VecDeque;
use std::num::NonZeroU64;
use std::time::Duration;

const SWITCHES: &[LaunchSwitch] = &[
    LaunchSwitch {
        key: "skip-question",
        label: "Skip question",
        help: "Keep the opening sequence.",
        default: false,
    },
    LaunchSwitch {
        key: "show-hints",
        label: "Hints",
        help: "Show hints.",
        default: true,
    },
];

struct Fake {
    declarations: &'static [LaunchSwitch],
    started: Option<StartConfig>,
    waits: VecDeque<Option<ExactDuration>>,
    current: Option<ExactDuration>,
    consumed: Vec<Option<ExactDuration>>,
    pointer: PointerPosition,
    request: Option<PointerPosition>,
    calls: Vec<String>,
    end: bool,
    fail: bool,
    samples: u64,
    startup: Option<ExactDuration>,
    sample_remainder: u64,
    pixels: Framebuffer,
    palette: Palette,
}

impl Fake {
    fn new() -> Self {
        Self {
            declarations: SWITCHES,
            started: None,
            waits: VecDeque::new(),
            current: wait(0),
            consumed: Vec::new(),
            pointer: PointerPosition { x: 0, y: 0 },
            request: None,
            calls: Vec::new(),
            end: false,
            fail: false,
            samples: 0,
            startup: None,
            sample_remainder: 0,
            pixels: Framebuffer::new(4, 3),
            palette: Palette::default(),
        }
    }
    fn render_time(
        &mut self,
        wait: Option<ExactDuration>,
        pcm: &mut dyn motionvm_playable::PcmSink,
    ) {
        if let Some(wait) = wait {
            let rate = self
                .started
                .as_ref()
                .map_or(1000, |c| c.audio.render_rate.get());
            let scaled = wait.units() * u64::from(rate) + self.sample_remainder;
            let frames = scaled / wait.units_per_second();
            self.sample_remainder = scaled % wait.units_per_second();
            let block = vec![
                [i16::try_from(self.consumed.len()).unwrap(); 2];
                usize::try_from(frames).unwrap()
            ];
            pcm.write(&block);
            self.samples += frames;
        }
    }
    fn reset(&mut self, p: PointerPosition) {
        self.pointer = p;
        self.request = Some(p);
        self.calls.push("reset".into());
    }
}

fn wait(n: u64) -> Option<ExactDuration> {
    Some(ExactDuration::new(n, NonZeroU64::new(1000).unwrap()))
}

impl Playable for Fake {
    fn name(&self) -> &str {
        "Synthetic game"
    }
    fn display_size(&self) -> Size {
        Size {
            width: 4,
            height: 3,
        }
    }
    fn launch_switches(&self) -> &[LaunchSwitch] {
        self.declarations
    }
    fn start(
        &mut self,
        config: &StartConfig,
        _pcm: &mut dyn motionvm_playable::PcmSink,
    ) -> Result<()> {
        config.validate(self.launch_switches())?;
        self.started = Some(config.clone());
        self.render_time(self.startup, _pcm);
        Ok(())
    }
    fn step(&mut self, _pcm: &mut dyn motionvm_playable::PcmSink) -> Result<()> {
        if self.fail {
            return Err("synthetic step error".into());
        }
        self.render_time(self.current, _pcm);
        // A palette-only publication is still a new visible state.
        self.palette.raw[0] = u8::try_from(self.consumed.len() % 64).unwrap();
        self.consumed.push(self.current);
        if let Some(wait) = self.waits.pop_front() {
            self.current = wait;
        }
        Ok(())
    }
    fn pointer(&mut self, x: i32, y: i32) {
        self.pointer = PointerPosition { x, y };
        self.request = None;
        self.calls.push(format!("move {x} {y}"));
    }
    fn take_pointer_request(&mut self) -> Option<PointerPosition> {
        self.calls.push("take".into());
        self.request.take()
    }
    fn button(&mut self, _: Button, down: bool) {
        self.calls.push(format!("button {down}"));
    }
    fn key_down(&mut self, p: &KeyPress) {
        self.calls.push(format!("down {:?}", p.key));
    }
    fn key_up(&mut self, p: &KeyPress) {
        self.calls.push(format!("up {:?}", p.key));
    }
    fn text(&mut self, text: &str, origin: Option<&KeyPress>) {
        self.calls.push(format!("text {text:?} {origin:?}"));
    }
    fn frame(&mut self) -> Frame<'_> {
        Frame {
            pixels: &self.pixels,
            palette: &self.palette,
        }
    }
    fn frame_duration(&self) -> Option<ExactDuration> {
        self.current
    }
    fn finished(&self) -> bool {
        self.end
    }
}

#[test]
fn launch_validates_before_start_and_help_uses_opened_game() {
    let mut game = Fake::new();
    let args = ["--skip-question", "somewhere"].map(str::to_owned);
    let options = cli::parse_args(&args).unwrap();
    let local = LocalDateTime::from_ymd_hms_nano(2024, 2, 29, 23, 59, 59, 999_999_999).unwrap();
    let config = cli::start_config(&game, local, &options.switches).unwrap();
    game.start(&config, &mut ()).unwrap();
    let received = game.started.unwrap();
    assert_eq!(received.local_time, local);
    assert!(received.switches["skip-question"]);
    assert!(received.switches["show-hints"]);
    game.started = None;
    let defaults = cli::start_config(&game, LocalDateTime::default(), &[]).unwrap();
    assert!(!defaults.switches["skip-question"]);
    assert_eq!(
        defaults.local_time.nanos_since_midnight(),
        43_200_000_000_000
    );
    let help = cli::game_usage(&game).unwrap();
    for text in [
        "--skip-question",
        "Skip question",
        "Keep the opening sequence.",
        "default: false",
    ] {
        assert!(help.contains(text));
    }
    assert!(cli::start_config(&game, local, &["unknown".into()]).is_err());
    assert!(
        cli::start_config(
            &game,
            local,
            &["skip-question".into(), "skip-question".into()]
        )
        .is_err()
    );
    for args in [
        vec!["--skip-question", "--skip-question"],
        vec!["--loc", "1", "--loc", "2"],
        vec!["-h", "--help"],
    ] {
        assert!(cli::parse_args(&args.into_iter().map(str::to_owned).collect::<Vec<_>>()).is_err());
    }
}

#[test]
fn invalid_or_conflicting_declarations_are_rejected() {
    let mut game = Fake::new();
    for key in [
        "help",
        "loc",
        "entry",
        "no-sound",
        "no-music",
        "no-effects",
        "",
        "Bad",
        "two--words",
        "a=b",
        "-x",
    ] {
        let declarations = Box::leak(
            vec![LaunchSwitch {
                key,
                label: "x",
                help: "x",
                default: false,
            }]
            .into_boxed_slice(),
        );
        game.declarations = declarations;
        assert!(cli::game_usage(&game).is_err(), "{key}");
        assert!(cli::start_config(&game, LocalDateTime::default(), &[]).is_err());
    }
    game.declarations = Box::leak(vec![SWITCHES[0], SWITCHES[0]].into_boxed_slice());
    assert!(cli::game_usage(&game).is_err());
}

#[test]
fn waits_are_queried_after_step_and_previous_wait_is_consumed_once() {
    let mut game = Fake::new();
    game.current = wait(500);
    game.waits = [wait(2), wait(3), wait(7)].into();
    let mut steps = 0;
    let result = pacing::batch(
        &mut game,
        &mut (),
        &mut pacing::Pacer::default(),
        &mut steps,
        || Duration::ZERO,
    )
    .unwrap();
    assert_eq!(result.spent, Duration::from_millis(12));
    assert_eq!(steps, 3);
    assert_eq!(game.consumed, [wait(500), wait(2), wait(3)]);
    assert_eq!(game.frame_duration(), wait(7));
}

#[test]
fn zero_waits_unpaced_end_errors_and_both_batch_guards() {
    let mut game = Fake::new();
    let mut steps = 0;
    let mut pacer = pacing::Pacer::default();
    assert_eq!(
        pacing::batch(&mut game, &mut (), &mut pacer, &mut steps, || {
            Duration::ZERO
        })
        .unwrap()
        .spent,
        Duration::ZERO
    );
    assert_eq!(steps, 64);
    steps = 0;
    pacing::batch(&mut game, &mut (), &mut pacer, &mut steps, || {
        Duration::from_millis(20)
    })
    .unwrap();
    assert_eq!(steps, 1);
    game.current = None;
    assert_eq!(
        pacing::batch(&mut game, &mut (), &mut pacer, &mut steps, || {
            Duration::ZERO
        })
        .unwrap()
        .spent,
        pacing::FRAME
    );
    game.end = true;
    assert!(
        pacing::batch(&mut game, &mut (), &mut pacer, &mut steps, || {
            Duration::ZERO
        })
        .unwrap()
        .finished
    );
    game.fail = true;
    assert!(
        pacing::batch(&mut game, &mut (), &mut pacer, &mut steps, || {
            Duration::ZERO
        })
        .err()
        .unwrap()
        .contains("synthetic step error")
    );
}

#[test]
fn current_input_supersedes_reset_before_request_is_taken() {
    let mut game = Fake::new();
    let center = PointerPosition { x: 2, y: 1 };
    let mut cache = (0, 0);
    game.reset(center);
    game.button(Button::Left, true);
    game.pointer(3, 2);
    input::finish_pointer(&mut game, &mut cache, |_| {
        panic!("the move superseded the reset")
    })
    .unwrap();
    assert_eq!(game.calls, ["reset", "button true", "move 3 2", "take"]);
    game.reset(center);
    input::finish_pointer(&mut game, &mut cache, |p| {
        assert_eq!(p, center);
        Ok(())
    })
    .unwrap();
    assert_eq!(cache, (2, 1));
    assert_eq!(game.pointer, center);
    input::finish_pointer(&mut game, &mut cache, |_| panic!("one shot")).unwrap();
    game.pointer(3, 2);
    assert_eq!(game.pointer, PointerPosition { x: 3, y: 2 });
    game.reset(center);
    cache = (3, 2);
    assert_eq!(
        input::finish_pointer(&mut game, &mut cache, |_| Err("warp failed".into())),
        Err("warp failed".into())
    );
    assert_eq!(cache, (3, 2));
    assert_eq!(
        game.pointer, center,
        "OS failure must not undo the logical reset"
    );
}

#[test]
fn pointer_mapping_round_trips_every_pixel_with_aspect_margins_and_hidpi() {
    for aspect in [
        PixelAspect::default(),
        PixelAspect {
            width: 5,
            height: 6,
        },
    ] {
        for window in [
            (320, 200),
            (961, 801),
            (1922, 1602),
            (1601, 1201),
            (100, 70),
        ] {
            let map = PointerMap::new((320, 200), aspect, window);
            for y in 0..200 {
                for x in 0..320 {
                    let p = PointerPosition { x, y };
                    let physical = map.to_window(p);
                    assert_eq!(map.to_game(physical.0, physical.1), p);
                }
            }
            assert_eq!(map.to_game(-10.0, -10.0), PointerPosition { x: 0, y: 0 });
        }
    }
}

#[test]
fn key_then_text_once_with_origin_controls_repeat_and_independent_commit() {
    let mut game = Fake::new();
    let press = KeyPress {
        key: Key::Letter(b'Q'),
        text: Some('q'),
        shift: false,
        ctrl: false,
        alt: true,
    };
    input::key(&mut game, &press, true, Some("q"));
    assert_eq!(
        game.calls,
        [
            format!("down {:?}", press.key),
            format!("text {:?} {:?}", "q", Some(&press))
        ]
    );
    input::key(&mut game, &press, true, Some("ab"));
    assert_eq!(
        game.calls.len(),
        4,
        "typematic repeats once with the complete string"
    );
    input::key(&mut game, &press, false, Some("q"));
    assert_eq!(game.calls.len(), 5, "release does not type");
    game.text("漢字", None);
    assert_eq!(game.calls.last().unwrap(), "text \"漢字\" None");
    for (key, text) in [
        (Key::Escape, "\u{1b}"),
        (Key::Enter, "\r"),
        (Key::Backspace, "\u{8}"),
        (Key::Space, " "),
    ] {
        let press = KeyPress { key, ..press };
        let before = game.calls.len();
        input::key(&mut game, &press, true, None);
        assert_eq!(game.calls.len(), before + 2);
        assert_eq!(
            game.calls.last().unwrap(),
            &format!("text {text:?} {:?}", Some(&press))
        );
    }
}

/// No optional method is implemented here, so the contract defaults themselves
/// are exercised rather than a fake copy of those defaults.
struct Basic(Fake);
impl Playable for Basic {
    fn name(&self) -> &str {
        self.0.name()
    }
    fn display_size(&self) -> Size {
        self.0.display_size()
    }
    fn start(
        &mut self,
        config: &StartConfig,
        _pcm: &mut dyn motionvm_playable::PcmSink,
    ) -> Result<()> {
        config.validate(self.launch_switches())
    }
    fn step(&mut self, _pcm: &mut dyn motionvm_playable::PcmSink) -> Result<()> {
        self.0.step(&mut ())
    }
    fn pointer(&mut self, x: i32, y: i32) {
        self.0.pointer(x, y);
    }
    fn button(&mut self, button: Button, down: bool) {
        self.0.button(button, down);
    }
    fn key_down(&mut self, key: &KeyPress) {
        self.0.key_down(key);
    }
    fn frame(&mut self) -> Frame<'_> {
        self.0.frame()
    }
    fn frame_duration(&self) -> Option<ExactDuration> {
        self.0.frame_duration()
    }
    fn finished(&self) -> bool {
        self.0.finished()
    }
}

struct SyntheticFamily;
impl motionvm_playable::Family for SyntheticFamily {
    fn name(&self) -> &'static str {
        "Synthetic family"
    }
    fn games(&self) -> &'static [motionvm_playable::GameCard] {
        static CARDS: [motionvm_playable::GameCard; 1] = [motionvm_playable::GameCard::new(
            "Synthetic game",
            "Synthetic",
            "no files",
        )];
        &CARDS
    }
    fn detect(&self, _: &std::path::Path) -> Option<motionvm_playable::GameCard> {
        Some(self.games()[0])
    }
    fn open(&self, _: &std::path::Path) -> Result<Box<dyn Playable>> {
        Ok(Box::new(Basic(Fake::new())))
    }
}

#[test]
fn a_synthetic_family_can_leave_all_host_additions_at_their_defaults() {
    use motionvm_playable::Family;
    let mut game = SyntheticFamily
        .open(std::path::Path::new("unused"))
        .unwrap();
    assert!(game.launch_switches().is_empty());
    let config = cli::start_config(game.as_ref(), LocalDateTime::default(), &[]).unwrap();
    game.start(&config, &mut ()).unwrap();
    assert!(game.take_pointer_request().is_none());
    game.text("typed", None);
    game.modifiers(true, true, true);
    game.wheel(1.0, 2.0);
    game.seed(17);

    assert_eq!(game.frame().pixels.pixels, vec![0; 12]);
    let mut invalid = config;
    invalid.switches.insert("unknown".into(), true);
    assert!(game.start(&invalid, &mut ()).is_err());
}

#[derive(Default)]
struct PcmRecording(Vec<[i16; 2]>);
impl motionvm_playable::PcmSink for PcmRecording {
    fn write(&mut self, frames: &[[i16; 2]]) {
        self.0.extend_from_slice(frames);
    }
}

#[test]
fn pcm_belongs_to_previous_wait_and_redraws_never_synthesize() {
    let mut game = Fake::new();
    game.current = wait(500);
    game.waits = [wait(2), wait(3), wait(7)].into();
    let mut pcm = PcmRecording::default();
    let mut pacer = pacing::Pacer::default();
    let mut steps = 0;
    pacing::batch(&mut game, &mut pcm, &mut pacer, &mut steps, || {
        Duration::ZERO
    })
    .unwrap();
    assert_eq!(game.samples, 505);
    assert_eq!(pcm.0.len(), 505);
    assert_eq!(&pcm.0[..500], &[[0, 0]; 500]);
    assert_eq!(&pcm.0[500..502], &[[1, 1]; 2]);
    assert_eq!(&pcm.0[502..], &[[2, 2]; 3]);
    let palette = game.frame().palette.clone();
    let consumed = game.consumed.clone();
    // A held window redraws without stepping.
    for _ in 0..10 {
        assert_eq!(game.frame().palette, &palette);
    }
    assert_eq!(steps, 3);
    assert_eq!(pcm.0.len(), 505);
    assert_eq!(game.consumed, consumed);
    game.current = None;
    pacing::batch(&mut game, &mut pcm, &mut pacer, &mut steps, || {
        Duration::from_millis(20)
    })
    .unwrap();
    assert_eq!(pcm.0.len(), 505, "unpaced wall time is not audio time");
    assert_ne!(game.frame().palette, &palette, "palette-only publication");
}

#[test]
fn output_loss_quiet_and_frame_reads_do_not_change_simulation() {
    let run = |pcm: &mut dyn motionvm_playable::PcmSink, reads: bool| {
        let mut game = Fake::new();
        game.current = wait(7);
        let mut pacer = pacing::Pacer::default();
        let mut steps = 0;
        for _ in 0..100 {
            game.key_down(&KeyPress {
                key: Key::Enter,
                text: None,
                shift: false,
                ctrl: false,
                alt: false,
            });
            pacing::batch(&mut game, pcm, &mut pacer, &mut steps, || {
                Duration::from_millis(25)
            })
            .unwrap();
            if reads {
                let _ = game.frame();
                let _ = game.frame();
            }
        }
        (game.samples, game.consumed, game.calls, game.palette)
    };
    let recorded = run(&mut PcmRecording::default(), true);
    assert_eq!(recorded, run(&mut (), false));
    assert_eq!(recorded, run(&mut crate::pcm::Queue::default(), true));
    // Four hundred frames of room, and nobody reading them.
    let (mut queue, _drain) = crate::pcm::Queue::new(1000, 1000);
    assert_eq!(recorded, run(&mut queue, false));
    assert_eq!(
        queue.counts(),
        (0, recorded.0 - 400),
        "a full device queue drops output only"
    );
}

#[test]
fn startup_pcm_uses_its_own_interval_and_validation_precedes_audio() {
    let mut game = Fake::new();
    game.startup = wait(7);
    let mut config = StartConfig::default();
    config.audio.render_rate = std::num::NonZeroU32::new(1000).unwrap();
    let mut pcm = PcmRecording::default();
    config.switches.insert("unknown".into(), true);
    assert!(game.start(&config, &mut pcm).is_err());
    assert!(pcm.0.is_empty());
    config.switches.clear();
    game.start(&config, &mut pcm).unwrap();
    assert_eq!(pcm.0.len(), 7);
    game.step(&mut pcm).unwrap();
    assert_eq!(pcm.0.len(), 7, "a step with no time adds no samples");
    game.current = wait(3);
    game.end = true;
    pacing::batch(
        &mut game,
        &mut pcm,
        &mut pacing::Pacer::default(),
        &mut 0,
        || Duration::ZERO,
    )
    .unwrap();
    assert_eq!(
        pcm.0.len(),
        10,
        "the ending step still delivers its elapsed interval"
    );
    game.fail = true;
    assert!(game.step(&mut pcm).is_err());
    assert_eq!(pcm.0.len(), 10, "a failed step invents no output");
}

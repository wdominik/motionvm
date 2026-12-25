//! The adgames family's front door: the crate a window reaches the family
//! through, and the only one that names both the engine and the contract.
//!
//! The engine runs on exact hardware time — the PIT, the VGA beam and the
//! sound card, each on its own clock — and drives itself through one timer
//! tick at a time: a PIT period or VGA event at a time up to the game's timer
//! interrupt, then on to the first frame completed after it. A step here is
//! one such stretch, or part of one when the window asks for its sound in
//! smaller pieces; a part ends between two hardware events, so where the
//! steps fall changes nothing the game does.
//!
//! The window's input reaches the game as it comes, the way a mouse driver
//! and a keyboard controller take it: the game reads the state when it
//! polls. Only a release waits — until the press has been down through one
//! whole tick, so the game has polled it once — or a tap shorter than the
//! game's poll would never be seen at all. A replay's input is handed over
//! at the timer interrupt instead, which is where the recordings of the
//! original inject it.

mod saves;

use std::path::{Path, PathBuf};

use motionvm_adgames_engine::audio::{MIX_RATE, Mixer, SharedMixer};
use motionvm_adgames_engine::data::GameData;
use motionvm_adgames_engine::dos_clock::{DosClock, DosTime};
use motionvm_adgames_engine::input::{Action, ChildKey};
use motionvm_adgames_engine::{BiosClock, SubTickAudioBudget, TIME_UNITS_PER_SECOND};
use motionvm_adgames_engine::{Game, TickRun, TickYield};
use motionvm_playable::{
    Button, Diagnostic, ExactDuration, Family, Frame, Framebuffer, GameCard, Key, KeyPress,
    LaunchSwitch, LocationRequest, Palette, PcmSink, PixelAspect, Playable, PointerPosition,
    Result, Size, StartConfig,
};

/// The rate the game's sound is rendered at, the only one it is right at.
const RENDER_RATE: u32 = MIX_RATE;

/// The picture's size: VGA mode 13h.
const SIZE: Size = Size {
    width: 320,
    height: 200,
};

/// The game's one launch switch, which the original takes as the argument
/// `WAHNSINN`.
const SWITCHES: &[LaunchSwitch] = &[LaunchSwitch {
    key: "wahnsinn",
    label: "WAHNSINN",
    help: "skip the question from the manual at startup, as the game's own WAHNSINN argument does",
    default: false,
}];

/// The game's card.
const CRAZY: GameCard = GameCard::new(
    "Crazy Circus",
    "crazy",
    "the CRAZY-CD folder of the CD: CRAZY.EXE, FILES.NDX, FILES.TOC and the rest",
);

/// The family, as a window's roster lists it.
#[derive(Debug)]
pub struct Adgames;

/// The one value of [`Adgames`], for a roster line to point at.
pub static ADGAMES: Adgames = Adgames;

impl Family for Adgames {
    fn name(&self) -> &'static str {
        "adgames"
    }

    fn games(&self) -> &'static [GameCard] {
        std::slice::from_ref(&CRAZY)
    }

    /// A directory holding the game's program and its file index.
    fn detect(&self, dir: &Path) -> Option<GameCard> {
        ["CRAZY.EXE", "FILES.NDX", "FILES.TOC"]
            .iter()
            .all(|name| dir.join(name).is_file())
            .then_some(CRAZY)
    }

    fn open(&self, dir: &Path) -> Result<Box<dyn Playable>> {
        Ok(Box::new(Front::open(dir)?))
    }
}

/// One opened game behind the contract.
///
/// Public for the family's tools, which replay recorded input through the
/// same door a window uses and read the engine's state between steps.
#[derive(Debug)]
pub struct Front {
    /// The engine.
    game: Game,
    /// Where the engine is in its tick.
    tick: TickRun,
    /// The length of the next step, in the engine's time units; `None`
    /// until the game has started.
    wait: Option<u64>,
    /// Whether the last step ended where a tick's picture is complete.
    captured: bool,
    /// The longest step the window wants, in the same units.
    quantum: u64,
    /// A replay's input, waiting for the next timer interrupt, oldest first.
    replay: Vec<Action>,
    /// Button and held-key transitions from the window that wait for the
    /// game to see the press before them, oldest first.
    transitions: std::collections::VecDeque<Action>,
    /// How many ticks have been captured, which is how a press is known to
    /// have been polled.
    captures: u64,
    /// The capture count when the last press reached the game.
    pressed_at: Option<u64>,
    /// Where the game last asked the platform's pointer to jump to, until
    /// the window takes it or the hand moves on.
    pointer_request: Option<PointerPosition>,
    /// The levels of Ctrl and Alt last reported, which the child programs
    /// read as held keys.
    modifiers: (bool, bool),
    /// The fraction of a sample each hardware stretch leaves over.
    budget: SubTickAudioBudget,
    /// The mixer's output for one stretch, before it is made into frames.
    mixed: Vec<f32>,
    /// The same, as the contract's frames.
    frames: Vec<[i16; 2]>,
    /// A BIOS tick count a replay pins in place of the one the start time
    /// implies.
    bios_ticks: Option<u32>,
    /// Where saving goes, once the window has said.
    saves: Option<PathBuf>,
    /// What went wrong reading or writing a save, for the diagnostics.
    save_errors: Vec<String>,
    /// The picture as the contract shows it, row by row.
    picture: Framebuffer,
    /// The palette that goes with it.
    palette: Palette,
}

impl Front {
    /// Opens the game in `dir`, ready for [`Playable::start`].
    pub fn open(dir: &Path) -> Result<Self> {
        Self::open_at(dir, None)
    }

    /// Opens the game in `dir` the same way, but past the intro and its
    /// selection, in room `start` — for a replay that begins where a
    /// recording does. `None` is [`Self::open`].
    pub fn open_at(dir: &Path, start: Option<u32>) -> Result<Self> {
        let data = GameData::load(dir)?;
        let mixer: SharedMixer =
            std::sync::Arc::new(std::sync::Mutex::new(Mixer::new(RENDER_RATE)));
        Ok(Self::new(Game::new(
            data,
            mixer,
            start.unwrap_or(0),
            start.is_some(),
        )?))
    }

    /// Wraps a game the caller has built itself.
    pub fn new(game: Game) -> Self {
        Self {
            tick: game.begin_tick(),
            game,
            wait: None,
            captured: false,
            quantum: u64::MAX,
            replay: Vec::new(),
            transitions: std::collections::VecDeque::new(),
            captures: 0,
            pressed_at: None,
            pointer_request: None,
            modifiers: (false, false),
            budget: SubTickAudioBudget::default(),
            mixed: Vec::new(),
            frames: Vec::new(),
            bios_ticks: None,
            saves: None,
            save_errors: Vec::new(),
            picture: Framebuffer::new(SIZE.width, SIZE.height),
            palette: Palette::from_6bit(&[]),
        }
    }

    /// Pins the BIOS tick count at startup, for a replay recorded on a
    /// machine whose counter did not follow its clock. Called before
    /// [`Playable::start`]; without it the count is the one the start time
    /// implies, as on a PC that set both at boot.
    pub fn pin_bios_ticks(&mut self, ticks: u32) {
        self.bios_ticks = Some(ticks);
    }

    /// Holds an input change given in the engine's own terms, for a tool
    /// replaying recorded input. It reaches the game at the next timer tick,
    /// as the window's input does.
    pub fn input(&mut self, action: Action) {
        if matches!(action, Action::Move { .. }) {
            self.pointer_request = None;
        }
        self.replay.push(action);
    }

    /// The engine, for a tool that reads its state between steps.
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// Whether the last step ended at the first frame completed after a
    /// timer tick — the picture a replay of the original records for it.
    pub fn captured(&self) -> bool {
        self.captured
    }

    /// Hands a button or held-key transition over, in order, as soon as the
    /// press before it has been seen.
    fn transition(&mut self, action: Action) {
        self.transitions.push_back(action);
        self.settle();
    }

    /// Hands over every waiting transition that may go: a release only once
    /// two ticks have been captured since its press — one whole tick with
    /// the button down, polled at least once.
    fn settle(&mut self) {
        while let Some(&action) = self.transitions.front() {
            let release = matches!(
                action,
                Action::LeftRelease | Action::RightRelease | Action::ChildKey { held: false, .. }
            );
            if release && self.pressed_at.is_some_and(|at| self.captures < at + 2) {
                break;
            }
            if !release {
                self.pressed_at = Some(self.captures);
            }
            action.apply(&mut self.game);
            self.transitions.pop_front();
        }
    }

    /// Runs the hardware for `units`, rendering its sound into `pcm` as it
    /// passes and handing the held input over at the timer interrupt.
    fn run(&mut self, mut units: u64, pcm: &mut dyn PcmSink) -> Result<()> {
        self.captured = false;
        loop {
            let Self {
                game,
                tick,
                budget,
                mixed,
                frames,
                ..
            } = self;
            let yielded = game.resume_tick(tick, &mut units, |game, units| {
                let count = budget.frames(RENDER_RATE, units);
                if count == 0 {
                    return;
                }
                mixed.clear();
                mixed.resize(count * 2, 0.0);
                // A panic elsewhere leaves the mixer's state whole.
                game.mixer()
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .fill(mixed);
                frames.clear();
                frames.extend(
                    mixed
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|&[l, r]| [sample(l), sample(r)]),
                );
                pcm.write(frames);
            })?;
            // A driver reset moves the game's pointer; a replayed move from
            // before it is older than the reset and must not undo it.
            if let Some((x, y)) = self.game.take_mouse_position_request() {
                self.pointer_request = Some(PointerPosition { x, y });
                self.replay
                    .retain(|action| !matches!(action, Action::Move { .. }));
            }
            match yielded {
                TickYield::Input => {
                    for action in self.replay.drain(..) {
                        action.apply(&mut self.game);
                    }
                }
                TickYield::Captured => {
                    self.captured = true;
                    self.captures += 1;
                    break;
                }
                TickYield::Paused => break,
            }
        }
        self.save_errors.extend(self.game.take_save_errors());
        self.settle();
        Ok(())
    }

    /// The next step's length: the rest of the engine's stretch, or one
    /// quantum.
    fn next_wait(&self) -> u64 {
        self.tick.stretch_remaining().min(self.quantum)
    }
}

/// One mixed sample as the contract's: the mixer's `[-1, 1]` scaled to 16
/// bits and cut toward zero.
#[expect(
    clippy::as_conversions,
    reason = "a float has no conversion to an integer but the cast; the mixer clamps to [-1, 1], so it never saturates"
)]
fn sample(value: f32) -> i16 {
    (value.clamp(-1.0, 1.0) * 32767.0) as i16
}

/// The child programs' held keys, by the key that holds them.
fn child_key(key: Key) -> Option<ChildKey> {
    match key {
        Key::Escape => Some(ChildKey::Escape),
        Key::Space => Some(ChildKey::Space),
        Key::Letter(b'R') => Some(ChildKey::Restart),
        Key::Letter(b'X') => Some(ChildKey::X),
        _ => None,
    }
}

/// The child programs' Ctrl and Alt, pressed or released as their levels
/// go from `before` to `after`, each `(ctrl, alt)`.
fn modifier_changes(before: (bool, bool), after: (bool, bool)) -> impl Iterator<Item = Action> {
    [
        (before.0, after.0, ChildKey::Control),
        (before.1, after.1, ChildKey::Alt),
    ]
    .into_iter()
    .filter(|(was, is, _)| was != is)
    .map(|(_, held, key)| Action::ChildKey { key, held })
}

/// What a key press asks of the game's own keyboard reader.
fn command(press: &KeyPress) -> Option<Action> {
    match press.key {
        Key::Letter(b'Q') if press.alt => Some(Action::Quit),
        Key::Function(1) => Some(Action::Help),
        Key::Function(4) => Some(Action::Inventory),
        Key::Function(5) => Some(Action::SaveMenu),
        Key::Escape => Some(Action::Key('\u{1b}')),
        Key::Backspace => Some(Action::Key('\u{8}')),
        Key::Enter => Some(Action::Key('\r')),
        Key::Space => Some(Action::Key(' ')),
        // With Alt or Ctrl held the BIOS reports no character.
        _ if press.alt || press.ctrl => None,
        _ => press.text.map(Action::Key),
    }
}

impl Playable for Front {
    fn name(&self) -> &str {
        CRAZY.name
    }

    fn display_size(&self) -> Size {
        SIZE
    }

    /// 320×200 on a 4:3 monitor.
    fn pixel_aspect(&self) -> PixelAspect {
        PixelAspect {
            width: 5,
            height: 6,
        }
    }

    fn start(&mut self, config: &StartConfig, _pcm: &mut dyn PcmSink) -> Result<()> {
        config.validate(SWITCHES)?;
        if config.audio.render_rate.get() != RENDER_RATE {
            return Err(format!(
                "Crazy Circus renders its sound at {RENDER_RATE} Hz only, not {}",
                config.audio.render_rate
            )
            .into());
        }
        let quantum = u128::from(config.audio.quantum_frames.get())
            * u128::from(TIME_UNITS_PER_SECOND)
            / u128::from(RENDER_RATE);
        self.quantum = u64::try_from(quantum).unwrap_or(u64::MAX).max(1);
        // A panic elsewhere leaves the mixer's state whole.
        self.game
            .mixer()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .set_heard(config.audible.music, config.audible.effects);
        let nanos = config.local_time.nanos_since_midnight();
        // Each field is below 60, the time being within one day.
        let field = |n: u64| u8::try_from(n).unwrap_or(u8::MAX);
        let time = DosTime {
            hour: field(nanos / 3_600_000_000_000),
            minute: field(nanos / 60_000_000_000 % 60),
            second: field(nanos / 1_000_000_000 % 60),
            centisecond: field(nanos / 10_000_000 % 100),
        };
        let wahnsinn = config.switches.get("wahnsinn").copied().unwrap_or(false);
        let bios_ticks = self
            .bios_ticks
            .unwrap_or_else(|| BiosClock::from_time(time).ticks());
        self.game
            .configure_boot(wahnsinn, DosClock::starting_at(time), bios_ticks);
        self.game.boot()?;
        // The schedule begins where startup left the hardware.
        self.tick = self.game.begin_tick();
        self.wait = Some(self.next_wait());
        Ok(())
    }

    fn preferred_audio_rate(&self) -> Option<std::num::NonZeroU32> {
        std::num::NonZeroU32::new(RENDER_RATE)
    }

    fn launch_switches(&self) -> &[LaunchSwitch] {
        SWITCHES
    }

    fn step(&mut self, pcm: &mut dyn PcmSink) -> Result<()> {
        let units = self.wait.ok_or("the game has not started")?;
        self.run(units, pcm)?;
        self.wait = Some(self.next_wait());
        Ok(())
    }

    fn pointer(&mut self, x: i32, y: i32) {
        self.pointer_request = None;
        Action::Move { x, y }.apply(&mut self.game);
    }

    fn take_pointer_request(&mut self) -> Option<PointerPosition> {
        self.pointer_request.take()
    }

    fn button(&mut self, which: Button, down: bool) {
        let action = match (which, down) {
            (Button::Left, true) => Action::LeftClick,
            (Button::Left, false) => Action::LeftRelease,
            (Button::Right, true) => Action::RightClick,
            (Button::Right, false) => Action::RightRelease,
            _ => return,
        };
        self.transition(action);
    }

    fn key_down(&mut self, press: &KeyPress) {
        if let Some(key) = child_key(press.key) {
            self.transition(Action::ChildKey { key, held: true });
        }
        if let Some(action) = command(press) {
            action.apply(&mut self.game);
        }
    }

    fn key_up(&mut self, press: &KeyPress) {
        if let Some(key) = child_key(press.key) {
            self.transition(Action::ChildKey { key, held: false });
        }
    }

    fn modifiers(&mut self, _shift: bool, ctrl: bool, alt: bool) {
        for action in modifier_changes(self.modifiers, (ctrl, alt)) {
            self.transition(action);
        }
        self.modifiers = (ctrl, alt);
    }

    fn frame(&mut self) -> Frame<'_> {
        let shown = self.game.displayed_frame();
        shown.copy_rows(&mut self.picture.pixels);
        self.palette = Palette::from_6bit(shown.palette);
        Frame {
            pixels: &self.picture,
            palette: &self.palette,
        }
    }

    fn frame_duration(&self) -> Option<ExactDuration> {
        const UNITS_PER_SECOND: std::num::NonZeroU64 =
            std::num::NonZeroU64::new(TIME_UNITS_PER_SECOND).unwrap();
        self.wait
            .map(|units| ExactDuration::new(units, UNITS_PER_SECOND))
    }

    fn set_saves(&mut self, dir: &Path) -> Result<()> {
        let own = motionvm_playable::resolve_dir(dir)?.join(CRAZY.short);
        self.game
            .set_save_storage(Box::new(saves::Directory::new(own.clone())));
        self.saves = Some(own);
        Ok(())
    }

    fn saves(&self) -> Option<&Path> {
        self.saves.as_deref()
    }

    fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut notes: Vec<Diagnostic> = self
            .save_errors
            .iter()
            .map(|error| Diagnostic {
                subject: "saving",
                detail: error.clone(),
            })
            .collect();
        let music_off = self
            .game
            .mixer()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .music_off()
            .map(str::to_owned);
        if let Some(why) = music_off {
            notes.push(Diagnostic {
                subject: "sound is off",
                detail: format!("{why}; the game plays without music"),
            });
        }
        notes
    }

    fn finished(&self) -> bool {
        self.game.has_exited()
    }

    /// Refused: the program decides where it begins while it boots — the
    /// intro, or the room its menu selects — and a request arrives after
    /// the boot. A room asked for then would be one the program never
    /// entered, with none of what entering it sets up.
    fn request_location(&mut self, at: LocationRequest) -> Result<()> {
        Err(format!(
            "Crazy Circus begins where its program begins and cannot be started in \
             room {}",
            at.location
        )
        .into())
    }
}

#[cfg(test)]
mod tests;

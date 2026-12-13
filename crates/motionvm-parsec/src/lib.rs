//! The PARSEC family's front door: the crate a window reaches the family
//! through, and the only one that names both the engine and the contract.
//!
//! The engine drives a game through its own [`Runtime`], shaped method for
//! method like the contract's [`Playable`]; the contract is not the
//! family's, so the one cannot simply be the other, and this crate is where
//! they meet. The front door owns synthesis and subdivides native waits. A
//! window holds a roster of families and nothing else, and this family is one
//! line of it: [`PARSEC`].
//!
//! Sound: the engine leaves its driver calls as bytes over its own
//! `MusicSink`, and never learns the codec; [`Playable::start`] pairs
//! it here with `motionvm_psm`'s player of the game's own `MUSADL.DRV` and
//! its `DMABLAST.DRV` — both handed over by the engine as bytes.

#[cfg(test)]
mod audio_tests;
mod music;

use std::path::Path;

use motionvm_parsec_engine::{Game, Runtime, Title};
use motionvm_parsec_formats::detect;
use motionvm_playable::{
    Button, Diagnostic, Family, Frame, GameCard, KeyPress, LocationRequest, PcmClock, PcmSink,
    PixelAspect, Playable, Result, Size,
};

/// The family, as a window's roster lists it.
#[derive(Debug)]
pub struct Parsec;

/// The one value of [`Parsec`], for a roster line to point at.
pub static PARSEC: Parsec = Parsec;

/// A game's card, from the names the engine keeps for it.
fn card(title: Title) -> GameCard {
    GameCard::new(title.name(), title.short(), title.needs())
}

impl Family for Parsec {
    fn name(&self) -> &'static str {
        "PARSEC"
    }

    /// The games the engine plays.
    fn games(&self) -> &'static [GameCard] {
        static CARDS: std::sync::OnceLock<Vec<GameCard>> = std::sync::OnceLock::new();
        CARDS.get_or_init(|| Title::ALL.into_iter().map(card).collect())
    }

    /// A directory holding the game's room container.
    fn detect(&self, dir: &Path) -> Option<GameCard> {
        detect::identify(dir).map(card)
    }

    fn open(&self, dir: &Path) -> Result<Box<dyn Playable>> {
        Ok(playable(Box::new(Game::open(dir)?)))
    }
}

/// A runtime the family opened itself, behind the contract.
///
/// What [`Family::open`] does after the engine has opened a game, for a
/// caller that has to touch the engine first — one that skips the title
/// program through `Game::skip_title`, say, before it drives the game the
/// way a window does.
pub fn playable(game: Box<dyn Runtime>) -> Box<dyn Playable> {
    Box::new(Front {
        game,
        audio: None,
        clock: PcmClock::new(Default::default()),
        audio_error: None,
    })
}

/// The front door's own face of the contract: one opened game, driven
/// through the engine's [`Runtime`]. Input and pictures forward; the reason
/// they have to is the orphan rule, and this is the crate it lands in. A step
/// does more: it renders the music for the wait the game asked for, then lets
/// the game take its next native step once that wait is over.
struct Front {
    /// The opened game.
    game: Box<dyn Runtime>,
    /// The music player, rendered on the game's own thread so that every
    /// sample is made whether or not a device is listening. `None` when the
    /// drivers would not open — see `audio_error`.
    audio: Option<Box<dyn music::Renderer>>,
    /// Splits the game's waits into the sample counts rendered for them.
    clock: PcmClock,
    /// Why the music would not open, reported with the diagnostics: the game
    /// is playable without it.
    audio_error: Option<String>,
}

impl Playable for Front {
    fn name(&self) -> &str {
        self.game.name()
    }

    fn display_size(&self) -> Size {
        self.game.display_size()
    }

    fn pixel_aspect(&self) -> PixelAspect {
        self.game.pixel_aspect()
    }

    fn seed(&mut self, seed: u64) {
        self.game.seed(seed);
    }

    fn start(
        &mut self,
        config: &motionvm_playable::StartConfig,
        _pcm: &mut dyn PcmSink,
    ) -> Result<()> {
        config.validate(self.launch_switches())?;
        self.clock = PcmClock::new(config.audio);
        match (|| {
            let driver = self.game.music_driver()?;
            let dac = self.game.dac_driver()?;
            music::open_music(&driver, dac, config.audio.render_rate.get())
        })() {
            Ok((renderer, sink)) => {
                self.audio = Some(renderer);
                self.game.set_music(sink);
            }
            Err(e) => self.audio_error = Some(e.to_string()),
        }
        Ok(self.game.start()?)
    }

    fn step(&mut self, pcm: &mut dyn PcmSink) -> Result<()> {
        let Self {
            game, audio, clock, ..
        } = self;
        clock.advance(
            pcm,
            |out| {
                if let Some(audio) = audio {
                    audio.fill(out.as_flattened_mut());
                }
            },
            || {
                game.step()?;
                Ok(game.frame_duration())
            },
        )
    }

    fn pointer(&mut self, x: i32, y: i32) {
        self.game.pointer(x, y);
    }

    fn button(&mut self, which: Button, down: bool) {
        self.game.button(which, down);
    }

    fn key_down(&mut self, press: &KeyPress) {
        self.game.key_down(press);
    }

    fn key_up(&mut self, press: &KeyPress) {
        self.game.key_up(press);
    }

    fn frame(&mut self) -> Frame<'_> {
        self.game.frame()
    }

    fn frame_duration(&self) -> Option<motionvm_playable::ExactDuration> {
        self.clock.frame_duration()
    }

    fn set_saves(&mut self, dir: &Path) -> Result<()> {
        Ok(self.game.set_saves(dir)?)
    }

    fn saves(&self) -> Option<&Path> {
        self.game.saves()
    }

    fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut notes = self.game.diagnostics();
        if let Some(error) = &self.audio_error {
            notes.push(Diagnostic {
                subject: "sound is off",
                detail: error.clone(),
            });
        }
        notes
    }

    fn finished(&self) -> bool {
        self.game.finished()
    }

    fn request_location(&mut self, at: LocationRequest) -> Result<()> {
        Ok(self.game.request_location(at)?)
    }

    fn start_location(&self) -> Option<i32> {
        self.game.start_location()
    }

    fn location_name(&self) -> Option<&str> {
        self.game.location_name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch directory holding empty files of these names.
    fn holding(name: &str, files: &[&str]) -> std::path::PathBuf {
        let dir = motionvm_parsec_testutil::saves_dir(&format!("ds1-front-{name}"));
        for f in files {
            std::fs::write(dir.join(f), b"").expect("a scratch file");
        }
        dir
    }

    #[test]
    fn the_roster_lists_what_plays() {
        let names: Vec<&str> = PARSEC.games().iter().map(|c| c.name).collect();
        assert_eq!(
            names,
            [
                "Dunkle Schatten",
                "Captain Zins",
                "Bi-Fi 2 - Action in Hollywood"
            ]
        );
    }

    #[test]
    fn the_room_container_is_claimed() {
        let dir = holding("ds1", &["DSROOM.DAT"]);
        let found = PARSEC.detect(&dir).expect("claimed");
        assert_eq!(found.short, "Dunkle Schatten");
        assert_eq!(found.needs, "RESOURCE/DSROOM.DAT beside XP01.EXE");
    }

    #[test]
    fn the_second_title_s_room_container_is_claimed() {
        let dir = holding("capzins", &["CZROOM.DAT"]);
        let found = PARSEC.detect(&dir).expect("claimed");
        assert_eq!(found.short, "Captain Zins");
        assert_eq!(found.needs, "RESOURCE/CZROOM.DAT beside XP01.EXE");
    }

    #[test]
    fn the_third_title_s_room_container_is_claimed() {
        let dir = holding("bifi2", &["BFROOM.DAT"]);
        let found = PARSEC.detect(&dir).expect("claimed");
        assert_eq!(found.short, "Bi-Fi 2");
        assert_eq!(found.needs, "RESOURCE/BFROOM.DAT beside XP01.EXE");
    }

    #[test]
    fn a_directory_without_a_title_is_not_claimed() {
        assert_eq!(PARSEC.detect(&holding("none", &["README.TXT"])), None);
    }

    /// Driven through the contract alone, the game starts, steps and lends
    /// a frame of the size it says.
    #[test]
    fn a_game_plays_through_the_contract() {
        let Some(dir) = motionvm_parsec_testutil::gamedata_ds1() else {
            eprintln!("skipping: no Dunkle Schatten gamedata directory");
            return;
        };
        let mut game = PARSEC.open(&dir).expect("open");
        assert_eq!(
            game.pixel_aspect(),
            PixelAspect {
                width: 5,
                height: 6
            }
        );
        game.start(&motionvm_playable::StartConfig::default(), &mut ())
            .expect("start");
        game.request_location(LocationRequest::at(2))
            .expect("the Zimmer");
        assert_eq!(game.start_location(), Some(2));
        game.step(&mut ()).expect("a step");
        assert!(!game.finished());
        let size = game.display_size();
        let shown = game.frame();
        assert_eq!(
            (shown.pixels.width, shown.pixels.height),
            (size.width, size.height)
        );
    }

    /// The same through the contract for *Captain Zins*: it starts, is
    /// sent to its first location, steps and lends a frame.
    #[test]
    fn the_second_title_plays_through_the_contract() {
        let Some(dir) = motionvm_parsec_testutil::gamedata_capzins() else {
            eprintln!("skipping: no Captain Zins gamedata directory");
            return;
        };
        let mut game = PARSEC.open(&dir).expect("open");
        game.start(&motionvm_playable::StartConfig::default(), &mut ())
            .expect("start");
        game.request_location(LocationRequest::at(1))
            .expect("the Wohnung");
        assert_eq!(game.start_location(), Some(1));
        game.step(&mut ()).expect("a step");
        assert!(!game.finished());
        let size = game.display_size();
        let shown = game.frame();
        assert_eq!(
            (shown.pixels.width, shown.pixels.height),
            (size.width, size.height)
        );
    }
}

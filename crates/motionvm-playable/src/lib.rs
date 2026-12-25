//! The contract between the window and a game, whatever engine runs it.
//!
//! Everything about a *game* crosses through this crate and nothing else
//! does: an engine implements what is declared here, the window calls it, and
//! neither ever names the other. What an engine measured from its original —
//! its formats, its words, its timing — stays on the engine's side of the
//! line; what a platform owns — the window, the devices, the event loop —
//! stays on the window's.

mod audio;
mod start;
pub use audio::{AudioConfig, PcmClock, PcmSink};
mod time;
pub use start::{Audible, LaunchSwitch, LaunchValues, StartConfig};
pub use time::{ExactDuration, LocalDateTime};

pub use motionvm_render::{Frame, Framebuffer, Palette};

/// How big a game's picture is, in its own pixels.
///
/// A struct and not a pair for the reason [`PixelAspect`] is one: two numbers
/// of the same type in a tuple invite each other's place, and a picture
/// composed at the transposed size is plausible enough to ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// Pixels per row.
    pub width: u16,
    /// Rows.
    pub height: u16,
}

/// The shape of one of a game's pixels on its original monitor, as the
/// familiar pixel aspect ratio: width to height. Square is 1:1; the era's
/// 320×200 mode, filling a 4:3 monitor, is 5:6 — each pixel six units tall
/// for five wide.
///
/// A struct and not a pair, because a pair invites the two numbers in the
/// wrong order, and a picture squashed by a swapped aspect looks plausible
/// enough to ship. Buildable literally, like [`KeyPress`], so a test can
/// name one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelAspect {
    /// Horizontal units of the ratio.
    pub width: u32,
    /// Vertical units of the ratio.
    pub height: u32,
}

/// Square pixels, the default shape.
impl Default for PixelAspect {
    fn default() -> Self {
        Self {
            width: 1,
            height: 1,
        }
    }
}

/// The error a game answers with when opening or running fails.
///
/// A box rather than an enum, because no caller on the window's side ever
/// branches on a case: the window prints the message, shows it in a dialog,
/// or degrades the one feature it belongs to. Each engine keeps its own rich
/// error type behind this, and its `Display` output *is* the message a player
/// reads — so an engine's messages are part of what its tests pin down.
/// `Send + Sync`, so that opening a game — the slowest thing a window does —
/// can move to a worker thread the day a window wants a splash screen; a
/// family's error type has to clear the same bar.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Result over the contract's [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// A physical key, by position — what a scan code names, not what the layout
/// types. [`Key::Other`] stands for every key without a variant here: such a
/// press still carries its [`KeyPress::text`], which is all an engine can read
/// off it.
///
/// `non_exhaustive`, so a key the contract learns to name later — a wheel
/// click, a keypad — is an addition and not a breakage: every match on this
/// enum carries a catch-all arm from day one.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A letter key, named by its US-layout capital: `Key::Letter(b'A')` is
    /// the key in A's position whatever the layout in force makes of it.
    /// Values outside `b'A'..=b'Z'` name no key.
    Letter(u8),
    /// A function key: `Key::Function(1)` is F1.
    Function(u8),
    /// A digit key in the top row, by position: `Key::Digit(1)` is the key
    /// that types `1` on a US layout, whatever the layout in force types —
    /// which is the half a layout like AZERTY takes away from
    /// [`KeyPress::text`]. Values outside `0..=9` name no key.
    Digit(u8),
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
    /// The left arrow.
    Left,
    /// The right arrow.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Insert.
    Insert,
    /// Delete.
    Delete,
    /// Enter.
    Enter,
    /// Escape.
    Escape,
    /// Backspace.
    Backspace,
    /// Tab.
    Tab,
    /// The space bar.
    Space,
    /// Plus on the numeric keypad, a key of its own beside the top row's.
    KeypadPlus,
    /// Minus on the numeric keypad.
    KeypadMinus,
    /// Any key without a variant of its own.
    Other,
}

/// A position in the game's own pixels: where the game asks the platform's
/// pointer to go. The window maps it through the same scale and margins it
/// draws the picture with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerPosition {
    /// Horizontal game coordinate.
    pub x: i32,
    /// Vertical game coordinate.
    pub y: i32,
}

/// A mouse button, as the platform names it.
///
/// `non_exhaustive` like [`Key`]: a wheel or a middle button the contract
/// learns to name later is an addition, not a breakage.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The left button.
    Left,
    /// The right button.
    Right,
}

/// One key press, as the platform reports it: the physical key, what the
/// layout in force makes of it, and the modifiers that were down.
///
/// Deliberately this crate's own type rather than a windowing library's,
/// so that a test can build one — a translator with no test is how cursor
/// keys end up on the floor. The platform fills it from its own events;
/// what an engine's scripts read out of a press is that engine's translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPress {
    /// The physical key, by position.
    pub key: Key,
    /// The character this press types under the layout in force, if any.
    pub text: Option<char>,
    /// Shift was down.
    pub shift: bool,
    /// Ctrl was down.
    pub ctrl: bool,
    /// Alt was down.
    pub alt: bool,
}

/// A game a window can drive, whichever engine runs it.
///
/// What a window needs: start it, step it, feed it input, take the picture
/// and the palette, know how long a frame lasts, give it music and a place
/// to save, ask whether it has ended. The methods with default bodies are
/// the optional affordances — saving, a location request — which a
/// game without the concept simply leaves alone. The engine behind
/// it stays out of reach — a window that could reach in and move the game's
/// state would be able to produce a picture the original never could.
///
/// `Send`, so a window may open a game on a worker thread — opening is the
/// slowest thing a window does — and move it back. `Sync` is deliberately
/// not promised: a game is driven from one thread at a time.
pub trait Playable: Send {
    /// The game's full name, as a window shows it.
    ///
    /// Words and not a roster type, because the roster is the family's own:
    /// what a window does with the answer — a title bar — needs a string.
    fn name(&self) -> &str;
    /// The size of the picture [`Playable::frame`] answers with.
    ///
    /// Constant for the game's lifetime, like [`Playable::pixel_aspect`]: a
    /// window may cache both, and a family whose original switches modes
    /// mid-run renders into one size and says so here.
    fn display_size(&self) -> Size;
    /// The shape of one of that picture's pixels on the game's own monitor.
    /// Square unless the game says otherwise: the display modes of the time
    /// were all shown on 4:3 screens, and a mode whose grid is not 4:3 had
    /// pixels stretched to make up the difference. A window that wants to
    /// show the picture as its first players saw it scales its two axes in
    /// this ratio. Constant for the game's lifetime, like
    /// [`Playable::display_size`].
    fn pixel_aspect(&self) -> PixelAspect {
        PixelAspect::default()
    }
    /// Reseeds whatever the game draws random numbers from, called before
    /// [`Playable::start`] and not again.
    ///
    /// The default body ignores it, which is right for a game with nothing
    /// random in it. A game that has something is expected to be *repeatable*
    /// without this call — the same seed, or none, gives the same run — because
    /// that is what lets a scene be rendered twice and compared, which is how
    /// an engine of this kind is checked at all. So the platform hands over a
    /// seed rather than the engine reaching for a clock: a window wants a
    /// different game every launch, and a test wants the same one every run,
    /// and only the caller knows which it is.
    fn seed(&mut self, seed: u64) {
        let _ = seed;
    }
    /// Begins the game the way it begins itself, with what `config` fixes
    /// for the whole run — the civil time its clock starts at, the values of
    /// its launch switches, the rate its sound is rendered at — and returns
    /// once the game is parked at its first wait. Everything after this is
    /// [`Playable::step`]'s.
    ///
    /// The sound is ready before the first command, because a game's first
    /// song can fire during its own startup. What startup's own waits cover
    /// is rendered into `pcm`, and nothing more: no wait is invented before
    /// the first step. A game with switches checks `config` against them with
    /// [`StartConfig::validate`] before it runs anything.
    fn start(&mut self, config: &StartConfig, pcm: &mut dyn PcmSink) -> Result<()>;
    /// The rate the game wants its PCM rendered at, when it has one of its
    /// own — `None`, the default body, lets the caller choose, and a window
    /// chooses its device's, so nothing is resampled on the way out. Whatever
    /// is chosen arrives in [`StartConfig`]; the game's own timing must not
    /// depend on it. A game whose logic reads its own mixer is right at one
    /// rate only: it names it here and refuses any other in `start`.
    fn preferred_audio_rate(&self) -> Option<std::num::NonZeroU32> {
        None
    }
    /// The game's own options, each a `--key` on the window's command line —
    /// see [`LaunchSwitch`]. Asked after open, so a family offers a switch
    /// only for the game that has it; the values arrive at
    /// [`Playable::start`] and do not change after. The default body has none.
    fn launch_switches(&self) -> &[LaunchSwitch] {
        &[]
    }
    /// Runs the game on to its next wait: the wait last reported by
    /// [`Playable::frame_duration`] is used up, the sound it covers is
    /// rendered into `pcm`, and the game goes as far as the next one.
    ///
    /// Not necessarily one round of the original's loop. A long wait may be
    /// split so its sound arrives in small pieces, and those extra steps must
    /// neither count as the game's own ticks nor take input out of its
    /// latches; a step may also end without a new picture. The sound a step
    /// renders belongs to the wait it used up, so it comes before whatever
    /// the game does at that wait's end.
    fn step(&mut self, pcm: &mut dyn PcmSink) -> Result<()>;
    /// Hands the game the pointer's position, in the game's own coordinates.
    ///
    /// Delivered as it moves, not once a frame, so the pointer a game draws
    /// itself can follow the hand without waiting for the next step.
    fn pointer(&mut self, x: i32, y: i32);
    /// Takes the position the game has asked the platform's pointer to jump
    /// to, if it has — a mouse driver reset, say, that recenters the hand.
    ///
    /// The game has already moved its own pointer there when it asks; the
    /// window moves the system's to match, once it has delivered the input it
    /// was holding. A [`Playable::pointer`] call that arrives before the
    /// window takes the request cancels it, because the hand has moved on
    /// since. Taking it changes nothing else, and the default body never asks.
    fn take_pointer_request(&mut self) -> Option<PointerPosition> {
        None
    }
    /// Hands the game one button transition — a press or a release, as the
    /// platform saw it.
    ///
    /// Every transition crosses, releases included, so nothing about a
    /// button dies before the seam: what a press *means* — a one-frame
    /// click, a held drag — is the engine's reading, made behind this call
    /// at the game's own pace. A press between two frames still lands, the
    /// way a keystroke in the buffer does.
    fn button(&mut self, which: Button, down: bool);
    /// Takes one key press.
    ///
    /// Nothing is answered on purpose: a press the game has no code for, or
    /// one arriving on a full buffer, is dropped as silently as the hardware
    /// of its day dropped it. What a press *means* is the engine's
    /// translation, made behind this call.
    fn key_down(&mut self, press: &KeyPress);
    /// Takes one key release.
    ///
    /// Its own method because a release is not a press: it was the same call
    /// with a `down: bool`, and every implementation opened by testing that
    /// flag and dropping half the calls. A game that reads only presses
    /// leaves this alone, which is the default body, and one that reads held
    /// keys has the releases it needs.
    fn key_up(&mut self, press: &KeyPress) {
        let _ = press;
    }
    /// The scroll wheel, in lines: positive `dy` rolls away from the hand,
    /// positive `dx` to the right. A game without anything to scroll leaves
    /// it alone, which is the default body.
    fn wheel(&mut self, dx: f32, dy: f32) {
        let _ = (dx, dy);
    }
    /// The typed stream, as the layout and the input method produce it — a
    /// whole string per commit, where [`KeyPress::text`] carries only the
    /// single character a key translator wants. A game with no text field
    /// leaves it alone, which is the default body.
    /// `origin` is the key press delivered just before, when this text is
    /// that key's typing, and `None` for text no single press typed, as an
    /// input method commits it — which the shipped window never sends: it
    /// keeps input methods off, since one would take keys into its
    /// composition that a game expects to see. A game that already types
    /// from [`KeyPress::text`] must not type this as well.
    fn text(&mut self, text: &str, origin: Option<&KeyPress>) {
        let _ = (text, origin);
    }
    /// The modifier keys' level state, delivered as it changes — for a game
    /// that reads "is Shift down *now*" on a click rather than on a press.
    /// The default body leaves it alone.
    fn modifiers(&mut self, shift: bool, ctrl: bool, alt: bool) {
        let _ = (shift, ctrl, alt);
    }
    /// The frame to show, pointer and all — the picture and the palette its
    /// indices mean, together.
    ///
    /// Borrowed, and the two halves in one call, because that is the only
    /// shape that can be: a picture handed over on its own would have to be
    /// owned, since the palette would be fetched by a second borrow — and an
    /// owned frame is 307 200 bytes allocated for every present.
    ///
    /// `&mut self` because a game composes the frame when it is asked for one
    /// — the pointer goes on last, over whatever the drawer left.
    fn frame(&mut self) -> Frame<'_>;
    /// How long the picture the last [`Playable::step`] left should stand on
    /// screen — the wait the original performed after painting it — or
    /// `None` for a picture the game wants no wait after at all, where the
    /// window paces the loop as it likes. Asked after the step, never
    /// before it: a step may paint inside a word and then wait, and it is
    /// that wait the picture stands for.
    /// `Some` of zero is "go on at once", a step with no time in it, which
    /// is not `None`. The units a game counts its waits in are its own
    /// choice, and do not change once it has started.
    fn frame_duration(&self) -> Option<ExactDuration>;
    /// Points saving and loading at a directory — the game's own, under the
    /// one given. Two games pointed at the same directory keep their slots
    /// apart, which they could not do if the caller chose the name. A game
    /// with no notion of saving accepts and ignores the offer, which is the
    /// default body.
    fn set_saves(&mut self, _dir: &std::path::Path) -> Result<()> {
        Ok(())
    }
    /// Where saving and loading go, or `None` while there is nowhere.
    fn saves(&self) -> Option<&std::path::Path> {
        None
    }
    /// What the game noticed about its own run: see [`Diagnostic`]. The
    /// default body has nothing to say.
    ///
    /// A pull rather than a sink handed in at open, so that a game reports
    /// only when asked and a window decides when that is — at exit, or behind
    /// a key. Calling it twice answers twice: it is the report as it stands,
    /// not a queue that empties.
    fn diagnostics(&self) -> Vec<Diagnostic> {
        Vec::new()
    }
    /// Whether the game has run to its end.
    fn finished(&self) -> bool;
    /// Asks the game to begin where `at` says — a location in the game's own
    /// numbering of its places, and optionally the way into it — instead of
    /// where it would. A debug affordance behind the window's `--loc` and
    /// `--entry`, called after [`Playable::start`]; a game with no such
    /// numbering ignores the request, which is the default body. A game that
    /// has locations and no arrival points refuses an `entry` rather than
    /// drop it, so a request is never quietly a different one.
    fn request_location(&mut self, _at: LocationRequest) -> Result<()> {
        Ok(())
    }
    /// The location the game itself wants to begin at, if it says.
    fn start_location(&self) -> Option<i32> {
        None
    }
    /// The name the game itself gives the location it is in or about to
    /// enter, if it has one — read from the game's own data, so a window can
    /// say where a run starts in the game's words and never in its own. The
    /// default body has none.
    fn location_name(&self) -> Option<&str> {
        None
    }
}

/// Where a game is asked to begin: a location, and optionally how one
/// arrives in it.
///
/// Both in the game's own numbering. The way in is a separate number because
/// a location is not always entered the same way: through one door or
/// another, a figure stands somewhere else and a different arrival runs, and
/// the first picture differs. A game that enters every location one way has
/// no `entry` to give.
///
/// `non_exhaustive` with constructors, like [`GameCard`], so a further part
/// of a request is an addition and not a breakage for every family.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationRequest {
    /// The location, in the game's own numbering.
    pub location: i32,
    /// The arrival point, in the game's own numbering, if one was asked for.
    pub entry: Option<i32>,
}

impl LocationRequest {
    /// Location `location`, entered however the game enters it.
    pub const fn at(location: i32) -> Self {
        Self {
            location,
            entry: None,
        }
    }

    /// Location `location`, entered through arrival point `entry`.
    pub const fn via(location: i32, entry: i32) -> Self {
        Self {
            location,
            entry: Some(entry),
        }
    }
}

/// Something a game noticed about its own run and could not act on.
///
/// Not an error: nothing here stopped anything. These are the things a
/// reimplementation knows about itself that nobody else can — a resource it
/// walked past, a read that went nowhere, a song it could not decode — and
/// that would otherwise be lost the moment the run ends. An engine of this
/// kind is a claim about another program, and a claim needs a way to say
/// where it fell short of one.
///
/// The family collects them; the window decides what to do with them, which
/// is why nothing here prints. A library that prints has chosen for its caller
/// both where the report goes and when, and on a windowed build the answer to
/// the first is *nowhere*.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// What this is about, in a word or two: a heading a reader can group by
    /// and a window can use as a prefix. A literal, because a category is
    /// always one.
    pub subject: &'static str,
    /// The sentence itself, in the family's own words.
    pub detail: String,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.subject, self.detail)
    }
}

/// One line of a family's roster, for a window to show: what a game is
/// called and what a copy of it has to hold.
///
/// `non_exhaustive` with a constructor, so a field the windows come to want
/// later is an addition and not a breakage for every family's roster. The
/// `&'static str` fields do constrain a roster to static data — a family
/// whose names come out of its game files would need the contract widened
/// first, and that trade keeps a card `Copy`.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameCard {
    /// The game's full name, the one on the box.
    pub name: &'static str,
    /// The name without its subtitle — what prose calls the game.
    pub short: &'static str,
    /// The files that identify a copy, the way the family's own messages
    /// name them.
    pub needs: &'static str,
}

impl GameCard {
    /// A card from its three names.
    pub const fn new(name: &'static str, short: &'static str, needs: &'static str) -> Self {
        Self { name, short, needs }
    }
}

/// One engine family: everything a window can do with an engine it cannot
/// name.
///
/// A family is a set of crates behind one implementation of this trait, and
/// the window holds a roster of families and nothing else — so adding one to
/// the program is adding a roster line, never editing call sites. `Sync`,
/// because a roster is a `static` list of these.
pub trait Family: Sync {
    /// The family's name, for prose.
    fn name(&self) -> &'static str;
    /// The games the family plays, in the order its documentation lists them
    /// — the ones it plays, and not every one it recognizes: what is listed
    /// here is what a usage text offers.
    ///
    /// Borrowed and static: a roster is a fixed list, and it was rebuilt into
    /// a fresh `Vec` every time a usage text was printed or a directory was
    /// refused. That the cards are `&'static str` already constrains a roster
    /// to static data, so answering a slice of them costs a family nothing it
    /// was not already paying.
    fn games(&self) -> &'static [GameCard];
    /// The game `dir` holds, if it holds one of this family's — answered
    /// from file names alone, so a window may ask every family cheaply
    /// before any of them opens anything, and told by its card, so what was
    /// recognized can be said before the slow open runs.
    ///
    /// A family may recognize more than it plays: a game it can tell by its
    /// files and cannot run yet is still claimed here, with its card, so the
    /// directory is not called "not a game" — and [`Family::open`] refuses it
    /// in a sentence that says so.
    fn detect(&self, dir: &std::path::Path) -> Option<GameCard>;
    /// Opens the game in `dir`.
    ///
    /// The error's `Display` output is the message a player reads; for a
    /// directory holding none of the family's games it lists what every one
    /// of them would need; for a game the family recognizes and does not
    /// play yet, it says that, by the game's name.
    fn open(&self, dir: &std::path::Path) -> Result<Box<dyn Playable>>;
}

/// An absolute, symlink-free path for a directory that need not exist yet.
///
/// For [`Playable::set_saves`]: every game refuses a save directory inside
/// its own data, and that check is only as good as the two paths it compares.
/// A relative path, a `..` or a symlinked parent walks around a plain
/// `starts_with`, and `canonicalize`, which resolves all three, refuses a path
/// that is not there yet — the usual case for a save directory about to be
/// created. So the deepest part that exists is canonicalized and the rest
/// appended. A `..` or a symlink can only sit in the part that exists, because
/// the part that does not is a name nobody has created yet.
///
/// A relative path is taken from the process's working directory, which is
/// what the file system would do with it.
///
/// # Errors
///
/// When there is no working directory to take a relative path from, or the
/// existing part cannot be canonicalized — which on Unix includes a `..`
/// that follows a part not there yet, since there is nothing to go up from.
/// Windows takes such a `..` off the name before it looks, and the path
/// resolves to where it would be written.
pub fn resolve_dir(dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let absolute = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        std::env::current_dir()?.join(dir)
    };
    let mut here = absolute.as_path();
    let mut rest = Vec::new();
    while !here.exists() {
        match (here.file_name(), here.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name.to_owned());
                here = parent;
            }
            _ => break,
        }
    }
    let mut out = here.canonicalize()?;
    out.extend(rest.into_iter().rev());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::resolve_dir;

    /// A directory that does not exist yet resolves under the canonical form
    /// of the part that does, so a `..` through it and the plain spelling
    /// come out the same, and a relative path is taken from the working
    /// directory.
    #[test]
    fn a_directory_not_there_yet_resolves_through_the_part_that_is() {
        let base = std::env::temp_dir().join("motionvm-resolve-dir");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("game")).expect("a scratch directory");
        let real = base.canonicalize().expect("canonical");

        let plain = resolve_dir(&base.join("game").join("saves").join("x")).expect("resolves");
        assert_eq!(plain, real.join("game").join("saves").join("x"));
        let through = base
            .join("game")
            .join("..")
            .join("game")
            .join("saves")
            .join("x");
        assert_eq!(resolve_dir(&through).expect("resolves"), plain);
        // A `..` after a part that does not exist: Unix has nothing to go up
        // from and the path is refused; Windows takes `..` off the name
        // before it looks, and the answer is where it would write.
        let around = base.join("other").join("..").join("game").join("saves");
        assert!(!base.join("other").exists());
        let resolved = resolve_dir(&around);
        if cfg!(windows) {
            assert_eq!(resolved.ok(), Some(real.join("game").join("saves")));
        } else {
            assert!(resolved.is_err(), "refused where Unix refuses it");
        }

        let relative = resolve_dir(std::path::Path::new("motionvm-not-there")).expect("resolves");
        let cwd = std::env::current_dir().expect("a working directory");
        assert_eq!(
            relative,
            cwd.canonicalize()
                .expect("canonical")
                .join("motionvm-not-there")
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A symlinked parent resolves to where it points.
    #[cfg(unix)]
    #[test]
    fn a_symlinked_parent_resolves_to_its_target() {
        let base = std::env::temp_dir().join("motionvm-resolve-link");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("game")).expect("a scratch directory");
        std::os::unix::fs::symlink(base.join("game"), base.join("link")).expect("a link");
        let real = base.canonicalize().expect("canonical");
        assert_eq!(
            resolve_dir(&base.join("link").join("saves")).expect("resolves"),
            real.join("game").join("saves")
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}

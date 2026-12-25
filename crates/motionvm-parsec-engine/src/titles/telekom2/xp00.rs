//! `XP00.EXE`, the title program of *Das Telekommando kehrt zurück*: the
//! makers' picture, the menu, and what its lines lead to. Addresses are of
//! its image, 59,984 bytes with `DGROUP` at `0D3Dh`, unless they are said
//! to be `XP01`'s.
//!
//! Its main routine is `0x00540`–`0x0062D`, and the screens are segment
//! `031Eh`, one routine each: the makers' picture ([`logo`]), the menu
//! ([`menu`]), the makers' names ([`team`]), the story so far ([`story`])
//! and the choice of the figure and its name ([`figure`]). The names and
//! the story lead back to the menu, and so does the figure's choice when it
//! is left.

mod figure;
mod logo;
mod menu;
mod story;
mod team;

use std::path::Path;

use crate::error::Result;
use crate::titles::parsec1993::title::host::TitleProgram;
use crate::titles::parsec1993::title::{Choice, Lib, Step};

use figure::Figure;
use logo::Logo;
use menu::{Line, Menu};
use story::Story;
use team::Team;

/// The program's name and the length it unpacks to.
const PROGRAM: (&str, usize) = ("XP00.EXE", 59_984);

/// The routine the main routine is in.
enum Screen {
    /// `031Eh:0AE5h`.
    Logo(Logo),
    /// `031Eh:069Eh`.
    Menu(Menu),
    /// `031Eh:0C73h`.
    Team(Box<Team>),
    /// `031Eh:000Dh`.
    Story(Box<Story>),
    /// `031Eh:1291h`.
    Figure(Figure),
}

/// The title program.
pub(crate) struct Xp00 {
    /// The library.
    lib: Lib,
    /// Where the main routine is.
    screen: Screen,
    /// `[1076h]`: whether a game was saved when the program started
    /// (`0x0055C`–`0x00569`).
    saved: bool,
}

impl Xp00 {
    /// The program of the install at `dir`.
    pub(crate) fn open(dir: &Path) -> Result<Self> {
        Ok(Xp00 {
            lib: Lib::open(dir, &super::BUILD, PROGRAM)?,
            screen: Screen::Logo(Logo::new()),
            saved: false,
        })
    }

    /// The menu from its start (`0x00575`).
    fn menu_again(&mut self) -> Step<Choice> {
        self.screen = Screen::Menu(Menu::new(self.saved));
        Step::Next
    }
}

/// What a screen that is not over makes the main routine do.
macro_rules! over {
    ($turn:expr) => {
        match $turn {
            Step::Done(answer) => answer,
            Step::Yield => return Step::Yield,
            Step::Next => return Step::Next,
        }
    };
}

impl TitleProgram for Xp00 {
    fn lib(&self) -> &Lib {
        &self.lib
    }

    fn lib_mut(&mut self) -> &mut Lib {
        &mut self.lib
    }

    fn begin(&mut self, saved: bool) {
        self.lib.begin();
        self.saved = saved;
    }

    fn run(&mut self) -> Step<Choice> {
        match &mut self.screen {
            Screen::Logo(logo) => over!(logo.turn(&mut self.lib)),
            Screen::Team(team) => over!(team.turn(&mut self.lib)),
            Screen::Story(story) => over!(story.turn(&mut self.lib)),
            Screen::Menu(menu) => {
                self.screen = match over!(menu.turn(&mut self.lib)) {
                    Line::Team => Screen::Team(Box::new(Team::new())),
                    Line::Story => Screen::Story(Box::new(Story::new())),
                    Line::New => Screen::Figure(Figure::new()),
                    Line::Continue => return Step::Done(Choice::Continue), // 0x00612
                    Line::Quit => return Step::Done(Choice::Quit),         // 0x0061A
                };
                return Step::Next;
            }
            Screen::Figure(figure) => {
                if let Some(player) = over!(figure.turn(&mut self.lib)) {
                    return Step::Done(Choice::New(player.block()));
                }
            }
        }
        self.menu_again()
    }
}

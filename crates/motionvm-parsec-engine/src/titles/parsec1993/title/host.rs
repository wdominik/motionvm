//! How the title program hands over to `XP01`: the batch file runs `XP00`,
//! and `XP01` only on errorlevel 0.

use std::path::Path;

use motionvm_render::{Framebuffer, Palette};

use super::{Choice, Lib, Step};
use crate::error::Result;
use crate::titles::Start;
use crate::titles::parsec1993::program::Program;

/// What a title's `XP00` offers the game that runs it: its main routine,
/// on the library, which takes the rest.
pub(crate) trait TitleProgram {
    /// The library.
    fn lib(&self) -> &Lib;
    /// The library, to be worked on.
    fn lib_mut(&mut self) -> &mut Lib;
    /// The main routine from where it stands to its next wait.
    fn run(&mut self) -> Step<Choice>;
    /// The main routine up to its first screen, a saved game there or not.
    fn begin(&mut self, saved: bool);

    /// A step of the host; the choice once the program has ended. A
    /// program the library stopped has ended with none.
    fn tick(&mut self) -> Option<Choice> {
        self.lib_mut().step();
        loop {
            if self.lib().inner.stopped().is_some() {
                return Some(Choice::Quit);
            }
            match self.run() {
                Step::Yield => return None,
                Step::Next => {}
                Step::Done(choice) => return Some(choice),
            }
        }
    }

    /// The screen as it stands.
    fn render(&self) -> Framebuffer {
        self.lib().inner.screen().clone()
    }

    /// The DAC as it stands.
    fn palette(&self) -> &Palette {
        self.lib().inner.palette()
    }
}

/// A title's `XP00` while it runs, before `XP01`.
pub(crate) struct TitleRun<T> {
    /// The program, until it has ended.
    pub(crate) program: Option<Box<T>>,
}

impl<T: TitleProgram> TitleRun<T> {
    /// None yet.
    pub(crate) fn new() -> Self {
        TitleRun { program: None }
    }

    /// The title program begun: read by `open`, with the machine as `game`
    /// has it so far, its clock, its saved games and its sound.
    pub(crate) fn begin(
        &mut self,
        game: &mut Program,
        open: impl FnOnce(&Path) -> Result<T>,
    ) -> Result<()> {
        let mut program = open(game.inner.root())?;
        program.lib_mut().inner.follow_on(&mut game.inner);
        program.begin(game.has_saved());
        self.program = Some(Box::new(program));
        Ok(())
    }

    /// A host's jump while the title program runs: it is taken down, and
    /// `XP01` starts as it does after the saved game is chosen, or from a new
    /// one where none is saved.
    pub(crate) fn leave_for_a_jump(&mut self, game: &mut Program) {
        if let Some(mut program) = self.program.take() {
            let before = &mut program.lib_mut().inner;
            before.silence();
            game.inner.follow_on(before);
            game.choose(Start::Continue);
        }
    }

    /// The title program's end, as the batch file takes it: errorlevel 0
    /// runs `XP01`, any other ends the run. The clock has gone on and the
    /// sound goes where it went.
    ///
    /// The short saved game of a new one is written over the one there, as
    /// the program does (`0x0060A`). Where that cannot be done the program
    /// ends with a text; here the game begins all the same, and the text is
    /// a notice.
    fn end(&mut self, game: &mut Program, choice: Choice) {
        let Some(mut program) = self.program.take() else {
            return;
        };
        let before = &mut program.lib_mut().inner;
        before.silence();
        let stopped = before.stopped().map(str::to_owned);
        game.inner.follow_on(before);
        match choice {
            Choice::Quit => {
                game.over = true;
                if let Some(text) = stopped {
                    game.inner.tell(text);
                }
            }
            Choice::New(block) => {
                game.begin_from(block);
                game.boot();
            }
            Choice::Continue => game.boot(),
        }
    }

    /// One step while the title program runs, and whether the game goes
    /// on; `None` when it does not run and `XP01` takes the step instead.
    pub(crate) fn tick(&mut self, game: &mut Program) -> Option<bool> {
        let choice = self.program.as_mut()?.tick();
        if let Some(choice) = choice {
            self.end(game, choice);
        }
        Some(!game.over)
    }
}

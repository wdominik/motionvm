//! 3ECD0 caller suspension and the final main-loop shutdown boundary.

use super::state::Pending as _;
use super::{CallerStage, Continuation, Game, LoopOwner};
use crate::{Error, Result};

/// Main-loop exit `[0x69724]` and suspended quit caller `0x3ECD0`.
/// Completion is engine bookkeeping for the original exit sequence.
#[derive(Default)]
pub(crate) struct QuitState {
    /// `[0x69724]` — main loop exit.
    pub(crate) quit: bool,
    pub(super) quit_call: Option<QuitCall>,
    pub(super) exit_complete: bool,
}

pub(super) struct QuitCall {
    pub(crate) state: crate::quit::State,
    return_stage: CallerStage,
    channel_ticks: u32,
    continuation: Continuation,
}

impl Game {
    /// The quit flag at 69724 can precede the caller's last frame and final
    /// fade at 11580. A window closes only after these operations return.
    pub fn has_exited(&self) -> bool {
        self.exit.has_exited()
    }

    #[cfg(test)]
    pub(crate) fn quit_state(&self) -> Option<&crate::quit::State> {
        self.exit.quit_state()
    }

    pub(crate) fn start_quit(&mut self, first_case: i32, continuation: Continuation) -> Result<()> {
        if self.exit.quit_call.is_some() {
            return Err(Error::format("quit helpers cannot be nested"));
        }
        self.exit.quit_call = Some(QuitCall {
            state: crate::quit::State::new(first_case, self.clock.ticks),
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
            continuation,
        });
        self.subtitles.channel_ticks = self.clock.ticks;
        self.enter_location_then(48, Continuation::QuitPalette)
    }

    pub(super) fn begin_quit_loop(&mut self) -> Result<()> {
        let call = self.exit.quit_call.take().pending("quit setup")?;
        call.state.start(self)?;
        self.exit.quit_call = Some(call);
        self.compose_intro()?; // 3EDAD before the first phase dispatch.
        self.caller.stage = CallerStage::LoopHead;
        Ok(())
    }

    pub(super) fn prepare_quit_loop(&mut self) -> Result<()> {
        let mut call = self.exit.quit_call.take().pending("quit loop")?;
        call.state.channel_ticks = self.subtitles.channel_ticks;
        let action = call.state.advance(self)?;
        self.exit.quit_call = Some(call);
        match action {
            crate::quit::Action::Frame => {
                self.caller.stage = CallerStage::Keyboard(LoopOwner::Quit);
            }
            crate::quit::Action::Finished => self.finish_quit_call()?,
        }
        Ok(())
    }

    pub(super) fn finish_quit_call(&mut self) -> Result<()> {
        let call = self.exit.quit_call.take().pending("quit return")?;
        self.exit.quit = true; // 3F75F; the outer main checks only at3FFFE.
        self.subtitles.channel_ticks = call.channel_ticks;
        self.caller.stage = call.return_stage;
        self.resume_continuation(call.continuation)
    }
}

#[cfg(test)]
#[path = "quit_call_tests.rs"]
mod tests;

impl QuitState {
    /// The quit flag at 69724 can precede the caller's last frame and final
    /// fade at 11580. A window closes only after these operations return.
    pub(super) fn has_exited(&self) -> bool {
        self.exit_complete
    }

    #[cfg(test)]
    pub(super) fn quit_state(&self) -> Option<&crate::quit::State> {
        self.quit_call.as_ref().map(|call| &call.state)
    }
}

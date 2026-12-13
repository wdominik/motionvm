//! Blocking palette fades, room publication, and return continuations.
//!
//! Fade routines `0x11528` and `0x11580` keep their retrace waits at `0x10010`
//! before each DAC write. Room entry publishes its composed pixels before
//! fading in, then performs the `0x12127..0x12133` state writes before resuming
//! its continuation. Continuations retain the suspended caller's return point.

use super::{BlockStage, BlockingCall, CallerStage, Continuation, Game};
use crate::error::Result;
use crate::flags;
use crate::timing::FadeRamp;

impl Game {
    /// `0x11528`: 17 DAC writes, each preceded by four retrace waits.
    #[cfg(test)]
    pub(crate) fn fade_in(&mut self) {
        self.fade_in_then(Continuation::None);
    }

    pub(crate) fn fade_in_then(&mut self, continuation: Continuation) {
        self.start_fade(true, continuation);
    }

    pub(crate) fn fade_out_then(&mut self, continuation: Continuation) {
        self.start_fade(false, continuation);
    }

    fn start_fade(&mut self, increasing: bool, continuation: Continuation) {
        if !self.caller.running_cpu {
            self.caller.stage = CallerStage::LoopHead;
        }
        self.presentation.fade_target = if increasing { 16 } else { 0 };
        self.caller.blocking = Some(BlockingCall {
            stage: BlockStage::Fade,
            ramp: FadeRamp::new(increasing),
            palette: None,
            continuation,
        });
    }

    pub(crate) fn is_blocked(&self) -> bool {
        self.caller.is_blocked()
    }

    /// One hardware edge while the CPU is inside `0x10010`.
    pub(super) fn blocked_retrace(&mut self) -> Result<()> {
        let Some(mut call) = self.caller.blocking.take() else {
            return Ok(());
        };
        if matches!(call.stage, BlockStage::RoomPublish) {
            self.presentation
                .displayed_framebuffer
                .pixels
                .copy_from_slice(&self.presentation.framebuffer.pixels);
            if let Some(palette) = call.palette.take() {
                self.presentation.palette = *palette;
            }
            self.presentation.fade_target = 16;
            call.ramp = FadeRamp::new(true);
            call.stage = BlockStage::RoomIn;
        } else {
            if let Some(level) = call.ramp.retrace() {
                self.presentation.fade_level = level;
                for (dac, source) in self
                    .presentation
                    .display_palette
                    .iter_mut()
                    .zip(self.presentation.palette)
                {
                    *dac = crate::timing::faded(source, level);
                }
            }
            if call.ramp.finished() {
                match call.stage {
                    BlockStage::RoomOut => {
                        self.compose()?;
                        call.stage = BlockStage::RoomPublish;
                    }
                    BlockStage::RoomIn => {
                        self.flags[flags::ROOM_ENTRY_ACTIVE] = 0; // `0x1212C`, after the final fade wait.
                        self.scene.last_animation_tick = self.clock.ticks; // 0x12127..0x12133
                        return self.resume_continuation(call.continuation);
                    }
                    BlockStage::Fade => return self.resume_continuation(call.continuation),
                    BlockStage::RoomPublish => unreachable!("handled above"),
                }
            }
        }
        self.caller.blocking = Some(call);
        Ok(())
    }

    pub(super) fn resume_continuation(&mut self, continuation: Continuation) -> Result<()> {
        continuation.resume(self)
    }
}

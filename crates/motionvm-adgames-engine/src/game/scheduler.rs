//! CPU caller dispatch and retrace publication.
//!
//! Caller stages retain the return points around the wait at `0x10010`:
//! frame work at `0x18590` and subtitle catch-up at `0x41070` precede composition.
//! Retrace publishes the frame prepared before that edge, then resumes CPU work
//! toward the next wait. A completed blocking fade resumes its continuation;
//! ordinary pixels composed afterward wait for a distinct retrace.

use super::state::Pending as _;
use super::{CallerStage, Continuation, Game, LoopOwner, Phase};
use crate::error::Result;
use crate::flags;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// CPU caller suspended around retrace wait `0x10010` and blocking room entry
/// `0x11FA0`. These fields encode the program's return points and the engine's
/// execution bookkeeping rather than additional original globals.
pub(super) struct CallerState {
    pub(super) blocking: Option<super::state::BlockingCall>,
    pub(super) stage: CallerStage,
    pub(super) running_cpu: bool,
}

impl Default for CallerState {
    fn default() -> Self {
        Self {
            blocking: None,
            stage: CallerStage::LoopHead,
            running_cpu: false,
        }
    }
}

impl Game {
    fn advance_expired_intro_cases(&mut self) -> Result<()> {
        while self.boot.phase == Phase::Intro && !self.is_blocked() && self.intro_wait_done() {
            self.intro_advance()?;
        }
        Ok(())
    }

    /// Continue CPU work until the next retrace wait or blocking call.
    /// No ordinary offscreen composition is published by this function.
    pub(super) fn run_cpu(&mut self) -> Result<()> {
        let was_running = std::mem::replace(&mut self.caller.running_cpu, true);
        let result = self.run_cpu_until_wait();
        self.caller.running_cpu = was_running;
        result
    }

    /// Retain the caller branches around `0x10010` in one dispatcher:
    /// frame work at `0x18590`, subtitle catch-up at `0x41070`, composition,
    /// publication wait, and keyboard handling keep their suspended tails.
    fn run_cpu_until_wait(&mut self) -> Result<()> {
        self.poll_child()?;
        while !self.is_blocked() && !self.exit.exit_complete && self.active_child().is_none() {
            match self.caller.stage {
                CallerStage::ChildRestore => {
                    if self.clock.pit_clock.irq_pending() {
                        break;
                    }
                    self.restore_child_room()?;
                }
                CallerStage::LoopHead => self.prepare_loop_head()?,
                CallerStage::SaveMenuRelease => self.finish_save_menu_release()?,
                CallerStage::SaveNameWait => {
                    if !self.poll_save_name()? {
                        break;
                    }
                }
                CallerStage::AfterMouse(owner, buttons) => {
                    // 1313B checks inventory exit before the button store1314D.
                    if owner == LoopOwner::Inventory && self.items.modal.is_none() {
                        self.return_from_inventory();
                        continue;
                    }
                    match owner {
                        LoopOwner::Opening => {
                            // Cash selection calls the card dialogue immediately
                            // (`0x1ABC6 -> 0x1ABCB`), before the outer form tail.
                            if self.boot.opening == 3 {
                                self.caller.stage = CallerStage::LoopHead;
                                continue;
                            }
                            self.input.opening_buttons = buttons;
                        }
                        LoopOwner::ManualCheck => self.input.manual_buttons = buttons,
                        _ => self.input.previous_buttons = buttons,
                    }
                    self.caller.stage =
                        if matches!(owner, LoopOwner::Inventory | LoopOwner::ManualCheck) {
                            CallerStage::Compose(owner)
                        } else {
                            CallerStage::Frame(owner)
                        };
                }
                CallerStage::Frame(owner) => {
                    // Keep this caller return point if 0x18590 enters a room.
                    self.caller.stage = CallerStage::Compose(owner);
                    self.frame_step()?;
                }
                CallerStage::Compose(owner) => {
                    self.compose_loop_frame(owner)?;
                }
                CallerStage::Publish(_) => break,
                CallerStage::Keyboard(owner) => {
                    self.poll_keyboard(owner)?;
                    if self.is_blocked() || self.caller.stage != CallerStage::Keyboard(owner) {
                        continue;
                    }
                    if owner == LoopOwner::Inventory && self.items.modal.is_none() {
                        self.return_from_inventory();
                    } else if owner == LoopOwner::ModalPage {
                        if let Some(call) = &mut self.modals.page
                            && call.page.deadline.is_some_and(|deadline| {
                                signed_tick_before(deadline, self.clock.ticks)
                            })
                        {
                            call.page.active = false;
                        }
                        self.caller.stage = CallerStage::LoopHead;
                    } else if matches!(
                        owner,
                        LoopOwner::Intro | LoopOwner::Chapter | LoopOwner::Ending | LoopOwner::Quit
                    ) {
                        self.caller.stage = CallerStage::Frame(owner);
                    } else {
                        self.caller.stage = CallerStage::LoopHead;
                    }
                }
            }
        }
        Ok(())
    }

    fn compose_loop_frame(&mut self, owner: LoopOwner) -> Result<()> {
        // 0x41070 is caller-owned catch-up, never IRQ work.
        // Page local `0x173AC` uses a signed JL, including its
        // zero initialization when the global counter is negative.
        let channel_ticks = if owner == LoopOwner::ChapterCard {
            self.modals
                .chapter
                .as_ref()
                .pending("chapter card caller")?
                .card
                .as_ref()
                .pending("chapter card")?
                .channel_ticks
        } else {
            self.subtitles.channel_ticks
        };
        let catch_up = !matches!(
            owner,
            LoopOwner::ModalPage
                | LoopOwner::Chapter
                | LoopOwner::ChapterCard
                | LoopOwner::FinalBoard
                | LoopOwner::Ending
                | LoopOwner::SaveMenu
                | LoopOwner::Quit
        ) || signed_tick_before(channel_ticks, self.clock.ticks);
        let elapsed = if catch_up {
            self.clock.ticks.wrapping_sub(channel_ticks)
        } else {
            0
        };
        for channel in &mut self.subtitles.channels {
            channel.countdown = channel.countdown.saturating_sub(elapsed);
        }
        if catch_up {
            if owner == LoopOwner::ChapterCard {
                self.modals
                    .chapter
                    .as_mut()
                    .pending("chapter card caller")?
                    .card
                    .as_mut()
                    .pending("chapter card")?
                    .channel_ticks = self.clock.ticks;
            } else {
                self.subtitles.channel_ticks = self.clock.ticks;
            }
        }
        if owner == LoopOwner::SaveMenu {
            self.compose_save_menu()?;
            return Ok(());
        }
        if owner == LoopOwner::ChapterCard {
            let mut call = self.modals.chapter.take().pending("chapter card caller")?;
            call.card.as_mut().pending("chapter card")?.step(self);
            self.modals.chapter = Some(call);
        }
        if (owner == LoopOwner::Intro && self.boot.intro.wait_kind != 0x6F)
            || matches!(
                owner,
                LoopOwner::Chapter | LoopOwner::ChapterCard | LoopOwner::Ending | LoopOwner::Quit
            )
        {
            self.compose_intro()?;
        } else {
            self.compose()?;
        }
        self.caller.stage = CallerStage::Publish(owner);
        Ok(())
    }

    /// Select the active polling loop without losing its entry order.
    /// The branches stay together to retain intro dispatch at `0x3DE16`,
    /// modal-page sampling at `0x17380..0x173A2`, and the opening return
    /// from `0x1AD2A` to `0x1ADBA` before their caller's next wait.
    pub(super) fn prepare_loop_head(&mut self) -> Result<()> {
        if self.exit.quit_call.is_some() {
            return self.prepare_quit_loop();
        }
        if self.modals.ending.is_some() {
            let mut call = self.modals.ending.take().pending("ending loop")?;
            let action = call.animation.advance(self);
            self.modals.ending = Some(call);
            return self.apply_ending_action(action);
        }
        if let Some(mut call) = self.modals.final_board.take() {
            let mut state = call.state.take().pending("active final board loop")?;
            if !state.active {
                let solved = state.finish(self);
                self.modals.final_board = Some(call);
                if solved {
                    self.flags[flags::CHAPTER_TRANSITION_ACTIVE] = 1;
                    self.enter_location_then(46, Continuation::FinalBoardSuccessEntered)?;
                } else {
                    self.enter_location_then(19, Continuation::FinalBoardReturned)?;
                }
            } else {
                state.poll(self, self.input.mouse_buttons, self.input.previous_buttons)?;
                self.input.previous_buttons = self.input.mouse_buttons;
                call.state = Some(state);
                self.modals.final_board = Some(call);
                self.caller.stage = CallerStage::Frame(LoopOwner::FinalBoard);
            }
            return Ok(());
        }
        if self.modals.chapter.is_some() {
            let mut call = self.modals.chapter.take().pending("chapter caller")?;
            let completed = call.animation.advance(self);
            self.modals.chapter = Some(call);
            if completed {
                self.start_chapter_card()?;
            } else {
                self.caller.stage = CallerStage::Keyboard(LoopOwner::Chapter);
            }
            return Ok(());
        }
        if let Some(call) = &mut self.modals.page {
            if !call.page.active {
                return self.finish_modal_page();
            }
            call.page
                .refresh(&mut self.subtitles.channels[subtitles::NARRATION]);
            // `0x17380..0x173A2` samples, but never stores a new previous
            // button mask. Even a closing click completes this publication.
            if self.input.mouse_buttons & 2 != 0 && self.input.previous_buttons == 0 {
                call.page.active = false;
            }
            self.caller.stage = CallerStage::Compose(LoopOwner::ModalPage);
            return Ok(());
        }
        if self.persistence.menu.is_some() {
            return self.prepare_save_menu();
        }
        if self.exit.quit && self.items.modal.is_none() {
            self.fade_out_then(Continuation::Shutdown);
            return Ok(());
        }
        self.prepare_interactive_loop()
    }

    fn prepare_interactive_loop(&mut self) -> Result<()> {
        let owner = if self.items.modal.is_some() {
            LoopOwner::Inventory
        } else {
            match self.boot.phase {
                Phase::Intro => {
                    // 0x3DE16 precedes mouse/keyboard polling. Expired cases
                    // may enter another fade without presenting a frame.
                    self.advance_expired_intro_cases()?;
                    if self.is_blocked() || self.boot.phase != Phase::Intro {
                        return Ok(());
                    }
                    self.caller.stage = CallerStage::Keyboard(LoopOwner::Intro);
                    // Only the interactive wait visits 0x3DF33. Other waits
                    // jump directly to the keyboard drain at 0x3E0B3.
                    if self.boot.intro.wait_kind == 0x6F {
                        let buttons = self.input.mouse_buttons;
                        let case = self.boot.intro.case;
                        self.poll_mouse(LoopOwner::Intro)?;
                        if self.boot.intro.case != case {
                            // The skip branch at 0x3DFB2 bypasses the mask
                            // store and rejoins the new case's wait tail.
                            self.caller.stage = CallerStage::LoopHead;
                            return Ok(());
                        }
                        self.input.previous_buttons = buttons;
                        // A skip click branches back through case dispatch.
                        if self.is_blocked() {
                            return Ok(());
                        }
                    }
                    return Ok(());
                }
                Phase::CursorSelect => {
                    if let Some(correct) = self.boot.manual_result.take() {
                        self.finish_manual_check(correct)?;
                        return Ok(());
                    }
                    LoopOwner::ManualCheck
                }
                Phase::Play if self.boot.opening != 0 => {
                    if self.boot.opening_exit {
                        self.finish_opening()?;
                        return Ok(());
                    }
                    let previous = self.boot.opening;
                    self.opening_advance();
                    if previous == 3 && self.boot.opening == 4 {
                        // 0x1AD2A joins the outer form at 0x1ADBA, after its
                        // mouse dispatch. The last modal poll supplies EDI.
                        self.input.opening_buttons = self.input.mouse_buttons;
                        self.caller.stage = CallerStage::Frame(LoopOwner::Opening);
                        return Ok(());
                    }
                    if matches!(self.boot.opening, 1 | 3) {
                        self.room.bank_scenery_deadline = self.clock.ticks.wrapping_add(0x50);
                        self.advance_dialogue(); // 0x1A7E6 / 0x1ABE5
                        // 0x40342 only samples here; neither button is acted
                        // on by these modal conversation loops.
                        self.caller.stage = CallerStage::Frame(LoopOwner::Opening);
                        return Ok(());
                    }
                    self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x96);
                    LoopOwner::Opening
                }
                Phase::Play => LoopOwner::World,
            }
        };
        self.caller.stage = CallerStage::AfterMouse(owner, self.input.mouse_buttons);
        self.poll_mouse(owner)
    }

    /// Complete the wait at a hardware edge, then run the resumed caller to
    /// its next wait. The frame published here was composed before this edge.
    pub(super) fn retrace(&mut self) -> Result<()> {
        let was_running = std::mem::replace(&mut self.caller.running_cpu, true);
        let result = (|| {
            if self.active_child().is_some() {
                return self.child_retrace();
            }
            if self.is_blocked() {
                self.blocked_retrace()?;
                // A completed ramp resumes its caller now, but newly prepared
                // ordinary pixels still await a distinct next retrace.
                return self.run_cpu();
            }
            if let CallerStage::Publish(owner) = self.caller.stage {
                self.presentation
                    .displayed_framebuffer
                    .pixels
                    .copy_from_slice(&self.presentation.framebuffer.pixels);
                if owner == LoopOwner::ChapterCardPrelude {
                    self.apply_palette_file("LOC17.PAL");
                    self.fade_in_then(Continuation::ChapterCardStart);
                    return Ok(());
                }
                if owner == LoopOwner::ChapterCard {
                    let call = self
                        .modals
                        .chapter
                        .as_ref()
                        .pending("chapter card caller")?;
                    if !call.card.as_ref().pending("chapter card")?.active {
                        let destination = call.return_location;
                        crate::chapter_card::State::finish(self);
                        self.enter_location_then(destination, Continuation::ChapterReturned)?;
                        return Ok(());
                    }
                }
                self.caller.stage = match owner {
                    LoopOwner::Intro | LoopOwner::Chapter | LoopOwner::Ending | LoopOwner::Quit => {
                        CallerStage::LoopHead
                    }
                    LoopOwner::ChapterCard => CallerStage::Frame(owner),
                    LoopOwner::SaveName => CallerStage::SaveNameWait,
                    LoopOwner::ManualCheck => {
                        self.hover_adjust(); // 0x1A371, after publication
                        CallerStage::LoopHead
                    }
                    _ => CallerStage::Keyboard(owner),
                };
            }
            self.run_cpu()
        })();
        self.caller.running_cpu = was_running;
        result
    }
}

impl CallerState {
    pub(super) fn is_blocked(&self) -> bool {
        self.blocking.is_some()
    }
}

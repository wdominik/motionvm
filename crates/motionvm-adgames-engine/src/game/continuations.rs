//! Suspended caller state writes after palette fades and room entry.
//!
//! Each continuation keeps its return point; `0x19760` resumes `0x186B8`
//! after animation and hover processing rather than restarting `0x18590`.

use super::state::Pending as _;
use super::{CallerStage, Continuation, Game, LoopOwner, Phase};
use crate::error::Result;
use crate::{flags, intro, items, locations};

impl Continuation {
    pub(super) fn resume(self, game: &mut Game) -> Result<()> {
        match self {
            Self::None => {}
            Self::ChildStart => game.begin_child()?,
            Self::ChildReturned => game.finish_child_return()?,
            Self::ArenaMemoryReturned => locations::loc13::after_memory_return(game)?,
            Self::StrudelPageReturned => locations::loc20::after_strudel_page(game),
            Self::Boot => game.resume_boot(),
            Self::WorldStart => game.resume_world_start(),
            Self::ManualCheck => game.resume_manual_check(),
            Self::IntroPalette => game.resume_intro_palette(),
            Self::IntroStart => game.resume_intro_start()?,
            Self::IntroCase(case) => {
                intro::resume_case(game, case)?;
                game.caller.stage = CallerStage::LoopHead;
            }
            Self::IntroFinished => game.resume_intro_finished()?,
            Self::ChapterPalette => game.resume_chapter_palette(),
            Self::ChapterStart => game.resume_chapter_start()?,
            Self::ChapterCardStart => game.resume_chapter_card_start()?,
            Self::ChapterReturned => game.resume_chapter_return()?,
            Self::FinalBoardEntered => game.resume_final_board_entry(),
            Self::FinalBoardSuccessEntered => game.resume_final_board_success()?,
            Self::FinalBoardReturned => game.resume_final_board_return()?,
            Self::EndingEntered => game.resume_ending_entry()?,
            Self::EndingStart => game.resume_ending_start()?,
            Self::EndingLoop => game.caller.stage = CallerStage::LoopHead,
            Self::LocationThirteenAfterRoom44 => locations::loc13::frame_after_sequence(game)?,
            Self::LocationThirteenAfterFinale => locations::loc13::after_finale(game)?,
            Self::LocationThirteenAfterFinalePageFive => {
                game.start_modal_page_then(6, Self::LocationThirteenAfterFinalePageSix)?;
            }
            Self::LocationThirteenAfterFinalePageSix => {
                game.resume_finale_page_six()?;
            }
            Self::Walk => game.resume_walk()?,
            Self::EntranceFrameAfterRoomChange => locations::loc04::frame_after_transition(game)?,
            Self::LocationNineAfterRoomChange => locations::loc09::frame_after_transition(game)?,
            Self::LocationElevenAfterOfficeEntry => {
                locations::loc11::frame_after_office_entry(game)?;
            }
            Self::LocationElevenAfterKitchenEntry => {
                locations::loc11::frame_after_kitchen_entry(game)?;
            }
            Self::LocationThirteenChapterOneAfterFadeOut => {
                locations::loc13::chapter_one_after_fade_out(game)?;
            }
            Self::LocationThirteenChapterTwoAfterFadeOut => {
                locations::loc13::chapter_two_after_fade_out(game)?;
            }
            Self::LocationThirteenAfterSequence => locations::loc13::frame_after_sequence(game)?,
            Self::LocationThirteenAfterPageThree => locations::loc13::after_page_three(game)?,
            Self::LocationThirteenAfterPageFour => locations::loc13::after_page_four(game)?,
            Self::LocationFourteenAfterTimerEntry => {
                locations::loc14::frame_after_timer_entry(game)?;
            }
            Self::LocationFourteenAfterStoryEntry => {
                locations::loc14::frame_after_story_entry(game)?;
            }
            Self::LocationSixteenAfterBackstageEntry => {
                locations::loc16::frame_after_backstage_entry(game)?;
            }
            Self::LocationSeventeenAfterFadeOut => locations::loc17::after_fade_out(game)?,
            Self::LocationSeventeenAfterSpeechFadeIn => {
                locations::loc17::after_speech_fade_in(game)?;
            }
            Self::LocationSeventeenAfterFinalFadeIn => locations::loc17::after_final_fade_in(game)?,
            Self::LocationSeventeenAfterPageTwo => locations::loc17::after_page_two(game)?,
            Self::LocationTwentyAfterStoryTransition => {
                locations::loc20::frame_after_story_transition(game)?;
            }
            Self::LocationTwentyThreeAfterFadeOut => locations::loc23::frame_after_fade_out(game)?,
            Self::LocationTwentyThreeAfterFadeIn => locations::loc23::frame_after_fade_in(game)?,
            Self::LocationTwentySixAfterUpperEntry => {
                locations::loc26::frame_after_upper_entry(game)?;
            }
            Self::LocationTwentySixAfterLowerEntry => {
                locations::loc26::frame_after_lower_entry(game)?;
            }
            Self::QuitPalette => game.resume_quit_palette(),
            Self::QuitStart => game.begin_quit_loop()?,
            Self::Shutdown => game.resume_shutdown(),
            Self::LocationZeroAfterQuit => locations::loc00::frame_after_quit(game),
            Self::SaveMenuLoaded => game.resume_save_menu_load()?,
            Self::LocationTwentySevenAfterRoomChange => {
                locations::loc27::frame_after_transition(game)?;
            }
        }
        Ok(())
    }
}

impl Game {
    fn resume_boot(&mut self) {
        self.boot_state_pre();
        if self.boot.after_select == 0 {
            self.start_opening();
        } else {
            self.boot_state_post();
        }
        self.subtitles.channel_ticks = self.clock.ticks;
        self.caller.stage = CallerStage::LoopHead;
    }

    fn resume_world_start(&mut self) {
        // `0x3FFF8`: main's subtitle local begins after boot returns.
        self.subtitles.channel_ticks = self.clock.ticks;
        self.caller.stage = CallerStage::LoopHead;
    }

    fn resume_manual_check(&mut self) {
        self.setup_manual_check();
        self.caller.stage = CallerStage::LoopHead;
    }

    fn resume_intro_palette(&mut self) {
        self.apply_palette_file("spar.pal");
        self.fade_in_then(Continuation::IntroStart);
    }

    fn resume_intro_start(&mut self) -> Result<()> {
        intro::run_case(self, 0)?;
        self.caller.stage = CallerStage::LoopHead;
        Ok(())
    }

    fn resume_intro_finished(&mut self) -> Result<()> {
        self.boot.phase = Phase::CursorSelect;
        self.input.cursor = 0;
        self.enter_select()?;
        Ok(())
    }

    fn resume_chapter_palette(&mut self) {
        self.apply_palette_file("umzug.pal");
        self.fade_in_then(Continuation::ChapterStart);
    }

    fn resume_chapter_start(&mut self) -> Result<()> {
        let mut call = self.modals.chapter.take().pending("chapter caller")?;
        call.animation.start(self);
        self.modals.chapter = Some(call);
        self.caller.stage = CallerStage::LoopHead;
        Ok(())
    }

    fn resume_chapter_card_start(&mut self) -> Result<()> {
        crate::chapter_card::State::after_fade(self)?;
        self.caller.stage = CallerStage::Frame(LoopOwner::ChapterCard);
        Ok(())
    }

    fn resume_chapter_return(&mut self) -> Result<()> {
        // `0x3E9EB` / `0x3EB32`: FIRST_ITEM is10, so item2 is
        // below the grant gate. Remove the wait cursor only.
        self.items.cursors[items::SEQUENCE_CURSOR] = 0;
        self.input.cursor = 0;
        let call = self.modals.chapter.take().pending("chapter return")?;
        self.subtitles.channel_ticks = call.channel_ticks;
        self.caller.stage = call.return_stage;
        Ok(())
    }

    fn resume_final_board_entry(&mut self) {
        crate::final_board::State::start(self);
        self.caller.stage = CallerStage::LoopHead;
    }

    fn resume_final_board_success(&mut self) -> Result<()> {
        self.flags[flags::CHAPTER_TRANSITION_ACTIVE] = 0;
        self.start_ending(
            crate::ending::Kind::BoardSuccess,
            Continuation::FinalBoardReturned,
        )?;
        Ok(())
    }

    fn resume_final_board_return(&mut self) -> Result<()> {
        let call = self
            .modals
            .final_board
            .take()
            .pending("final board return")?;
        self.subtitles.channel_ticks = call.channel_ticks;
        self.caller.stage = call.return_stage;
        Ok(())
    }

    fn resume_ending_entry(&mut self) -> Result<()> {
        if self
            .modals
            .ending
            .as_ref()
            .pending("ending entry")?
            .animation
            .kind
            == crate::ending::Kind::Finale
        {
            self.apply_palette_file("LOC04.PAL");
            self.fade_in_then(Continuation::EndingStart);
        } else {
            self.resume_continuation(Continuation::EndingStart)?;
        }
        Ok(())
    }

    fn resume_ending_start(&mut self) -> Result<()> {
        let mut call = self.modals.ending.take().pending("ending start")?;
        let action = call.animation.start(self);
        self.modals.ending = Some(call);
        if action == crate::ending::Action::Frame {
            self.caller.stage = CallerStage::LoopHead;
        } else {
            self.apply_ending_action(action)?;
        }
        Ok(())
    }

    fn resume_finale_page_six(&mut self) -> Result<()> {
        self.flags[flags::FINAL_CHAPTER_STAGE] = 10;
        self.enter_location(21)?;
        Ok(())
    }

    fn resume_walk(&mut self) -> Result<()> {
        self.play_sample_if_free("brems.voc");
        self.walk_timers_after_entry()?;
        // Return from `0x19760` to `0x186B8`, not to the start of
        // `0x18590`: animation and hover already ran before entry.
        self.frame_after_walk()?;
        Ok(())
    }

    fn resume_quit_palette(&mut self) {
        self.apply_palette_file("LOC04.PAL");
        self.fade_in_then(Continuation::QuitStart);
    }

    fn resume_shutdown(&mut self) {
        if let Ok(mut mixer) = self.mixer.lock() {
            mixer.stop_voc();
            mixer.stop_xmi();
        }
        self.exit.exit_complete = true;
    }

    fn resume_save_menu_load(&mut self) -> Result<()> {
        self.persistence
            .menu
            .as_mut()
            .pending("save-menu load return")?
            .state
            .finish_load();
        Ok(())
    }
}

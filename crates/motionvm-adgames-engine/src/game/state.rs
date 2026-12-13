//! Dialogue, phase, continuation, and caller state definitions.

use crate::timing::FadeRamp;
use motionvm_adgames_formats::palette::VGA_BYTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Intro,
    CursorSelect,
    Play,
}

/// Call sites suspended by retrace waits. These are Rust control flow,
/// not a new game scripting language.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Continuation {
    None,
    Boot,
    WorldStart,
    SaveMenuLoaded,
    ChildStart,
    ChildReturned,
    ArenaMemoryReturned,
    StrudelPageReturned,
    QuitPalette,
    QuitStart,
    Shutdown,
    LocationZeroAfterQuit,
    ManualCheck,
    IntroPalette,
    IntroStart,
    IntroCase(u32),
    IntroFinished,
    ChapterPalette,
    ChapterStart,
    ChapterCardStart,
    ChapterReturned,
    FinalBoardEntered,
    FinalBoardSuccessEntered,
    FinalBoardReturned,
    EndingEntered,
    EndingStart,
    EndingLoop,
    LocationThirteenAfterRoom44,
    LocationThirteenAfterFinale,
    LocationThirteenAfterFinalePageFive,
    LocationThirteenAfterFinalePageSix,
    Walk,
    EntranceFrameAfterRoomChange,
    LocationNineAfterRoomChange,
    LocationElevenAfterOfficeEntry,
    LocationElevenAfterKitchenEntry,
    LocationThirteenChapterOneAfterFadeOut,
    LocationThirteenChapterTwoAfterFadeOut,
    LocationThirteenAfterSequence,
    LocationThirteenAfterPageThree,
    LocationThirteenAfterPageFour,
    LocationFourteenAfterTimerEntry,
    LocationFourteenAfterStoryEntry,
    LocationSixteenAfterBackstageEntry,
    LocationSeventeenAfterFadeOut,
    LocationSeventeenAfterSpeechFadeIn,
    LocationSeventeenAfterFinalFadeIn,
    LocationSeventeenAfterPageTwo,
    LocationTwentyAfterStoryTransition,
    LocationTwentyThreeAfterFadeOut,
    LocationTwentyThreeAfterFadeIn,
    LocationTwentySixAfterUpperEntry,
    LocationTwentySixAfterLowerEntry,
    LocationTwentySevenAfterRoomChange,
}

#[derive(Clone, Copy)]
pub(super) enum BlockStage {
    RoomOut,
    RoomPublish,
    RoomIn,
    Fade,
}

pub(super) struct BlockingCall {
    pub(super) stage: BlockStage,
    pub(super) ramp: FadeRamp,
    pub(super) palette: Option<Box<[u8; VGA_BYTES]>>,
    pub(super) continuation: Continuation,
}

pub(super) struct ModalPageCall {
    pub(super) page: crate::modal_page::Page,
    pub(super) continuation: Continuation,
    pub(super) return_stage: CallerStage,
    pub(super) channel_ticks: u32,
}

pub(super) struct ChapterCall {
    pub(super) animation: crate::chapter::State,
    pub(super) card: Option<crate::chapter_card::State>,
    pub(super) return_location: u32,
    pub(super) return_stage: CallerStage,
    pub(super) channel_ticks: u32,
}

pub(super) struct FinalBoardCall {
    pub(super) state: Option<crate::final_board::State>,
    pub(super) return_stage: CallerStage,
    pub(super) channel_ticks: u32,
}

pub(super) struct EndingCall {
    pub(super) animation: crate::ending::State,
    pub(super) continuation: Continuation,
    pub(super) return_stage: CallerStage,
    pub(super) channel_ticks: u32,
}

pub(super) enum BufferedKey {
    Character(char),
    Inventory,
    Help,
    SaveMenu,
    Quit,
}

/// The caller waiting for a presentation, rather than a game script.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LoopOwner {
    World,
    Opening,
    Intro,
    ManualCheck,
    Inventory,
    SaveMenu,
    SaveName,
    Quit,
    ModalPage,
    Chapter,
    ChapterCardPrelude,
    ChapterCard,
    FinalBoard,
    Ending,
}

/// CPU return points on either side of `0x10010`. A blocking room/fade
/// callback has its own continuation; this state retains its caller's tail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CallerStage {
    LoopHead,
    AfterMouse(LoopOwner, u8),
    Frame(LoopOwner),
    Compose(LoopOwner),
    Publish(LoopOwner),
    Keyboard(LoopOwner),
    SaveMenuRelease,
    SaveNameWait,
    ChildRestore,
}

/// A suspended call the scheduler resumes: its state waits in an `Option`
/// slot from the moment the call is entered until it returns.
pub(super) trait Pending<T> {
    /// The waiting state. An empty slot means the scheduler resumed a call
    /// it never entered, which stops the game with an error naming the call.
    fn pending(self, call: &'static str) -> crate::Result<T>;
}

impl<T> Pending<T> for Option<T> {
    fn pending(self, call: &'static str) -> crate::Result<T> {
        self.ok_or_else(|| crate::Error::format(format!("{call}: no suspended call to resume")))
    }
}

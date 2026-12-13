//! Shared game state and module wiring for the location runtime.
//!
//! Hardware advancement, blocking transitions, and caller scheduling retain
//! separate responsibilities around the retrace wait at `0x10010`. Audio
//! advancement precedes IRQ handling and VGA events; retrace publishes the
//! prepared frame before subsequent CPU work. Child modules implement `Game`
//! methods; each subsystem owns its cohesive state.

mod audio;
mod boot;
mod child_call;
mod commands;
mod content;
mod continuations;
mod dialogue;
mod frontend;
mod hardware;
mod initialization;
mod input;
mod interaction;
mod intro_flow;
mod objects;
mod quit_call;
mod rooms;
mod save_call;
mod scheduler;
mod state;
mod transitions;
mod world;

pub use hardware::{TickRun, TickYield};

use crate::audio::SharedMixer;
use crate::data::GameData;
pub(crate) use crate::subtitles::SubtitleChannel;
pub(crate) use dialogue::DialogueState;
#[cfg(test)]
use motionvm_adgames_formats::voc::VocSample;
use state::{
    BlockStage, BlockingCall, BufferedKey, CallerStage, ChapterCall, EndingCall, FinalBoardCall,
    LoopOwner, ModalPageCall,
};
pub(crate) use state::{Continuation, Phase};

/// Game runtime with explicit input, hardware time, and published output.
///
/// Every `*_deadline` and `room_deadlines` entry holds an absolute game tick,
/// not a duration. Consumers retain their original signed comparison, equality,
/// and zero-sentinel rules; the bank scenery deadline has no zero guard.
pub struct Game {
    pub(crate) data: GameData,
    pub(crate) clock: hardware::Clocks,
    pub(crate) presentation: world::Presentation,
    pub(crate) scene: objects::SceneObjects,
    pub(crate) actors: rooms::Actors,
    pub(crate) room: world::RoomState,
    pub(crate) subtitles: crate::subtitles::Subtitles,
    pub(crate) input: input::InputState,
    pub(crate) boot: boot::BootState,
    pub(crate) account: crate::locations::loc00::AccountState,
    caller: scheduler::CallerState,
    pub(crate) items: interaction::InventoryState,
    modals: interaction::ModalCalls,
    persistence: save_call::Persistence,
    child: child_call::ChildState,
    pub(crate) exit: quit_call::QuitState,
    /// `[0x68ED0]`: raw saved state block, size `0x3B8`; bytes are not normalized.
    pub(crate) flags: [u8; crate::flags::LEN],
    pub(crate) mixer: SharedMixer,
    pub(crate) dialogue: DialogueState,
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod caller_tests;

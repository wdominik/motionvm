//! Device-independent AIL FM playback, XMIDI scheduling, and digital mixing.

mod ail_fm;
mod mixer;
mod num;
mod xmi_player;
mod xmi_sequence;

#[cfg(test)]
pub(crate) use ail_fm::AilFm;
pub use mixer::{Mixer, SharedMixer};

/// The rate the game's sound is mixed at, and the only one it is right at:
/// the game waits for a voice to end, and when it ends is counted in these
/// samples, so another rate would be another game.
pub const MIX_RATE: u32 = 22_050;

#[cfg(test)]
fn load_game_data() -> Option<crate::data::GameData> {
    Some(crate::data::GameData::load(&motionvm_adgames_testutil::game_data()?).expect("load"))
}

//! The music.
//!
//! Two stacks, one per engine generation, because the games' songs are two
//! formats: the 32-bit games' are [HMI](motionvm_motion_formats::m32::hmi) sequences
//! played through the FM driver out of `HMIMDRV.386`, the 16-bit games' are
//! [PSM 2](motionvm_psm::format) sections played through `MUSADL.DRV`.
//! They are under [`m32`] and [`m16`], and they share no code path — only the
//! [`Chip`] both end at and the [`Write`] they answer in, which are the
//! [`motionvm_opl`] component's.
//!
//! **No sound is computed in either driver.** Both turn a song into the
//! byte-for-byte register writes the original sends, and the chip turns those
//! into samples. Keeping the two apart is what makes a driver checkable
//! against a recording of the original; see [`motionvm_opl::chip`] for what
//! the one piece that is not rebuilt costs.

pub mod error;
pub mod m16;
pub mod m32;
mod num;

pub use error::{Error, Result};
pub use motionvm_opl::{Chip, Write};

/// A song going in, samples coming out.
///
/// What the two stacks have in common once they are built, which is what a
/// caller feeding an audio device wants and all of it: the two players are
/// otherwise unrelated code over unrelated formats, and even making one takes
/// different files. So there is no constructor here, and the generation is
/// chosen once, by whoever opens the game's music files.
pub trait Player {
    /// What one song is on this stack — a sequence for the 32-bit games, a
    /// section and a repeat count for the 16-bit ones.
    type Song;

    /// What one digital sample is on this stack — an `SM8` block for the
    /// 16-bit games, a WAV file with the sound layer's volume and loop count
    /// for the 32-bit ones.
    type Sample;

    /// The sample rate it was made with.
    fn rate(&self) -> u32;

    /// Starts `song`, in place of whatever was playing.
    fn start(&mut self, song: Self::Song);

    /// Stops what is playing. Whether that is immediate is the driver's own
    /// business: the 16-bit one fades first, and stays [`Player::playing`]
    /// while it does.
    fn stop(&mut self);

    /// Stops what is playing **without the fade**: the driver's hard stop
    /// alone, landing where a stop's would. The 16-bit `PLAYSAMPLE` cuts a
    /// tune this way before it would play a sample; the 32-bit driver has no
    /// fade, so there a stop already is one.
    fn cut(&mut self);

    /// Plays `sample` over the music: the 16-bit `PLAYSAMPLE`'s hand-over to
    /// the digital driver, whose one channel drops whatever sample was
    /// playing, and the 32-bit start words' to the sound layer, which mixes
    /// it with every other sample sounding.
    fn sample(&mut self, sample: Self::Sample);

    /// Stops the sample started under `handle`: the 32-bit `STOPSAMPLE`'s
    /// stop (`0x6f478`) of that one sample among the sounding ones. The
    /// 16-bit driver's `StopAll` takes no handle and no 16-bit word reaches
    /// it for a sample alone; that player stops its one sample whatever the
    /// handle.
    fn stop_sample(&mut self, handle: i32);

    /// Sets the music's volume on the sound layer's `0x7fff` scale — the
    /// 32-bit `MUSVOLUME`'s duck under speech, which the sequencer turns
    /// into controller 7 on every channel. The 16-bit stack has no such
    /// control and no word asks; its player takes the call and changes
    /// nothing.
    fn music_volume(&mut self, volume: u16);

    /// Whether anything is still sounding.
    fn playing(&self) -> bool;

    /// Renders the next samples, running the sequencer as their time passes.
    ///
    /// Interleaved stereo, two `i16` per frame. Allocation-free by
    /// construction: it is called a few hundred samples at a time for as
    /// long as the game runs, and stays fit for an audio callback.
    fn fill(&mut self, out: &mut [i16]);
}

//! The sound drivers behind segment `1188h`, as far as the program knows
//! them, and where what it asks of them goes.
//!
//! The drivers are files of `PSMDRV.DAT`, which the library's start loads
//! and installs ([`super::start`]): `MUSADL.DRV` (resource
//! 5) for the music, and for digital sound the one of the card, here
//! always `DMABLAST.DRV` (resource 1). The program calls them through the
//! slots of the segment, a jump each:
//!
//! | slot | what |
//! |---|---|
//! | `0305h(song)` | the music driver's `SetSong` |
//! | `031Eh(count)` | its `Play` |
//! | `0314h(ms)` | its `FadeOut` |
//! | `0319h()` | its level |
//! | `0323h()` | its `Stop` |
//! | `032Dh()` | the pass that plays |
//! | `0431h(sample, repeats)` | the digital driver's play |
//! | `0436h(1)` | its `StopAll` |
//! | `0445h(samples, voices)` | the digital part of the song to come |
//! | `044Ah(volume)` | the default volume of a sample |
//!
//! What is to be heard goes over a [`MusicSink`], as the drivers' own
//! entries. What the program reads back, the level and the pass, is
//! counted here ([`SongClock`]) and never asked of the host, so that the
//! game runs the same with sound and without.
//!
//! A song lies in the heap as the archive has it, and
//! [`super::music::start`] turns the offsets in its head into far pointers.
//! A [`MusicSink`] takes a module with its offsets and a number to know it
//! by, so both are made here: the head is turned back, and songs and
//! samples are numbered as they first come.
//!
//! Three things are not taken over. The original can be set up for three
//! other digital cards, or for a driver that plays effects on the PC's
//! speaker; here the card is always the first kind. And the first card's oldest variant plays at 70 percent of
//! the speed (`0x0DDE`), which is not asked for.

use super::heap::linear;
use super::song_clock::SongClock;
use crate::music_sink::MusicSink;
use crate::titles::parsec1993::Far;

/// The head of a song's module: nine double words from `+10h` on, the
/// first the `PLX` section, the next eight the samples, and the double word
/// that says they are far pointers. The voices follow at `+38h`.
const SECTIONS: usize = 0x10;
const SAMPLES: usize = 0x14;
const TURNED: usize = 0x34;
const VOICES: usize = 0x38;
/// The sample channels the start asks for (`0x0D9B`) and the volume it
/// gives them (`0x0DF2`).
const EFFECTS: u16 = 3;
const VOLUME: u16 = 0x28;

/// What the drivers are asked, in their own entries. A song's digital part
/// and a sample go by number, in the order they first came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Request {
    /// The digital driver installed (entry 0) with this many channels.
    Install(u16),
    /// Its entry 22: the volume a sample plays at.
    EffectVolume(u16),
    /// Its entry 21: the digital part of the song to come, or none.
    Digital(Option<u16>),
    /// Its entry 17: a sample played, and then `repeats` times more.
    Effect {
        /// The sample's number.
        sample: u16,
        /// The passes after the first.
        repeats: u16,
    },
    /// Its entry 18: every sample stopped.
    StopEffects,
    /// `SetSong` and `Play` of the music driver.
    Play {
        /// How many more times, `-1` without end.
        loops: i16,
    },
    /// Its `FadeOut`, in milliseconds.
    FadeOut(u16),
    /// Its `Stop`.
    Stop,
}

/// The drivers' side of the runtime.
#[derive(Default)]
pub(crate) struct Sound {
    /// Whether the digital driver is installed.
    digital: bool,
    /// The song `SetSong` has named.
    song: Vec<u8>,
    /// Where the song is.
    clock: SongClock,
    /// The modules and the samples handed over so far, each known by its
    /// place.
    modules: Vec<Vec<u8>>,
    samples: Vec<Vec<u8>>,
    /// Where the requests go, once the host has given a place.
    sink: Option<Box<dyn MusicSink>>,
    /// What was asked, for a test.
    #[cfg(test)]
    pub(crate) sent: Vec<Request>,
}

/// The number of `bytes` in `list`, where it is put if it is new.
fn number(list: &mut Vec<Vec<u8>>, bytes: Vec<u8>) -> u16 {
    let at = list
        .iter()
        .position(|known| *known == bytes)
        .unwrap_or_else(|| {
            list.push(bytes);
            list.len() - 1
        });
    u16::try_from(at).unwrap_or(u16::MAX)
}

/// The `SM8` block at the start of `bytes`: a head of ten bytes, the word
/// at `+6` the length of what follows it.
fn sample(bytes: &[u8]) -> Option<&[u8]> {
    let head = bytes.first_chunk::<10>()?;
    if !head.starts_with(b"SM8\0") {
        return None;
    }
    bytes.get(..10 + usize::from(u16::from_le_bytes([head[6], head[7]])))
}

/// A module's bytes with the far pointers in its head turned back into
/// offsets from the module, which lies at the linear address `at`.
fn module(bytes: &[u8], at: u32) -> Option<Vec<u8>> {
    let mut bytes = bytes.to_vec();
    let (sections, _) = bytes.get_mut(SECTIONS..TURNED)?.as_chunks_mut::<4>();
    for section in sections {
        let [a, b, c, d] = *section;
        let to = Far {
            off: u16::from_le_bytes([a, b]),
            seg: u16::from_le_bytes([c, d]),
        };
        if to != Far::NULL {
            *section = linear(to).checked_sub(at)?.to_le_bytes();
        }
    }
    bytes.get_mut(TURNED..VOICES)?.fill(0);
    Some(bytes)
}

impl Sound {
    /// Where the requests go from now on.
    pub(super) fn set_sink(&mut self, sink: Box<dyn MusicSink>) {
        self.sink = Some(sink);
    }

    /// The digital driver installed and its volume set, by the library's
    /// start (`0x0D85`–`0x0DFA`).
    pub(super) fn install(&mut self) {
        self.digital = true;
        self.send(Request::Install(EFFECTS));
        self.send(Request::EffectVolume(VOLUME));
    }

    /// `1188h:044Ah(volume)`: the volume a sample plays at.
    pub(super) fn volume(&mut self, volume: u16) {
        self.send(Request::EffectVolume(volume));
    }

    /// The place the requests go, taken over from another program's
    /// drivers with what has a number there already.
    pub(super) fn follow_on(&mut self, before: &mut Self) {
        self.sink = before.sink.take();
        self.modules = std::mem::take(&mut before.modules);
        self.samples = std::mem::take(&mut before.samples);
        #[cfg(test)]
        self.sent.append(&mut before.sent);
    }

    /// The music driver taken down with its program; the next one installs
    /// its copy.
    pub(super) fn reinstall(&mut self) {
        if let Some(sink) = &mut self.sink {
            sink.reinstall();
        }
    }

    /// One request. The entries of a digital driver that is not installed
    /// are the image's own jumps, which do nothing.
    fn send(&mut self, request: Request) {
        let music = matches!(
            request,
            Request::Play { .. } | Request::FadeOut(_) | Request::Stop
        );
        if !music && !self.digital {
            return;
        }
        #[cfg(test)]
        self.sent.push(request);
        let Some(sink) = &mut self.sink else { return };
        let known = |list: &[Vec<u8>], n: u16| list.get(usize::from(n)).cloned();
        match request {
            Request::Install(effects) => sink.install_digital(effects),
            Request::EffectVolume(volume) => sink.effect_volume(volume),
            Request::Digital(None) => sink.set_digital(None),
            Request::Digital(Some(n)) => {
                if let Some(module) = known(&self.modules, n) {
                    sink.set_digital(Some((n, &module)));
                }
            }
            Request::Effect { sample, repeats } => {
                if let Some(bytes) = known(&self.samples, sample) {
                    sink.play_effect(sample, &bytes, repeats);
                }
            }
            Request::StopEffects => sink.stop_effects(),
            Request::Play { loops } => sink.play(&self.song, loops),
            Request::FadeOut(ms) => sink.fade_out(ms),
            Request::Stop => sink.stop(),
        }
    }

    /// `1188h:0445h(samples, voices)`: the digital part of the song about
    /// to start, given by the module the two pointers lie in, which begins
    /// at the linear address `at`; or none.
    pub(super) fn bank(&mut self, given: Option<(&[u8], u32)>) {
        let part = given
            .and_then(|(bytes, at)| module(bytes, at))
            .map(|module| number(&mut self.modules, module));
        self.send(Request::Digital(part));
    }

    /// `1188h:0305h(song)`: the song that plays is stopped, and the one to
    /// play is named.
    pub(super) fn set_song(&mut self, song: Vec<u8>) {
        self.clock.set(song.clone());
        self.song = song;
    }

    /// `1188h:031Eh(count)`.
    pub(super) fn play(&mut self, count: u16) {
        self.clock.play(count);
        self.send(Request::Play {
            loops: count.cast_signed(),
        });
    }

    /// `1188h:0314h(ms)`.
    pub(super) fn fade(&mut self, ms: u16) {
        self.clock.fade_out(ms);
        self.send(Request::FadeOut(ms));
    }

    /// `1188h:0323h()`.
    pub(super) fn stop(&mut self) {
        self.clock.stop();
        self.send(Request::Stop);
    }

    /// `1188h:0431h(sample, repeats)`: the sample at the start of `bytes`.
    pub(super) fn effect(&mut self, bytes: &[u8], repeats: u16) {
        if let Some(block) = sample(bytes) {
            let sample = number(&mut self.samples, block.to_vec());
            self.send(Request::Effect { sample, repeats });
        }
    }

    /// `1188h:0436h(1)`. The original waits for the card to be through with
    /// the block it plays, at most an eightieth of a second; nothing the
    /// program does depends on that wait.
    pub(super) fn effects_stop(&mut self) {
        self.send(Request::StopEffects);
    }

    /// The song's count.
    pub(super) fn clock(&self) -> &SongClock {
        &self.clock
    }

    /// Lets `cycles` of the timer chip go by.
    pub(super) fn advance(&mut self, cycles: u16) {
        self.clock.advance(cycles);
    }
}

/// How far from the start of a module the samples' pointers lie, which the
/// program hands to `1188h:0445h` first.
pub(super) fn module_of(samples: Far) -> Far {
    let head = u16::try_from(SAMPLES).unwrap_or(0);
    Far {
        off: samples.off.wrapping_sub(head),
        seg: samples.seg,
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, Sound, module, sample};

    /// The far pointers of a module's head become offsets again, and the
    /// mark that they are pointers goes.
    #[test]
    fn a_module_s_head_is_turned_back() {
        let mut bytes = vec![0u8; 0x40];
        bytes[0x10..0x14].copy_from_slice(&[0x08, 0, 0x04, 0x30]); // 3004:0008
        bytes[0x34..0x38].fill(0xFF);
        let back = module(&bytes, 0x3_0000).expect("a module");
        assert_eq!(back[0x10..0x14], 0x48u32.to_le_bytes());
        assert_eq!(back[0x14..0x38], [0; 0x24]);
        assert!(module(&bytes, 0x4_0000).is_none(), "a pointer before it");
        assert!(module(&bytes[..0x20], 0).is_none(), "a head cut short");
    }

    /// A sample is as long as its head says.
    #[test]
    fn a_sample_is_cut_to_its_length() {
        let bytes = [b'S', b'M', b'8', 0, 0, 1, 2, 0, 59, 0, 0x80, 0x81, 0x82];
        assert_eq!(sample(&bytes).map(<[u8]>::len), Some(12));
        assert_eq!(sample(&bytes[..11]), None);
        assert_eq!(sample(b"PLX\0\0\0\0\0\0\0"), None);
    }

    /// Without the digital driver its entries do nothing; with it the same
    /// sample keeps its number.
    #[test]
    fn a_sample_keeps_its_number() {
        let one = [b'S', b'M', b'8', 0, 0, 1, 1, 0, 59, 0, 0x80];
        let mut other = one;
        other[10] = 0x81;
        let mut sound = Sound::default();
        sound.effect(&one, 0);
        assert!(sound.sent.is_empty());
        sound.install();
        for bytes in [&one, &other, &one] {
            sound.effect(bytes, 0);
        }
        let numbers: Vec<_> = sound
            .sent
            .iter()
            .filter_map(|r| match r {
                Request::Effect { sample, .. } => Some(*sample),
                _ => None,
            })
            .collect();
        assert_eq!(numbers, [0, 1, 0]);
    }
}

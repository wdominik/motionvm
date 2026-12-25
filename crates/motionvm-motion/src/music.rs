//! The family's music, joined up for the front door: a sink for the engine,
//! a renderer for the front door's steps, and the channel between them.
//!
//! ```text
//!   Engine ─ MusicSink ──── mpsc ────▶  Renderer::fill
//!            Song::parse here            commands applied, then synthesis
//! ```
//!
//! Both ends live on the game's own thread, and the front door renders the
//! samples each of the game's waits covers as it steps — see
//! [`PcmClock::advance`](motionvm_playable::PcmClock::advance). The channel is
//! what lets the engine own its sink and the front door own the player
//! without either borrowing the other. Commands wait in the order the engine
//! issued them, and a fill applies every one waiting before it renders, so a
//! command is heard from the first sample after the step that gave it. No
//! device is involved: a window only carries the finished PCM to one.
//!
//! Every game comes through here with the same shape and its generation's
//! player: Dunkle Schatten 2's HMI songs through the rebuilt MIDI driver,
//! the 16-bit games' PSM 2 tunes through the rebuilt `MUSADL.DRV` sequencer.

use motionvm_motion_audio::m16::Cue;
use motionvm_motion_audio::{Player, m16, m32};
use motionvm_motion_engine::MusicSink;
use motionvm_motion_engine::titles;
use motionvm_motion_formats::m32::DriverArchive;
use motionvm_motion_formats::m32::Wav;
use motionvm_motion_formats::m32::bnk::Bank as InstrumentBank;
use motionvm_motion_formats::m32::hmi::Song;
use motionvm_playable::{Audible, Result};
use motionvm_psm::{Plx, Sample};
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};

/// The player as the front door sees it: whatever the generation, one call
/// that brings it up to date and renders the next stretch.
pub(crate) trait Renderer: Send {
    /// Applies the commands waiting, then renders exactly `out.len() / 2`
    /// stereo frames into `out`, interleaved.
    fn fill(&mut self, out: &mut [i16]);
}

/// What crosses from the engine to the player. Boxed because a parsed
/// song is far larger than the rest of the enum and the channel would carry
/// that size on every message.
enum Command<P: Player> {
    Start(Box<P::Song>),
    Stop,
    Cut,
    Sample(Box<P::Sample>),
    StopSample(i32),
    MusicVolume(u16),
}

impl<P: Player> Command<P> {
    /// Whether this is played at all, by what is to be heard. The start of a
    /// sound is held back; what ends one finds nothing to do. The music's
    /// volume goes with the effects, because all it does is duck the music
    /// under speech, and there is no reason to under speech nobody hears.
    fn heard(&self, audible: Audible) -> bool {
        match self {
            Self::Start(_) => audible.music,
            Self::Sample(_) | Self::MusicVolume(_) => audible.effects,
            _ => true,
        }
    }
}

/// The front door's player: drain the command channel, then render.
///
/// Generic over the player, because that is the whole of the difference:
/// what a song is, and which driver turns it into registers, are both the
/// player's.
struct Backend<P: Player> {
    player: P,
    rx: Receiver<Command<P>>,
    audible: Audible,
}

impl<P: Player + Send + 'static> Renderer for Backend<P>
where
    P::Song: Send + 'static,
    P::Sample: Send + 'static,
{
    fn fill(&mut self, out: &mut [i16]) {
        while let Ok(command) = self.rx.try_recv() {
            if !command.heard(self.audible) {
                continue;
            }
            match command {
                Command::Start(song) => self.player.start(*song),
                Command::Stop => self.player.stop(),
                Command::Cut => self.player.cut(),
                Command::Sample(sample) => self.player.sample(*sample),
                Command::StopSample(handle) => self.player.stop_sample(handle),
                Command::MusicVolume(volume) => self.player.music_volume(volume),
            }
        }
        self.player.fill(out);
    }
}

/// What the 32-bit games' engine talks to. Everything it is handed goes over
/// the channel.
///
/// The parse happens here, on the game thread: reading, checking and
/// allocating are separate from rendering a known number of samples.
struct Music {
    tx: Sender<Command<m32::Player>>,
    /// Tunes that would not decode, kept for [`MusicSink::diagnostics`].
    notes: Vec<String>,
}

impl MusicSink for Music {
    fn start(&mut self, _handle: i32, tune: i32, _looping: bool, song: &[u8]) {
        match Song::parse(song) {
            Ok(song) => {
                let _ = self.tx.send(Command::Start(Box::new(song)));
            }
            // A song that will not parse is worth saying out loud — it means a
            // block the decoder does not understand — but not worth stopping
            // for. Kept rather than printed: this is a library, and on a
            // windowed build a print goes nowhere.
            Err(e) => self.notes.push(format!("tune {tune} did not parse: {e}")),
        }
    }

    fn stop(&mut self, _handle: i32) {
        let _ = self.tx.send(Command::Stop);
    }

    fn cut(&mut self, _handle: i32) {
        let _ = self.tx.send(Command::Cut);
    }

    /// The 16-bit `PLAYSAMPLE`'s hand-over, which no 32-bit word makes: the
    /// 32-bit samples arrive through [`MusicSink::start_sample`] with a
    /// handle and a volume. Noted rather than dropped, should a word ever get
    /// here.
    fn sample(&mut self, block: i32, _sample: &[u8]) {
        self.notes.push(format!(
            "sample {block}: a 16-bit sample on the 32-bit stack"
        ));
    }

    /// The WAV parsed here, on the game thread, as a song is; one that will
    /// not parse is worth saying out loud and not worth stopping for.
    fn start_sample(&mut self, handle: i32, wav: &[u8], volume: u16, loops: i32) {
        match Wav::parse(wav) {
            Ok(wav) => {
                let _ = self.tx.send(Command::Sample(Box::new(m32::Sample {
                    handle,
                    wav,
                    volume,
                    loops,
                })));
            }
            Err(e) => self
                .notes
                .push(format!("sample {handle} did not parse: {e}")),
        }
    }

    fn stop_sample(&mut self, handle: i32) {
        let _ = self.tx.send(Command::StopSample(handle));
    }

    fn music_volume(&mut self, volume: u16) {
        let _ = self.tx.send(Command::MusicVolume(volume));
    }

    fn diagnostics(&self) -> Vec<String> {
        self.notes.clone()
    }
}

/// The 16-bit games' sink. `STARTTUNE`'s loop count is `-1` at every call
/// site in those games — endless — and the driver reads it unsigned, so the
/// bool comes back out as the count it stands for.
struct PsmMusic {
    tx: Sender<Command<m16::Player>>,
    /// Tunes that would not decode, as [`Music`] keeps them.
    notes: Vec<String>,
}

impl MusicSink for PsmMusic {
    fn start(&mut self, _handle: i32, tune: i32, looping: bool, song: &[u8]) {
        match Plx::parse(song) {
            Ok(song) => {
                let loops = if looping { -1 } else { 0 };
                let _ = self.tx.send(Command::Start(Box::new(Cue { song, loops })));
            }
            Err(e) => self.notes.push(format!("tune {tune} did not parse: {e}")),
        }
    }

    fn stop(&mut self, _handle: i32) {
        let _ = self.tx.send(Command::Stop);
    }

    fn cut(&mut self, _handle: i32) {
        let _ = self.tx.send(Command::Cut);
    }

    /// The block parsed here, on the game thread, as a song is; a block that
    /// is not an `SM8` sample is worth saying out loud and not worth stopping
    /// for.
    fn sample(&mut self, block: i32, sample: &[u8]) {
        match Sample::parse(sample) {
            Ok(sample) => {
                let _ = self.tx.send(Command::Sample(Box::new(sample)));
            }
            Err(e) => self
                .notes
                .push(format!("sample {block} did not parse: {e}")),
        }
    }

    /// No 16-bit word reaches the three below — they are the 32-bit sample
    /// words' — so a start is worth a note, and a stop or a volume for a
    /// sample that never started is worth nothing.
    fn start_sample(&mut self, handle: i32, _wav: &[u8], _volume: u16, _loops: i32) {
        self.notes.push(format!(
            "sample {handle}: a 32-bit sample on the 16-bit stack"
        ));
    }

    fn stop_sample(&mut self, _handle: i32) {}

    fn music_volume(&mut self, _volume: u16) {}

    fn diagnostics(&self) -> Vec<String> {
        self.notes.clone()
    }
}

/// The sound for the game in `dir`, rendered at `rate` as far as `audible`
/// lets it be heard: a renderer for the
/// front door and a sink for the game, already joined.
///
/// Which stack comes up is the opened game's answer: its generation names
/// the format, and it is asked rather than detected from the directory a
/// second time. The files are the game's own — `HMIMDRV.386` and the two
/// instrument banks for the 32-bit games, the same three files `ENGINE.EXE`
/// hands its MIDI layer; `MUSADL.DRV` for the 16-bit games, the same file
/// their player loads whole and installs. All five 16-bit games ship that
/// driver: the four later ones carry byte-identical copies, Victor Loomes
/// an older build with one entry fewer, and `m16::Driver` reads either — so
/// one opener serves them.
pub(crate) fn open_music(
    dir: &Path,
    generation: titles::Generation,
    rate: u32,
    audible: Audible,
) -> Result<(Box<dyn Renderer>, Box<dyn MusicSink>)> {
    // `find_ci` throughout: the files are looked up by name, and a copied
    // install is as likely to spell them in lower case as on the disc.
    let read = |name: &str| -> std::result::Result<Vec<u8>, String> {
        let path = motionvm_motion_formats::find_ci(dir, name)
            .ok_or_else(|| format!("{name}: not found"))?;
        std::fs::read(path).map_err(|e| format!("{name}: {e}"))
    };
    match generation {
        titles::Generation::Motion32 => {
            let archive = read("HMIMDRV.386")?;
            let archive =
                DriverArchive::parse(&archive).map_err(|e| format!("HMIMDRV.386: {e}"))?;
            let driver = archive
                .device(m32::fm::Fm::DEVICE)
                .ok_or("HMIMDRV.386 has no OPL3 driver")?;
            let melodic = read("MELODIC.BNK")?;
            let drums = read("DRUM.BNK")?;
            let melodic =
                InstrumentBank::parse(&melodic).map_err(|e| format!("MELODIC.BNK: {e}"))?;
            let drums = InstrumentBank::parse(&drums).map_err(|e| format!("DRUM.BNK: {e}"))?;
            let player = m32::Player::new(rate, driver, &melodic, &drums)
                .map_err(|e| format!("the FM driver did not come up: {e}"))?;
            let (tx, rx) = channel();
            Ok((
                Box::new(Backend {
                    player,
                    rx,
                    audible,
                }),
                Box::new(Music {
                    tx,
                    notes: Vec::new(),
                }),
            ))
        }
        titles::Generation::Motion16 => {
            let driver = read("MUSADL.DRV")?;
            let player = m16::Player::new(rate, &driver)
                .map_err(|e| format!("the Ad Lib driver did not come up: {e}"))?;
            let (tx, rx) = channel();
            Ok((
                Box::new(Backend {
                    player,
                    rx,
                    audible,
                }),
                Box::new(PsmMusic {
                    tx,
                    notes: Vec::new(),
                }),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use motionvm_playable::{AudioConfig, ExactDuration, PcmClock};
    use std::num::{NonZeroU32, NonZeroU64};

    /// Original game tunes over both music stacks, with explicit sample
    /// boundaries: rendering each interval whole and rendering it in a front
    /// door's quanta produce exactly the same samples, commands included.
    #[test]
    fn command_sample_plans_match_on_both_stacks() {
        if let Some(dir) = motionvm_motion_testutil::gamedata_ds2() {
            use motionvm_motion_formats::m32::{Kind, rsc::Bank};
            let bank = Bank::open_dir(&dir).unwrap();
            let tune = bank.item(Kind::Block, 25).unwrap().unwrap();
            compare(&dir, titles::Generation::Motion32, tune, &wav());
        } else {
            eprintln!("skipping: no Dunkle Schatten 2 gamedata directory");
        }
        if let Some(dir) = motionvm_motion_testutil::gamedata_eddiem() {
            use motionvm_motion_formats::m16::{Container, Segment};
            let container = Container::open_dir(&dir).unwrap();
            let tune = container.item(Segment::Blk, 24).unwrap().unwrap();
            let sample = container.item(Segment::Blk, 13).unwrap().unwrap();
            compare(&dir, titles::Generation::Motion16, tune, sample);
        } else {
            eprintln!("skipping: no Falsches Spiel mit Eddie M. gamedata directory");
        }
    }

    /// Without the music a sample sounds as it does with no tune asked for,
    /// and without the effects a tune sounds as it does with no sample.
    #[test]
    fn music_and_effects_are_heard_apart() {
        if let Some(dir) = motionvm_motion_testutil::gamedata_ds2() {
            use motionvm_motion_formats::m32::{Kind, rsc::Bank};
            let bank = Bank::open_dir(&dir).unwrap();
            let tune = bank.item(Kind::Block, 25).unwrap().unwrap();
            apart(&dir, titles::Generation::Motion32, tune, &wav());
        } else {
            eprintln!("skipping: no Dunkle Schatten 2 gamedata directory");
        }
        if let Some(dir) = motionvm_motion_testutil::gamedata_eddiem() {
            use motionvm_motion_formats::m16::{Container, Segment};
            let container = Container::open_dir(&dir).unwrap();
            let tune = container.item(Segment::Blk, 24).unwrap().unwrap();
            let sample = container.item(Segment::Blk, 13).unwrap().unwrap();
            apart(&dir, titles::Generation::Motion16, tune, sample);
        } else {
            eprintln!("skipping: no Falsches Spiel mit Eddie M. gamedata directory");
        }
    }

    fn apart(dir: &Path, generation: titles::Generation, tune: &[u8], sample: &[u8]) {
        let render = |music, effects, with_tune: bool, with_sample: bool| {
            let audible = Audible { music, effects };
            let (mut source, mut sink) = open_music(dir, generation, 44100, audible).unwrap();
            if with_tune {
                sink.start(0, 25, true, tune);
            }
            if with_sample {
                match generation {
                    titles::Generation::Motion16 => sink.sample(13, sample),
                    titles::Generation::Motion32 => {
                        sink.music_volume(0x3800);
                        sink.start_sample(1, sample, 0x7fff, 0);
                    }
                }
            }
            let mut out = vec![0; 2 * 44100];
            source.fill(&mut out);
            out
        };
        let nothing = render(true, true, false, false);
        let song = render(true, true, true, false);
        let effect = render(true, true, false, true);
        assert!(song != nothing && effect != nothing && song != effect);
        assert!(render(false, true, true, true) == effect, "no music");
        assert!(render(true, false, true, true) == song, "no effects");
        assert!(render(false, false, true, true) == nothing, "neither");
    }

    /// Synthetic unsigned mono PCM; no game recording or fixture is stored.
    fn wav() -> Vec<u8> {
        let data: Vec<u8> = (0..4096).map(|n| u8::try_from(n % 256).unwrap()).collect();
        let length = u32::try_from(data.len()).unwrap();
        let mut bytes = b"RIFF".to_vec();
        bytes.extend((36 + length).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(8u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(length.to_le_bytes());
        bytes.extend(data);
        bytes
    }

    fn compare(dir: &Path, generation: titles::Generation, tune: &[u8], sample: &[u8]) {
        let run = |quantum: Option<u32>, block: usize| {
            let (mut source, mut sink) =
                open_music(dir, generation, 44100, Audible::default()).unwrap();
            let mut clock = PcmClock::new(AudioConfig {
                quantum_frames: NonZeroU32::new(quantum.unwrap_or(441)).unwrap(),
                ..AudioConfig::default()
            });
            let mut pcm = Vec::new();
            for (event, frames) in [0u64, 123, 3100, 0, 2300, 700, 200, 2700, 2000]
                .into_iter()
                .enumerate()
            {
                match event {
                    0 => sink.start(0, 25, true, tune),
                    1 => sink.music_volume(0x4000),
                    2 => sink.stop(0),
                    3 => sink.cut(0),
                    4 => match generation {
                        titles::Generation::Motion16 => sink.sample(13, sample),
                        titles::Generation::Motion32 => sink.start_sample(1, sample, 0x7fff, 2),
                    },
                    5 => sink.start(0, 25, true, tune),
                    6 => sink.music_volume(0x7fff),
                    7 => sink.stop_sample(1),
                    _ => sink.cut(0),
                }
                if quantum.is_none() {
                    let mut out = vec![0; usize::try_from(frames).unwrap() * 2];
                    source.fill(&mut out);
                    pcm.extend(out);
                } else {
                    clock
                        .set_wait(Some(ExactDuration::new(
                            frames,
                            NonZeroU64::new(44100).unwrap(),
                        )))
                        .unwrap();
                    loop {
                        let (n, due) = clock.consume();
                        let mut out = vec![0; n * 2];
                        for part in out.chunks_mut(block * 2) {
                            source.fill(part);
                        }
                        pcm.extend(out);
                        if due {
                            break;
                        }
                    }
                }
            }
            assert!(sink.diagnostics().is_empty());
            pcm
        };
        let reference = run(None, 1);
        assert!(reference.iter().any(|&s| s != 0));
        for quantum in [17, 441, 2048] {
            for block in [1, 97, 1024] {
                assert_eq!(reference, run(Some(quantum), block));
            }
        }
    }
}

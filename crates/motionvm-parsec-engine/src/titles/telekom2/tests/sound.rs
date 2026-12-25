//! The sound the program asks for: which songs and samples, and when, and
//! that the game goes the same whether a host listens or not.

use std::sync::{Arc, Mutex};

use super::first_turn;
use crate::music_sink::MusicSink;
use crate::titles::Start;
use crate::titles::parsec1993::program::Program;
use crate::titles::parsec1993::runtime::sound::Request;
use crate::titles::parsec1993::{Api, Far};

/// The slots of the table of rooms that a room's file is there for.
fn rooms() -> impl Iterator<Item = u16> {
    (0..=16).chain(19..=26).chain(28..=30)
}

/// The program past its options, on an install whose setup program was
/// never run: with music and digital sound.
fn program() -> Option<Program> {
    let mut program = unstarted()?;
    program.past_options();
    Some(program)
}

/// The same ahead of the program's first instruction, when a host hands
/// over where the sound goes.
fn unstarted() -> Option<Program> {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return None;
    };
    let mut program = crate::titles::telekom2::open(&dir).expect("the program");
    program.choose(Start::New);
    Some(program)
}

/// Has the main loop go to `room` next, and the running handler leave.
pub(super) fn go(program: &mut Program, room: u16) {
    program.inner.set_word(0x2F9A, room);
    program.inner.set_word(0x2F98, 0xFFFF);
}

/// Runs until `room`'s handler has had a turn. How many steps it took.
pub(super) fn arrive(program: &mut Program, room: u16) -> u32 {
    for step in 0..3000 {
        if program.inner.word(0x2F9C) == room && !program.inner.effects_busy() {
            return step;
        }
        assert!(program.tick(), "the program ends on the way to {room}");
    }
    panic!("room {room} is not reached");
}

/// What the drivers were asked since this was last asked.
fn asked(program: &mut Program) -> Vec<Request> {
    std::mem::take(&mut program.inner.sound.sent)
}

/// The program's start, on an install without the setup program's file: the
/// digital driver with three channels at volume 28h, and the words of music
/// and digital sound.
#[test]
fn the_sound_starts_whatever_the_setup_says() {
    let Some(mut program) = program() else { return };
    assert_eq!(program.inner.stopped(), None);
    assert_eq!(
        asked(&mut program)[..2],
        [Request::Install(3), Request::EffectVolume(0x28)]
    );
    let words = [0x9E, 0xA0, 0xA2, 0xA4, 0xA6].map(|at| program.inner.word(at));
    assert_eq!(words, [1, 0, 1, 0x65, 1]);
    assert_ne!(program.inner.word(0x2F4A), 0, "the songs' archive is open");
    let music = program.music_driver().expect("the music driver");
    let digital = program.dac_driver().expect("the digital driver");
    assert!(music.starts_with(b"MUS\0"), "{:02x?}", &music[..4]);
    assert!(digital.starts_with(b"DMA\0"), "{:02x?}", &digital[..4]);
}

/// Every room twice over: its song, the one the table at `DS:1FE0h` names,
/// starts without end once its entry is through; the leaving fades it over
/// two seconds and stops it. The memory lasts, and nothing that is called
/// on the way is missing.
#[test]
fn every_room_has_its_song() {
    let Some(mut program) = program() else { return };
    assert!(first_turn(&mut program), "the program ends at its start");
    let mut songs = std::collections::BTreeMap::new();
    let mut most = 0;
    for room in rooms().chain(rooms()) {
        if room != program.inner.word(0x2F9C) {
            go(&mut program, room);
            asked(&mut program);
            arrive(&mut program, room);
            let sent = asked(&mut program);
            assert_eq!(program.inner.stopped(), None, "room {room}");
            let song = program.inner.word(0x1FE0 + 2 * room);
            let plays: Vec<_> = sent
                .iter()
                .filter(|r| matches!(r, Request::Play { .. }))
                .collect();
            let digital = sent.iter().rev().find_map(|r| match r {
                Request::Digital(Some(n)) => Some(*n),
                _ => None,
            });
            assert!(sent.contains(&Request::FadeOut(2000)), "{sent:?}");
            assert!(sent.contains(&Request::Stop), "{sent:?}");
            if song.cast_signed() < 0 {
                assert!(plays.is_empty(), "room {room} has no song: {sent:?}");
            } else {
                assert_eq!(plays, [&Request::Play { loops: -1 }], "room {room}");
                let n = digital.expect("the song's digital part");
                assert_eq!(*songs.entry(song).or_insert(n), n, "one song, one number");
            }
        }
        most = most.max(program.inner.heap_held());
    }
    let missing: Vec<_> = program.inner.unbuilt_calls();
    eprintln!("songs {songs:?}; at most {most:#x} bytes held; not built: {missing:?}");
    let sound = ["song", "sound", "effect", "engine_start", "slot_unload"];
    assert!(
        missing
            .iter()
            .all(|(name, ..)| !sound.iter().any(|part| name.contains(part))),
        "{missing:?}"
    );
}

/// The dialogues in slots 32 and 33 end their song with a fade of half a
/// second that the program waits for: the song's block is let go, and the
/// next room entered, only once it is silent.
#[test]
fn a_fade_is_waited_for() {
    a_scene_passes(32, 20);
    a_scene_passes(33, 12);
}

/// Plays the dialogue in `slot` to its end and into the room behind it.
fn a_scene_passes(slot: u16, next: u16) {
    let Some(mut program) = program() else { return };
    assert!(first_turn(&mut program), "the program ends at its start");
    // Slot 32 is entered with this byte from 1 on; it picks the dialogue.
    program.inner.set_byte(0x33BF, 1);
    go(&mut program, slot);
    // The slot is no visit: it stores the room it goes on with at once.
    for _ in 0..3000 {
        assert!(program.tick(), "the program ends on the way");
        if program.inner.word(0x2F9A) == next && !program.inner.effects_busy() {
            break;
        }
    }
    let sent = asked(&mut program);
    assert_eq!(sent.last(), Some(&Request::Play { loops: -1 }), "{sent:?}");
    let mut turns = 0;
    while !program.inner.effects_busy() {
        assert!(program.tick(), "the program ends in the dialogue");
        turns += 1;
        assert!(
            turns < 20_000,
            "the dialogue does not end: state {}",
            program.inner.word(0x2EF4)
        );
    }
    assert_eq!(asked(&mut program), [Request::FadeOut(500)]);
    let held = program.inner.heap_held();
    let mut steps = 0;
    while program.inner.effects_busy() {
        assert!(steps < 200, "the fade does not end");
        assert_eq!(program.inner.heap_held(), held, "the song goes too soon");
        assert!(asked(&mut program).is_empty(), "the song stops too soon");
        assert!(program.tick(), "the program ends in the fade");
        steps += 1;
    }
    eprintln!("slot {slot}: the dialogue took {turns} turns, the fade {steps} steps");
    // 500 ms are 60 steps; the driver's own tick is the fade's grain.
    assert!((58..=63).contains(&steps), "{steps} steps");
    assert_eq!(asked(&mut program), [Request::Stop, Request::Digital(None)]);
    assert!(program.inner.heap_held() < held, "the song's block stays");
    arrive(&mut program, next);
    assert!(program.inner.unbuilt_calls().is_empty());
}

/// The samples of `PSAMPL.DAT` at `DS:2F58h` reach the digital driver, each
/// under its own number, and not while sound is off.
#[test]
fn the_samples_reach_the_driver() {
    let Some(mut program) = program() else { return };
    asked(&mut program);
    let sample = |program: &Program, i: u16| Far {
        off: program.inner.word(0x2F58 + 4 * i),
        seg: program.inner.word(0x2F5A + 4 * i),
    };
    for i in 0..7 {
        let at = sample(&program, i);
        assert_ne!(at, Far::NULL, "sample {i}");
        program.inner.effect_play(at, 0, 0);
        assert_eq!(
            asked(&mut program),
            [Request::Effect {
                sample: i,
                repeats: 0
            }]
        );
    }
    program.inner.effects_stop();
    assert_eq!(asked(&mut program), [Request::StopEffects]);
    program.inner.set_word(0xA6, 0);
    let at = sample(&program, 0);
    program.inner.effect_play(at, 0, 0);
    program.inner.effects_stop();
    assert!(asked(&mut program).is_empty(), "sound is off");
}

/// A host that writes down what it is asked.
struct Heard(Arc<Mutex<Vec<String>>>);

impl Heard {
    fn note(&self, what: String) {
        self.0.lock().expect("the list").push(what);
    }
}

impl MusicSink for Heard {
    fn play(&mut self, song: &[u8], loops: i16) {
        assert!(song.starts_with(b"PLX\0"), "no song");
        self.note(format!("play {loops}"));
    }
    fn play_fade(&mut self, _song: &[u8], _loops: i16, _ms: u16) {
        self.note("play_fade".into());
    }
    fn fade_out(&mut self, ms: u16) {
        self.note(format!("fade {ms}"));
    }
    fn stop(&mut self) {
        self.note("stop".into());
    }
    fn reinstall(&mut self) {
        self.note("reinstall".into());
    }
    fn install_digital(&mut self, effects: u16) {
        self.note(format!("install {effects}"));
    }
    fn effect_volume(&mut self, volume: u16) {
        self.note(format!("volume {volume}"));
    }
    fn play_effect(&mut self, row: u16, sample: &[u8], _repeats: u16) {
        assert!(sample.starts_with(b"SM8\0"), "no sample");
        self.note(format!("effect {row}"));
    }
    fn stop_effects(&mut self) {
        self.note("stop_effects".into());
    }
    fn set_digital(&mut self, module: Option<(u16, &[u8])>) {
        if let Some((_, module)) = module {
            assert_eq!(module[0x38..0x3C], *b"MDH\0", "no voices");
        }
        self.note(format!("digital {:?}", module.map(|m| m.0)));
    }
}

/// The same way through five rooms with a host that listens and without
/// one: the megabyte is the same after every step.
#[test]
fn the_game_goes_the_same_with_sound_and_without() {
    let (Some(mut with), Some(mut without)) = (program(), program()) else {
        return;
    };
    let list = Arc::new(Mutex::new(Vec::new()));
    with.inner.set_music(Box::new(Heard(Arc::clone(&list))));
    for room in [0, 6, 4, 14, 32, 20] {
        for program in [&mut with, &mut without] {
            go(program, room);
        }
        for step in 0..700 {
            assert!(with.tick() && without.tick(), "the program ends");
            if step % 50 == 0 {
                assert!(
                    with.inner.megabyte() == without.inner.megabyte(),
                    "room {room}, step {step}"
                );
            }
        }
    }
    let list = list.lock().expect("the list");
    eprintln!("heard: {list:?}");
    assert!(list.iter().any(|heard| heard == "play -1"));
    assert!(list.iter().any(|heard| heard.starts_with("digital Some")));
}

/// The songs' archive is opened to the record the original makes of it: the
/// count, the path, and for each song where it lies behind its mark, how
/// long it is there and how long unpacked; and a song is brought into
/// memory as the file's reader has it.
#[test]
fn the_archive_s_songs_are_the_file_s() {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let Some(mut program) = program() else { return };
    let path = motionvm_parsec_formats::detect::resource_dir(&dir);
    let path = motionvm_parsec_formats::find_ci(&path, "PMUSIC.DAT").expect("PMUSIC.DAT");
    let file = std::fs::read(path).expect("PMUSIC.DAT");
    let long = |at: usize| u32::from_le_bytes(*file[at..].first_chunk::<4>().expect("the file"));
    let inner = &mut program.inner;
    let archive = Far {
        off: inner.word(0x2F48),
        seg: inner.word(0x2F4A),
    };
    assert_eq!(inner.far_word(archive.at(2)), 11);
    let named: Vec<u8> = (4..)
        .map(|i| inner.far_byte(archive.at(i)))
        .take(23)
        .collect();
    assert_eq!(named, *b"\\RESOURCE\\PMUSIC.DAT\0\0\0");
    let tables = [0x54, 0x58, 0x5C].map(|at| inner.far_word(archive.at(at)));
    assert_eq!(tables, [0x60, 0x90, 0xBC]);
    for i in 0..11u16 {
        let words = tables.map(|table| {
            let at = Far {
                off: table + 4 * i,
                seg: archive.seg,
            };
            u32::from(inner.far_word(at)) | (u32::from(inner.far_word(at.at(2))) << 16)
        });
        let (place, size) = (long(4 * usize::from(i)), long(48 + 4 * usize::from(i)));
        let at = usize::try_from(place).expect("a place");
        let end = at + usize::try_from(size).expect("a length");
        assert_eq!(words, [place + 8, size - 8, long(at + 4)], "song {i}");
        let song = inner.song_lookup(i);
        let plain = motionvm_parsec_formats::Rib::parse(&file[at..end]).expect("a song");
        let ours: Vec<u8> = (0u16..)
            .zip(&plain.decoded)
            .map(|(at, _)| inner.far_byte(song.at(at)))
            .collect();
        assert!(ours == plain.decoded, "song {i} is another");
        inner.heap_release(song);
    }
}

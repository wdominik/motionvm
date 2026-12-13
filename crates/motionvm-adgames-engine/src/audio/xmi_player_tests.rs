//! The XMI sequencer and player, held to the shipped songs and the driver.
//! Integer waits follow a32sbfm.dll `0x13234`/`0x1317F`, without a DWORD total.

use crate::audio;
use crate::audio::load_game_data;
use motionvm_adgames_formats::xmi::XmiSong;

#[test]
fn zoff02_first_note_on() {
    let Some(gd) = load_game_data() else { return };
    let xmi = gd.files_bytes("zoff02.xmi").expect("xmi");
    let song = XmiSong::parse(xmi).expect("parse");
    let note = song
        .events
        .iter()
        .find(|e| e.status & 0xF0 == 0x90 && e.data2 > 0)
        .expect("note on");
    assert_eq!(note.status, 0x92);
    assert_eq!(note.data1, 89);
    assert_eq!(note.data2, 93);
}

#[test]
fn zoff_tracks_carry_xmidi_loop_pairs() {
    let Some(gd) = load_game_data() else { return };
    for name in ["zoff02.xmi", "zoff01.xmi", "zoff19.xmi"] {
        let song = XmiSong::parse(gd.files_bytes(name).expect(name)).expect("parse");
        let has_for = song
            .events
            .iter()
            .any(|e| e.status & 0xF0 == 0xB0 && e.data1 == 116);
        let has_next = song
            .events
            .iter()
            .any(|e| e.status & 0xF0 == 0xB0 && e.data1 == 117);
        assert!(has_for && has_next, "{name} must carry a FOR/NEXT pair");
    }
}

#[test]
fn xmi_player_loops_on_controller_117() {
    use motionvm_adgames_formats::xmi::{MidiEvent, XmiSong};
    // Synthetic track: FOR, one note, NEXT — must never run out.
    let song = XmiSong {
        track_count: 1,
        events: vec![
            MidiEvent {
                duration: 0,
                delay: 0,
                status: 0xB0,
                data1: 116,
                data2: 0,
            },
            MidiEvent {
                duration: 0,
                delay: 0,
                status: 0x90,
                data1: 60,
                data2: 100,
            },
            MidiEvent {
                duration: 0,
                delay: 10,
                status: 0x80,
                data1: 60,
                data2: 0,
            },
            MidiEvent {
                duration: 0,
                delay: 2,
                status: 0xB0,
                data1: 117,
                data2: 77,
            },
        ],
    };
    let Some(gd) = load_game_data() else { return };
    let bank = motionvm_adgames_formats::gtl::Gtl::parse(gd.files_bytes("sample.ad").expect("ad"))
        .expect("gtl");
    let tables = motionvm_adgames_formats::gtl::FmTables::from_driver(
        gd.files_bytes("a32sbfm.dll").expect("dll"),
    )
    .expect("tables");
    let mut mix = audio::Mixer::new(22050);
    mix.fm_setup = Some((bank, tables));
    mix.play_xmi(song);
    // One second ≈ 120 XMI ticks ≈ 10 loop passes.
    let mut buf = vec![0f32; 22050 * 2];
    mix.fill(&mut buf);
    assert!(mix.music_playing(), "looped track must keep playing");
}

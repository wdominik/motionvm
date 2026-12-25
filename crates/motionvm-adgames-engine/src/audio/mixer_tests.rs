//! The mixer, held to the shipped samples and the driver.

use crate::audio;
use crate::audio::load_game_data;
use motionvm_adgames_formats::voc::VocSample;
use motionvm_adgames_formats::xmi::XmiSong;

#[test]
fn speech_voc_is_not_ten_milliseconds() {
    let Some(gd) = load_game_data() else { return };
    let raw = gd.voc_bytes("SP22.VOC").expect("SP22.VOC");
    let sample = VocSample::parse(raw).expect("parse");
    assert!(
        sample.duration_secs() > 1.0,
        "SP22.VOC is {:.3}s — type-2 blocks dropped?",
        sample.duration_secs()
    );
    let door = VocSample::parse(gd.files_bytes("door.voc").expect("door")).expect("door");
    assert!(
        door.duration_secs() > 0.05,
        "door.voc {:.3}s",
        door.duration_secs()
    );
    let mut mix = audio::Mixer::new(22050);
    mix.play_voc(sample);
    let mut buf = vec![0f32; 22050 / 5 * 2]; // 200 ms stereo
    mix.fill(&mut buf);
    assert!(mix.voc_playing(), "VOC must still be playing after 200 ms");
}

/// A voice that is not heard is silence of the same length, which is what
/// the game waits by; with the music unheard as well the output is empty
/// throughout.
#[test]
fn what_is_not_heard_plays_as_long() {
    let Some(gd) = load_game_data() else { return };
    let run = |music: bool, voc: bool| {
        let raw = gd.voc_bytes("SP22.VOC").expect("SP22.VOC");
        let mut mix = audio::Mixer::new(22050);
        mix.set_heard(music, voc);
        mix.play_voc(VocSample::parse(raw).expect("parse"));
        let (mut blocks, mut heard) = (0, false);
        while mix.voc_playing() {
            let mut buf = [0f32; 2 * 64];
            mix.fill(&mut buf);
            heard |= buf.iter().any(|&s| s != 0.0);
            blocks += 1;
        }
        (blocks, heard)
    };
    let (length, heard) = run(true, true);
    assert!(heard && length > 300, "{length} blocks");
    assert_eq!(run(false, true), (length, true), "a voice is no music");
    assert_eq!(run(true, false), (length, false));
}

#[test]
fn music_output_is_audible() {
    let Some(gd) = load_game_data() else { return };
    let bank = motionvm_adgames_formats::gtl::Gtl::parse(gd.files_bytes("sample.ad").expect("ad"))
        .expect("gtl");
    let tables = motionvm_adgames_formats::gtl::FmTables::from_driver(
        gd.files_bytes("a32sbfm.dll").expect("dll"),
    )
    .expect("tables");
    let song = XmiSong::parse(gd.files_bytes("zoff02.xmi").expect("xmi")).expect("parse");
    let mut mix = audio::Mixer::new(22050);
    mix.fm_setup = Some((bank, tables));
    mix.play_xmi(song);
    // Skip the sparse knocking intro; measure the fuller section.
    let mut buf = vec![0f32; 22050 * 2 * 3]; // 3 s
    mix.fill(&mut buf); // 0..3 s
    mix.fill(&mut buf); // 3..6 s
    mix.fill(&mut buf); // 6..9 s
    let rms = (buf.iter().map(|s| s * s).sum::<f32>()
        / super::super::num::sample_count(u32::try_from(buf.len()).unwrap()))
    .sqrt();
    assert!(rms > 0.005, "music RMS {rms} — OPL output silent");
}

#[test]
fn replacing_and_stopping_music_preserves_the_fm_driver_and_sends_pending_offs() {
    // `0x137BF` -> `0x12A3F` stops the sequence; `0x13763` starts it without
    // resetting the FM channel cursor at `0x10F27` or the register shadow.
    let Some(data) = load_game_data() else { return };
    let bank =
        motionvm_adgames_formats::gtl::Gtl::parse(data.files_bytes("sample.ad").unwrap()).unwrap();
    let tables = motionvm_adgames_formats::gtl::FmTables::from_driver(
        data.files_bytes("a32sbfm.dll").unwrap(),
    )
    .unwrap();
    let first = XmiSong::parse(data.files_bytes("zoff02.xmi").unwrap()).unwrap();
    let next = XmiSong::parse(data.files_bytes("zoff14.xmi").unwrap()).unwrap();
    let mut mix = audio::Mixer::new(120);
    mix.fm_setup = Some((bank, tables));
    mix.play_xmi(first);
    mix.enable_fm_log();
    mix.fill(&mut [0.0; 2]);
    let opening = mix.take_fm_log();
    assert_eq!(opening.last(), Some(&(0xB0, 0x37)));

    mix.play_xmi(next);
    assert_eq!(mix.take_fm_log(), [(0xB0, 0x17)]);
    mix.fill(&mut [0.0; 2]);
    assert_eq!(mix.take_fm_log().last(), Some(&(0xB1, 0x32)));
    mix.stop_xmi();
    assert!(!mix.music_playing());
    assert_eq!(mix.take_fm_log(), [(0xB1, 0x12)]);
    mix.stop_xmi();
    mix.fill(&mut [0.0; 2]);
    assert!(mix.take_fm_log().is_empty());
}

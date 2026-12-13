//! Original pointer rows, time selection, and resulting text/voice behavior.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::data::responses::DefaultResponses;
use crate::dos_clock::{DosClock, DosTime};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn data() -> Option<GameData> {
    Some(GameData::load(&motionvm_adgames_testutil::game_data()?).expect("original game files"))
}

#[test]
fn every_dos_centisecond_selects_the_original_text_and_voice_row() {
    let Some(data) = data() else { return };
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 0, true).unwrap();
    game.flags[6] = 1;
    for use_failure in [false, true] {
        for centisecond in 0..100 {
            game.clock.dos_clock = DosClock::starting_at(DosTime {
                hour: 23,
                minute: 59,
                second: 59,
                centisecond,
            });
            let index = usize::from(centisecond / 10);
            let response = if use_failure {
                &game.data.responses.use_failure[index]
            } else {
                &game.data.responses.talk[index]
            }
            .clone();
            let original_voice =
                VocSample::parse(game.data.voc_bytes(&response.voice).unwrap()).unwrap();
            let output_frames = (original_voice.pcm.len() * 22_050)
                .div_ceil(usize::try_from(original_voice.rate).unwrap())
                + 2;
            let mut expected_mixer = Mixer::new(22_050);
            expected_mixer.play_voc(original_voice);
            if use_failure {
                game.default_use();
            } else {
                game.default_talk();
            }
            assert_eq!(game.subtitles.channels[0].text, response.text);
            assert_eq!(game.subtitles.channels[0].countdown, 0x55);
            // Several original voices begin with identical silence. Compare
            // the entire sample and completion, not just that shared prefix.
            let mut expected = vec![0.0; output_frames * 2];
            let mut actual = vec![0.0; output_frames * 2];
            let mut actual_mixer = game.mixer.lock().unwrap();
            assert!(actual_mixer.voc_playing());
            expected_mixer.fill(&mut expected);
            actual_mixer.fill(&mut actual);
            assert!(expected.array_windows::<2>().any(|pair| pair[0] != pair[1]));
            assert!(
                actual == expected,
                "original voice at centisecond {centisecond}, use={use_failure}"
            );
            assert!(!expected_mixer.voc_playing());
            assert!(!actual_mixer.voc_playing());
        }
    }
}

#[test]
fn original_pointers_and_spelling_replace_copied_response_constants() {
    let Some(data) = data() else { return };
    for (texts, voices, rows) in [
        (0x11038, 0x11060, &data.responses.talk),
        (0x11088, 0x110B0, &data.responses.use_failure),
    ] {
        for (index, row) in rows.iter().enumerate() {
            for (table, value) in [(texts, &row.text), (voices, &row.voice)] {
                let pointer = u32::from_le_bytes(
                    data.exe
                        .va_slice(table + u32::try_from(index * 4).unwrap(), 4)
                        .unwrap()
                        .try_into()
                        .unwrap(),
                );
                let bytes: Vec<_> = value
                    .chars()
                    .map(crate::video::to_cp437)
                    .chain(std::iter::once(0))
                    .collect();
                assert_eq!(
                    data.exe.va_slice(pointer + 0x50000, bytes.len()).unwrap(),
                    bytes
                );
            }
        }
    }
    crate::content_tests::assert_text(
        &(data.responses.talk[0].text),
        0x991C0,
        54,
        0x3B0E42CBF0949261,
    );
    crate::content_tests::assert_text(
        &(data.responses.use_failure[2].text),
        0x993C8,
        53,
        0x4DC4F3161005A3F6,
    );
    for (index, row) in data.responses.talk.iter().enumerate() {
        assert_eq!(row.voice, format!("SP{}.VOC", index + 1));
    }
    for (index, row) in data.responses.use_failure.iter().enumerate() {
        assert_eq!(row.voice, format!("SP{}.VOC", index + 11));
    }
    for site in [0x193D9, 0x19431] {
        assert_eq!(
            data.exe.va_slice(site, 4).unwrap(),
            [0x0F, 0xB6, 0x55, 0xFF]
        );
        assert_eq!(data.exe.va_slice(site + 4, 5).unwrap(), [0xBB, 10, 0, 0, 0]);
        assert_eq!(data.exe.va_slice(site + 14, 2).unwrap(), [0xF7, 0xFB]);
    }
    assert_eq!(data.exe.va_slice(0x46644, 3).unwrap(), [0x88, 0x53, 3]);
}

#[test]
fn invalid_response_pointer_and_missing_terminator_fail_loading() {
    let Some(data) = data() else { return };
    let mut exe = data.exe.clone();
    let pointer = usize::try_from(exe.va_to_file(0x11038).unwrap()).unwrap();
    exe.bytes[pointer..pointer + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(DefaultResponses::load(&exe).is_err());
    let mut exe = data.exe;
    let text = usize::try_from(exe.va_to_file(0x991C0).unwrap()).unwrap();
    exe.bytes[text..text + 256].fill(b'a');
    assert!(DefaultResponses::load(&exe).is_err());
}

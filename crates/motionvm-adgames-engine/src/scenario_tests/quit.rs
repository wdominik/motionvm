//! The quit sequence's state, held to the disassembly.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::quit::{Action, State};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let data = GameData::load(&motionvm_adgames_testutil::game_data()?).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 48, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 48;
    game.flags[2..10].fill(0);
    game.clock.ticks = 1000;
    Some(game)
}

fn source_word(game: &Game, address: u32) -> u32 {
    u32::from_le_bytes(
        game.data
            .exe
            .va_slice(address, 4)
            .unwrap()
            .try_into()
            .unwrap(),
    )
}

fn target(game: &Game, phase: u32) -> u32 {
    source_word(game, 0x3EC2C + (phase - 1) * 4) + 0x10000
}

fn source_text(game: &Game, displacement: u32) -> String {
    game.data
        .exe
        .va_slice(displacement + 0x50000, 256)
        .unwrap()
        .iter()
        .copied()
        .take_while(|&byte| byte != 0)
        .map(motionvm_adgames_formats::text::decode_byte)
        .collect()
}

fn begin(game: &mut Game, first_case: i32) -> State {
    let state = State::new(first_case, game.clock.ticks);
    state.start(game).unwrap();
    // Keep speech disabled for tests which isolate timer branches.
    game.flags[6..10].fill(0);
    state
}

#[test]
fn entry_preserves_local_clock_raw_item_values_and_exact_object_bounds() {
    let Some(mut game) = fixture() else { return };
    for (index, object) in game.scene.objects[48].iter_mut().enumerate() {
        object.drawn = 1;
        game.scene.frame[index] = 8;
    }
    game.items.cursors[84] = 0xFE;
    game.flags[6..10].fill(0xFF);
    game.subtitles.channels[0].set_text("before initial composition");
    let mut state = State::new(13, game.clock.ticks);
    game.clock.ticks = 1150;
    state.start(&mut game).unwrap();
    assert_eq!(
        (state.channel_ticks, state.deadline, state.wait_kind),
        (1000, 1000, 0)
    );
    assert_eq!((game.input.cursor, game.items.cursors[84]), (84, 0xFE));
    assert_eq!(&game.flags[6..10], &1_u32.to_le_bytes());
    assert!(
        game.scene.objects[48][..96]
            .iter()
            .all(|object| object.drawn == 0)
    );
    assert!(
        game.scene.objects[48][96..]
            .iter()
            .all(|object| object.drawn == 1)
    );
    assert_eq!(
        (
            game.scene.frame[95],
            game.scene.frame[96],
            game.scene.frame[97]
        ),
        (8, 0, 8)
    );
    assert_eq!(
        game.subtitles.channels[0].text,
        "before initial composition"
    );
    assert!(!game.mixer.lock().unwrap().music_playing()); // The literal is "xxx".
    assert!(!game.exit.quit);
    state.advance(&mut game).unwrap();
    assert_eq!(state.deadline, 1180); // Dispatch occurs after initial composition.
}

#[test]
fn all_forty_one_source_cases_follow_deadlines_and_post_voice_tails() {
    let Some(mut game) = fixture() else { return };
    let mut state = begin(&mut game, 1);
    assert_eq!(state.advance(&mut game).unwrap(), Action::Frame);
    for phase in 1..=41 {
        assert_eq!(state.phase, phase);
        assert!(state.active);
        if (14..40).contains(&phase) {
            assert_eq!(state.wait_kind, 74);
            assert_eq!(state.deadline, game.clock.ticks + 20);
        } else {
            assert_eq!(state.wait_kind, 99);
            let hold = match phase {
                1 => 10,
                2..=7 => 100,
                8 => 40,
                9 | 10 => 70,
                11 => 50,
                12 | 13 => 30,
                40 => 150,
                41 => 5000,
                _ => unreachable!(),
            };
            assert_eq!(state.deadline, game.clock.ticks + hold);
        }
        // Equality never advances either deadline branch.
        game.clock.ticks = state.deadline;
        assert_eq!(state.advance(&mut game).unwrap(), Action::Frame);
        assert_eq!(state.phase, phase);
        game.clock.ticks += 1;
        assert_eq!(
            state.advance(&mut game).unwrap(),
            if phase == 41 {
                Action::Finished
            } else {
                Action::Frame
            }
        );
    }
    assert_eq!(state.phase, 42);
    assert!(!state.active);
    assert!(!game.exit.quit); // The game writes the quit flag at the return boundary.
    assert_eq!(game.scene.location, 48);
    assert_eq!(game.input.cursor, 84);
}

#[test]
fn every_subtitle_uses_the_original_branch_operands_and_raw_text_bytes() {
    let Some(mut game) = fixture() else { return };
    for phase in 2..=12 {
        let entry = target(&game, phase);
        // The first six blocks place EDX at +5; later ones have the same
        // layout except case12, which first computes its shorter deadline.
        let text_instruction = entry + if phase == 12 { 7 } else { 5 };
        assert_eq!(game.data.exe.va_slice(text_instruction, 1).unwrap(), [0xBA]);
        let text_pointer = source_word(&game, text_instruction + 1);
        let color_instruction = entry
            + match phase {
                12 => 21,
                8..=11 => 19,
                _ => 17,
            };
        assert_eq!(
            game.data.exe.va_slice(color_instruction, 1).unwrap(),
            [0xB8]
        );
        let color = source_word(&game, color_instruction + 1);
        let mut state = begin(&mut game, crate::num::signed_dword(phase));
        state.advance(&mut game).unwrap();
        let channel = &game.subtitles.channels[0];
        assert_eq!(
            channel.text,
            source_text(&game, text_pointer),
            "case {phase}"
        );
        assert_eq!(channel.color, color, "case {phase}");
        assert_eq!((channel.x, channel.y, channel.wrap), (10, 25, 299));
        assert_eq!(
            (
                channel.cardinal_outline,
                channel.diagonal_outline,
                channel.centered
            ),
            (0x99, 0x80, 1)
        );
        let raw = game
            .data
            .exe
            .va_slice(text_pointer + 0x50000, channel.text.chars().count() + 1)
            .unwrap();
        assert_eq!(&channel.raw_text[..raw.len()], raw);
        if phase == 12 {
            assert_eq!(
                (
                    state.deadline - game.clock.ticks,
                    channel.seed,
                    channel.countdown
                ),
                (30, 70, 70)
            );
        }
    }
}

#[test]
fn every_credit_uses_original_immediates_and_preserves_channel_selection() {
    let Some(mut game) = fixture() else { return };
    for phase in 15..=39 {
        let entry = target(&game, phase);
        assert_eq!(game.data.exe.va_slice(entry, 1).unwrap(), [0x68]);
        assert_eq!(source_word(&game, entry + 1), 250);
        assert_eq!(game.data.exe.va_slice(entry + 5, 1).unwrap(), [0xB9]);
        let pointer = source_word(&game, entry + 6);
        let mut state = begin(&mut game, crate::num::signed_dword(phase));
        state.wait_kind = 99; // Normal predecessor restores ESI before advancing.
        state.advance(&mut game).unwrap();
        let channel = &game.subtitles.channels[2];
        assert_eq!(channel.text, source_text(&game, pointer), "case {phase}");
        assert_eq!(channel.color, source_word(&game, entry + 21));
        assert_eq!((channel.x, channel.y, channel.wrap), (160, 130, 319));
        assert_eq!(
            (channel.seed, channel.countdown, channel.centered),
            (250, 250, 1)
        );
        assert_eq!(state.wait_kind, 74);
    }
}

#[test]
fn every_spoken_case_selects_the_pcm_named_by_its_original_operand() {
    let Some(mut game) = fixture() else { return };
    for phase in (2..=12).chain(14..=39) {
        let entry = target(&game, phase);
        let voice_operand = entry
            + match phase {
                2..=7 => 28,
                8..=11 => 30,
                12 => 32,
                14 => 111,
                _ => 31,
            };
        assert_eq!(
            game.data.exe.va_slice(voice_operand - 1, 1).unwrap(),
            [0xB8]
        );
        let voice = source_text(&game, source_word(&game, voice_operand));
        let sample = VocSample::parse(game.data.voc_bytes(&voice).unwrap()).unwrap();
        let frames = usize::try_from(
            u64::try_from(sample.pcm.len()).unwrap() * 22_050 / u64::from(sample.rate) + 2,
        )
        .unwrap();
        let mut expected = Mixer::new(22_050);
        expected.play_voc(sample);
        let mut state = State::new(crate::num::signed_dword(phase), game.clock.ticks);
        state.start(&mut game).unwrap();
        state.wait_kind = 99;
        state.advance(&mut game).unwrap();
        let mut expected_pcm = vec![0.0; frames * 2];
        let mut actual_pcm = vec![0.0; frames * 2];
        expected.fill(&mut expected_pcm);
        game.mixer.lock().unwrap().fill(&mut actual_pcm);
        assert_eq!(actual_pcm, expected_pcm, "case {phase}, {voice}");
        assert!(!game.mixer.lock().unwrap().voc_playing());
    }
}

#[test]
fn music_and_final_digital_effects_match_source_resources_and_retain_layout() {
    let Some(mut game) = fixture() else { return };
    // `0x137BF` stops sequences while preserving FM register and envelope state.
    let mut expected = Mixer::new(22_050);
    expected.fm_setup = game.mixer.lock().unwrap().fm_setup.clone();
    for phase in [13, 40, 41] {
        game.flags[2..6].copy_from_slice(&2_u32.to_le_bytes());
        let mut state = State::new(phase, game.clock.ticks);
        state.start(&mut game).unwrap();
        game.subtitles.channels[0].set_text("title before copyright");
        state.advance(&mut game).unwrap();
        expected.stop_xmi();
        if phase != 41 {
            let name = source_text(&game, if phase == 13 { 0x4DF30 } else { 0x52498 });
            expected.play_xmi(XmiSong::parse(game.data.files_bytes(&name).unwrap()).unwrap());
        }
        if phase != 13 {
            let name = source_text(&game, 0x53574);
            expected.play_voc(VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap());
            let channel = &game.subtitles.channels[2];
            assert_eq!(
                channel.text,
                source_text(&game, if phase == 40 { 0x53C40 } else { 0x53C68 })
            );
            assert_eq!(
                (channel.color, channel.x, channel.y, channel.wrap),
                (0xA7, 160, 120, 319)
            );
            assert_eq!(channel.seed, if phase == 40 { 200 } else { 5000 });
            assert_eq!(
                game.subtitles.channels[0].text,
                if phase == 40 {
                    ""
                } else {
                    "title before copyright"
                }
            );
        }
        let mut expected_pcm = vec![0.0; 44_100];
        let mut actual_pcm = vec![0.0; 44_100];
        expected.fill(&mut expected_pcm);
        game.mixer.lock().unwrap().fill(&mut actual_pcm);
        assert!(actual_pcm.iter().any(|&sample| sample != 0.0));
        assert_eq!(actual_pcm, expected_pcm, "case {phase}");
    }
}

#[test]
fn speaker_title_uses_33333_tick_seed_and_preserves_font_and_raw_tail() {
    let Some(mut game) = fixture() else { return };
    game.subtitles.channels[0].font_slot = 3;
    game.subtitles.channels[0].raw_text.fill(0xAA);
    let mut state = begin(&mut game, 14);
    state.advance(&mut game).unwrap();
    let channel = &game.subtitles.channels[0];
    assert_eq!(channel.text, source_text(&game, 0x53814));
    assert_eq!(
        (channel.color, channel.seed, channel.countdown),
        (0xE0, 33333, 33333)
    );
    assert_eq!((channel.x, channel.y, channel.wrap), (160, 100, 299));
    assert_eq!(channel.font_slot, 3);
    assert_eq!(channel.raw_text[10], 0xAA);
    assert_eq!(game.subtitles.channels[2].text, source_text(&game, 0x53820));
    assert_eq!(game.subtitles.channels[2].color, 0xEF);
}

#[test]
fn voice_wait_uses_sample_completion_then_a_strict_twenty_tick_tail() {
    let Some(mut game) = fixture() else { return };
    let mut state = State::new(14, game.clock.ticks);
    state.start(&mut game).unwrap();
    state.advance(&mut game).unwrap();
    assert!(game.mixer.lock().unwrap().voc_playing());
    assert_eq!((state.phase, state.wait_kind), (14, 99));
    // Advancing the clock alone cannot finish an active digital sample.
    game.clock.ticks += 10_000;
    state.advance(&mut game).unwrap();
    assert_eq!((state.phase, state.wait_kind), (14, 99));
    game.mixer.lock().unwrap().play_voc(VocSample {
        rate: 22_050,
        pcm: vec![128; 2],
    });
    game.mixer.lock().unwrap().fill(&mut [0.0; 4]);
    state.advance(&mut game).unwrap();
    assert_eq!(
        (state.phase, state.wait_kind, state.deadline),
        (14, 74, 11_020)
    );
    game.clock.ticks = 11_020;
    state.advance(&mut game).unwrap();
    assert_eq!(state.phase, 14);
    game.clock.ticks += 1;
    state.advance(&mut game).unwrap();
    assert_eq!((state.phase, state.wait_kind), (15, 99));
    assert!(game.mixer.lock().unwrap().voc_playing());
}

#[test]
fn final_credit_uses_voice_helper_without_shared_deadline_writes() {
    let Some(mut game) = fixture() else { return };
    let mut state = State::new(39, game.clock.ticks);
    state.start(&mut game).unwrap();
    state.wait_kind = 99;
    game.dialogue.voc_started = 0xDEAD_BEEF;
    game.dialogue.line_deadline = 0xABC0;
    game.dialogue.mouth_deadline = 0xABC1;
    state.advance(&mut game).unwrap();
    assert_eq!(game.dialogue.voc_started, 0xDEAD_BEEF);
    assert_eq!(
        (game.dialogue.line_deadline, game.dialogue.mouth_deadline),
        (0xABC0, 0xABC1)
    );
    assert!(game.mixer.lock().unwrap().voc_playing());
    assert_eq!(state.wait_kind, 99);
}

#[test]
fn direct_credit_entry_retains_zero_wait_kind_and_advances_to_copyright() {
    let Some(mut game) = fixture() else { return };
    let mut state = begin(&mut game, 15);
    game.scene.frame[0] = 0;
    state.advance(&mut game).unwrap();
    assert_eq!(
        (state.phase, state.wait_kind, state.deadline),
        (40, 99, 1150)
    );
    assert_eq!(game.subtitles.channels[2].text, source_text(&game, 0x53C40));
    assert_eq!(
        (
            game.subtitles.channels[2].seed,
            game.subtitles.channels[2].y
        ),
        (200, 120)
    );
    assert_eq!(game.subtitles.channels[0].text, "");
}

#[test]
fn deadline_and_invalid_case_fallback_use_signed_widths() {
    let Some(mut game) = fixture() else { return };
    let mut state = begin(&mut game, 0);
    game.scene.frame[0] = 0x8000;
    state.advance(&mut game).unwrap();
    assert_eq!(state.phase, 0);
    game.scene.frame[0] = 0;
    state.advance(&mut game).unwrap();
    assert_eq!((state.phase, state.deadline), (1, 1010));

    game.clock.ticks = u32::MAX - 9;
    let mut state = begin(&mut game, 1);
    state.advance(&mut game).unwrap();
    assert_eq!(state.deadline, 0); // No zero-timer guard in this helper.
    game.clock.ticks = 0;
    state.advance(&mut game).unwrap();
    assert_eq!(state.phase, 1);
    game.clock.ticks = 1;
    state.advance(&mut game).unwrap();
    assert_eq!(state.phase, 2);
}

#[test]
fn escape_and_natural_completion_clear_only_original_objects_and_channels() {
    let Some(mut game) = fixture() else { return };
    for escape in [true, false] {
        let mut state = begin(&mut game, if escape { 13 } else { 42 });
        for (index, channel) in game.subtitles.channels.iter_mut().enumerate() {
            channel.seed = 100 + u32::try_from(index).unwrap();
            channel.countdown = 1;
            channel.set_text("retained tail");
            channel.countdown = 1;
        }
        game.mixer.lock().unwrap().play_voc(VocSample {
            rate: 22_050,
            pcm: vec![128; 2],
        });
        for key in [0, 13, 32, -16, -59] {
            assert!(!state.key(&mut game, key));
            assert!(state.active);
        }
        if escape {
            assert!(state.key(&mut game, 27));
        }
        assert_eq!(state.advance(&mut game).unwrap(), Action::Finished);
        assert!(!state.key(&mut game, 27));
        assert_eq!(
            (
                game.scene.objects[48][95].drawn,
                game.scene.objects[48][96].drawn,
                game.scene.objects[48][97].drawn
            ),
            (0, 0, 1)
        );
        for (index, channel) in game.subtitles.channels[..3].iter().enumerate() {
            assert_eq!(channel.text, "");
            assert_eq!(channel.countdown, 100 + u32::try_from(index).unwrap());
            assert_eq!(&channel.raw_text[..4], &[0, b'e', b't', b'a']);
        }
        assert_eq!(game.subtitles.channels[3].text, "retained tail");
        assert_eq!(game.subtitles.channels[3].countdown, 1);
        assert!(game.mixer.lock().unwrap().voc_playing());
        assert_eq!((game.scene.location, game.input.cursor), (48, 84));
        assert!(!game.exit.quit);
    }
}

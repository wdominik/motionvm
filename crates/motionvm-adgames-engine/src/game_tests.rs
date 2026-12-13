//! Verifies the game's state and rendering against the shipping executable and
//! assets.

use super::*;
use crate::audio::Mixer;
use crate::data::font::RuntimeFont;
use crate::video::Framebuffer;
use crate::{intro, locations};
use std::sync::{Arc, Mutex};

fn fixture(room: u32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mixer = Arc::new(Mutex::new(Mixer::new(22_050)));
    let mut game = Game::new(data, mixer, room, true).unwrap();
    game.boot.phase = Phase::Play;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.boot_state_post();
    game.room.scheduled_scene_deadline = 0;
    game.enter_location(room).unwrap();
    finish_room(&mut game);
    Some(game)
}

// These tests control each wait return directly. PIT advancement is
// supplied explicitly where needed; this helper is not a clock model.
fn finish_room(game: &mut Game) {
    for edge in 0..133 {
        assert!(game.is_blocked(), "room returned before edge {edge}");
        game.retrace().unwrap();
    }
    assert!(!game.is_blocked());
}

#[test]
fn default_response_uses_elapsed_hardware_time_and_wraps_the_civil_second() {
    let Some(mut game) = fixture(0) else { return };
    game.clock.dos_clock = crate::dos_clock::DosClock::starting_at(crate::dos_clock::DosTime {
        hour: 23,
        minute: 59,
        second: 59,
        centisecond: 95,
    });
    game.clock.elapsed_units = 0;
    game.clock.ticks = u32::MAX;
    game.default_talk();
    assert_eq!(
        game.subtitles.channels[0].text,
        game.data.responses.talk[9].text
    );
    game.clock.elapsed_units = u128::from(crate::timing::TIME_UNITS_PER_SECOND) * 12 / 100;
    game.default_talk();
    assert_eq!(
        game.subtitles.channels[0].text,
        game.data.responses.talk[0].text
    );
    game.default_use();
    assert_eq!(
        game.subtitles.channels[0].text,
        game.data.responses.use_failure[0].text
    );
}

#[test]
fn channel_renderer_uses_selected_font_and_low_color_byte() {
    let Some(mut game) = fixture(0) else { return };
    game.subtitles.channels = std::array::from_fn(|_| SubtitleChannel::default());
    game.subtitles.channels[0] = SubtitleChannel {
        seed: 72,
        font_slot: 3,
        color: 0x1234_56E0,
        cardinal_outline: -1,
        diagonal_outline: -1,
        x: 12,
        y: 20,
        wrap: 319,
        ..SubtitleChannel::default()
    };
    game.subtitles.channels[0].set_text(&game.data.exe.cp437_string(0x87B18, 256).unwrap());
    game.presentation.framebuffer.pixels.fill(0);
    let mut expected = Framebuffer::default();
    expected.draw_wrapped(
        &game.subtitles.fonts[3].font,
        12,
        20,
        &game.data.exe.cp437_string(0x87B18, 256).unwrap(),
        0xE0,
        -1,
        -1,
        319,
        false,
    );
    game.compose_channels();
    assert_eq!(game.presentation.framebuffer.pixels, expected.pixels);
    assert!(expected.pixels.contains(&0xE0));
    game.subtitles.channels[0].font_slot = 0;
    game.presentation.framebuffer.pixels.fill(0);
    game.compose_channels();
    assert_ne!(
        game.presentation.framebuffer.pixels, expected.pixels,
        "font 4 is distinct"
    );
}

#[test]
fn boot_updates_only_the_first_forty_nine_walk_rows() {
    let Some(mut game) = fixture(0) else { return };
    game.actors.walk[49].reserved = 0xB7;
    game.actors.walk[49].cur_actor = -7;
    game.actors.walk[49].actor = -19;
    game.actors.walk[49].cur_x = -11;
    game.actors.walk[49].cur_y = 300;
    game.boot_state_post();
    let row = game.actors.walk[49];
    assert_eq!(
        (row.reserved, row.cur_actor, row.cur_x, row.cur_y),
        (0xB7, -7, -11, 300)
    );
    assert_eq!(row.actor, -19);
    for row in &game.actors.walk[..49] {
        assert_eq!(
            row.actor,
            game.actors.player_object_base + if row.selector == 2 { 2 } else { 1 }
        );
    }
}

#[test]
fn modal_pages_extract_original_text_geometry_and_timeout_constants() {
    let Some(game) = fixture(0) else { return };
    let targets = game.data.exe.va_slice(0x17148, 28).unwrap();
    let expected_targets = [0x72AA_u32, 0x72CA, 0x72EA, 0x7307, 0x7324, 0x7341, 0x735E];
    for (index, (va, x, y, wrap)) in [
        (0x999FC, 0x60, 0x38, 0x118),
        (0x99AFC, 0x4C, 0x25, 0x104),
        (0x99BF4, 0x4C, 0x2B, 0x104),
        (0x99CE4, 0x4C, 0x28, 0x104),
        (0x99DE0, 0x4C, 0x35, 0x104),
        (0x99E84, 0x4C, 0x35, 0x104),
        (0x99F1C, 0x4C, 0x35, 0x104),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            u32::from_le_bytes(targets[index * 4..index * 4 + 4].try_into().unwrap()),
            expected_targets[index]
        );
        let page =
            crate::modal_page::Page::load(&game.data.exe, u32::try_from(index).unwrap(), 1000)
                .unwrap();
        let mut channel = SubtitleChannel::default();
        page.refresh(&mut channel);
        assert_eq!(channel.text, crate::dialogue::read_cstr(&game.data.exe, va));
        assert!(!channel.text.is_empty());
        assert_eq!((channel.x, channel.y, channel.wrap), (x, y, wrap));
        assert_eq!(
            (channel.seed, channel.countdown, channel.centered),
            (72, 72, 1)
        );
        assert_eq!(
            (
                channel.color,
                channel.cardinal_outline,
                channel.diagonal_outline
            ),
            (0xE0, 0x80, 0x80)
        );
        assert_eq!(
            page.deadline,
            match index {
                3 => Some(1240),
                5 => Some(1140),
                _ => None,
            }
        );
    }
    assert!(crate::modal_page::Page::load(&game.data.exe, 7, 0).is_err());
}

#[test]
fn modal_entry_and_return_preserve_raw_drawn_semantics_and_caller_clock() {
    for drawn in [0, 1, 2] {
        let Some(mut game) = fixture(0) else { return };
        let actor = game.actors.walk[0].cur_actor;
        game.flags[0xBC..0xC0].copy_from_slice(&0x50_i32.to_le_bytes());
        game.scene.objects[0][0x50].drawn = drawn;
        game.subtitles.channel_ticks = 777;
        game.start_modal_page_then(4, Continuation::None).unwrap();
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.scene.objects[0][0x50].drawn, 0);
        assert!(!game.scene.object_drawn(actor));
        assert!(game.scene.object_drawn(0x4F));
        assert_eq!(game.subtitles.channel_ticks, 0);
        game.prepare_loop_head().unwrap();
        game.finish_modal_page().unwrap();
        assert_eq!(game.scene.objects[0][0x50].drawn, i16::from(drawn != 0));
        assert!(game.scene.object_drawn(actor));
        assert!(!game.scene.object_drawn(0x4F));
        assert_eq!(game.subtitles.channel_ticks, 777);
        assert!(game.subtitles.channels[0].text.is_empty());
        assert_eq!(game.subtitles.channels[0].countdown, 72);
    }
}

#[test]
fn modal_loop_freezes_room_animation_and_refreshes_after_its_zero_clock_catch_up() {
    let Some(mut game) = fixture(0) else { return };
    game.clock.ticks = 1000;
    let frames = game.scene.frame;
    let timers = (
        game.actors.idle_deadline,
        game.room.bank_scenery_deadline,
        game.room.deadlines,
    );
    game.start_modal_page_then(0, Continuation::None).unwrap();
    game.run_cpu().unwrap();
    assert_eq!(
        game.subtitles.channels[0].countdown, 0,
        "first iteration catches local zero up to game ticks"
    );
    game.clock.ticks += 100;
    game.retrace().unwrap();
    assert_eq!(game.subtitles.channels[0].countdown, 0);
    game.retrace().unwrap();
    assert_eq!(
        game.subtitles.channels[0].countdown, 72,
        "page refresh runs every iteration"
    );
    assert_eq!(game.scene.frame, frames);
    assert_eq!(
        (
            game.actors.idle_deadline,
            game.room.bank_scenery_deadline,
            game.room.deadlines
        ),
        timers
    );
    assert_eq!(game.modal_page_index(), Some(0));
}

#[test]
fn modal_keyboard_drains_unrelated_keys_and_escape_without_dispatching_them() {
    let Some(mut game) = fixture(0) else { return };
    game.start_modal_page_then(0, Continuation::None).unwrap();
    game.caller.stage = CallerStage::Keyboard(LoopOwner::ModalPage);
    game.queue_key('s');
    game.queue_help();
    game.queue_inventory();
    game.queue_key('\u{1b}');
    game.queue_key('d');
    let modes = (game.flags[2], game.flags[6]);
    game.poll_keyboard(LoopOwner::ModalPage).unwrap();
    assert!(game.input.keyboard.is_empty());
    assert!(!game.modals.page.as_ref().unwrap().page.active);
    assert_eq!((game.flags[2], game.flags[6]), modes);
    assert!(game.items.modal.is_none());
    assert!(!game.exit.quit);
}

#[test]
fn modal_right_button_requires_the_unchanged_caller_mask_and_still_publishes() {
    let Some(mut game) = fixture(0) else { return };
    game.start_modal_page_then(0, Continuation::None).unwrap();
    for (buttons, previous, active) in [(1, 0, true), (2, 1, true), (2, 0, false)] {
        game.input.mouse_buttons = buttons;
        game.input.previous_buttons = previous;
        game.prepare_loop_head().unwrap();
        assert_eq!(game.modals.page.as_ref().unwrap().page.active, active);
        assert_eq!(game.input.previous_buttons, previous);
        assert_eq!(
            game.caller.stage,
            CallerStage::Compose(LoopOwner::ModalPage)
        );
    }
}

#[test]
fn modal_timeout_checks_follow_publication_and_use_signed_strict_deadlines() {
    for index in [3, 5] {
        let Some(mut game) = fixture(0) else { return };
        game.clock.ticks = 1000;
        game.start_modal_page_then(index, Continuation::None)
            .unwrap();
        let deadline = game.modals.page.as_ref().unwrap().page.deadline.unwrap();
        game.run_cpu().unwrap();
        game.clock.ticks = deadline;
        game.retrace().unwrap();
        assert_eq!(game.modal_page_index(), Some(index));
        game.clock.ticks += 1;
        game.retrace().unwrap();
        assert_eq!(game.modal_page_index(), None);
    }
    let Some(mut game) = fixture(0) else { return };
    game.clock.ticks = 0x8000_0000;
    game.start_modal_page_then(4, Continuation::None).unwrap();
    game.run_cpu().unwrap();
    assert_eq!(
        game.subtitles.channel_ticks, 0,
        "signed JL does not catch positive zero up to a negative tick"
    );
    assert_eq!(game.subtitles.channels[0].countdown, 72);
}

#[test]
fn modal_speech_mode_stops_only_music_and_help_respects_the_dialogue_lock() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[2] = 2;
    game.flags[6] = 2;
    game.mixer.lock().unwrap().music_enabled = true;
    game.play_location_music();
    game.play_voc_named("DOOR2.VOC");
    game.start_modal_page_then(0, Continuation::None).unwrap();
    assert!(!game.mixer.lock().unwrap().music_playing());
    assert!(game.mixer.lock().unwrap().voc_playing());
    game.finish_modal_page().unwrap();
    assert!(game.mixer.lock().unwrap().music_playing());
    assert!(game.mixer.lock().unwrap().voc_playing());
    game.flags[0x11] = 1;
    game.caller.stage = CallerStage::Keyboard(LoopOwner::World);
    game.queue_help();
    game.poll_keyboard(LoopOwner::World).unwrap();
    assert_eq!(game.modal_page_index(), None);
    game.flags[0x11] = 0;
    game.queue_help();
    game.poll_keyboard(LoopOwner::World).unwrap();
    assert_eq!(game.modal_page_index(), Some(0));
}

#[test]
fn sound_disable_preserves_the_playing_digital_sample_and_its_position() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[2] = 2;
    game.flags[6] = 2;
    game.play_location_music();
    game.play_voc_named("DOOR2.VOC");
    let sample = VocSample::parse(game.data.voc_bytes("DOOR2.VOC").unwrap()).unwrap();
    let mut expected = Mixer::new(22_050);
    // `0x137BF` sends key-offs without resetting the FM chip: the digital
    // position comparison includes the same music history and release tail.
    expected.fm_setup = game.mixer.lock().unwrap().fm_setup.clone();
    expected.play_xmi(
        motionvm_adgames_formats::xmi::XmiSong::parse(
            game.data.files_bytes(&game.data.content.music[0]).unwrap(),
        )
        .unwrap(),
    );
    expected.play_voc(sample);
    expected.fill(&mut [0.0; 34]);
    game.mixer.lock().unwrap().fill(&mut [0.0; 34]);
    game.key('s').unwrap();
    expected.stop_xmi();
    assert_eq!(&game.flags[2..6], &[0, 0, 0, 0]);
    let mut mixer = game.mixer.lock().unwrap();
    assert!(!mixer.music_playing());
    assert!(mixer.voc_playing());
    let mut actual_pcm = [0.0; 256];
    let mut expected_pcm = [0.0; 256];
    mixer.fill(&mut actual_pcm);
    expected.fill(&mut expected_pcm);
    assert_eq!(actual_pcm, expected_pcm);
}

#[test]
fn sound_enable_acknowledgment_requires_an_idle_channel_and_enabled_speech() {
    for speech in [0, 2] {
        for busy in [false, true] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[2] = 1;
            game.flags[6] = speech;
            assert_eq!(
                game.data.exe.data_disp_string(0x4A00C).unwrap(),
                "SPPPP.VOC"
            );
            let expected_name = if busy { "DOOR2.VOC" } else { "SPPPP.VOC" };
            let mut expected = Mixer::new(22_050);
            if busy || speech != 0 {
                expected.play_voc(
                    VocSample::parse(game.data.voc_bytes(expected_name).unwrap()).unwrap(),
                );
            }
            if busy {
                game.play_voc_named("DOOR2.VOC");
                game.mixer.lock().unwrap().fill(&mut [0.0; 34]);
                expected.fill(&mut [0.0; 34]);
            }
            game.key('S').unwrap();
            assert_eq!(&game.flags[2..6], &[2, 0, 0, 0]);
            let mut mixer = game.mixer.lock().unwrap();
            assert!(mixer.music_playing());
            assert_eq!(mixer.voc_playing(), busy || speech != 0);
            mixer.stop_xmi();
            let mut actual_pcm = [0.0; 256];
            let mut expected_pcm = [0.0; 256];
            mixer.fill(&mut actual_pcm);
            expected.fill(&mut expected_pcm);
            assert_eq!(actual_pcm, expected_pcm, "speech={speech}, busy={busy}");
        }
    }
}

#[test]
fn sound_toggle_uses_the_full_dword_and_preserves_other_modes() {
    for mode in [3_u32, 0x102, u32::MAX] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
        game.key('s').unwrap();
        assert_eq!(&game.flags[2..6], &mode.to_le_bytes());
    }
}

#[test]
fn standalone_speech_updates_shared_voice_state_and_missing_deadlines() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[6] = 2;
    game.clock.ticks = 1000;
    game.dialogue.line_deadline = 333;
    game.dialogue.mouth_deadline = 222;
    game.play_dialogue_sample("DOOR2.VOC");
    assert_ne!(game.dialogue.voc_started, 0);
    assert!(game.mixer.lock().unwrap().voc_playing());
    assert_eq!(
        (game.dialogue.line_deadline, game.dialogue.mouth_deadline),
        (333, 222)
    );
    game.play_dialogue_sample("missing-speech-sample.voc");
    assert_eq!(game.dialogue.voc_started, 0);
    assert!(!game.mixer.lock().unwrap().voc_playing());
    assert_eq!(
        (game.dialogue.line_deadline, game.dialogue.mouth_deadline),
        (1025, 25)
    );
    game.play_dialogue_sample("DOOR2.VOC");
    game.flags[6] = 0;
    game.play_dialogue_sample("missing-speech-sample.voc");
    assert!(
        game.dialogue.voc_started != 0,
        "disabled speech does not clear shared status"
    );
    assert!(!game.mixer.lock().unwrap().voc_playing());
    assert_eq!(
        (game.dialogue.line_deadline, game.dialogue.mouth_deadline),
        (1025, 25)
    );
}

#[test]
fn street_entry_records_the_original_companion_for_modal_pages() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1) else { return };
        game.actors.player_object_base = actor;
        game.actors.other_player_object_base = 0x24 - actor;
        game.flags[0x60] = 0;
        game.flags[0x99] = 0;
        locations::dispatch(&mut game, -1, -1).unwrap();
        let companion = game.actors.other_player_object_base + 2;
        assert_eq!(
            i32::from_le_bytes(game.flags[0xBC..0xC0].try_into().unwrap()),
            companion
        );
        assert!(game.scene.object_drawn(companion));
        game.start_modal_page_then(0, Continuation::None).unwrap();
        assert!(!game.scene.object_drawn(companion));
        game.finish_modal_page().unwrap();
        assert!(game.scene.object_drawn(companion));
    }
}

#[test]
fn scheduled_helper_reads_the_same_dword_written_by_room_logic() {
    let Some(mut game) = fixture(12) else { return };
    game.set_scheduled_scene(0xA1);
    game.flags[0xB4..0xB8].copy_from_slice(&0x9D_u32.to_le_bytes());
    game.start_scheduled_helper_scene().unwrap();
    assert_eq!(game.dialogue.item, 0x9D);
    assert_eq!(game.scheduled_scene(), 0x9D);
    game.flags[0xB3] = 0xA5;
    game.flags[0xB8] = 0x5A;
    game.set_scheduled_scene(0x1234_5678);
    assert_eq!(&game.flags[0xB4..0xB8], &[0x78, 0x56, 0x34, 0x12]);
    assert_eq!((game.flags[0xB3], game.flags[0xB8]), (0xA5, 0x5A));
}

#[test]
fn replacing_music_stops_the_previous_sequence_before_gating_or_loading() {
    let Some(mut game) = fixture(0) else { return };
    game.mixer.lock().unwrap().music_enabled = true;
    game.flags[2] = 2;
    game.play_location_music();
    assert!(game.mixer.lock().unwrap().music_playing());
    game.play_voc_named("DOOR2.VOC");
    assert!(game.mixer.lock().unwrap().voc_playing());

    game.flags[2] = 1;
    game.play_location_music();
    assert!(!game.mixer.lock().unwrap().music_playing());
    assert!(game.mixer.lock().unwrap().voc_playing());

    game.flags[2] = 2;
    game.play_location_music();
    assert!(game.mixer.lock().unwrap().music_playing());
    game.play_xmi_named("missing-music.xmi");
    assert!(!game.mixer.lock().unwrap().music_playing());
    assert!(game.mixer.lock().unwrap().voc_playing());
}

#[test]
fn final_bank_entry_uses_absolute_ten_and_strict_expiry() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x10] = 5;
    game.flags[0x9E] = 10;
    game.clock.ticks = 0;
    locations::dispatch(&mut game, -1, -1).unwrap();
    assert_eq!(game.room.deadlines[5], 10);
    game.clock.ticks = 10;
    locations::loc00::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 10);
    assert!(!game.flag(0x11));
    game.clock.ticks = 11;
    locations::loc00::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[5], 0);
    assert_eq!(game.dialogue.item, 6);
    assert_eq!(game.room.deadlines[3], 31);
}

#[test]
fn walking_into_office_releases_the_busy_timer_before_the_fade() {
    let Some(mut game) = fixture(9) else { return };
    game.walk_to(19, 2);
    assert!(game.actors.busy());
    game.clock.ticks = game.actors.walk_deadline;
    game.walk_timers().unwrap();
    assert_eq!(game.scene.location, 19);
    assert!(game.is_blocked());
    assert_eq!(game.actors.walk_deadline, 0);
    assert_eq!(game.actors.walk_destination, None);
    finish_room(&mut game);
    assert!(!game.actors.busy());

    // Polygon 191, keyed by its id rather than its position in the table: the
    // entry at position 191 is the neighboring blackboard.
    game.input.mouse_x = 150;
    game.input.mouse_y = 55;
    game.input.cursor = 6;
    assert_eq!(game.hit_test(), 7);
    game.left_click().unwrap();
    assert!(game.flag(0x59));
}

#[test]
fn companion_walk_in_clears_the_raw_deadline_and_busy_uses_that_deadline() {
    let Some(mut game) = fixture(9) else { return };
    game.actors.walk_deadline = 900;
    game.actors.walk_destination = None;
    assert!(
        game.actors.busy(),
        "0x17BC8 reads the deadline, not the destination"
    );
    game.actors.companion = game.actors.player_object_base + 0x14;
    game.walk_in();
    assert_eq!(game.actors.walk_deadline, 0);
    assert_eq!(game.actors.companion, 0);
    assert!(!game.actors.busy());
}

#[test]
fn dialogue_setup_preserves_sample_and_shared_voice_status_until_the_runner() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[6] = 1;
    game.play_voc_named("DOOR2.VOC");
    game.dialogue.voc_started = 1;
    game.start_item(2);
    assert!(game.mixer.lock().unwrap().voc_playing());
    assert_ne!(game.dialogue.voc_started, 0);
    game.clock.ticks = 100;
    game.advance_dialogue();
    assert_eq!(
        game.dialogue.line_cursor, 0,
        "the inherited voice is still playing"
    );
    assert_eq!(game.dialogue.line_deadline, 125);
    game.mixer.lock().unwrap().stop_voc();
    game.advance_dialogue();
    assert_eq!(game.dialogue.voc_started, 0);
    assert_eq!(game.dialogue.line_deadline, 106);
    game.clock.ticks = 107;
    game.advance_dialogue();
    assert_eq!(game.dialogue.line_cursor, 1);
}

#[test]
fn dialogue_line_width_reads_the_live_shared_attention_flag() {
    let Some(mut game) = fixture(0) else { return };
    game.start_item(2);
    game.flags[0xB2] = 1;
    game.clock.ticks = 100;
    game.advance_dialogue();
    assert_eq!(game.subtitles.channels[1].wrap, 0xE7);
    game.flags[0xB2] = 0;
    game.clock.ticks = game.dialogue.line_deadline + 1;
    game.advance_dialogue();
    assert_eq!(game.subtitles.channels[1].wrap, 0x12B);
}

#[test]
fn walk_and_bank_deadlines_use_signed_absolute_order() {
    let Some(mut game) = fixture(9) else { return };
    game.walk_to(19, 2);
    game.actors.walk_deadline = 0x7FFF_FFFF;
    game.clock.ticks = 0x8000_0000;
    game.walk_timers().unwrap();
    assert_eq!(game.scene.location, 9);
    assert!(!game.is_blocked());
    game.actors.walk_deadline = 0x8000_0001;
    game.clock.ticks = 0x7FFF_FFFF;
    game.walk_timers().unwrap();
    assert_eq!(game.scene.location, 19);
    assert!(game.is_blocked());
    assert_eq!(game.actors.walk_deadline, 0);

    let Some(mut bank) = fixture(0) else { return };
    bank.room.deadlines[5] = 0x7FFF_FFFF;
    bank.clock.ticks = 0x8000_0000;
    locations::loc00::frame(&mut bank).unwrap();
    assert_eq!(bank.room.deadlines[5], 0x7FFF_FFFF);
    bank.room.deadlines[5] = 0x8000_0001;
    bank.clock.ticks = 0x7FFF_FFFF;
    locations::loc00::frame(&mut bank).unwrap();
    assert_eq!(bank.room.deadlines[5], 0);
    assert_eq!(bank.dialogue.item, 6);
}

#[test]
fn expired_intro_primary_wait_bypasses_the_auxiliary_action() {
    let Some(mut game) = fixture(48) else { return };
    game.boot.intro.wait_kind = 0x6F;
    game.boot.intro.deadline = 100;
    game.boot.intro.easter_egg_deadline = 99;
    game.clock.ticks = 101;
    game.scene.show_object(0x24);
    assert!(game.scene.object_drawn(0x24));
    assert!(game.intro_wait_done());
    assert_eq!(game.boot.intro.easter_egg_deadline, 99);
    assert!(game.scene.object_drawn(0x24));

    game.boot.intro.deadline = 101; // Equality keeps the primary wait active.
    assert!(!game.intro_wait_done());
    assert_eq!(game.boot.intro.easter_egg_deadline, 0);
    assert!(!game.scene.object_drawn(0x24));
}

fn point_at(game: &mut Game, slot: i32) {
    for y in 0..200 {
        for x in 0..320 {
            game.input.mouse_x = x;
            game.input.mouse_y = y;
            if game.hit_test() == slot {
                return;
            }
        }
    }
    panic!("original hotspot {slot} has no hit");
}

#[test]
fn retrace_publishes_prepared_pixels_before_keyboard_and_next_cpu_update() {
    let Some(mut game) = fixture(45) else { return };
    let prepared = game.presentation.framebuffer.pixels;
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::World));
    game.clock.ticks = 2;
    game.queue_key('1');
    game.retrace().unwrap();
    assert_eq!(game.presentation.displayed_framebuffer.pixels, prepared);
    assert_eq!(game.account.atm_input, "/01");
    assert_ne!(
        game.presentation.framebuffer.pixels, prepared,
        "key affects the next picture"
    );
    let next = game.presentation.framebuffer.pixels;
    game.retrace().unwrap();
    assert_eq!(game.presentation.displayed_framebuffer.pixels, next);
    assert_eq!(
        game.presentation.framebuffer.pixels, next,
        "no intervening IRQ or input"
    );
}

#[test]
fn mouse_room_return_finishes_its_frame_before_reading_buffered_keys() {
    let Some(mut game) = fixture(0) else { return };
    game.input.cursor = 0x2B;
    game.actors.arrival_deadline = 0;
    point_at(&mut game, 4);
    game.input.set_mouse_button(1, true);
    game.retrace().unwrap();
    assert!(game.is_blocked());
    assert_eq!(game.scene.location, 45);
    assert_eq!(
        game.caller.stage,
        CallerStage::AfterMouse(LoopOwner::World, 1)
    );
    game.queue_key('1');
    game.input.set_mouse_button(1, false);
    game.clock.ticks = 150; // Welcome deadline expired while its caller waited.
    game.subtitles.channels[2].countdown = 500;
    finish_room(&mut game);
    assert_eq!(
        game.account.atm_input, "/0",
        "keyboard follows next publication"
    );
    assert_eq!(
        game.input.previous_buttons, 1,
        "no extra mouse poll on return"
    );
    assert_eq!(
        game.room.deadlines[2], 0,
        "0x18590 resumes after the mouse handler"
    );
    assert!(game.scene.object_drawn(0x61));
    assert_eq!(game.subtitles.channels[2].countdown, 350);
    assert_eq!(game.scene.frame[0x61], 0);
    let prepared = game.presentation.framebuffer.pixels;
    assert_ne!(prepared, game.presentation.displayed_framebuffer.pixels);
    game.retrace().unwrap();
    assert_eq!(game.presentation.displayed_framebuffer.pixels, prepared);
    assert_eq!(game.account.atm_input, "/01");
    assert_eq!(game.input.previous_buttons, 0);
    assert_eq!(game.subtitles.channels[2].countdown, 350);
}

#[test]
fn keyboard_room_return_drains_remaining_keys_before_world_mouse_poll() {
    let Some(mut game) = fixture(45) else { return };
    game.queue_key('\u{1b}');
    game.queue_inventory();
    game.retrace().unwrap();
    assert!(game.is_blocked());
    assert_eq!(game.scene.location, 0);
    assert_eq!(game.caller.stage, CallerStage::Keyboard(LoopOwner::World));
    game.input.set_mouse_button(2, true);
    finish_room(&mut game);
    assert!(
        game.items.modal.is_some(),
        "F4 resumes the suspended key drain"
    );
    assert_eq!(game.input.cursor, 7, "the right press belongs to inventory");
    assert_eq!(
        game.caller.stage,
        CallerStage::Publish(LoopOwner::Inventory)
    );
    assert_ne!(
        game.presentation.framebuffer.pixels,
        game.presentation.displayed_framebuffer.pixels
    );
}

#[test]
fn walk_return_runs_arrival_swap_and_room_tail_without_new_animation() {
    let Some(mut game) = fixture(1) else { return };
    game.walk_to(4, 2);
    game.clock.ticks = game.actors.walk_deadline;
    game.retrace().unwrap();
    assert!(game.is_blocked());
    assert_eq!(game.scene.location, 4);
    assert_eq!(game.caller.stage, CallerStage::Compose(LoopOwner::World));
    let idle_step = game.actors.idle_step;
    game.clock.ticks = 100;
    game.actors.arrival_deadline = 99;
    game.actors.actor_swap_deadline = 99;
    game.actors.swap_actor = 6;
    game.actors.idle_deadline = 99;
    finish_room(&mut game);
    assert_eq!(
        (
            game.actors.arrival_deadline,
            game.actors.actor_swap_deadline
        ),
        (0, 0)
    );
    assert_eq!(
        game.actors.idle_deadline, 130,
        "swap rearms before the idle check"
    );
    assert_eq!(game.actors.idle_step, idle_step);
    assert_eq!(
        game.dialogue.item, 15,
        "destination room frame runs before compose"
    );
    assert_eq!(game.room.deadlines[1], 0);
    assert_eq!(game.scene.last_animation_tick, 100);
    assert_eq!(
        game.scene.frame[0x52], 0,
        "no second animation pass after entry"
    );
}

#[test]
fn opening_escape_keeps_following_keys_in_the_dialogue_drain() {
    let Some(mut game) = fixture(0) else { return };
    game.clock.ticks = 10;
    game.start_opening();
    game.run_cpu().unwrap();
    let dialogue = game.presentation.framebuffer.pixels;
    game.queue_key('\u{1b}');
    game.queue_key('q');
    game.retrace().unwrap();
    assert_eq!(game.presentation.displayed_framebuffer.pixels, dialogue);
    assert_eq!(game.boot.opening, 2);
    assert!(
        game.account.name.is_empty(),
        "q was consumed by the dialogue keyboard loop"
    );
    assert_ne!(game.presentation.framebuffer.pixels, dialogue);
    point_at(&mut game, 3);
    game.input.set_mouse_button(1, true);
    game.retrace().unwrap();
    assert_eq!(game.boot.opening, 3);
    assert_eq!(game.dialogue.item, 1);
    assert_eq!(
        game.dialogue.line_cursor, 1,
        "nested dialogue runs before its first wait"
    );
    assert_eq!(game.room.bank_scenery_deadline, game.clock.ticks + 80);
}

#[test]
fn world_escape_ends_dialogue_before_the_pending_lion_timer_runs() {
    let Some(mut game) = fixture(15) else { return };
    assert_eq!(crate::dialogue::read_cstr(&game.data.exe, 0x9995C), "");
    // `0x18154..0x181A4`: locked world dialogue, empty sample, teardown.
    let code = game.data.exe.va_slice(0x18154, 85).unwrap();
    assert_eq!(&code[..7], &[0x80, 0x3D, 0xE1, 0x8E, 0x06, 0, 0]);
    assert_eq!(&code[13..18], &[0xBA, 0x5C, 0x99, 0x04, 0]);
    game.flags[0x10] = 1;
    game.room.deadlines[2] = 0;
    game.clock.ticks = 100;
    game.room.deadlines[3] = 90;
    game.start_item(0x2B);
    game.play_voc_named("DOOR2.VOC");
    assert!(game.mixer.lock().unwrap().voc_playing());
    game.key('\u{1b}').unwrap();
    assert_eq!(
        (
            game.flags[0x11],
            game.dialogue.item,
            game.dialogue.line_cursor
        ),
        (0, 0, 0)
    );
    assert!(!game.mixer.lock().unwrap().voc_playing());
    assert_eq!(
        game.room.deadlines[3], 90,
        "teardown does not recursively dispatch the room"
    );
    game.frame_step().unwrap();
    assert_eq!((game.room.deadlines[3], game.room.deadlines[1]), (0, 150));
    assert!(game.scene.object_drawn(0x51));
    game.clock.ticks = 150;
    game.frame_step().unwrap();
    assert_eq!(
        game.scene.location, 15,
        "the timer expires strictly after its deadline"
    );
    game.clock.ticks = 151;
    game.frame_step().unwrap();
    assert_eq!(game.scene.location, 14);
    assert!(game.is_blocked());
}

#[test]
fn unlocked_world_escape_preserves_the_running_sample() {
    let Some(mut game) = fixture(14) else { return };
    game.play_voc_named("DOOR2.VOC");
    game.key('\u{1b}').unwrap();
    assert!(game.mixer.lock().unwrap().voc_playing());
    assert_eq!(game.scene.location, 14);
    assert_eq!(game.flags[0x11], 0);
}

#[test]
fn forced_sample_gate_reads_the_full_sound_mode() {
    let Some(mut game) = fixture(14) else { return };
    game.flags[2..6].copy_from_slice(&0x100_u32.to_le_bytes());
    game.play_sample("DOOR2.VOC");
    assert!(game.mixer.lock().unwrap().voc_playing());
    game.flags[2..6].copy_from_slice(&0_u32.to_le_bytes());
    game.play_sample("DOOR2.VOC");
    assert!(!game.mixer.lock().unwrap().voc_playing());
}

#[test]
fn chapter_entry_waits_for_both_room_ramps_and_the_extra_palette_ramp() {
    let Some(mut game) = fixture(14) else { return };
    game.clock.ticks = 100;
    game.start_chapter_transition(2, 14).unwrap();
    assert_eq!(
        (game.scene.location, game.input.cursor, game.flags[0x10]),
        (48, 0x54, 2)
    );
    assert!(game.items.cursors[0x54] != 0);
    for edge in 0..201 {
        assert!(game.is_blocked(), "entry returned before edge{edge}");
        game.retrace().unwrap();
    }
    assert!(!game.is_blocked());
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::Chapter));
    let state = &game.modals.chapter.as_ref().unwrap().animation;
    assert_eq!((state.case, state.object, state.threshold), (0, 4, 13));
    assert!(game.scene.object_drawn(4));
    assert!(game.scene.object_drawn(28));
    assert!(!game.scene.object_drawn(0));
}

#[test]
fn chapter_escape_publishes_blank_card_before_fading_and_never_polls_card_keys() {
    let Some(mut game) = fixture(14) else { return };
    game.clock.ticks = 100;
    game.start_chapter_transition(2, 14).unwrap();
    for _ in 0..201 {
        game.retrace().unwrap();
    }
    game.queue_key('\u{1b}');
    game.queue_key('s');
    game.retrace().unwrap();
    assert_eq!(
        game.caller.stage,
        CallerStage::Publish(LoopOwner::ChapterCardPrelude)
    );
    assert!(
        !game.is_blocked(),
        "card first composes before its publication wait"
    );
    assert_eq!(game.input.keyboard.len(), 1);
    let prelude = game.presentation.framebuffer.pixels;
    game.retrace().unwrap();
    assert_eq!(game.presentation.displayed_framebuffer.pixels, prelude);
    assert!(game.is_blocked());
    for _ in 0..68 {
        game.retrace().unwrap();
    }
    assert_eq!(
        game.caller.stage,
        CallerStage::Publish(LoopOwner::ChapterCard)
    );
    assert_eq!(game.input.keyboard.len(), 1);
    assert_eq!(game.flags[2], 0);
    assert!(game.scene.object_drawn(0x46));
    let clock = game
        .modals
        .chapter
        .as_ref()
        .unwrap()
        .card
        .as_ref()
        .unwrap()
        .deadline;
    game.clock.ticks = clock.wrapping_add(1);
    game.retrace().unwrap();
    assert_eq!(
        game.input.keyboard.len(),
        1,
        "the card never services keyboard input"
    );
    assert_eq!(game.flags[2], 0);
    assert_eq!(
        game.modals
            .chapter
            .as_ref()
            .unwrap()
            .card
            .as_ref()
            .unwrap()
            .phase,
        1
    );
}

#[test]
fn all_four_chapter_animations_cards_and_return_fades_finish_through_the_game() {
    for chapter in 2..=5 {
        let Some(mut game) = fixture(14) else { return };
        game.clock.ticks = 100;
        game.start_chapter_transition(chapter, 14).unwrap();
        let mut saw_card = false;
        let mut completed = false;
        for edge in 0..6000 {
            // Explicit test clock: one game tick per four VGA edges.
            // This exercises state flow, not measured wall time.
            if edge % 4 == 0 {
                game.clock.ticks = game.clock.ticks.wrapping_add(1);
            }
            game.retrace().unwrap();
            if let Some(call) = &game.modals.chapter {
                saw_card |= call.card.is_some();
            } else {
                completed = true;
                break;
            }
        }
        assert!(saw_card, "chapter{chapter} did not reach its card");
        assert!(completed, "chapter{chapter} did not return");
        assert_eq!(game.scene.location, 14);
        assert_eq!(game.flags[0x10], u8::try_from(chapter).unwrap());
        assert!(game.items.cursors[0x54] == 0);
        assert_eq!(game.input.cursor, 0);
        assert!(!game.is_blocked());
    }
}

#[test]
fn pin_slip_click_publishes_its_last_form_frame_before_boot_continues() {
    let Some(mut game) = fixture(0) else { return };
    game.boot.opening = 3;
    game.caller.stage = CallerStage::LoopHead;
    game.run_cpu().unwrap();
    assert_eq!(game.boot.opening, 4);
    point_at(&mut game, 9);
    game.input.set_mouse_button(1, true);
    game.retrace().unwrap();
    assert!(game.boot.opening_exit);
    assert!(!game.is_blocked(), "0x1A9F6 first completes the form frame");
    let last_form = game.presentation.framebuffer.pixels;
    game.retrace().unwrap();
    assert_eq!(game.presentation.displayed_framebuffer.pixels, last_form);
    assert!(game.is_blocked(), "next loop head returns to boot");
    assert_eq!(game.boot.opening, 0);
}

#[test]
fn intro_checks_strict_expiration_before_keys_and_frame_preparation() {
    let Some(mut game) = fixture(48) else { return };
    game.boot.phase = Phase::Intro;
    game.boot.skip_manual_check = true;
    game.boot.after_select = 0;
    game.boot.intro.case = 13;
    game.boot.intro.wait_kind = 0x63;
    game.boot.intro.deadline = 10;
    game.clock.ticks = 10;
    game.presentation.framebuffer.clear(7);
    game.caller.stage = CallerStage::Publish(LoopOwner::Intro);
    game.queue_key('\u{1b}');
    game.retrace().unwrap();
    assert!(
        game.presentation
            .displayed_framebuffer
            .pixels
            .iter()
            .all(|&pixel| pixel == 7)
    );
    assert_eq!(
        game.boot.intro.case, 13,
        "deadline equality does not advance case"
    );
    assert_eq!(
        game.scene.location, 0,
        "Escape runs before another intro frame"
    );
    assert!(game.is_blocked());

    let Some(mut chained) = fixture(48) else {
        return;
    };
    chained.boot.phase = Phase::Intro;
    chained.boot.intro.wait_kind = 0x63;
    chained.boot.intro.deadline = 10;
    chained.presentation.displayed_framebuffer.clear(42);
    intro::run_case(&mut chained, 14).unwrap();
    chained.queue_key('\u{1b}');
    chained.clock.ticks = 20;
    for _ in 0..68 {
        chained.retrace().unwrap();
    }
    assert_eq!(chained.boot.intro.case, 16);
    assert!(
        chained.is_blocked(),
        "expired case chain begins the second fade"
    );
    assert_eq!(
        chained.input.keyboard.len(),
        1,
        "case dispatch precedes Escape"
    );
    assert!(
        chained
            .presentation
            .displayed_framebuffer
            .pixels
            .iter()
            .all(|&pixel| pixel == 42)
    );
}

#[test]
fn manual_check_owns_its_counter_and_publishes_before_returning_to_boot() {
    let Some(mut game) = fixture(0) else { return };
    game.boot.skip_manual_check = false;
    game.clock.ticks = 100;
    game.enter_select().unwrap();
    game.clock.ticks = 150;
    game.queue_key('q');
    finish_room(&mut game);
    assert_eq!(game.subtitles.channels[1].countdown, 0x4650 - 50);
    assert_eq!(game.subtitles.channels[2].countdown, 0x4650 - 50);
    let frames = game.scene.frame;
    let animation_tick = game.scene.last_animation_tick;
    let index = usize::try_from(game.boot.select_number).unwrap() * 8 + game.boot.select_prompt;
    let answer = game.data.content.answers[index];
    point_at(&mut game, answer);
    game.input.set_mouse_button(1, true);
    game.clock.ticks = 152;
    game.retrace().unwrap();
    assert_eq!(game.boot.phase, Phase::CursorSelect);
    assert!(!game.is_blocked());
    assert_eq!(game.boot.manual_result, Some(true));
    assert_eq!(
        game.scene.frame, frames,
        "manual check does not call 0x18590"
    );
    assert_eq!(game.scene.last_animation_tick, animation_tick);
    assert_eq!(
        game.input.keyboard.len(),
        1,
        "manual check has no keyboard drain"
    );
    let final_question = game.presentation.framebuffer.pixels;
    game.retrace().unwrap();
    assert_eq!(
        game.presentation.displayed_framebuffer.pixels,
        final_question
    );
    assert_eq!(game.scene.location, 0);
    assert!(game.is_blocked(), "bank entry follows the last publication");
}

#[test]
fn opaque_cursor_pixels_cover_subtitle_glyphs() {
    let Some(mut game) = fixture(0) else { return };
    game.input.cursor = 2;
    game.input.mouse_x = 100;
    game.input.mouse_y = 80;
    let cursor = game.scene.overlay.cursors[2];
    let image = game
        .data
        .circus_image(usize::try_from(cursor.bms).unwrap() - 1)
        .unwrap();
    let mut opaque = Vec::new();
    for x in 0..image.header.width {
        for y in 0..image.header.height {
            let color = image.pixel(x, y);
            if color != 0 {
                let offset = Framebuffer::ofs(
                    game.input.mouse_x - i32::from(cursor.hot_x) + i32::from(x),
                    game.input.mouse_y - i32::from(cursor.hot_y) + i32::from(y),
                )
                .unwrap();
                opaque.push((offset, color));
            }
        }
    }
    let (overlap, cursor_color) = opaque[0];
    let glyph = (0..game.subtitles.fonts[0].font.run_width(b'w'))
        .find_map(|x| {
            (0..game.subtitles.fonts[0].font.height).find_map(|y| {
                game.subtitles.fonts[0]
                    .font
                    .glyph_pixel(b'w', u8::try_from((x) & 0xff).unwrap(), y)
                    .then_some((x, i32::from(y)))
            })
        })
        .expect("original w glyph has a visible pixel");
    let channel = &mut game.subtitles.channels[0];
    channel.text = "w".into();
    channel.countdown = 100;
    channel.x = i32::try_from(overlap / crate::video::HEIGHT).unwrap() - glyph.0;
    channel.y = i32::try_from(overlap % crate::video::HEIGHT).unwrap() - glyph.1;
    channel.wrap = 319;
    channel.centered = 0;
    channel.color = if cursor_color == 127 { 126 } else { 127 };
    channel.cardinal_outline = -1;
    channel.diagonal_outline = -1;
    let text_color = channel.color;
    game.compose_scene();
    game.compose_channels();
    assert_eq!(
        u32::from(game.presentation.framebuffer.pixels[overlap]),
        text_color,
        "visible overlapping glyph"
    );
    game.compose().unwrap();
    for (offset, color) in opaque {
        assert_eq!(
            game.presentation.framebuffer.pixels[offset], color,
            "0x11F62 text precedes 0x11D04 cursor"
        );
    }
}

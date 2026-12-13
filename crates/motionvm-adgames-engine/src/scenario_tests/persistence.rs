//! Saving and restoring the live game state; entering the room afterwards and
//! the disk itself are the front door's.

use crate::audio::Mixer;
use crate::data::GameData;
use crate::persistence::{self, ReadFailure};
use crate::save::{self, Block, SaveImage};
use crate::{Error, Game};
use motionvm_adgames_formats::font::Font;
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let data = GameData::load(&motionvm_adgames_testutil::game_data()?).unwrap();
    Some(Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 0, true).unwrap())
}

/// Every slot saved under `MOTIONVM_SAVES`, in slot order.
fn saves() -> Vec<Vec<u8>> {
    let Some(dir) = motionvm_adgames_testutil::saves() else {
        return Vec::new();
    };
    (0..10)
        .filter_map(|n| std::fs::read(dir.join(format!("CRAZY{n}.SAV"))).ok())
        .collect()
}

#[test]
fn every_saved_slot_hydrates_and_snapshots_byte_exactly() {
    let Some(root) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    for bytes in saves() {
        let Some(mut game) = fixture() else { return };
        let mut menu_cursor = 84;
        let mut reloaded = Vec::new();
        let report = persistence::restore(&mut game, &bytes, &mut menu_cursor, |slot, target| {
            let name: String = target
                .filename
                .iter()
                .take_while(|&&byte| byte != 0)
                .map(|&byte| char::from(byte))
                .collect();
            target.font =
                Font::parse(&std::fs::read(root.join(name.to_ascii_uppercase())).unwrap())?;
            reloaded.push(slot);
            Ok(())
        })
        .unwrap();
        assert!(report.complete);
        assert!(report.failed_read.is_none());
        assert!(report.font_failures.is_empty());
        assert_eq!(reloaded, [0, 1, 2, 3]);
        assert_eq!(game.input.cursor, menu_cursor);
        assert_eq!(
            persistence::snapshot(&game, menu_cursor).unwrap().body(),
            bytes
        );
        assert_eq!(game.subtitles.fonts[3].font.height, 9);
        let pin = Block::Flags.range().start + 0x23A;
        assert_eq!(game.account.pin, &bytes[pin..pin + 4]);
    }
}

#[test]
fn every_block_boundary_retains_available_bytes_even_when_fread_returns_zero_items() {
    let Some(mut game) = fixture() else { return };
    game.scene.frame.fill(17);
    let source: Vec<_> = (0..save::BODY_LEN)
        .map(|index| u8::try_from((index * 37 + 11) & 0xff).unwrap())
        .collect();
    let mut cuts = vec![0, 1, 2, 3, 4];
    for block in save::BLOCKS {
        let range = block.range();
        cuts.extend([
            range.start,
            range.start + 1,
            range.start + range.len() / 2,
            range.end - 1,
            range.end,
        ]);
    }
    for slot in 0..4 {
        cuts.push(Block::Fonts.range().start + slot * 80 + 3);
    }
    cuts.sort_unstable();
    cuts.dedup();
    for cut in cuts {
        let before = persistence::snapshot(&game, -1).unwrap();
        let mut expected = before.into_bytes();
        expected[..cut].copy_from_slice(&source[..cut]);
        let mut menu_cursor = -1;
        let report =
            persistence::restore(&mut game, &source[..cut], &mut menu_cursor, |_, _| Ok(()))
                .unwrap();
        assert_eq!(report.complete, cut == save::BODY_LEN, "cut {cut:#x}");
        assert_eq!(
            persistence::snapshot(&game, -1).unwrap().body(),
            expected,
            "cut {cut:#x}"
        );
        assert_eq!(menu_cursor, -1);
        assert!(game.scene.frame.iter().all(|frame| *frame == 17));
    }
}

#[test]
fn signed_menu_cursor_selects_read_destination_and_only_full_read_updates_active_cursor() {
    let Some(mut game) = fixture() else { return };
    for saved in [-1, i32::MIN, 0, 0x1234_5678] {
        for count in 0..=4 {
            game.input.cursor = 0x2345_6789;
            let mut menu_cursor = saved;
            let source = i32::MIN.to_le_bytes();
            let mut expected = if saved >= 0 { saved } else { game.input.cursor }.to_le_bytes();
            expected[..count].copy_from_slice(&source[..count]);
            let expected = i32::from_le_bytes(expected);
            let report =
                persistence::restore(&mut game, &source[..count], &mut menu_cursor, |_, _| {
                    panic!("no font read")
                })
                .unwrap();
            assert!(!report.complete);
            if saved >= 0 {
                assert_eq!(menu_cursor, expected);
                assert_eq!(
                    game.input.cursor,
                    if count == 4 { expected } else { 0x2345_6789 }
                );
            } else {
                assert_eq!(menu_cursor, saved);
                assert_eq!(game.input.cursor, expected);
            }
        }
    }
    game.input.cursor = i32::MIN;
    assert_eq!(persistence::snapshot(&game, -1).unwrap().cursor(), i32::MIN);
    assert_eq!(
        persistence::snapshot(&game, 0x7FFF_FFFF).unwrap().cursor(),
        i32::MAX
    );
}

#[test]
fn font_headers_reload_in_order_only_after_complete_nonempty_reads_and_failure_is_nonfatal() {
    let Some(mut game) = fixture() else { return };
    let mut source = persistence::snapshot(&game, -1).unwrap();
    let mut empty = [0xEE; 80];
    empty[0] = 0;
    source.set_font_name(1, &empty).unwrap();
    let mut calls = Vec::new();
    let report = persistence::restore(&mut game, source.body(), &mut -1, |slot, font| {
        calls.push(slot);
        font.font.field_a = 0x1234;
        if slot == 2 {
            return Err(Error::format("intentional source font reload failure"));
        }
        Ok(())
    })
    .unwrap();
    assert!(report.complete);
    assert_eq!(calls, [0, 2, 3]);
    assert_eq!(report.font_failures.len(), 1);
    assert_eq!(report.font_failures[0].slot, 2);
    assert_eq!(
        game.subtitles.fonts[2].font.field_a, 0x1234,
        "callback's partial mutations survive error"
    );
    assert_eq!(game.subtitles.fonts[1].filename, empty);
    assert_eq!(
        game.subtitles.fonts[1].font.field_a, 3,
        "empty name preserves existing glyph memory"
    );
    let Some(mut game) = fixture() else { return };
    let old_slot2 = game.subtitles.fonts[2].font.glyphs.clone();
    calls.clear();
    let cut = Block::Fonts.range().start + 2 * 80 + 7;
    let report = persistence::restore(&mut game, &source.body()[..cut], &mut -1, |slot, _| {
        calls.push(slot);
        Ok(())
    })
    .unwrap();
    assert_eq!(calls, [0]);
    assert_eq!(
        report.failed_read,
        Some(ReadFailure {
            block: Block::Fonts,
            font_slot: Some(2),
            bytes_read: 7,
            expected: 80
        })
    );
    assert_eq!(game.subtitles.fonts[2].font.glyphs, old_slot2);
}

#[test]
fn aliases_export_their_full_width_without_overwriting_opaque_tails_or_pin_padding() {
    let Some(mut game) = fixture() else { return };
    game.flags.fill(0xD5);
    game.dialogue.voc_started = 0xFEDC_BA98;
    game.dialogue.item = u32::MAX;
    game.dialogue.line_cursor = usize::try_from(u32::MAX).unwrap();
    game.dialogue.current_voc = 0x8000_0001;
    game.actors.swap_actor = -123;
    game.room.scheduled_scene_deadline = 0x1234_5678;
    game.account.name = "hü".into();
    game.actors.player_object_base = -17;
    game.actors.other_player_object_base = i32::MIN;
    game.account.pin = *b"9876";
    game.account.money = -55;
    game.account.money_pending = i32::MAX;
    for (index, item) in game.items.cursors.iter_mut().enumerate() {
        *item = u8::try_from((index + 137) & 0xff).unwrap();
    }
    let image = persistence::snapshot(&game, -1).unwrap();
    for (offset, value) in [
        (0x0A, 0xFEDC_BA98),
        (0x12, u32::MAX),
        (0x16, u32::MAX),
        (0x1A, 0x8000_0001),
        (0x1E, crate::num::unsigned_dword(-123i32)),
        (0xAE, 0x1234_5678),
        (0x232, crate::num::unsigned_dword(-17i32)),
        (0x236, 0x8000_0000),
        (0x240, crate::num::unsigned_dword(-55i32)),
        (0x244, u32::try_from(i32::MAX).unwrap()),
    ] {
        assert_eq!(image.read_u32(Block::Flags, offset).unwrap(), value);
    }
    assert_eq!(&image.flags()[0x1E2..0x1E6], &[b'h', 0x81, 0, 0xD5]);
    assert_eq!(
        &image.flags()[0x23A..0x240],
        &[b'9', b'8', b'7', b'6', 0xD5, 0xD5]
    );
    assert_eq!(image.block(Block::Items), game.items.cursors);
    let Some(mut loaded) = fixture() else { return };
    let report = persistence::restore(&mut loaded, image.body(), &mut -1, |_, _| Ok(())).unwrap();
    assert!(report.complete);
    assert_eq!(loaded.account.name, "hü");
    assert_eq!(loaded.dialogue.voc_started, 0xFEDC_BA98);
    assert_eq!(
        loaded.dialogue.line_cursor,
        usize::try_from(u32::MAX).unwrap()
    );
    assert_eq!(loaded.account.money, -55);
    assert_eq!(persistence::snapshot(&loaded, -1).unwrap(), image);
}

#[test]
fn restoration_preserves_unsaved_runtime_clocks_frames_timers_input_and_playback() {
    let Some(mut game) = fixture() else { return };
    let Some(original) = saves().into_iter().next() else {
        return;
    };
    game.clock.ticks = 0xAABB_CCDD;
    game.scene.frame.fill(0xABCD);
    game.scene.last_animation_tick = 77;
    game.room.deadlines = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    game.actors.walk_deadline = 0x1234;
    game.room.blink_phase = 7;
    game.account.atm_input = "13579".into();
    game.dialogue.line_deadline = 88;
    game.dialogue.mouth_deadline = 99;
    game.dialogue.line_count = 101;
    game.play_sample("SP1.VOC");
    let was_playing = game.mixer.lock().unwrap().voc_playing();
    assert!(was_playing, "original sample is active before restoration");
    let report = persistence::restore(&mut game, &original, &mut -1, |_, _| Ok(())).unwrap();
    assert!(report.complete);
    assert_eq!(game.clock.ticks, 0xAABB_CCDD);
    assert!(game.scene.frame.iter().all(|&frame| frame == 0xABCD));
    assert_eq!(game.scene.last_animation_tick, 77);
    assert_eq!(game.room.deadlines, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(game.actors.walk_deadline, 0x1234);
    assert_eq!(game.room.blink_phase, 7);
    assert_eq!(game.account.atm_input, "13579");
    assert_eq!(
        (
            game.dialogue.line_deadline,
            game.dialogue.mouth_deadline,
            game.dialogue.line_count
        ),
        (88, 99, 101)
    );
    assert_eq!(game.mixer.lock().unwrap().voc_playing(), was_playing);
    assert_eq!(
        game.room.scheduled_scene_deadline, 827,
        "saved absolute deadline is not rebased"
    );
}

#[test]
fn channel_raw_buffers_dwords_font_headers_and_fiftieth_walk_row_round_trip() {
    let Some(mut game) = fixture() else { return };
    let mut image = persistence::snapshot(&game, -1).unwrap();
    let mut channel = image.channel(3).unwrap();
    channel.text.fill(0xE1);
    channel.text[0] = 0x81;
    channel.text[1] = 0;
    channel.color = u32::MAX;
    channel.parameter = i32::MIN;
    channel.outline = -1;
    channel.font = -1;
    channel.seed = 0x8000_0000;
    channel.countdown = 99;
    channel.x = -123;
    channel.y = 456;
    channel.wrap = -33;
    channel.centered = -7;
    image.set_channel(3, &channel).unwrap();
    let mut walk = image.walk(49).unwrap();
    walk.reserved = 0xDE;
    walk.current_actor = -3;
    walk.current_x = i32::MIN;
    image.set_walk(49, walk).unwrap();
    let mut font = [0xE3; 80];
    font[0] = 0;
    image.set_font_name(3, &font).unwrap();
    let report = persistence::restore(&mut game, image.body(), &mut -1, |_, _| Ok(())).unwrap();
    assert!(report.complete);
    assert_eq!(game.subtitles.channels[3].text, "ü");
    assert_eq!(game.subtitles.channels[3].raw_text, channel.text);
    assert_eq!(
        game.subtitles.channels[3].countdown, 99,
        "hydration must not call set_text and rearm its seed"
    );
    assert_eq!(game.subtitles.channels[3].font_slot, u32::MAX);
    assert_eq!(game.actors.walk[49].reserved, 0xDE);
    assert_eq!(game.actors.walk[49].cur_actor, -3);
    assert_eq!(game.subtitles.fonts[3].filename, font);
    assert_eq!(persistence::snapshot(&game, -1).unwrap(), image);
}

#[test]
fn trailing_file_bytes_are_not_copied_into_live_state() {
    let Some(mut game) = fixture() else { return };
    let Some(original) = saves().into_iter().next() else {
        return;
    };
    let mut source = original.clone();
    source.extend_from_slice(b"ignored bytes after the body");
    assert!(
        persistence::restore(&mut game, &source, &mut -1, |_, _| Ok(()))
            .unwrap()
            .complete
    );
    assert_eq!(persistence::snapshot(&game, -1).unwrap().body(), original);
}

#[test]
fn invalid_live_shapes_or_unrepresentable_aliases_fail_before_any_import_mutation() {
    let Some(mut game) = fixture() else { return };
    game.account.name = "🙂".into();
    assert!(persistence::snapshot(&game, -1).is_err());
    let original_cursor = game.input.cursor;
    assert!(persistence::restore(&mut game, &[1, 2, 3, 4], &mut -1, |_, _| Ok(())).is_err());
    assert_eq!(game.input.cursor, original_cursor);
    game.account.name = "a".repeat(81);
    assert!(persistence::snapshot(&game, -1).is_err());
    game.account.name.clear();
    game.actors.walk.pop();
    assert!(persistence::snapshot(&game, -1).is_err());
}

#[test]
fn partial_flags_read_updates_torn_aliases_and_leaves_later_live_aliases() {
    let Some(mut game) = fixture() else { return };
    game.account.money = 0x1122_3344;
    game.account.money_pending = 0x5566_7788;
    let mut image = persistence::snapshot(&game, -1).unwrap();
    image.write_i32(Block::Flags, 0x240, 0x0102_0304).unwrap();
    image.write_i32(Block::Flags, 0x244, 0x090A_0B0C).unwrap();
    let cut = Block::Flags.range().start + 0x242;
    let report =
        persistence::restore(&mut game, &image.body()[..cut], &mut -1, |_, _| Ok(())).unwrap();
    assert!(!report.complete);
    assert_eq!(game.account.money, 0x1122_0304);
    assert_eq!(game.account.money_pending, 0x5566_7788);
    assert_eq!(&game.flags[0x240..0x244], &0x1122_0304i32.to_le_bytes());
}

#[test]
fn imported_unterminated_name_region_can_be_preserved_without_fabricating_a_nul() {
    let Some(mut game) = fixture() else { return };
    let mut image = persistence::snapshot(&game, -1).unwrap();
    image.flags_mut()[0x1E2..0x232].fill(0x81);
    assert!(
        persistence::restore(&mut game, image.body(), &mut -1, |_, _| Ok(()))
            .unwrap()
            .complete
    );
    assert_eq!(game.account.name.chars().count(), 80);
    assert_eq!(persistence::snapshot(&game, -1).unwrap(), image);
    let codec = SaveImage::decode(image.body()).unwrap();
    assert_eq!(codec.flags()[0x231], 0x81);
}

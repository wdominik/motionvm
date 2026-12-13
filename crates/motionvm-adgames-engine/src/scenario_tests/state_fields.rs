//! The text, font and walk storage a save keeps, byte for byte.

use crate::Game;
use crate::data::GameData;
use crate::game::SubtitleChannel;
use crate::overlay::{WALK_BASE, WALK_STRIDE, load_walk};
use motionvm_adgames_testutil::game_data;

#[test]
fn text_copy_stops_at_nul_and_retains_old_tail_and_full_color() {
    let mut channel = SubtitleChannel {
        seed: 72,
        color: 0x1234_56E0,
        ..SubtitleChannel::default()
    };
    channel.set_text("aöcd");
    assert_eq!(&channel.raw_text[..5], &[b'a', 0x94, b'c', b'd', 0]);
    channel.set_text("x\0ignored");
    assert_eq!(channel.text, "x");
    assert_eq!(&channel.raw_text[..5], &[b'x', 0, b'c', b'd', 0]);
    assert_eq!(channel.countdown, 72);
    channel.countdown = 0;
    channel.set_text("");
    assert_eq!(&channel.raw_text[..5], &[0, 0, b'c', b'd', 0]);
    assert_eq!(channel.countdown, 72, "empty copy also reloads the seed");
    assert_eq!(channel.color, 0x1234_56E0, "color is a DWORD");
}

#[test]
fn engine_can_move_between_host_threads_without_a_window_or_audio_device() {
    fn assert_send<T: Send>() {}
    assert_send::<Game>();
}

#[test]
fn all_four_fonts_and_fifty_walk_rows_retain_the_original_bytes() {
    let Some(root) = game_data() else { return };
    let data = GameData::load(&root).unwrap();
    assert_eq!(
        data.fonts.each_ref().map(|font| font.height),
        [11, 11, 11, 9]
    );
    for font in &data.fonts[1..3] {
        assert_eq!(font.widths, data.fonts[0].widths);
        assert_eq!(font.glyphs, data.fonts[0].glyphs);
    }
    assert_ne!(data.fonts[3].glyphs, data.fonts[0].glyphs);
    let walk = load_walk(&data.exe).unwrap();
    assert_eq!(walk.len(), 50);
    for (index, row) in walk.iter().enumerate() {
        let offset = u32::try_from(index * WALK_STRIDE).unwrap();
        let raw = data.exe.va_slice(WALK_BASE + offset, WALK_STRIDE).unwrap();
        assert_eq!(row.selector, raw[0]);
        assert_eq!(row.reserved, raw[1]);
        for (field, bytes) in [row.actor, row.x, row.y, row.cur_actor, row.cur_x, row.cur_y]
            .into_iter()
            .zip(raw[2..].as_chunks::<4>().0)
        {
            assert_eq!(&field.to_le_bytes(), bytes);
        }
    }
}

#[test]
fn room_entry_compares_item_bytes_to_one_instead_of_coercing_them_to_booleans() {
    use crate::audio::Mixer;
    use crate::locations;
    use std::sync::{Arc, Mutex};

    let Some(root) = game_data() else { return };
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 9, true).unwrap();
    game.flags[2..10].fill(0);
    game.flags[0x10] = 1;
    game.clock.ticks = 1000;
    for raw in [0, 1, 2, 255] {
        // 1F849..1F861: DL is chapter1 when compared with item26.
        game.scene.location = 9;
        game.flags[0x5F] = 2;
        game.items.cursors[0x26] = raw;
        game.room.deadlines[3] = 0;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.room.deadlines[3], if raw == 1 { 1020 } else { 0 });
        for room in [10, 23] {
            // 206C3 and 2C60F compare byte D[69816] with literal1.
            game.scene.location = room;
            game.items.cursors[0x2A] = raw;
            game.subtitles.channel_clear(0);
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(
                !game.subtitles.channels[0].text.is_empty(),
                raw == 1,
                "room {room}, byte {raw}"
            );
        }
    }
}

#[test]
fn initial_channels_and_pickup_item_bounds_match_the_saved_fields() {
    use crate::audio::Mixer;
    use std::sync::{Arc, Mutex};

    let Some(root) = game_data() else { return };
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 0, true).unwrap();
    // 13BB5..13BF7 iterates all four channel records, not only channel0.
    for channel in &game.subtitles.channels {
        assert_eq!(
            (
                channel.color,
                channel.cardinal_outline,
                channel.diagonal_outline
            ),
            (13, 9, 1)
        );
        assert_eq!((channel.seed, channel.countdown), (72, 0));
        assert_eq!(
            (channel.x, channel.y, channel.wrap, channel.centered),
            (0, 0, 319, 1)
        );
    }
    game.boot_state_post();
    assert_eq!(&game.flags[0xB8..0xBC], &1_u32.to_le_bytes());
    game.items.cursors[2] = 0xA5;
    game.items.cursors[9] = 0x5A;
    game.items.cursors[10] = 2;
    for item in [9, 10, 106] {
        game.grab_item(item, 2, 0);
        assert_eq!(game.input.cursor, 2);
    }
    assert_eq!(game.items.cursors[2], 0xA5, "17D4B skips the cursor2 grant");
    assert_eq!(game.items.cursors[9], 0x5A, "17D23 skips IDs below10");
    assert_eq!(
        game.items.cursors[10], 2,
        "17D2B preserves nonzero item bytes"
    );
    assert_eq!(game.items.cursors[106], 1);
    for (before, after) in [(-9, 0), (-3, -2), (7, 0), (106, 0), (i32::MIN, -7)] {
        game.input.cursor = before;
        game.right_click();
        assert_eq!(
            game.input.cursor, after,
            "4002F..4005F signed compare and IDIV"
        );
    }
    for (mode, printed) in [
        (0_i32, true),
        (1, true),
        (2, false),
        (256, false),
        (-1, true),
    ] {
        game.flags[6..10].copy_from_slice(&mode.to_le_bytes());
        game.subtitles.channels[0].set_text("existing");
        game.play_line("", "new");
        assert_eq!(
            game.subtitles.channels[0].text,
            if printed { "new" } else { "existing" },
            "128EF signed DWORD speech gate"
        );
    }
}

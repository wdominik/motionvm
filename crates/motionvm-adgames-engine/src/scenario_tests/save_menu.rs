//! The F5 menu, held to the disassembly; file I/O and what the game does
//! afterwards are tested with the game.

use crate::data::GameData;
use crate::save_menu::{Assets, EditorAction, Effect, Hit, SlotLabels, State};
use crate::video::Framebuffer;
use motionvm_adgames_formats::{bitmap::image_at, font::Font};

fn data() -> Option<GameData> {
    Some(GameData::load(&motionvm_adgames_testutil::game_data()?).unwrap())
}

fn assets(data: &GameData) -> Assets {
    Assets::parse(
        &data.exe,
        &std::fs::read(data.root.join("MENU.BMS")).unwrap(),
        &std::fs::read(data.root.join("MENU.BTN")).unwrap(),
        &data.bitmaps_rsc,
    )
    .unwrap()
}

fn state(data: &GameData) -> State {
    let mut world = Framebuffer::new();
    world.clear(17);
    State::new(
        assets(data),
        &world,
        SlotLabels::original(&data.exe).unwrap(),
        84,
        1000,
    )
}

fn click(menu: &mut State, x: i32, y: i32) -> Effect {
    menu.poll_mouse(x, y, 1, 0);
    assert_eq!(menu.release(1), Effect::None);
    let effect = menu.release(0);
    menu.finish_release();
    effect
}

fn editor(menu: &mut State) {
    assert_eq!(click(menu, 185, 54), Effect::None);
    assert_eq!(click(menu, 185, 108), Effect::BeginName);
}

#[test]
fn original_command_tables_and_default_labels_match_bytes() {
    let Some(data) = data() else { return };
    let targets: Vec<_> = data
        .exe
        .va_slice(0x186CC, 56)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
        .collect();
    assert_eq!(
        targets,
        [
            0x18777, 0x1879D, 0x187C7, 0x187E0, 0x187F4, 0x18733, 0x18755, 0x1878E, 0x187EA,
            0x1871E, 0x1871E, 0x1871E, 0x1871E, 0x1871E
        ]
    );
    let labels = SlotLabels::original(&data.exe).unwrap();
    for slot in 0..10 {
        crate::content_tests::assert_bytes(
            labels.row(slot).unwrap(),
            0x82E78,
            11,
            0xFE55A9326A029312,
        );
    }
}

#[test]
fn all_hitbox_edges_and_gaps_are_inclusive_in_the_original_order() {
    let Some(data) = data() else { return };
    let assets = assets(&data);
    for row in 0..5 {
        let top = 54 + row * 10;
        let expected = Some(Hit {
            command: 108 + row,
            image: None,
        });
        for x in [185, 246] {
            for y in [top, top + 8] {
                assert_eq!(assets.hit_test(x, y), expected);
            }
        }
        for (x, y) in [(184, top), (247, top), (185, top - 1), (185, top + 9)] {
            assert_eq!(assets.hit_test(x, y), None);
        }
    }
    for (row, command) in [104, 103, 105].into_iter().enumerate() {
        let top = 54 + i32::try_from(row).unwrap() * 17;
        for x in [252, 266] {
            for y in [top, top + 16] {
                assert_eq!(
                    assets.hit_test(x, y),
                    Some(Hit {
                        command,
                        image: Some(row)
                    })
                );
            }
        }
        assert_eq!(assets.hit_test(251, top), None);
        assert_eq!(assets.hit_test(267, top), None);
    }
    for (index, command) in [99, 100, 102, 107, 101, 106].into_iter().enumerate() {
        let left = 185 + i32::try_from(index % 3).unwrap() * 29;
        let top = 108 + i32::try_from(index / 3).unwrap() * 29;
        for x in [left, left + 23] {
            for y in [top, top + 23] {
                assert_eq!(
                    assets.hit_test(x, y),
                    Some(Hit {
                        command,
                        image: Some(index + 3)
                    })
                );
            }
        }
        for (x, y) in [
            (left - 1, top),
            (left + 24, top),
            (left, top - 1),
            (left, top + 24),
        ] {
            assert_eq!(assets.hit_test(x, y), None);
        }
    }
    for (x, y) in [
        (i32::MIN, i32::MIN),
        (i32::MAX, i32::MAX),
        (0, 0),
        (319, 199),
    ] {
        assert_eq!(assets.hit_test(x, y), None);
    }
}

#[test]
fn every_mouse_mask_requires_a_zero_previous_mask_and_left_bit() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    for buttons in 0..=u8::MAX {
        for previous in [0, 1, 2, 3, 255] {
            menu.release(0);
            menu.finish_release();
            menu.poll_mouse(185, 54, buttons, previous);
            assert_eq!(menu.pressed().is_some(), buttons & 1 != 0 && previous == 0);
        }
    }
    menu.release(0);
    menu.finish_release();
    menu.poll_mouse(185, 54, 1, 0);
    menu.poll_mouse(310, 190, 0, 1);
    assert_eq!(menu.release(0), Effect::None);
    assert_eq!(menu.selected(), Some(0));
    assert!(
        menu.pressed().is_some(),
        "release command remains until its return"
    );
    assert_eq!(menu.release(0), Effect::None);
    menu.finish_release();
    assert!(menu.pressed().is_none());
}

#[test]
fn row_selection_and_scrolling_preserve_original_boundary_behavior() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    click(&mut menu, 185, 94);
    assert_eq!(menu.selected(), Some(4));
    click(&mut menu, 252, 54); // At zero, up preserves selection.
    assert_eq!(menu.selected(), Some(4));
    for first in 1..=5 {
        click(&mut menu, 252, 88);
        assert_eq!(menu.first_visible(), first);
        assert_eq!(menu.selected(), None);
    }
    click(&mut menu, 185, 94);
    assert_eq!(menu.selected(), Some(9));
    click(&mut menu, 252, 88); // At five, down preserves selection.
    assert_eq!((menu.first_visible(), menu.selected()), (5, Some(9)));
    for first in (0..5).rev() {
        click(&mut menu, 252, 54);
        assert_eq!((menu.first_visible(), menu.selected()), (first, None));
    }
}

#[test]
fn commands_return_effects_before_external_completion_and_keep_raw_cursor() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    assert_eq!(menu.saved_cursor, 84);
    assert_eq!(menu.channel_ticks, 1000);
    assert_eq!(click(&mut menu, 185, 108), Effect::None); // No selected save slot.
    assert_eq!(click(&mut menu, 214, 108), Effect::None);
    assert_eq!(click(&mut menu, 243, 108), Effect::Sound);
    assert_eq!(click(&mut menu, 185, 137), Effect::Speech);
    assert_eq!(click(&mut menu, 252, 71), Effect::Help);
    click(&mut menu, 185, 74);
    assert_eq!(click(&mut menu, 214, 108), Effect::Load(2));
    assert!(menu.active, "load completes before setting the exit flag");
    menu.saved_cursor = i32::MIN;
    menu.finish_load();
    assert!(!menu.active);
    assert_eq!(menu.saved_cursor, i32::MIN);
    let mut menu = state(&data);
    assert_eq!(click(&mut menu, 214, 137), Effect::Quit);
    assert!(!menu.active);
    let mut menu = state(&data);
    assert_eq!(click(&mut menu, 243, 137), Effect::None);
    assert!(!menu.active);
    let mut menu = state(&data);
    for key in [0, 1, 13, -63, 255] {
        menu.key(key);
        assert!(menu.active);
    }
    menu.key(27);
    assert!(!menu.active);
}

#[test]
fn editor_waits_without_redraw_and_cancels_without_changing_labels() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    let original = menu.labels.clone();
    editor(&mut menu);
    assert_eq!(menu.editor_key(0), EditorAction::Wait);
    for key in [13, 8, -63, 1] {
        assert_eq!(menu.editor_key(key), EditorAction::Redraw);
    }
    assert_eq!(menu.editor.as_ref().unwrap().bytes(), &[0; 11]);
    assert_eq!(menu.editor_key(i32::from(b'A')), EditorAction::Redraw);
    assert_eq!(menu.editor_key(27), EditorAction::Cancel);
    assert_eq!(menu.labels, original);
    assert!(
        menu.active,
        "parent sets exit only after nested editor returns"
    );
    menu.finish_editor();
    assert!(!menu.active);
    assert!(menu.editor.is_none());
}

#[test]
fn editor_accepts_ten_bytes_keeps_cp437_and_preserves_old_label_tail() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    let mut labels = [0; 110];
    labels[..11].copy_from_slice(b"abcdefghij\0");
    menu.labels = SlotLabels::decode(&labels).unwrap();
    editor(&mut menu);
    for byte in [
        0x84, b'b', b'c', b'd', b'e', b'f', b'g', b'h', b'i', b'j', b'X',
    ] {
        assert_eq!(menu.editor_key(i32::from(byte)), EditorAction::Redraw);
    }
    assert_eq!(menu.editor.as_ref().unwrap().bytes(), b"\x84bcdefghij\0");
    for _ in 0..9 {
        menu.editor_key(8);
    }
    let accepted = [0x84, 0, b'c', b'd', b'e', b'f', b'g', b'h', b'i', b'j', 0];
    // Backspace clears each removed byte; only the imported label's untouched
    // tail survives acceptance into the global slot-name table.
    assert_eq!(
        menu.editor_key(13),
        EditorAction::Accept([0x84, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    );
    assert_eq!(menu.labels.row(0).unwrap(), &accepted);
    assert_eq!(menu.editor_save_effect(), Effect::Save(0));
    assert!(menu.active);
    menu.finish_editor();
    assert!(!menu.active);
}

#[test]
fn frozen_panel_uses_original_row_major_pixels_without_repainting_world() {
    let Some(data) = data() else { return };
    let menu = state(&data);
    let raw = std::fs::read(data.root.join("MENU.BTN")).unwrap();
    let mut frame = Framebuffer::new();
    menu.restore_background(&mut frame);
    for x in 0..320 {
        for y in 0..200 {
            let panel = if (160..290).contains(&x) && (20..179).contains(&y) {
                raw[4 + (y - 20) * 130 + x - 160]
            } else {
                0
            };
            assert_eq!(
                frame.pixels[x * 200 + y],
                if panel == 0 { 17 } else { panel }
            );
        }
    }
    frame.clear(99);
    menu.restore_background(&mut frame);
    assert_eq!(frame.pixels[0], 17);
}

#[test]
fn editor_caret_uses_slot_three_signed_last_row_and_only_redraws_its_rectangle() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    editor(&mut menu);
    let mut frame = Framebuffer::new();
    frame.clear(17);
    let mut font: Font = data.fonts[3].clone();
    font.last_row_index = 4; // Distinct from file height: exact source field.
    menu.editor.as_ref().unwrap().draw(&font, &mut frame);
    for x in 183..244 {
        for y in 54..63 {
            let expected = if (186..=187).contains(&x) && y < 59 {
                4
            } else {
                0
            };
            assert_eq!(frame.pixels[x * 200 + y], expected);
        }
    }
    assert_eq!(frame.pixels[182 * 200 + 54], 17);
    assert_eq!(frame.pixels[244 * 200 + 54], 17);
    font.last_row_index = u16::MAX;
    frame.clear(17);
    menu.editor.as_ref().unwrap().draw(&font, &mut frame);
    assert_eq!(frame.pixels[186 * 200 + 54], 0);
}

#[test]
fn asset_parser_rejects_incomplete_tables_and_outside_panel() {
    let Some(data) = data() else { return };
    let bms = std::fs::read(data.root.join("MENU.BMS")).unwrap();
    let panel = std::fs::read(data.root.join("MENU.BTN")).unwrap();
    assert!(Assets::parse(&data.exe, &bms[..35], &panel, &data.bitmaps_rsc).is_err());
    assert!(Assets::parse(&data.exe, &bms, &panel[..3], &data.bitmaps_rsc).is_err());
    let mut outside = panel.clone();
    outside[..2].copy_from_slice(&161u16.to_le_bytes());
    assert!(Assets::parse(&data.exe, &bms, &outside, &data.bitmaps_rsc).is_err());
    assert!(Assets::parse(&data.exe, &bms, &panel, &[]).is_err());
}

#[test]
fn pressed_images_use_shipped_positions_and_any_nonzero_held_mask() {
    let Some(data) = data() else { return };
    let mut menu = state(&data);
    let bms = std::fs::read(data.root.join("MENU.BMS")).unwrap();
    let positions = data.exe.va_slice(0x82FBE, 36).unwrap();
    let mut font = data.fonts[3].clone();
    font.widths.fill(1); // Suppress labels to isolate the original button blit.
    for (index, (x, y)) in [
        (252, 54),
        (252, 71),
        (252, 88),
        (185, 108),
        (214, 108),
        (243, 108),
        (185, 137),
        (214, 137),
        (243, 137),
    ]
    .into_iter()
    .enumerate()
    {
        menu.finish_release();
        menu.poll_mouse(x, y, 1, 0);
        let offset = u32::from_le_bytes(bms[index * 4..index * 4 + 4].try_into().unwrap());
        let image = image_at(&data.bitmaps_rsc, offset).unwrap();
        let position = &positions[index * 4..index * 4 + 4];
        let left = usize::try_from(i16::from_le_bytes(position[..2].try_into().unwrap())).unwrap();
        let top = usize::try_from(i16::from_le_bytes(position[2..].try_into().unwrap())).unwrap();
        for mask in [1, 2, 255] {
            let mut frame = Framebuffer::new();
            frame.clear(17);
            menu.draw_controls(&font, &mut frame, mask);
            for px in 0..320 {
                for py in 0..200 {
                    let source = if px >= left && py >= top {
                        image.pixel(
                            u16::try_from(px - left).unwrap(),
                            u16::try_from(py - top).unwrap(),
                        )
                    } else {
                        0
                    };
                    assert_eq!(
                        frame.pixels[px * 200 + py],
                        if source == 0 { 17 } else { source },
                        "image {index}"
                    );
                }
            }
        }
        let mut released = Framebuffer::new();
        released.clear(17);
        menu.draw_controls(&font, &mut released, 0);
        assert!(released.pixels.iter().all(|&pixel| pixel == 17));
    }
}

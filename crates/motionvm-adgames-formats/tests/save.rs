//! The save slot's layout, held to the program's writer at `0x13748` and
//! its reader at `0x134C8`, and every slot the player has saved, which has
//! to come back byte for byte through every record it is read into.
//!
//! The game this file drives is Crazy Circus (adgames).

use motionvm_adgames_formats::le::LeImage;
use motionvm_adgames_formats::save::{
    BLOCKS, BODY_LEN, Block, CHANNEL_COUNT, FLAGS_LEN, FONT_COUNT, HOTSPOTS_PER_LOCATION,
    HotspotRecord, ITEM_COUNT, LOCATION_COUNT, OBJECTS_PER_LOCATION, ObjectRecord, SaveImage,
    SpriteSlot, TYPE_COUNT, TYPE_SLOTS, WALK_COUNT, WalkRecord,
};

/// Loads executable bytes for source assertions without an engine dependency.
fn load_le(path: &std::path::Path) -> Result<LeImage, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path)?;
    Ok(LeImage::parse(&bytes)?)
}

/// Every slot saved under `MOTIONVM_SAVES`, in slot order, with the label
/// file beside them when there is one.
fn saves() -> (Vec<Vec<u8>>, Option<Vec<u8>>) {
    let Some(dir) = motionvm_adgames_testutil::saves() else {
        return (Vec::new(), None);
    };
    let slots = (0..10)
        .filter_map(|n| std::fs::read(dir.join(format!("CRAZY{n}.SAV"))).ok())
        .collect();
    (slots, std::fs::read(dir.join("SAVED.FIL")).ok())
}

fn patterned() -> Vec<u8> {
    (0..BODY_LEN)
        .map(|i| u8::try_from((i * 37 + 11) & 0xff).unwrap())
        .collect()
}

/// Rebuild every field through its typed view into a separate poisoned image.
/// A missing field, normalized byte, or wrong row extent breaks exact equality.
fn rebuild(source: &SaveImage) -> SaveImage {
    let mut output = SaveImage::decode(&vec![0xAD; BODY_LEN]).unwrap();
    output.set_cursor(source.cursor());
    output.set_location(source.location());
    for sprite_type in 0..TYPE_COUNT {
        for slot in 0..TYPE_SLOTS {
            output
                .set_sprite_slot(
                    sprite_type,
                    slot,
                    source.sprite_slot(sprite_type, slot).unwrap(),
                )
                .unwrap();
        }
    }
    for location in 0..LOCATION_COUNT {
        for object in 0..OBJECTS_PER_LOCATION {
            output
                .set_object(location, object, source.object(location, object).unwrap())
                .unwrap();
        }
        for slot in 0..HOTSPOTS_PER_LOCATION {
            output
                .set_hotspot(location, slot, source.hotspot(location, slot).unwrap())
                .unwrap();
        }
    }
    for item in 0..ITEM_COUNT {
        output.set_item(item, source.item(item).unwrap()).unwrap();
    }
    for channel in 0..CHANNEL_COUNT {
        output
            .set_channel(channel, &source.channel(channel).unwrap())
            .unwrap();
    }
    for font in 0..FONT_COUNT {
        output
            .set_font_name(font, source.font_name(font).unwrap())
            .unwrap();
    }
    output.flags_mut().copy_from_slice(source.flags());
    for walk in 0..WALK_COUNT {
        output.set_walk(walk, source.walk(walk).unwrap()).unwrap();
    }
    output
}

#[test]
fn every_typed_record_rebuilds_an_arbitrary_body_without_normalizing_bytes() {
    let bytes = patterned();
    let source = SaveImage::decode(&bytes).unwrap();
    let rebuilt = rebuild(&source);
    assert_eq!(rebuilt.into_bytes(), bytes);
    assert_eq!(source.flags().len(), FLAGS_LEN);
}

#[test]
fn save_blocks_are_contiguous_and_stop_at_the_proven_output_length() {
    let expected = [
        (0, 4),
        (4, 4),
        (8, 160_740),
        (160_748, 21_560),
        (182_308, 3_528),
        (185_836, 107),
        (185_943, 1_184),
        (187_127, 320),
        (187_447, 952),
        (188_399, 1_300),
    ];
    let mut end = 0;
    for (block, (offset, len)) in BLOCKS.into_iter().zip(expected) {
        let range = block.range();
        assert_eq!(range, offset..offset + len);
        assert_eq!(range.start, end);
        end = range.end;
    }
    assert_eq!(end, 189_699);
    assert_eq!(end, BODY_LEN);
}

#[test]
fn truncated_reads_fail_before_a_save_image_is_constructed() {
    let bytes = patterned();
    for length in BLOCKS.into_iter().flat_map(|block| {
        let range = block.range();
        [range.start, range.end - 1]
    }) {
        assert!(
            SaveImage::decode(&bytes[..length]).is_err(),
            "length {length}"
        );
    }
}

#[test]
fn trailing_bytes_accepted_by_the_loader_are_explicit_and_survive_edits() {
    let mut bytes = patterned();
    bytes.extend_from_slice(&[0, 0xFF, 0x80, b'X']);
    let mut image = SaveImage::decode(&bytes).unwrap();
    assert_eq!(image.body(), &bytes[..BODY_LEN]);
    assert_eq!(image.as_bytes(), bytes);
    assert_eq!(image.trailing_bytes(), [0, 0xFF, 0x80, b'X']);
    image.set_cursor(-1);
    image.set_location(u32::MAX);
    bytes[..4].copy_from_slice(&(-1_i32).to_le_bytes());
    bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(image.into_bytes(), bytes);
}

#[test]
fn checked_access_rejects_overflow_and_cross_block_writes_atomically() {
    let bytes = patterned();
    let mut image = SaveImage::decode(&bytes).unwrap();
    for block in BLOCKS {
        let len = image.block(block).len();
        assert!(image.read_i16(block, len - 1).is_err());
        assert!(image.read_u32(block, len - 3).is_err());
        assert!(image.read_bytes(block, usize::MAX, 2).is_err());
        assert!(image.write_u32(block, len - 3, 0).is_err());
        assert!(image.write_bytes(block, usize::MAX, &[1, 2]).is_err());
        assert!(image.write_bytes(block, len + 1, &[]).is_err());
        image.write_bytes(block, len, &[]).unwrap();
    }
    assert_eq!(image.as_bytes(), bytes);
}

#[test]
fn typed_record_indices_reject_the_first_invalid_row_and_extreme_indices() {
    let bytes = patterned();
    let mut image = SaveImage::decode(&bytes).unwrap();
    for bad in [TYPE_COUNT, usize::MAX] {
        assert!(image.sprite_slot(bad, 0).is_err());
        assert!(
            image
                .set_sprite_slot(
                    bad,
                    0,
                    SpriteSlot {
                        bitmap: 0,
                        x: 0,
                        y: 0
                    }
                )
                .is_err()
        );
    }
    assert!(image.sprite_slot(0, TYPE_SLOTS).is_err());
    assert!(image.object(LOCATION_COUNT, 0).is_err());
    assert!(image.object(0, OBJECTS_PER_LOCATION).is_err());
    assert!(image.hotspot(LOCATION_COUNT, 0).is_err());
    assert!(image.hotspot(0, HOTSPOTS_PER_LOCATION).is_err());
    assert!(image.item(ITEM_COUNT).is_err());
    assert!(image.channel(CHANNEL_COUNT).is_err());
    assert!(image.font_name(FONT_COUNT).is_err());
    assert!(image.walk(WALK_COUNT).is_err());
    assert!(
        image
            .set_object(
                0,
                usize::MAX,
                ObjectRecord {
                    sprite_type: 0,
                    drawn: 0
                }
            )
            .is_err()
    );
    assert!(
        image
            .set_hotspot(
                usize::MAX,
                0,
                HotspotRecord {
                    polygon: 0,
                    enabled: 0
                }
            )
            .is_err()
    );
    assert!(image.set_item(usize::MAX, 0).is_err());
    assert!(
        image
            .set_channel(usize::MAX, &image.channel(0).unwrap())
            .is_err()
    );
    assert!(image.set_font_name(usize::MAX, &[0; 80]).is_err());
    assert!(image.set_walk(usize::MAX, image.walk(0).unwrap()).is_err());
    assert_eq!(image.as_bytes(), bytes);
}

#[test]
fn raw_item_and_visibility_values_do_not_collapse_to_booleans() {
    let mut image = SaveImage::decode(&patterned()).unwrap();
    for value in [0, 1, 2, 0x80, 0xFF] {
        image.set_item(106, value).unwrap();
        assert_eq!(image.item(106).unwrap(), value);
        assert_eq!(image.as_bytes()[185_942], value);
    }
    let object = ObjectRecord {
        sprite_type: -1,
        drawn: i16::MIN,
    };
    image.set_object(48, 109, object).unwrap();
    assert_eq!(image.object(48, 109).unwrap(), object);
    let hotspot = HotspotRecord {
        polygon: -1,
        enabled: -7,
    };
    image.set_hotspot(48, 17, hotspot).unwrap();
    assert_eq!(image.hotspot(48, 17).unwrap(), hotspot);
    assert_eq!(&image.as_bytes()[182_304..182_308], &[0xFF, 0xFF, 0, 0x80]);
    assert_eq!(
        &image.as_bytes()[185_832..185_836],
        &[0xFF, 0xFF, 0xF9, 0xFF]
    );
}

#[test]
fn channel_text_tails_font_selection_and_full_width_fields_survive() {
    let mut image = SaveImage::decode(&patterned()).unwrap();
    let mut channel = image.channel(3).unwrap();
    channel.text[0] = 0;
    channel.text[255] = 0xE1;
    channel.color = 0xFEDC_BA98;
    channel.font = -3;
    channel.x = i32::MIN;
    channel.centered = -7;
    channel.countdown = u32::MAX;
    image.set_channel(3, &channel).unwrap();
    assert_eq!(image.channel(3).unwrap(), channel);
    let base = 185_943 + 3 * 296;
    assert_eq!(&image.as_bytes()[base..base + 256], &channel.text);
    assert_eq!(
        &image.as_bytes()[base + 256..base + 260],
        &[0x98, 0xBA, 0xDC, 0xFE]
    );
    assert_eq!(
        &image.as_bytes()[base + 268..base + 272],
        &(-3_i32).to_le_bytes()
    );
    let mut font = *image.font_name(3).unwrap();
    font[0] = 0;
    font[79] = 0xFF;
    image.set_font_name(3, &font).unwrap();
    assert_eq!(*image.font_name(3).unwrap(), font);
}

#[test]
fn fiftieth_walk_row_preserves_its_reserved_byte_and_signed_fields() {
    let mut image = SaveImage::decode(&patterned()).unwrap();
    let row = WalkRecord {
        selector: 0xFF,
        reserved: 0xA5,
        actor: -1,
        x: i32::MIN,
        y: i32::MAX,
        current_actor: -32,
        current_x: -100,
        current_y: 107,
    };
    image.set_walk(49, row).unwrap();
    assert_eq!(image.walk(49).unwrap(), row);
    assert_eq!(
        &image.as_bytes()[189_673..189_679],
        &[0xFF, 0xA5, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(&image.as_bytes()[189_695..189_699], &107_i32.to_le_bytes());
}

#[test]
fn flag_alias_edits_use_unaligned_offsets_and_preserve_neighbors() {
    let mut bytes = patterned();
    let mut image = SaveImage::decode(&bytes).unwrap();
    image.write_i32(Block::Flags, 0x240, -50).unwrap();
    bytes[187_447 + 0x240..187_447 + 0x244].copy_from_slice(&(-50_i32).to_le_bytes());
    assert_eq!(image.as_bytes(), bytes);
    assert_eq!(image.read_i32(Block::Flags, 0x240).unwrap(), -50);
    image.write_u32(Block::Flags, 0xAE, 0xFFFF_FFF0).unwrap();
    assert_eq!(image.read_u32(Block::Flags, 0xAE).unwrap(), 0xFFFF_FFF0);
    assert_eq!(&image.flags()[0xAE..0xB2], &[0xF0, 0xFF, 0xFF, 0xFF]);
}

#[test]
fn original_read_and_write_sizes_and_pointers_establish_the_layout() {
    let Some(path) = motionvm_adgames_testutil::executable() else {
        return;
    };
    let exe = load_le(&path).unwrap();
    for (size_instruction, size, pointer_operand, displacement) in [
        (0x1350C, 4_u32, 0x13514, 0x32F90_u32),
        (0x13541, 4, 0x13549, 0x32F8C),
        (0x1356C, 4, 0x13572, 0x6971C),
        (0x13592, 0x273E4, 0x1359C, 0x5EB8),
        (0x135BA, 0x5438, 0x135C4, 0x2D29C),
        (0x135E2, 0xDC8, 0x135EC, 0x50F0),
        (0x1360A, 0x6B, 0x13614, 0x697EC),
        (0x13632, 0x4A0, 0x1363C, 0x69978),
        (0x13687, 0x50, 0x1367E, 0x69E18),
        (0x136CA, 0x3B8, 0x136D0, 0x68ED0),
        (0x136F0, 0x514, 0x136FA, 0x32960),
        (0x1378C, 4_u32, 0x13794, 0x32F90_u32),
        (0x137B5, 4, 0x137BD, 0x32F8C),
        (0x137DE, 4, 0x137E4, 0x6971C),
        (0x13804, 0x273E4, 0x1380E, 0x5EB8),
        (0x1382C, 0x5438, 0x13836, 0x2D29C),
        (0x13854, 0xDC8, 0x1385E, 0x50F0),
        (0x1387C, 0x6B, 0x13886, 0x697EC),
        (0x138A4, 0x4A0, 0x138AE, 0x69978),
        (0x138F2, 0x50, 0x138FC, 0x69E18),
        (0x13923, 0x3B8, 0x1392D, 0x68ED0),
        (0x1394B, 0x514, 0x13955, 0x32960),
    ] {
        assert_eq!(exe.va_slice(size_instruction, 1).unwrap(), [0xBA]);
        assert_eq!(
            exe.va_slice(size_instruction + 1, 4).unwrap(),
            size.to_le_bytes()
        );
        assert_eq!(
            exe.va_slice(pointer_operand, 4).unwrap(),
            displacement.to_le_bytes()
        );
    }
    // Four font names are written; the 8,534-byte live font stride is not
    // a file stride. The fiftieth walk row also precedes the next global.
    assert_eq!(exe.va_slice(0x1391D, 4).unwrap(), [0x83, 0x7D, 0xFC, 4]);
    assert_eq!(exe.va_slice(0x136C0, 3).unwrap(), [0x83, 0xFF, 4]);
    assert_eq!(
        exe.va_slice(0x82E5A, 26).unwrap(),
        [
            2, 0, 0, 0, 0, 0, 100, 0, 0, 0, 107, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 107, 0, 0, 0,
        ]
    );
}

#[test]
fn every_saved_slot_round_trips_through_every_typed_record() {
    for bytes in saves().0 {
        assert_eq!(bytes.len(), BODY_LEN, "a slot is one body long");
        let image = SaveImage::decode(&bytes).unwrap();
        for font in 0..4 {
            let header = image.font_name(font).unwrap();
            let name = format!("crazy{}.fnt\0", font + 1);
            assert_eq!(&header[..name.len()], name.as_bytes(), "font {font}");
        }
        assert_eq!(image.as_bytes(), bytes, "decoding keeps every byte");
        assert_eq!(
            rebuild(&image).into_bytes(),
            bytes,
            "the typed records keep every byte"
        );
    }
}

#[test]
fn original_slot_labels_are_ten_fixed_rows_separate_from_the_save_body() {
    let Some(path) = motionvm_adgames_testutil::executable() else {
        return;
    };
    let exe = load_le(&path).unwrap();
    // The index helpers transfer one 110-byte block; name entry advances by
    // 11 bytes per slot and accepts only when the current length is below 10.
    for site in [0x12331, 0x12385] {
        assert_eq!(exe.va_slice(site, 5).unwrap(), [0xBA, 0x6E, 0, 0, 0]);
    }
    assert_eq!(exe.va_slice(0x13AFA, 4).unwrap(), [0x6B, 0x7D, 0xFC, 0x0B]);
    assert_eq!(exe.va_slice(0x13ACA, 3).unwrap(), [0x83, 0xFE, 0x0A]);
    if let Some(labels) = saves().1 {
        assert_eq!(labels.len(), 110, "ten rows of eleven bytes");
        let empty = exe.va_slice(0x82E78, 11).unwrap();
        for row in labels.as_chunks::<11>().0 {
            assert!(
                row == empty || row.contains(&0),
                "a row is the empty label or a name of at most ten bytes: {row:?}"
            );
        }
    }
}

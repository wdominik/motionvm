use super::{LeImage, LeObject};

fn image(bytes: &[u8], initialized: u32) -> LeImage {
    LeImage {
        bytes: bytes.to_vec(),
        page_size: 1,
        data_pages_offset: 0,
        objects: vec![LeObject {
            virtual_size: 32,
            reloc_base: 0x50000,
            flags: 0,
            page_map_index: 1,
            page_count: initialized,
        }],
    }
}

#[test]
fn bounded_cp437_decodes_high_bytes_and_retains_controls() {
    let exe = image(&[b'X', 0x81, 0xE1, b'\t', 0, b'Y'], 6);
    assert_eq!(exe.cp437_string(0x50000, 5).unwrap(), "Xüß\t");
    assert_eq!(exe.data_disp_cp437(1, 4).unwrap(), "üß\t");
    assert_eq!(exe.cp437_string(0x50004, 1).unwrap(), "");
    assert!(exe.cp437_string(0x50000, 4).is_err());
    assert!(exe.cp437_string(0x50004, 0).is_err());
}

#[test]
fn bounded_cp437_rejects_unmapped_unbacked_truncated_and_overflowing_reads() {
    let exe = image(&[b'X', b'Y', 0], 2);
    assert!(exe.cp437_string(0x50000, 256).is_err()); // NUL outside initialized object.
    assert!(exe.cp437_string(0x50002, 256).is_err());
    assert!(exe.cp437_string(0x40000, 256).is_err());
    assert!(exe.data_disp_cp437(u32::MAX, 256).is_err());
    assert!(image(b"X", 2).cp437_string(0x50000, 2).is_err());
    let mut tiny = image(&[b'X', 0], 2);
    tiny.objects[0].virtual_size = 1;
    assert!(tiny.cp437_string(0x50000, 2).is_err());
}

#[test]
fn content_decoders_use_pointer_slots_signed_words_and_bounded_busy_counts() {
    use crate::executable::content::{Content, read_busy};
    let mut exe = content_image();
    exe.bytes[0x2000..0x2004].copy_from_slice(&[b'X', 0x81, b'Z', 0]);
    // All pointer words are zero, referencing the synthetic data string.
    for i in 0..8 {
        exe.bytes[0x1118 + i * 80] = b'A' + u8::try_from(i).unwrap();
    }
    for i in 0..72 {
        exe.bytes[0x1398 + i * 4..0x139C + i * 4]
            .copy_from_slice(&(i32::try_from(i).unwrap() - 36).to_le_bytes());
    }
    for (start, count) in [
        (0x865AC, 0x865B0),
        (0x865B4, 0x865B8),
        (0x865BC, 0x865C0),
        (0x865C4, 0x865CC),
        (0x865D0, 0x865D4),
        (0x865D8, 0x865E8),
        (0x865EC, 0x865F0),
        (0x865F8, 0x865FC),
        (0x86600, 0x86604),
        (0x86608, 0x8660C),
        (0x86610, 0x86614),
        (0x86618, 0x86620),
        (0x86624, 0x86628),
        (0x8662C, 0x86630),
        (0x86634, 0x86638),
        (0x8663C, 0x86640),
        (0x86644, 0x86648),
        (0x8664C, 0x86654),
        (0x86658, 0x86660),
        (0x86664, 0x86668),
        (0x8666C, 0x86678),
        (0x8667C, 0x86684),
        (0x86688, 0x866A0),
        (0x866A4, 0x866A8),
        (0x866AC, 0x866C4),
        (0x866C8, 0x866E0),
        (0x866E8, 0x866F0),
        (0x866F4, 0x86704),
        (0x86708, 0x8670C),
        (0x86710, 0x86714),
        (0x86718, 0x86724),
        (0x86728, 0x8672C),
        (0x86730, 0x86734),
        (0x86738, 0x8673C),
        (0x86740, 0x86744),
        (0x86748, 0x8674C),
        (0x86750, 0x86754),
        (0x86758, 0x8675C),
        (0x86760, 0x86764),
        (0x86768, 0x86770),
    ] {
        let file = usize::try_from(exe.va_to_file(count).unwrap()).unwrap();
        exe.bytes[file..file + 4].copy_from_slice(&((count - start) / 4).to_le_bytes());
        let file = usize::try_from(exe.va_to_file(start).unwrap()).unwrap();
        exe.bytes[file..file + 4].copy_from_slice(&(-1_i32).to_le_bytes());
    }
    let content = Content::read(&exe).unwrap();
    assert_eq!(
        (
            content.music.len(),
            content.sounds.len(),
            content.credits.len()
        ),
        (44, 21, 9)
    );
    assert_eq!(content.music[0], "xüz");
    assert_eq!(content.credits[8], "XüZ");
    assert_eq!(content.prompts[7], "H");
    assert_eq!((content.answers[0], content.answers[71]), (-36, 35));
    assert_eq!(content.busy[0], [-1]);
    assert_eq!(content.busy[5], content.busy[4]);
    assert!(read_busy(&exe, 0x865AC, 0x865AB).is_err());
    assert!(read_busy(&exe, 0x865AC, 0x865B1).is_err());
    let file = usize::try_from(exe.va_to_file(0x865B0).unwrap()).unwrap();
    for count in [-1_i32, 0, 2, i32::MAX] {
        exe.bytes[file..file + 4].copy_from_slice(&count.to_le_bytes());
        assert!(read_busy(&exe, 0x865AC, 0x865B0).is_err());
    }
    // A prompt cannot consume the next 80-byte slot's terminator.
    exe.bytes[0x1118..0x1168].fill(b'Q');
    assert!(exe.cp437_string(0x11118, 80).is_err());
}

fn content_image() -> LeImage {
    LeImage {
        bytes: vec![0; 0x42000],
        page_size: 1,
        data_pages_offset: 0,
        objects: vec![
            LeObject {
                virtual_size: 0x2000,
                reloc_base: 0x10000,
                flags: 0,
                page_map_index: 1,
                page_count: 0x2000,
            },
            LeObject {
                virtual_size: 0x40000,
                reloc_base: 0x50000,
                flags: 0,
                page_map_index: 0x2001,
                page_count: 0x40000,
            },
        ],
    }
}

#[test]
fn bounded_cp437_rejects_overflowing_object_file_mappings() {
    let mut exe = image(b"X\0", 2);
    exe.data_pages_offset = u32::MAX;
    assert!(exe.cp437_string(0x50001, 1).is_err());
    exe.objects[0].page_map_index = u32::MAX;
    exe.page_size = u32::MAX;
    assert!(exe.cp437_string(0x50000, 1).is_err());
    exe.objects[0].page_map_index = 0;
    assert!(exe.cp437_string(0x50000, 1).is_err());
}

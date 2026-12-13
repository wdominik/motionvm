//! Independent fixed fingerprints of CP437 output; no original wording.
//! FNV-1a is a deterministic test fingerprint, not a cryptographic integrity check.
//! The accompanying inventory audit separately checks the original SHA-256 values.

pub(crate) fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3)
    })
}

pub(crate) fn text_fingerprint(text: &str) -> u64 {
    fingerprint(
        &text
            .chars()
            .map(motionvm_adgames_formats::text::encode_char)
            .collect::<Vec<_>>(),
    )
}

pub(crate) fn assert_bytes(bytes: &[u8], address: u32, length: usize, hash: u64) {
    assert_eq!(
        bytes.len(),
        length,
        "original bytes at {address:#x}: length"
    );
    assert_eq!(
        fingerprint(bytes),
        hash,
        "original bytes at {address:#x}: fingerprint"
    );
}

pub(crate) fn assert_text(text: &str, address: u32, length: usize, hash: u64) {
    let bytes: Vec<_> = text
        .chars()
        .map(motionvm_adgames_formats::text::encode_char)
        .collect();
    assert_bytes(&bytes, address, length, hash);
}

#[test]
fn decoded_original_blocks_have_independent_fingerprints() {
    let Some(root) = motionvm_adgames_testutil::game_data() else {
        return;
    };
    let data = crate::data::GameData::load(&root).unwrap();
    let content = &data.content;
    let strings = |values: &[String]| -> Vec<u8> {
        values
            .iter()
            .flat_map(|text| {
                text.chars()
                    .map(motionvm_adgames_formats::text::encode_char)
                    .chain(std::iter::once(0))
            })
            .collect()
    };
    let words =
        |values: &[i32]| -> Vec<u8> { values.iter().flat_map(|word| word.to_le_bytes()).collect() };
    assert_bytes(&strings(&content.music), 0x10E10, 484, 0xB28AFCE02D063B91);
    assert_bytes(&strings(&content.sounds), 0x10EC0, 232, 0xE605DC947F549BC5);
    assert_bytes(&strings(&content.prompts), 0x11118, 112, 0xC0A8E2969BB54741);
    assert_bytes(&strings(&content.credits), 0x114F4, 870, 0x21727FFAC3B0198B);
    assert_bytes(&words(&content.answers), 0x11398, 288, 0x33BC8909521310B0);
    assert_bytes(&words(&content.idle_a), 0x110D8, 20, 0x28D763426B56F7EC);
    assert_bytes(&words(&content.idle_b), 0x110EC, 20, 0xED986DA2334CD870);
    assert_bytes(
        &words(&content.bank_scenery),
        0x11100,
        24,
        0x5B8B4A0E57080CFA,
    );
    for (room, address, length, hash) in [
        (0, 0x865AC, 8, 0xAEC0017DF5913650),
        (1, 0x865B4, 8, 0xAEC0017DF5913650),
        (2, 0x865BC, 8, 0xAEC0017DF5913650),
        (3, 0x865C4, 12, 0x36361E63A984F009),
        (4, 0x865D0, 8, 0xAEC0017DF5913650),
        (9, 0x865D8, 20, 0x626201BE7C8374C9),
        (10, 0x865EC, 8, 0xAEC0017DF5913650),
        (11, 0x865F8, 8, 0xCFFC484D35A2278D),
        (12, 0x86600, 8, 0xAEC0017DF5913650),
        (13, 0x86608, 8, 0xB25A66F0C274DC0A),
        (14, 0x86610, 8, 0xAEC0017DF5913650),
        (15, 0x86618, 12, 0xD142D7099904E484),
        (16, 0x86624, 8, 0xAEC0017DF5913650),
        (17, 0x8662C, 8, 0xAEC0017DF5913650),
        (18, 0x86634, 8, 0xAEC0017DF5913650),
        (19, 0x8663C, 8, 0xAEC0017DF5913650),
        (20, 0x86644, 8, 0xAEC0017DF5913650),
        (21, 0x8664C, 12, 0x1AD31F0D691FEA44),
        (22, 0x86658, 12, 0x68584E25EDDD5854),
        (23, 0x86664, 8, 0x710C29337E47644A),
        (24, 0x8666C, 16, 0xE92D42AD36775415),
        (25, 0x8667C, 12, 0x123443CA43189B2F),
        (26, 0x86688, 28, 0xF3A1C7727EE77498),
        (27, 0x866A4, 8, 0x29746B0873FB3914),
        (28, 0x866AC, 28, 0x4AC04E16CD8C0D64),
        (29, 0x866C8, 28, 0x5A6943EB5690021C),
        (30, 0x866E8, 12, 0x9DE7A552F4FE57FA),
        (31, 0x866F4, 20, 0x6B024775174B1815),
        (32, 0x86708, 8, 0xAEC0017DF5913650),
        (33, 0x86710, 8, 0xAEC0017DF5913650),
        (34, 0x86718, 16, 0x602333A8ACFF9D34),
        (35, 0x86728, 8, 0xAEC0017DF5913650),
        (36, 0x86730, 8, 0xAEC0017DF5913650),
        (37, 0x86738, 8, 0xAEC0017DF5913650),
        (38, 0x86740, 8, 0xAEC0017DF5913650),
        (39, 0x86748, 8, 0xAEC0017DF5913650),
        (40, 0x86750, 8, 0xAEC0017DF5913650),
        (41, 0x86758, 8, 0xAEC0017DF5913650),
        (42, 0x86760, 8, 0xAEC0017DF5913650),
        (43, 0x86768, 12, 0x9B2F78EE7478427B),
    ] {
        let mut bytes = words(&content.busy[room]);
        bytes.extend(
            i32::try_from(content.busy[room].len())
                .unwrap()
                .to_le_bytes(),
        );
        assert_bytes(&bytes, address, length, hash);
    }
}

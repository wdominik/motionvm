//! The FM driver, held to the shipped timbre bank and the driver's tables.

use crate::audio;
use crate::audio::load_game_data;
#[test]
fn sample_ad_gtl_and_driver_tables() {
    let Some(gd) = load_game_data() else { return };
    // GTL b0p40 ("Violin"), the record the original driver's writes repeat.
    let bank = motionvm_adgames_formats::gtl::Gtl::parse(gd.files_bytes("sample.ad").expect("ad"))
        .expect("gtl");
    let t = bank.get(0, 40).expect("b0p40");
    assert_eq!(t.transpose, 0);
    assert_eq!(
        t.data,
        [
            0x32, 0x11, 0xDD, 0x18, 0x01, 0x08, 0x01, 0x00, 0x56, 0x26, 0x00
        ]
    );
    // Driver tables from a32sbfm.dll.
    let tables = motionvm_adgames_formats::gtl::FmTables::from_driver(
        gd.files_bytes("a32sbfm.dll").expect("dll"),
    )
    .expect("tables");
    assert_eq!(tables.fnum[0], 690);
    assert_eq!(tables.fnum[5 * 16], 921);
    assert_eq!(tables.veltab[11], 115);
    // Key 89 → A0=0x99, B0=0x37, as the original driver writes it.
    let fm = audio::AilFm::new(bank, tables);
    let (fnum, blk) = fm.pitch(89 - 12, 0x2000);
    assert_eq!(fnum, 921 & 0x3FF);
    assert_eq!(blk, 5);
    assert_eq!(0x20 | (blk << 2) | u8::try_from(fnum >> 8).unwrap(), 0x37);
    assert_eq!(u8::try_from(fnum & 0xFF).unwrap(), 0x99);
}

/// Synthetic timbre and tables isolate allocation from proprietary resources.
fn allocation_model() -> audio::AilFm {
    use motionvm_adgames_formats::gtl::{FmTables, Gtl};
    let mut bytes = vec![0, 0, 8, 0, 0, 0, 0xFF, 0xFF, 14, 0, 12];
    bytes.extend_from_slice(&[0; 11]);
    let bank = Gtl::parse(&bytes).unwrap();
    let tables = FmTables {
        fnum: [690; 192],
        oct: std::array::from_fn(|index| u8::try_from(index / 12).unwrap()),
        note: std::array::from_fn(|index| u8::try_from(index % 12).unwrap()),
        veltab: [127; 16],
    };
    let mut fm = audio::AilFm::new(bank, tables);
    fm.log = Some(Vec::new());
    fm
}

#[test]
fn round_robin_skips_busy_channels_and_reuses_the_next_free_one() {
    // `0x11A57..0x11A6F` advances the cursor before checking the free sentinel.
    let mut fm = allocation_model();
    for key in 60..69 {
        fm.note_on(1, key, 100);
    }
    fm.note_off(1, 64);
    fm.note_on(1, 70, 100);
    assert_eq!(fm.voices[4].physical, Some(4));
    assert_eq!(fm.voices[4].key, 70);
    assert_eq!(fm.voices[0].key, 60);
    assert_eq!(fm.next_voice, 5);
}

#[test]
fn stealing_prefers_the_last_logical_slot_when_scores_tie() {
    // `0x1207D` replaces on <=; `0x1209F` sends off before `0x120DC` sends on.
    let mut fm = allocation_model();
    for key in 60..69 {
        fm.note_on(1, key, 100);
    }
    fm.log.as_mut().unwrap().clear();
    fm.note_on(2, 70, 100);
    assert!(!fm.voices[8].active);
    assert_eq!(fm.voices[9].physical, Some(8));
    assert_eq!(fm.next_voice, 0);
    let log = fm.log.as_ref().unwrap();
    assert_eq!(log[0].0, 0xB8);
    assert_eq!(log[0].1 & 0x20, 0);
    assert_eq!(log.last().unwrap().0, 0xB8);
    assert_ne!(log.last().unwrap().1 & 0x20, 0);
}

#[test]
fn stealing_uses_channel_population_and_controller_priority() {
    // `0x11FF2..0x1201C`: 0x7FFF (or 0xFFFF for CC112 >= 64) minus
    // assigned channels. `0x12086..0x1208D` refuses a lower waiting score.
    let mut fm = allocation_model();
    for key in 60..68 {
        fm.note_on(1, key, 100);
    }
    fm.note_on(2, 68, 100);
    fm.note_on(3, 69, 100);
    assert!(!fm.voices[7].active);
    assert_eq!(fm.voices[9].physical, Some(7));
    for priority in [0, 63, 64, 127, 128, 255] {
        let mut fm = allocation_model();
        fm.control(1, 112, priority);
        for key in 60..69 {
            fm.note_on(1, key, 100);
        }
        fm.note_on(2, 70, 100);
        assert!(fm.voices[9].active);
        // Signed byte JNL at `0x11FFE` excludes values with bit 7 set.
        assert_eq!(
            fm.voices[9].physical.is_none(),
            (64..=127).contains(&priority)
        );
    }
}

#[test]
fn a_full_logical_voice_table_rejects_new_notes() {
    // First-free logical scan `0x122F0..0x12304` has sixteen entries.
    let mut fm = allocation_model();
    fm.control(1, 112, 64);
    for key in 60..69 {
        fm.note_on(1, key, 100);
    }
    for key in 70..77 {
        fm.note_on(2, key, 100);
    }
    assert!(fm.voices.iter().all(|voice| voice.active));
    fm.log.as_mut().unwrap().clear();
    fm.note_on(2, 78, 100);
    assert!(fm.voices.iter().all(|voice| voice.key != 78));
    assert!(fm.log.as_ref().unwrap().is_empty());
}

#[test]
fn duplicate_key_note_offs_follow_logical_slots_instead_of_physical_channels() {
    // `0x1221A..0x12237` scans logical slots from zero, not the nine OPL channels.
    let mut fm = allocation_model();
    fm.note_on(1, 60, 100);
    fm.note_on(1, 61, 100);
    fm.note_off(1, 60);
    fm.note_on(1, 61, 100);
    fm.log.as_mut().unwrap().clear();
    fm.note_off(1, 61);
    assert_eq!(
        fm.log
            .as_ref()
            .unwrap()
            .iter()
            .map(|&(reg, _)| reg)
            .collect::<Vec<_>>(),
        [0xB2, 0xB1]
    );
}

#[test]
fn note_ons_outside_the_drivers_midi_channels_leave_voices_untouched() {
    // `0x1241E..0x12426` rejects channel 0 and channels 10..=15 before allocation.
    let mut fm = allocation_model();
    for channel in std::iter::once(0).chain(10..=15) {
        fm.note_on(channel, 60, 100);
    }
    assert!(fm.voices.iter().all(|voice| !voice.active));
    assert!(fm.log.as_ref().unwrap().is_empty());
    assert_eq!(fm.next_voice, 0);
}

#[test]
fn channel_volume_defaults_follow_the_driver_initialization_table() {
    // `0x1347A..0x134B0`: controller indices at `0x12616`, values at `0x1261F`.
    let fm = allocation_model();
    assert_eq!(&fm.cc7[1..=9], &[127; 9]);
    let Some(data) = load_game_data() else { return };
    let driver = data.files_bytes("a32sbfm.dll").unwrap();
    assert_eq!(driver[0x12616 - 0xF200], 7);
    assert_eq!(driver[0x1261F - 0xF200], 127);
}

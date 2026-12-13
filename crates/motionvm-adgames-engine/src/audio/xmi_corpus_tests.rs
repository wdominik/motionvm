//! Corpus regressions: every song keeps every event and tick, independent of
//! tie order. The ordered FM writes are held separately, by the intro's
//! 6,022-write stream in `intro_registers_tests`. Slot order: `a32sbfm.dll`
//! `0x12F0D` / `0x131CC`.

use super::XmiSequence;
use crate::audio::{AilFm, load_game_data};
use motionvm_adgames_formats::gtl::{FmTables, Gtl};
use motionvm_adgames_formats::xmi::{MidiEvent, XmiSong};

// One linear pass through all 35 shipped tracks, including trailing note expiry.
// Fields: name, final tick, event count, unordered event hash, writes, ordered hash.
const CORPUS: [(&str, u64, usize, u64, usize, u64); 35] = [
    (
        "zoff01.xmi",
        7039,
        1309,
        0x6F6CA1889A7B1352,
        5526,
        0x32B57C5FC1F2932D,
    ),
    (
        "zoff02.xmi",
        9597,
        2362,
        0x60190DB880B03D45,
        11542,
        0x39FB225E77F93029,
    ),
    (
        "zoff03.xmi",
        2879,
        630,
        0x63E9065A036D73F2,
        2787,
        0xB9A9D42A07C099AE,
    ),
    (
        "zoff04.xmi",
        3832,
        738,
        0x7E34BD4FEDA77BBC,
        3127,
        0xF98C78D60BD9C4BC,
    ),
    (
        "zoff05.xmi",
        7178,
        1769,
        0x60813A176F198D99,
        7215,
        0x0DE3B0D10B3CAA72,
    ),
    (
        "zoff06.xmi",
        4800,
        956,
        0xA62987816E22A973,
        3746,
        0x462507573BEA56B8,
    ),
    (
        "zoff07.xmi",
        4313,
        331,
        0xE74DF405862342D0,
        681,
        0xF077706025629B6C,
    ),
    (
        "zoff08.xmi",
        7687,
        2526,
        0x57A2D65CDE0446C7,
        13115,
        0x4AF03DD52E6976F9,
    ),
    (
        "zoff09.xmi",
        4323,
        1582,
        0xCB661E0823F4B1A4,
        5106,
        0x3A1A51B32F3EA8EA,
    ),
    (
        "zoff10.xmi",
        2879,
        960,
        0x0E3858B89C342515,
        1538,
        0x616F0117A0365CE6,
    ),
    (
        "zoff11.xmi",
        12479,
        10413,
        0x64DD46419288CDAF,
        21783,
        0x60302E82AFCC358C,
    ),
    (
        "zoff12.xmi",
        5752,
        2745,
        0xB6B7CB4E8BC614AF,
        13050,
        0x15F4F284DA4040F6,
    ),
    (
        "zoff13.xmi",
        4559,
        2515,
        0x1D2EC1B7F3101D41,
        7737,
        0xCD82C58D1E46AC5D,
    ),
    (
        "zoff14.xmi",
        6226,
        2198,
        0x6915CF1E3C23F95D,
        10558,
        0xA92679FB390B98E9,
    ),
    (
        "zoff15.xmi",
        10082,
        2177,
        0xC268209AC07D3639,
        9558,
        0x478BEF5679049A32,
    ),
    (
        "zoff16.xmi",
        5774,
        1419,
        0x5E9C0F6D72347790,
        5597,
        0xEF7A9DFE36730CD9,
    ),
    (
        "zoff17.xmi",
        4319,
        500,
        0x8CA9680B5CD90AB1,
        2075,
        0xD9F499A7CE99D340,
    ),
    (
        "zoff18.xmi",
        3946,
        1674,
        0x0230F3E77CC6AE9D,
        7259,
        0xB447FF751F4834AE,
    ),
    (
        "zoff19.xmi",
        23753,
        3721,
        0xE59B6C14EC949FE9,
        16240,
        0x7CA144370DDCC158,
    ),
    (
        "zoff20.xmi",
        20639,
        5364,
        0x76B9806B348F46A4,
        23747,
        0x9C3A4A3C477CA989,
    ),
    (
        "zoff22.xmi",
        7685,
        1542,
        0xB72214F17D8DB743,
        7803,
        0x5DC8BF2FCD859E1B,
    ),
    (
        "zoff23.xmi",
        5744,
        928,
        0x7F1CE760012B7C33,
        4095,
        0x5C89AADB545473A6,
    ),
    (
        "zoff24.xmi",
        12959,
        564,
        0x7D7432ECD334C238,
        1634,
        0xEB01981173DD4242,
    ),
    (
        "zoff25.xmi",
        5820,
        1094,
        0x8475CC7C699D651D,
        5506,
        0xCD37620DB84A549B,
    ),
    (
        "zoff26.xmi",
        7919,
        2770,
        0x81733337DA8A36EB,
        8672,
        0xDD40E0F199CD95E9,
    ),
    (
        "zoff27.xmi",
        4486,
        1416,
        0x44C42A494D3849A5,
        6825,
        0x082F635D35B7E636,
    ),
    (
        "zoff28.xmi",
        10559,
        1286,
        0x01474100E3B00586,
        2640,
        0x696E536368521B9E,
    ),
    (
        "zoff29.xmi",
        3839,
        59,
        0x4AB37E3303F26835,
        313,
        0x93ED3A92814C21A8,
    ),
    (
        "zoff30.xmi",
        6202,
        1287,
        0xC99BC0A50EBF817F,
        1711,
        0x54CB3A86D6B59A39,
    ),
    (
        "zoff31.xmi",
        6704,
        310,
        0x0D3DF45BFF5A3082,
        878,
        0x9F4E55DBE589DEC5,
    ),
    (
        "zoff32.xmi",
        4325,
        1127,
        0x706BD2D181CBAFC6,
        5555,
        0x49FFA637C426E7F5,
    ),
    (
        "zoff33.xmi",
        5750,
        893,
        0xB9128AABBB7280EE,
        4305,
        0xA84D00DBA473A088,
    ),
    (
        "zoff34.xmi",
        1921,
        503,
        0x90B34A94F1AA5625,
        2382,
        0xCD1BBAEF1FB3091B,
    ),
    (
        "zoff35.xmi",
        36539,
        2118,
        0xF79F7F460A38EE7B,
        4757,
        0xF0D4CC7D789F1B3B,
    ),
    (
        "zoff36.xmi",
        959,
        869,
        0xB7B9689251CE0C15,
        3636,
        0x3720C055B779F70B,
    ),
];

fn hash(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

fn linear_sequence(mut song: XmiSong) -> XmiSequence {
    // Suppress NEXT for a finite corpus pass; live-loop behavior has its own test.
    for event in &mut song.events {
        if event.status & 0xF0 == 0xB0 && event.data1 == 117 {
            event.data1 = 118;
        }
    }
    XmiSequence::new(song)
}

fn schedule(song: XmiSong, ticks: u64) -> Vec<(u64, u8, u8, u8)> {
    let mut sequence = linear_sequence(song);
    let mut events = Vec::new();
    for tick in 0..=ticks {
        sequence.advance(if tick == 0 { 0.0 } else { 1.0 }, &mut |event| {
            if event.status & 0xF0 != 0xB0 || ![116, 118].contains(&event.data1) {
                events.push((tick, event.status, event.data1, event.data2));
            }
        });
    }
    events
}

#[test]
fn shipped_tracks_preserve_every_event_and_tick_independent_of_tie_order() {
    let Some(data) = load_game_data() else { return };
    for (name, ticks, count, expected, _, _) in CORPUS {
        let song = XmiSong::parse(data.files_bytes(name).unwrap()).unwrap();
        assert_eq!(song.track_count, 1, "{name}");
        let mut events = schedule(song, ticks);
        assert_eq!(events.len(), count, "{name}");
        events.sort_unstable();
        let bytes = events
            .into_iter()
            .flat_map(|(tick, status, key, velocity)| {
                tick.to_le_bytes()
                    .into_iter()
                    .chain([status, key, velocity])
            });
        assert_eq!(hash(bytes), expected, "{name}");
    }
}

fn send(fm: &mut AilFm, event: MidiEvent) {
    let channel = event.status & 0x0F;
    match event.status & 0xF0 {
        0x90 if event.data2 > 0 => fm.note_on(channel, event.data1, event.data2),
        0x80 | 0x90 => fm.note_off(channel, event.data1),
        0xC0 => fm.program(channel, event.data1),
        0xB0 => fm.control(channel, event.data1, event.data2),
        0xE0 => fm.bend(
            channel,
            u16::from(event.data1) | (u16::from(event.data2) << 7),
        ),
        _ => {}
    }
}

#[test]
fn shipped_tracks_retain_the_measured_ordered_fm_register_streams() {
    let Some(data) = load_game_data() else { return };
    let bank = Gtl::parse(data.files_bytes("sample.ad").unwrap()).unwrap();
    let tables = FmTables::from_driver(data.files_bytes("a32sbfm.dll").unwrap()).unwrap();
    for (name, ticks, _, _, count, expected) in CORPUS {
        let song = XmiSong::parse(data.files_bytes(name).unwrap()).unwrap();
        let mut sequence = linear_sequence(song);
        let mut fm = AilFm::new(bank.clone(), tables.clone());
        fm.log = Some(Vec::new());
        let mut bytes = Vec::new();
        for tick in 0..=ticks {
            sequence.advance(if tick == 0 { 0.0 } else { 1.0 }, &mut |event| {
                send(&mut fm, event);
            });
            for (register, value) in fm.log.as_mut().unwrap().drain(..) {
                bytes.extend(tick.to_le_bytes());
                bytes.extend(register.to_le_bytes());
                bytes.push(value);
            }
        }
        assert_eq!(bytes.len() / 11, count, "{name}");
        assert_eq!(hash(bytes), expected, "{name}");
    }
}

#[test]
fn shipped_zero_duration_notes_expire_on_the_next_callback() {
    let Some(data) = load_game_data() else { return };
    let bytes = data.files_bytes("zoff27.xmi").unwrap();
    let song = XmiSong::parse(bytes).unwrap();
    let events = schedule(song, 4000);
    // `0x12F30` seeds -1; `0x131EA`/`0x131F2` expire it before stream input.
    for (offset, onset, status, key, velocity) in [
        (0xD7, 162, 0x96, 0x24, 0x49),
        (0x3C0, 1487, 0x99, 0x24, 0x58),
        (0x3C4, 1487, 0x99, 0x46, 0x52),
        (0x4B0, 1650, 0x96, 0x24, 0x49),
        (0x89A, 2975, 0x99, 0x24, 0x58),
        (0x89E, 2975, 0x99, 0x46, 0x52),
        (0x959, 3138, 0x96, 0x24, 0x4A),
    ] {
        assert_eq!(&bytes[offset..offset + 4], &[status, key, velocity, 0]);
        let start = events
            .iter()
            .position(|&event| event == (onset, status, key, velocity))
            .unwrap();
        let off = events[start + 1..]
            .iter()
            .find(|&&(_, event_status, event_key, _)| {
                event_status == status - 0x10 && event_key == key
            })
            .unwrap();
        assert_eq!(*off, (onset + 1, status - 0x10, key, 0));
    }
}

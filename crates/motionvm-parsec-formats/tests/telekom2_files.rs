//! The readers hold on the files of *Das Telekommando kehrt zurück*.
//!
//! The game is of the 1993 program, which keeps a file per room and steps
//! from one walk graph to the next by another stride than the 1994 one.
//! The readers are handed the shipped `RESOURCE/ROOMnn.DAT` and the two
//! programs: every count pinned below was read out of the game's files.
//!
//! They need the game's files — `MOTIONVM_GAMEDATA_TELEKOM2` — and skip
//! without them.
//!
//! The game this file drives is Das Telekommando kehrt zurück (PARSEC).

use motionvm_parsec_formats::detect::resource_dir;
use motionvm_parsec_formats::rdv::{RoomFile, room_samples_1993};
use motionvm_parsec_formats::{Dialogue, Rib, Unpacked, WalkGraph, find_ci};
use motionvm_parsec_testutil::gamedata_telekom2;

/// The install, or a skip.
macro_rules! telekom2_or_skip {
    () => {
        match gamedata_telekom2() {
            Some(dir) => dir,
            None => {
                eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
                return;
            }
        }
    };
}

/// One room file as counted: its number, the resources of its RIB, the
/// room's layers, its hotspots, the nodes and edges of each walk graph,
/// and its samples.
type Row = (u8, usize, usize, usize, &'static [(usize, usize)], usize);

/// Every room file the game ships. There is no room 17 or 18.
const ROOMS: &[Row] = &[
    (0, 3, 1, 4, &[(6, 5)], 0),
    (1, 3, 2, 9, &[(13, 16)], 0),
    (2, 3, 2, 9, &[(10, 14)], 0),
    (3, 3, 1, 4, &[(4, 4)], 0),
    (4, 3, 1, 6, &[(6, 12)], 0),
    (5, 3, 2, 5, &[(10, 14)], 0),
    (6, 4, 1, 8, &[(17, 30)], 1),
    (7, 3, 1, 4, &[(7, 8)], 0),
    (8, 3, 1, 6, &[(12, 22)], 0),
    (9, 3, 2, 10, &[(15, 23)], 0),
    (10, 3, 2, 5, &[(8, 8)], 0),
    (11, 3, 2, 4, &[(7, 8)], 0),
    (12, 3, 2, 5, &[(12, 20)], 0),
    (13, 3, 1, 5, &[(12, 17)], 0),
    (14, 3, 1, 0, &[(6, 6), (2, 1)], 0),
    (15, 3, 2, 6, &[(8, 11)], 0),
    (16, 3, 2, 4, &[(8, 8), (2, 1)], 0),
    (19, 2, 1, 0, &[], 0),
    (20, 2, 1, 4, &[], 0),
    (21, 5, 3, 11, &[], 2),
    (22, 2, 1, 4, &[], 0),
    (23, 2, 1, 2, &[], 0),
    (24, 2, 1, 6, &[], 0),
    (25, 2, 1, 7, &[], 0),
    (26, 2, 1, 9, &[], 0),
    (27, 2, 1, 9, &[], 0),
    (28, 4, 1, 6, &[], 1),
    (29, 2, 1, 4, &[], 0),
    (30, 4, 1, 7, &[], 1),
];

/// The RIB of room `n`.
fn room_rib(dir: &std::path::Path, n: u8) -> Rib {
    let name = format!("ROOM{n:02}.DAT");
    let path = find_ci(&resource_dir(dir), &name).unwrap_or_else(|| panic!("no {name}"));
    Rib::parse(&std::fs::read(path).expect(&name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Both programs unpack and say where their data segment is.
///
/// `XP00.EXE` is the title and `XP01.EXE` the game; `DS:xxxx` addresses in
/// the readers' comments are relative to these.
#[test]
fn both_programs_name_their_own_data_segment() {
    // (program, unpacked image length, DGROUP as an image offset)
    let want: &[(&str, usize, usize)] = &[
        ("XP00.EXE", 59_984, 0x0_d3d0),
        ("XP01.EXE", 128_752, 0x1_bb00),
    ];
    let dir = telekom2_or_skip!();
    for &(prog, len, ds) in want {
        let path = find_ci(&dir, prog).unwrap_or_else(|| panic!("no {prog}"));
        let exe = Unpacked::parse(&std::fs::read(&path).expect(prog)).expect(prog);
        assert_eq!(exe.image.len(), len, "{prog}");
        assert_eq!(exe.dgroup().unwrap(), ds, "{prog}");
    }
}

/// The game ships 29 room files, and no others: every `ROOMnn.DAT` in the
/// directory is one of the table's.
#[test]
fn the_game_ships_twenty_nine_room_files() {
    let dir = telekom2_or_skip!();
    assert_eq!(ROOMS.len(), 29);
    let mut found: Vec<String> = std::fs::read_dir(resource_dir(&dir))
        .expect("the resource directory")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_ascii_uppercase())
        .filter(|n| n.starts_with("ROOM"))
        .collect();
    found.sort();
    let want: Vec<String> = ROOMS
        .iter()
        .map(|r| format!("ROOM{:02}.DAT", r.0))
        .collect();
    assert_eq!(found, want);
}

/// Every room file reads the way the 1993 room loader takes it: a
/// 320×128 playfield from resource 0 with a bank of 32 colors from DAC 0,
/// the hotspots from 1, the walk graphs from 2 and up to two samples
/// behind them.
///
/// Counted: 163 hotspots in 27 files, 19 graphs in 17, five samples in
/// four.
#[test]
fn every_room_file_reads_as_the_1993_loader_takes_it() {
    let dir = telekom2_or_skip!();
    let (mut spots, mut graphs, mut samples) = (0usize, 0usize, 0usize);
    for &(n, resources, layers, hotspots, walks, sampled) in ROOMS {
        let rib = room_rib(&dir, n);
        assert_eq!(rib.resources.len(), resources, "room {n} resources");
        let file = RoomFile::from_1993_file(&rib).unwrap_or_else(|e| panic!("room {n}: {e}"));
        assert_eq!(file.room.view, (320, 128), "room {n} view");
        assert_eq!(
            (file.room.palette_start, file.room.palette_count),
            (0, 32),
            "room {n} palette bank"
        );
        assert_eq!(file.room.layers.len(), layers, "room {n} layers");
        assert_eq!(file.hotspots.spots.len(), hotspots, "room {n} hotspots");
        let counted: Vec<(usize, usize)> = file
            .walks
            .iter()
            .map(|g| (g.nodes.len(), g.edges.len()))
            .collect();
        assert_eq!(counted, walks, "room {n} walk graphs");
        let held = room_samples_1993(&rib);
        assert_eq!(held.iter().flatten().count(), sampled, "room {n} samples");
        for sample in held.iter().flatten() {
            assert_eq!(&sample[..4], b"SM8\0", "room {n} sample");
        }
        spots += hotspots;
        graphs += walks.len();
        samples += sampled;
    }
    assert_eq!((spots, graphs, samples), (163, 19, 5));
}

/// Every hotspot is a named rectangle inside the playfield.
///
/// Counted: 564 texts on the 163 hotspots, the name not among them.
#[test]
fn every_hotspot_is_a_named_rectangle() {
    let dir = telekom2_or_skip!();
    let mut texts = 0usize;
    for &(n, ..) in ROOMS {
        let rib = room_rib(&dir, n);
        let file = RoomFile::from_1993_file(&rib).unwrap_or_else(|e| panic!("room {n}: {e}"));
        for (i, spot) in file.hotspots.spots.iter().enumerate() {
            assert!(!spot.name.is_empty(), "room {n} hotspot {i} has no name");
            assert!(spot.active <= 1, "room {n} hotspot {i} active word");
            assert!(
                u32::from(spot.x) + u32::from(spot.w) <= 320
                    && u32::from(spot.y) + u32::from(spot.h) <= 128,
                "room {n} hotspot {i} leaves the playfield"
            );
            texts += spot.texts.iter().filter(|t| !t.is_empty()).count();
        }
    }
    assert_eq!(texts, 564);
}

/// A hotspot table's header is the one the loader follows, in every
/// file: the pointer at `+0` is 8, there are no 18-byte objects in front
/// of the records, and the records end where the strings begin.
///
/// The room loader takes the records from the pointer and the count at
/// `+6`; the release `0251h:03C6h` unregisters first the word at `+4`
/// many 18-byte objects from `+8` and then the records (`0x28F1`–`0x2949`
/// in the game's `XP01.EXE`). With no 18-byte object in any file, the
/// records start at `+8`. Each begins with a far pointer that is null in
/// the file, and `count` records of 46 bytes end at the string pool: the
/// lowest string a record points at follows them directly, or follows a
/// `Nichts.` that no record points at.
#[test]
fn a_hotspot_tables_header_is_the_one_the_loader_follows() {
    let dir = telekom2_or_skip!();
    for &(n, _, _, hotspots, ..) in ROOMS {
        if hotspots == 0 {
            continue;
        }
        let rib = room_rib(&dir, n);
        let table = rib.get(1).unwrap();
        assert_eq!(table[..4], [8, 0, 0, 0], "room {n} records pointer");
        assert_eq!(table[4..6], [0, 0], "room {n} 18-byte objects");
        let count = usize::from(u16::from_le_bytes([table[6], table[7]]));
        assert_eq!(count, hotspots, "room {n} count");
        let dword = |at: usize| u32::from_le_bytes(table[at..at + 4].try_into().unwrap());
        for k in 0..count {
            assert_eq!(dword(8 + 46 * k), 0, "room {n} record {k} link");
        }
        let end = 8 + 46 * count;
        let lowest = (0..count)
            .flat_map(|k| (0..7).map(move |j| 8 + 46 * k + 18 + 4 * j))
            .map(dword)
            .filter(|&off| off != 0)
            .min()
            .unwrap();
        let between = &table[end..usize::try_from(lowest).unwrap()];
        assert!(
            between.is_empty() || between == b"Nichts.\0",
            "room {n}: {between:?} between the records and the lowest string"
        );
    }
}

/// Rooms 14 and 16 hold a second walk graph, behind a header 28h bytes
/// after the first.
///
/// The 1994 stride of 2Eh finds the first graph in these files and not the
/// second: its header would begin inside the first graph's node array.
/// Both second graphs are two nodes joined by one edge.
#[test]
fn the_second_walk_graph_sits_twenty_eight_hex_behind_the_first() {
    let dir = telekom2_or_skip!();
    for n in [14u8, 16] {
        let rib = room_rib(&dir, n);
        let graphs = rib.get(2).unwrap();
        assert_eq!(graphs[..2], [2, 0], "room {n} graph count");
        let by_1993 = WalkGraph::parse_all_1993(graphs);
        assert_eq!(by_1993.len(), 2, "room {n}");
        let second = &by_1993[1];
        assert_eq!((second.nodes.len(), second.edges.len()), (2, 1), "room {n}");
        let edge = &second.edges[0];
        assert_eq!((edge.a, edge.b), (1, 0), "room {n} second graph's edge");
        // The first header names where its nodes start: right behind the
        // two headers, 4 + 2 × 28h.
        assert_eq!(graphs[8..12], [0x54, 0, 0, 0], "room {n} first node array");
        assert_ne!(
            WalkGraph::parse_all(graphs).get(1),
            Some(second),
            "room {n}: the 1994 stride must not find the second graph"
        );
    }
}

/// A room without a table says so with the empty-slot literal, and the
/// reader answers with nothing rather than an error.
///
/// Rooms 14 and 19 have no hotspots; rooms 21, 28 and 30 have a sample and
/// therefore a resource 2, which is the literal.
#[test]
fn an_absent_table_is_the_empty_slot_literal() {
    let dir = telekom2_or_skip!();
    for n in [14u8, 19] {
        let rib = room_rib(&dir, n);
        assert!(
            rib.get(1)
                .unwrap()
                .starts_with(motionvm_parsec_formats::NULLPTR)
        );
        assert!(
            RoomFile::from_1993_file(&rib)
                .unwrap()
                .hotspots
                .spots
                .is_empty()
        );
    }
    for n in [21u8, 28, 30] {
        let rib = room_rib(&dir, n);
        assert!(
            rib.get(2)
                .unwrap()
                .starts_with(motionvm_parsec_formats::NULLPTR)
        );
        assert!(RoomFile::from_1993_file(&rib).unwrap().walks.is_empty());
    }
}

/// `DIALOG.DAT` is one RIB of 66 dialogues, and every record's word at
/// `+0` is one of the three the player tells apart.
///
/// Counted: 672 records. 184 are a choice among the previous record's
/// replies, 190 a line of the player and 298 a line of the other speaker.
/// Every reply is a next-list, and the longest has five entries.
#[test]
fn the_dialogue_file_is_sixty_six_trees_of_three_kinds_of_record() {
    let dir = telekom2_or_skip!();
    let path = find_ci(&resource_dir(&dir), "DIALOG.DAT").expect("DIALOG.DAT");
    let rib = Rib::parse(&std::fs::read(path).expect("DIALOG.DAT")).expect("DIALOG.DAT");
    let trees = Dialogue::all_1993(&rib).expect("DIALOG.DAT");
    assert_eq!(trees.len(), 66);
    let mut kinds = [0usize; 3];
    let mut longest = 0usize;
    for (n, tree) in trees.iter().enumerate() {
        let blob = rib.get(n).unwrap();
        for i in 0..tree.len() {
            let record = tree.record(i).unwrap();
            // The reply offset as the file has it: a record that has one
            // must come out with a list, or the reader has taken it for
            // a string.
            let reply_off = u16::from_le_bytes([blob[10 + 8 * i], blob[11 + 8 * i]]);
            assert_eq!(
                reply_off != 0,
                !record.next.is_empty(),
                "dialogue {n} record {i} reply at {reply_off:#x}"
            );
            kinds[usize::from(record.flags)] += 1;
            assert!(record.reply.is_empty(), "dialogue {n} record {i} reply");
            assert!(
                record.next.iter().all(|&k| usize::from(k) < tree.len()),
                "dialogue {n} record {i} names a record past the count"
            );
            longest = longest.max(record.next.len());
        }
    }
    assert_eq!(kinds, [184, 190, 298]);
    assert_eq!(longest, 5);
}

/// The texts carry the two controls the 1993 copy knows and no third.
///
/// Counted over the 672 records: 102 inks (`01`) and 34 substitutions
/// (`02`), 26 of them with a zero for an argument — the first ink again,
/// or substitution 0 — which a reading that ended at the first zero would
/// cut the text at. No text holds a `03`, the control the 1994 copy adds.
#[test]
fn the_dialogue_texts_hold_two_controls_and_no_third() {
    let dir = telekom2_or_skip!();
    let path = find_ci(&resource_dir(&dir), "DIALOG.DAT").expect("DIALOG.DAT");
    let rib = Rib::parse(&std::fs::read(path).expect("DIALOG.DAT")).expect("DIALOG.DAT");
    let (mut inks, mut substitutions, mut zero_arguments, mut threes) = (0, 0, 0, 0);
    for tree in Dialogue::all_1993(&rib).expect("DIALOG.DAT") {
        for line in &tree.lines {
            let mut chars = line.text.chars();
            while let Some(c) = chars.next() {
                match c {
                    '\u{1}' | '\u{2}' => {
                        if c == '\u{1}' {
                            inks += 1;
                        } else {
                            substitutions += 1;
                        }
                        if chars.next() == Some('\0') {
                            zero_arguments += 1;
                        }
                    }
                    '\u{3}' => threes += 1,
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        (inks, substitutions, zero_arguments, threes),
        (102, 34, 26, 0)
    );
}

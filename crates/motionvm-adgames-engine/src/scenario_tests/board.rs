//! The evidence board, held to its resources and the state the original keeps.

use crate::Game;
use crate::audio::Mixer;
use crate::board::{self, get, set, table};
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{loc19, loc47};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

const PAIRS: [[i32; 2]; 10] = [
    [20, 32],
    [21, 22],
    [23, 24],
    [25, 33],
    [26, 34],
    [27, 35],
    [28, 36],
    [29, 37],
    [30, 38],
    [31, 39],
];
const CLUES: [i32; 8] = [0x53, 0x50, 0x41, 0x46, 0x13, 0x1B, 0x1F, 0x3F];

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 47, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 47;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[47].cur_actor = game.actors.walk[47].actor;
    game.flags[0x10] = 1;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.flags[0x251..0x27B].fill(0);
    game.items.cursors.fill(0);
    game.clock.ticks = 1000;
    Some(game)
}

fn position(game: &Game, object: usize) -> (i16, i16) {
    let typ = usize::try_from(
        game.scene.objects[usize::try_from(game.scene.location).unwrap()][object].typ,
    )
    .unwrap();
    let (_, x, y) = game.scene.types[typ].slots[0];
    (x, y)
}

fn available(game: &mut Game) {
    game.flags[0x251..0x267].fill(1);
    for item in CLUES {
        game.items.cursors[usize::try_from(item).unwrap()] = 1;
    }
}

fn put_side(game: &mut Game, right: bool, object: i32) {
    let (side, kind, selected) = if right {
        (0x69274, 0x69280, 0x69284)
    } else {
        (0x69270, 0x69278, 0x6927C)
    };
    set(game, side, object);
    let (category, index) = if object < 32 {
        (0, object - 20)
    } else {
        (1, object - 32)
    };
    set(game, kind, category);
    set(game, selected, index);
    game.scene.show_object(object);
}

fn assert_line(game: &Game, va: u32) {
    let expected = game.data.exe.data_disp_string(va - 0x50000).unwrap();
    assert_eq!(
        game.subtitles.channels[0]
            .text
            .chars()
            .map(crate::video::to_cp437)
            .collect::<Vec<_>>(),
        expected
            .chars()
            .map(|value| u8::try_from(value).unwrap())
            .collect::<Vec<_>>()
    );
}

#[test]
fn boot_tables_remain_canonical_saved_dwords_and_original_objects_decode() {
    let Some(game) = fixture(0) else { return };
    assert_eq!(
        game.data.exe.va_slice(0x18E53, 7).unwrap(),
        [0xC6, 5, 0x9F, 0x8F, 6, 0, 1]
    );
    assert_eq!(game.flags[0xCF], 1);
    for (base, count, first) in [
        (0x69174, 10, 0),
        (0x6914C, 10, 10),
        (0x6919C, 12, 20),
        (0x691CC, 8, 32),
    ] {
        for index in 0..count {
            assert_eq!(table(&game, base, index).unwrap(), first + index);
        }
    }
    for (index, pair) in PAIRS.into_iter().enumerate() {
        assert_eq!(
            table(&game, 0x691EC, i32::try_from(index).unwrap() * 2).unwrap(),
            pair[0]
        );
        assert_eq!(
            table(&game, 0x691EC, i32::try_from(index).unwrap() * 2 + 1).unwrap(),
            pair[1]
        );
    }
    for (index, cursor) in CLUES.into_iter().enumerate() {
        assert_eq!(
            table(&game, 0x6923C, i32::try_from(index).unwrap()).unwrap(),
            cursor
        );
    }
    for index in 0..9 {
        assert_eq!(table(&game, 0x69264, index).unwrap(), 99);
    }
    let raw = game.data.exe.va_slice(0x86984, 32).unwrap();
    let globals: Vec<i32> = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|v| i32::from_le_bytes(*v))
        .collect();
    assert_eq!(globals, [0, 9, 11, 7, 7, 11, 0, 0]);
    assert_eq!(
        (
            game.room.board.suspect_limit,
            game.room.board.statement_limit,
            game.room.board.item_limit,
            game.room.board.clue_limit,
            game.room.board.item_scan,
            game.room.board.removed_tail,
            game.room.board.score
        ),
        (9, 11, 7, 7, 11, 0, 0)
    );
    assert_cards_and_object_bitmaps(&game);
}

fn assert_cards_and_object_bitmaps(game: &Game) {
    for (card, row) in game.room.board.cards.iter().zip(
        game.data
            .exe
            .va_slice(0x86774, 528)
            .unwrap()
            .as_chunks::<44>()
            .0,
    ) {
        let values: Vec<i32> = row
            .as_chunks::<4>()
            .0
            .iter()
            .map(|v| i32::from_le_bytes(*v))
            .collect();
        assert_eq!(
            [
                card.bounds[0],
                card.bounds[1],
                card.bounds[2],
                card.bounds[3],
                card.cursor,
                card.object,
                card.target[0],
                card.target[1],
                card.weight,
                card.available,
                card.slot
            ],
            values.as_slice()
        );
    }
    for object in &game.scene.objects[47] {
        if object.typ <= 0 {
            continue;
        }
        for &(bitmap, x, _) in &game.scene.types[usize::try_from(object.typ).unwrap()].slots {
            if x == -1 {
                break;
            }
            if bitmap > 0 {
                game.data
                    .circus_image(usize::try_from(bitmap).unwrap() - 1)
                    .unwrap();
            }
        }
    }
}

#[test]
fn entry_selects_first_available_preserves_scan_and_initializes_only_once() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x25D + 2] = 1;
        game.flags[0x25D + 8] = 255;
        game.flags[0x251 + 3] = 2;
        game.flags[0x251 + 11] = 1;
        game.flags[0x267 + 4] = 1;
        game.items.cursors[10] = 1;
        game.items.cursors[19] = 1;
        game.items.cursors[83] = 1;
        game.items.cursors[84] = 1;
        game.room.board.item_scan = 50;
        game.room.deadlines[8] = 1234;
        loc47::handle(&mut game, -1, -1).unwrap();
        assert_eq!(
            (
                game.room.board.suspect_limit,
                game.room.board.statement_limit,
                game.room.board.item_limit
            ),
            (8, 11, 83)
        );
        assert_eq!(
            (
                get(&game, 0x69264),
                get(&game, 0x69268),
                get(&game, 0x68F90)
            ),
            (2, 3, 19)
        );
        assert!(!game.scene.object_drawn(2));
        assert!(!game.scene.object_drawn(12));
        assert_eq!(position(&game, 23), (119, 22));
        assert!(game.scene.object_drawn(23));
        assert_eq!(
            (
                game.flags[0xCF],
                game.flags[0xCD],
                game.input.cursor,
                game.room.board.item_scan
            ),
            (0, 1, 7, 50)
        );
        assert_eq!(game.room.deadlines[8], 1234);
        set(&mut game, 0x69264, 8);
        set(&mut game, 0x69268, 11);
        loc47::handle(&mut game, -1, 0).unwrap();
        assert_eq!((get(&game, 0x69264), get(&game, 0x69268)), (8, 11));
        for object in [0x28, 0x29, 0x2A, 0x49, 0x4C, 0x5A, 0x5B, 0x5C, 0x5D] {
            assert!(!game.scene.object_drawn(object));
        }
    }
}

#[test]
fn final_entry_preparation_hides_exact_objects_and_resets_unsaved_score() {
    let Some(mut game) = fixture(0) else { return };
    for object in &mut game.scene.objects[47] {
        object.drawn = 1;
    }
    for hotspot in &mut game.scene.hotspots[47] {
        hotspot.enabled = 1;
    }
    game.flags[0xD1] = 1;
    game.room.board.score = 123;
    game.flags[0xCD] = 23;
    loc47::handle(&mut game, -1, 0).unwrap();
    for object in &game.scene.objects[47][..40] {
        assert_eq!(object.drawn, 0);
    }
    assert_eq!(game.scene.objects[47][40].drawn, 1);
    for hotspot in &game.scene.hotspots[47][..6] {
        assert_eq!(hotspot.enabled, 0);
    }
    assert_eq!(game.scene.hotspots[47][6].enabled, 1);
    for object in 0x37..=0x3A {
        assert_eq!(position(&game, object), (3, 113));
        assert_eq!(game.scene.objects[47][object].drawn, 0);
    }
    assert!(game.scene.object_drawn(0x3B));
    assert_eq!(
        (game.input.cursor, game.room.board.score, game.flags[0xCD]),
        (2, 0, 23)
    );
}

#[test]
fn selection_scans_skip_solved_consumed_occupied_and_do_not_wrap_twice() {
    let Some(mut game) = fixture(0) else { return };
    available(&mut game);
    loc47::handle(&mut game, -1, 0).unwrap();
    game.flags[0x267 + 2] = 1;
    game.flags[0x25D + 2] = 0;
    loc47::handle(&mut game, 7, 0).unwrap();
    assert_eq!(get(&game, 0x69264), 3);
    assert!(game.scene.object_drawn(13));
    assert!(!game.scene.object_drawn(10));
    set(&mut game, 0x69264, 8);
    game.flags[0x267 + 18] = 1;
    loc47::handle(&mut game, 7, 1).unwrap();
    assert_eq!(
        get(&game, 0x69264),
        9,
        "no candidate does not cause a second scan"
    );
    loc47::handle(&mut game, 7, 1).unwrap();
    assert_eq!(get(&game, 0x69264), 0);
    set(&mut game, 0x6919C + 4, 99);
    game.flags[0x251 + 2] = 0;
    put_side(&mut game, false, 23);
    loc47::handle(&mut game, 7, 2).unwrap();
    assert_eq!(get(&game, 0x69268), 4);
    assert_eq!(position(&game, 24), (119, 22));
    put_side(&mut game, true, 24);
    loc47::handle(&mut game, 7, 2).unwrap();
    assert!(
        game.scene.object_drawn(24),
        "placed old statement stays drawn"
    );
    set(&mut game, 0x69268, 10);
    game.flags[0x251 + 11] = 0;
    loc47::handle(&mut game, 7, 2).unwrap();
    assert_eq!(get(&game, 0x69268), 11);
    loc47::handle(&mut game, 7, 2).unwrap();
    assert_eq!(get(&game, 0x69268), 0);
}

#[test]
fn statements_fill_left_then_right_and_full_sides_do_not_read_sentinel_index() {
    let Some(mut game) = fixture(0) else { return };
    available(&mut game);
    loc47::handle(&mut game, -1, 0).unwrap();
    loc47::handle(&mut game, 6, 2).unwrap();
    assert_eq!(
        (
            get(&game, 0x69270),
            get(&game, 0x69278),
            get(&game, 0x6927C)
        ),
        (20, 0, 0)
    );
    assert_eq!(position(&game, 20), (40, 108));
    loc47::handle(&mut game, 6, 2).unwrap();
    assert_eq!(
        (
            get(&game, 0x69274),
            get(&game, 0x69280),
            get(&game, 0x69284)
        ),
        (21, 0, 1)
    );
    assert_eq!(position(&game, 21), (128, 108));
    set(&mut game, 0x69268, 99);
    let before = game.flags;
    loc47::handle(&mut game, 6, 2).unwrap();
    assert_eq!(game.flags, before);
    for (cursor, slot) in [
        (5, 0),
        (6, 1),
        (5, 2),
        (5, 3),
        (7, 6),
        (7, 7),
        (6, 4),
        (6, 5),
    ] {
        loc47::handle(&mut game, cursor, slot).unwrap();
        assert_eq!(game.flags, before);
    }
}

#[test]
fn item_scan_includes_11_through_83_and_mapped_clues_preserve_inventory() {
    let Some(mut game) = fixture(0) else { return };
    for item in [10, 11, 19, 83, 84] {
        game.items.cursors[item] = 1;
    }
    loc47::handle(&mut game, -1, 0).unwrap();
    assert_eq!(get(&game, 0x68F90), 11);
    loc47::handle(&mut game, 7, 3).unwrap();
    assert_eq!(get(&game, 0x68F90), 19);
    loc47::handle(&mut game, 7, 3).unwrap();
    assert_eq!(get(&game, 0x68F90), 83);
    loc47::handle(&mut game, 7, 3).unwrap();
    assert_eq!(get(&game, 0x68F90), 11);
    for (index, item) in CLUES.into_iter().enumerate() {
        let Some(mut game) = fixture(0) else { return };
        game.items.cursors[usize::try_from(item).unwrap()] = 1;
        set(&mut game, 0x68F90, item);
        let before = game.items.cursors;
        loc47::handle(&mut game, 6, 3).unwrap();
        assert_eq!(
            (
                get(&game, 0x69270),
                get(&game, 0x69278),
                get(&game, 0x6927C)
            ),
            (
                32 + i32::try_from(index).unwrap(),
                1,
                i32::try_from(index).unwrap()
            )
        );
        assert_eq!(position(&game, 32 + index), (40, 108));
        assert!(game.scene.object_drawn(32 + i32::try_from(index).unwrap()));
        assert_eq!(game.items.cursors, before);
    }
}

#[test]
fn unmapped_item_uses_original_bitmap_transparency_and_exact_buffer_origins() {
    let Some(mut game) = fixture(0) else { return };
    let item = 11;
    for (mode, x, y) in [(0, 220, 60), (1, 70, 120), (2, 150, 120)] {
        game.flags[0xCE] = mode;
        game.presentation.framebuffer.clear(253);
        let bitmap = game
            .data
            .circus_image(usize::try_from(game.scene.overlay.cursors[item].bms).unwrap() - 1)
            .unwrap();
        let mut expected = [253; 64_000];
        for column in 0..usize::from(bitmap.header.width) {
            for row in 0..usize::from(bitmap.header.height) {
                let color = bitmap.pixels[column * usize::from(bitmap.header.height) + row];
                if color != 0 {
                    expected[(x + column) * 200 + y + row] = color;
                }
            }
        }
        board::draw_item(&mut game, i32::try_from(item).unwrap()).unwrap();
        assert_eq!(game.presentation.framebuffer.pixels, expected);
    }
    set(&mut game, 0x68F90, i32::try_from(item).unwrap());
    loc47::handle(&mut game, 6, 3).unwrap();
    assert_eq!(
        (get(&game, 0x69270), get(&game, 0x69278), game.flags[0xCE]),
        (0, 1, 1)
    );
    assert_eq!(get(&game, 0x6927C), 99);
    assert_eq!(game.scene.hotspots[47][3].enabled, 0);
    loc47::handle(&mut game, 6, 3).unwrap();
    assert_eq!(
        (get(&game, 0x69274), get(&game, 0x69280), game.flags[0xCE]),
        (0, 1, 2)
    );
    let flags = game.flags;
    loc47::handle(&mut game, 6, 3).unwrap();
    assert_eq!(game.flags, flags);
    game.flags[0xCE] = 3;
    game.presentation.framebuffer.clear(253);
    board::draw_item(&mut game, -1).unwrap();
    assert_eq!(game.presentation.framebuffer.pixels, [253; 64_000]);
}

#[test]
fn every_correct_pair_accepts_both_orders_consumes_saved_rows_and_wraps_byte_counter() {
    let lines = [
        0xA24B0, 0xA24DC, 0xA2540, 0xA25C0, 0xA2634, 0xA26D0, 0xA2734, 0xA27A4, 0xA2814, 0xA28B0,
    ];
    for (suspect, pair) in PAIRS.into_iter().enumerate() {
        for reversed in [false, true] {
            let Some(mut game) = fixture(if reversed { 0x24 } else { 0 }) else {
                return;
            };
            available(&mut game);
            set(&mut game, 0x69264, i32::try_from(suspect).unwrap());
            game.flags[0x23E] = 255;
            let ordered = if reversed { [pair[1], pair[0]] } else { pair };
            put_side(&mut game, false, ordered[0]);
            put_side(&mut game, true, ordered[1]);
            game.flags[0xCE] = 2;
            game.scene.disable_slot(3);
            let items = game.items.cursors;
            loc47::handle(&mut game, 6, 6).unwrap();
            assert_eq!(game.flags[0x23E], 0);
            assert_eq!(game.flags[0x267 + suspect * 2], 1);
            assert_eq!(
                (game.room.deadlines[1], game.room.deadlines[5]),
                (1035, 1010)
            );
            assert!(game.scene.object_drawn(0x2A));
            assert_eq!(
                (game.flags[0xCE], game.scene.hotspots[47][3].enabled),
                (0, 1)
            );
            assert_eq!(game.items.cursors, items);
            assert_line(&game, lines[suspect]);
            assert_eq!(
                (
                    game.subtitles.channels[0].color,
                    game.subtitles.channels[0].cardinal_outline,
                    game.subtitles.channels[0].diagonal_outline
                ),
                (0xE0, 0x99, 0x80)
            );
            for object in pair {
                let (base, index) = if object < 32 {
                    (0x6919C, object - 20)
                } else {
                    (0x691CC, object - 32)
                };
                assert_eq!(table(&game, base, index).unwrap(), 99);
                assert!(!game.scene.object_drawn(object));
            }
            for address in [0x69270, 0x69274, 0x69278, 0x6927C, 0x69280, 0x69284] {
                assert_eq!(get(&game, address), 99);
            }
        }
    }
}

#[test]
fn incomplete_and_wrong_combinations_have_different_cleanup_and_timer_behavior() {
    for side in [false, true] {
        let Some(mut game) = fixture(0) else { return };
        put_side(&mut game, side, 20);
        game.flags[0xCE] = 2;
        game.scene.disable_slot(3);
        game.room.deadlines[1] = 1212;
        let old = game.flags;
        loc47::handle(&mut game, 6, 6).unwrap();
        assert_eq!(game.flags, old);
        assert_eq!(
            (game.room.deadlines[1], game.room.deadlines[5]),
            (1212, 1010)
        );
        assert_eq!(game.scene.hotspots[47][3].enabled, 0);
        assert!(game.scene.object_drawn(20));
    }
    let Some(mut game) = fixture(0) else { return };
    set(&mut game, 0x69264, 0);
    put_side(&mut game, false, 20);
    put_side(&mut game, true, 21);
    let rows = game.flags[0x2CC..0x36C].to_vec();
    loc47::handle(&mut game, 6, 6).unwrap();
    assert_eq!(game.flags[0x2CC..0x36C], rows);
    assert_eq!(game.flags[0x23E], 0);
    assert_eq!(game.flags[0x267], 0);
    assert!(game.scene.object_drawn(0x29));
    assert!(!game.scene.object_drawn(20));
    assert!(!game.scene.object_drawn(21));
    assert_eq!(
        (
            get(&game, 0x69270),
            get(&game, 0x69274),
            game.room.deadlines[1],
            game.room.deadlines[5]
        ),
        (99, 99, 1035, 1010)
    );
}

#[test]
fn descending_tail_limits_follow_jump_table_then_refresh_discovered_maxima() {
    for suspect in 1..=9 {
        let Some(mut game) = fixture(0) else { return };
        game.room.board.removed_tail = 9 - suspect;
        set(&mut game, 0x69264, suspect);
        let pair = PAIRS[usize::try_from(suspect).unwrap()];
        put_side(&mut game, false, pair[0]);
        put_side(&mut game, true, pair[1]);
        loc47::handle(&mut game, 6, 6).unwrap();
        let statement = if suspect >= 3 {
            suspect + 1
        } else if suspect == 2 {
            2
        } else {
            0
        };
        assert_eq!(
            (
                game.room.board.removed_tail,
                game.room.board.suspect_limit,
                game.room.board.statement_limit,
                game.room.board.clue_limit
            ),
            (10 - suspect, suspect - 1, statement, (suspect - 3).max(0))
        );
    }
    let Some(mut game) = fixture(0) else { return };
    available(&mut game);
    set(&mut game, 0x69264, 9);
    put_side(&mut game, false, 31);
    put_side(&mut game, true, 39);
    loc47::handle(&mut game, 6, 6).unwrap();
    assert_eq!(
        (
            game.room.board.removed_tail,
            game.room.board.suspect_limit,
            game.room.board.statement_limit,
            game.room.board.clue_limit
        ),
        (1, 9, 11, 6)
    );
    for removed in [-1, 1, 9, i32::MAX] {
        let Some(mut game) = fixture(0) else { return };
        game.room.board.removed_tail = removed;
        set(&mut game, 0x69264, 9);
        put_side(&mut game, false, 31);
        put_side(&mut game, true, 39);
        loc47::handle(&mut game, 6, 6).unwrap();
        assert_eq!(game.room.board.removed_tail, removed);
        assert_eq!(game.room.board.clue_limit, 7);
    }
}

#[test]
fn strict_signed_deadlines_and_zero_sentinel_control_result_indicators() {
    for (deadline, now, due) in [
        (1000, 1000, false),
        (1000, 1001, true),
        (0, 1, false),
        (u32::MAX, 1, true),
        (0x7FFF_FFFF, 0x8000_0000, false),
        (0x8000_0000, 0x7FFF_FFFF, true),
    ] {
        let Some(mut game) = fixture(0) else { return };
        game.room.deadlines[1] = deadline;
        game.room.deadlines[5] = deadline;
        game.clock.ticks = now;
        for object in 0x28..=0x2A {
            game.scene.show_object(object);
        }
        loc47::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], if due { 0 } else { deadline });
        assert_eq!(game.room.deadlines[5], if due { 0 } else { deadline });
        for object in 0x28..=0x2A {
            assert_eq!(game.scene.object_drawn(object), !due);
        }
    }
}

#[test]
fn tutorial_chain_uses_absolute_actor_heads_and_dialogue_gates_world_timers() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x97] = 4;
        loc47::handle(&mut game, -1, 0).unwrap();
        assert_eq!(game.flags[0x97], 5);
        assert_eq!(game.room.deadlines[2], 1040);
        game.clock.ticks = 1040;
        loc47::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks = 1041;
        loc47::frame(&mut game).unwrap();
        let idle = if actor == 0 { 0x5A } else { 0x5C };
        assert_eq!(
            (game.dialogue.item, game.room.deadlines[3], game.flags[0xB2]),
            (0x94, 1061, 1)
        );
        assert_eq!(
            (
                game.dialogue.actor,
                game.dialogue.player_listen,
                game.dialogue.player_talk
            ),
            (idle, idle, idle + 1)
        );
        for object in 0x5A..=0x5D {
            assert_eq!(position(&game, object), (100, 107));
        }
        game.clock.ticks = 1062;
        game.frame_step().unwrap();
        assert_eq!(game.room.deadlines[3], 1061);
        assert_eq!(game.dialogue.item, 0x94);
        game.end_dialogue();
        game.frame_step().unwrap();
        assert_eq!(
            (game.dialogue.item, game.room.deadlines[4], game.flags[0xCC]),
            (0x95, 1082, 1)
        );
        game.scene.objects[47][0x48].drawn = 1;
        game.clock.ticks = 1083;
        game.frame_step().unwrap();
        assert_eq!(game.room.deadlines[4], 1082);
        assert_eq!(game.scene.objects[47][0x48].drawn, 1);
        game.end_dialogue();
        loc47::frame(&mut game).unwrap();
        assert_eq!(game.flags[0xCC], 0);
        assert_eq!(game.scene.objects[47][0x48].drawn, 0);
        assert_eq!(get(&game, 0x68F84), 0);
        assert_eq!(game.room.deadlines[4], 0);
        for object in [0x49, 0x4C, 0x5A, 0x5B, 0x5C, 0x5D] {
            assert!(!game.scene.object_drawn(object));
        }
    }
    for (chapter, stage) in [(0, 4), (2, 4), (1, 3), (1, 5), (1, 255)] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0x10] = chapter;
        game.flags[0x97] = stage;
        loc47::handle(&mut game, -1, 0).unwrap();
        assert_eq!(game.flags[0x97], stage);
        assert_eq!(game.room.deadlines[2], 0);
    }
}

#[test]
fn tutorial_tables_lines_and_shifted_voice_assets_match_shipping_data() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        for (scene, table, count) in [(0x94, 0x861B8, 22), (0x95, 0x86294, 20)] {
            game.start_item(scene);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(game.dialogue.prefix, "ca");
            assert_eq!(dialogue::voice_id(scene), scene + 1);
            let raw = game.data.exe.va_slice(table, count * 10).unwrap();
            for (line, row) in game.dialogue.lines.iter().zip(raw.as_chunks::<10>().0) {
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(row[..4].try_into().unwrap())
                );
                assert_eq!(line.npc, row[4] == 1);
                let text = game
                    .data
                    .exe
                    .data_disp_string(u32::from_le_bytes(row[6..].try_into().unwrap()))
                    .unwrap();
                assert_eq!(
                    line.text
                        .chars()
                        .map(crate::video::to_cp437)
                        .collect::<Vec<_>>(),
                    text.chars()
                        .map(|c| u8::try_from(c).unwrap())
                        .collect::<Vec<_>>()
                );
                if line.voc_no != 99 {
                    let prefix = if line.npc {
                        "ca"
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    VocSample::parse(
                        game.data
                            .voc_bytes(&format!("{prefix}{}_{}.voc", scene + 1, line.voc_no))
                            .unwrap(),
                    )
                    .unwrap();
                }
            }
        }
    }
}

#[test]
fn first_case_success_returns_through_room_loader_and_unlocks_chapter_two_for_both_actors() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x97] = 5;
        // Bounded success fixture: discovery is supplied, not claimed as a story traversal.
        game.flags[0x25D] = 1;
        game.flags[0x251] = 1;
        game.items.cursors[0x53] = 1;
        for item in [0x2A, 0x4D, 0x4E] {
            game.items.cursors[item] = 1;
        }
        loc47::handle(&mut game, -1, 0).unwrap();
        loc47::handle(&mut game, 6, 2).unwrap();
        set(&mut game, 0x68F90, 0x53);
        loc47::handle(&mut game, 6, 3).unwrap();
        loc47::handle(&mut game, 6, 6).unwrap();
        assert_eq!(game.flags[0x267], 1);
        loc47::handle(&mut game, 6, 7).unwrap();
        assert_eq!(game.scene.location, 19);
        assert!(game.is_blocked());
        assert_eq!(game.flags[0xCD], 0);
        assert_eq!(get(&game, 0x68F90), 0);
        for _ in 0..180 {
            if !game.is_blocked() {
                break;
            }
            game.tick().unwrap();
        }
        assert!(!game.is_blocked());
        // Execute the actual parent-room branch and its interlude continuation.
        loc19::frame(&mut game).unwrap();
        assert_eq!(
            (game.flags[0x268], game.flags[0x58], game.dialogue.item),
            (1, 1, 0x34)
        );
        for item in [0x2A, 0x4E, 0x53] {
            assert!(game.items.cursors[item] == 0);
        }
        assert!(game.items.cursors[0x4D] != 0);
        let deadline = game.room.deadlines[1];
        game.clock.ticks = deadline;
        loc19::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x10], 1);
        game.clock.ticks = deadline.wrapping_add(1);
        game.end_dialogue();
        loc19::frame(&mut game).unwrap();
        assert_eq!(
            (game.flags[0x10], game.scene.location, game.input.cursor),
            (2, 48, 0x54)
        );
        assert!(game.is_blocked());
    }
}

//! The circus wagons (room 9), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc09};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original assets");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 9, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.scene.location = 9;
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.actors.walk_destination = None;
}

fn assert_original_line(game: &Game, displacement: u32) {
    let expected: Vec<u8> = game
        .data
        .exe
        .data_disp_string(displacement)
        .unwrap()
        .chars()
        .map(|ch| u8::try_from(ch).unwrap())
        .collect();
    let actual: Vec<u8> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn original_dispatch_tables_select_only_room_nine_and_keep_its_resources() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FADBu32), (0x3FCF4, 0x2FDF0u32)] {
        let raw = game.data.exe.va_slice(table, 48 * 4).unwrap();
        let selected: Vec<usize> = raw
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(index, bytes)| (u32::from_le_bytes(*bytes) == target).then_some(index))
            .collect();
        assert_eq!(selected, [9]);
    }
    assert_eq!(game.scene.overlay.palettes[9], (10, "loc06.pal".into()));
    assert_eq!(game.scene.hotspots[9][14].polygon, 66);
    assert_eq!(game.scene.hotspots[9][15].enabled, 0);
}

#[test]
fn chapter_one_entry_has_exact_kitchen_and_photo_gates() {
    for (stage, item, show, photographed) in [
        (0, false, 0, false),
        (1, true, 9, false),
        (2, false, 10, true),
        (2, true, 10, false),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[0x5F] = stage;
        game.items.cursors[0x26] = u8::from(item);
        game.flags[0xA0] = show;
        game.flag_set(0x259, photographed);
        game.flags[0x3A..=0x3C].fill(1);
        enter(&mut game);
        assert_eq!(game.flags[0x5F], if stage == 2 { 2 } else { 0 });
        assert_eq!(
            game.room.deadlines[3],
            if stage == 2 && item { 1020 } else { 0 }
        );
        assert_eq!(game.room.deadlines[2], if photographed { 0 } else { 1050 });
        assert_eq!(game.scene.hotspots[9][3].enabled, i16::from(show < 10));
        assert_eq!(game.scene.object_drawn(0x51), show < 10);
        assert_eq!(&game.flags[0x3A..=0x3C], &[0, 0, 0]);
        assert_eq!(game.scene.hotspots[9][1].enabled, 0);
        assert_eq!(game.scene.hotspots[9][2].enabled, 0);
    }
}

#[test]
fn gerda_visibility_requires_the_original_open_interval() {
    for chapter in [1, 2, 3, 4, 5] {
        for stage in [4, 5, 8, 9] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            game.flags[0xA1] = stage;
            enter(&mut game);
            let visible = chapter == 2 && (5..9).contains(&stage);
            assert_eq!(game.scene.hotspots[9][2].enabled, i16::from(visible));
            assert_eq!(game.scene.object_drawn(0x54), visible);
            assert_eq!(game.scene.object_drawn(0x56), visible);
        }
    }
}

#[test]
fn chapter_five_viktor_entry_changes_walk_coordinates_and_greeting_once() {
    for actor in [0, 0x24] {
        for hidden in [false, true] {
            let Some(mut game) = fixture(5, actor) else {
                return;
            };
            game.flag_set(0xCB, hidden);
            enter(&mut game);
            let walk = game.actors.walk[9];
            assert_eq!((walk.x, walk.y, walk.cur_x, walk.cur_y), (161, 89, 161, 89));
            assert_eq!(game.scene.object_drawn(0x57), !hidden);
            assert_eq!(game.scene.object_drawn(0x58), !hidden);
            assert_eq!(game.room.viktor_deadline, 1040);
            game.clock.ticks = 1040;
            loc09::frame(&mut game).unwrap();
            assert_eq!(game.flags[0xC9], 0, "deadline equality does not fire");
            game.clock.ticks = 1041;
            loc09::frame(&mut game).unwrap();
            assert_eq!(game.flags[0xC9], 1);
            assert_eq!(game.room.viktor_deadline, 0);
            assert_eq!(game.dialogue.item, 0x12);
            assert_eq!(game.dialogue.player_talk, actor + 8);
            assert_eq!(game.dialogue.player_listen, actor + 1);
            game.enter_location(9).unwrap();
            assert_eq!(
                game.room.viktor_deadline, 0,
                "loader reset and greeted gate"
            );
        }
    }
}

#[test]
fn door_toggles_gate_walks_and_busy_clicks_do_not_change_channels() {
    for (slot, flag, object, destination, side) in [
        (6, 0x3A, 0x50, 20, 2),
        (8, 0x3B, 0x60, 26, 2),
        (10, 0x3C, 0x61, 19, 2),
    ] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        game.subtitles.channels[0].color = 7;
        game.actors.actor_swap_deadline = 1100;
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 0);
        assert_eq!(game.subtitles.channels[0].color, 7);
        game.actors.actor_swap_deadline = 0;
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert!(game.scene.object_drawn(object));
        assert_eq!(game.flags[flag], 1);
        assert_eq!(game.subtitles.channels[0].color, 0xE0);
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert!(!game.scene.object_drawn(object));
        assert_eq!(game.flags[flag], 0);
        locations::dispatch(&mut game, 6, slot).unwrap();
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(destination));
        assert_eq!(game.actors.walk_deadline, 1035);
        assert_eq!(
            game.actors.companion,
            game.actors.player_object_base + if side == 2 { 0x14 } else { 0x13 }
        );
    }
}

#[test]
fn original_busy_list_preserves_actor_relative_and_absolute_object_ids() {
    let Some(game) = fixture(1, 0) else { return };
    let raw = game.data.exe.va_slice(0x865D8, 20).unwrap();
    let words: Vec<i32> = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|word| i32::from_le_bytes(*word))
        .collect();
    assert_eq!(words, [0x22, 0x1D, 0x5C, 0x5B, 4]);
    assert_eq!(
        game.data.exe.va_slice(0x17C24, 11).unwrap(),
        &[0x66, 0x83, 0xBC, 0x86, 0x9E, 0xD2, 0x02, 0, 1, 0x75, 0x0A],
        "busy service compares the drawn WORD to exactly one"
    );
}

#[test]
fn each_source_busy_pose_blocks_only_drawn_one_before_colors_and_actions() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        for object in &mut game.scene.objects[9] {
            object.drawn = 0;
        }
        for object in [actor + 0x22, actor + 0x1D, 0x5C, 0x5B] {
            for drawn in [-1, 0, 1, 2] {
                game.scene.objects[9][usize::try_from(object).unwrap()].drawn = drawn;
                game.scene.objects[9][0x50].drawn = 0;
                game.flags[0x3A] = 0;
                game.subtitles.channels[0].color = 31;
                game.subtitles.channels[0].cardinal_outline = 47;
                game.subtitles.channels[0].diagonal_outline = 59;
                loc09::handle(&mut game, 6, 6).unwrap();
                let blocked = drawn == 1;
                assert_eq!(game.flags[0x3A], u8::from(!blocked));
                assert_eq!(game.scene.objects[9][0x50].drawn, i16::from(!blocked));
                assert_eq!(
                    (
                        game.subtitles.channels[0].color,
                        game.subtitles.channels[0].cardinal_outline,
                        game.subtitles.channels[0].diagonal_outline
                    ),
                    if blocked {
                        (31, 47, 59)
                    } else {
                        (0xE0, 0x99, 0x80)
                    },
                    "actor {actor}, object {object}, drawn {drawn}"
                );
                game.scene.objects[9][usize::try_from(object).unwrap()].drawn = 0;
            }
        }
    }
}

#[test]
fn busy_list_does_not_invent_guards_for_other_actors_or_fall_entry_pose() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        for object in &mut game.scene.objects[9] {
            object.drawn = 0;
        }
        let other_actor = if actor == 0 { 0x24 } else { 0 };
        for object in [actor + 0x11, other_actor + 0x22, other_actor + 0x1D, 0x5D] {
            game.scene.objects[9][usize::try_from(object).unwrap()].drawn = 1;
            game.flags[0x3A] = 0;
            loc09::handle(&mut game, 6, 6).unwrap();
            assert_eq!(game.flags[0x3A], 1, "unlisted object {object}");
            game.scene.objects[9][usize::try_from(object).unwrap()].drawn = 0;
        }
    }
}

#[test]
fn every_movement_timer_precedes_pose_checks_and_channel_setup() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    for object in &mut game.scene.objects[9] {
        object.drawn = 0;
    }
    for timer in 0..3 {
        for value in [1, u32::MAX] {
            game.actors.walk_deadline = if timer == 0 { value } else { 0 };
            game.actors.arrival_deadline = if timer == 1 { value } else { 0 };
            game.actors.actor_swap_deadline = if timer == 2 { value } else { 0 };
            game.subtitles.channels[0].color = 31;
            loc09::handle(&mut game, 6, 6).unwrap();
            assert_eq!(game.flags[0x3A], 0);
            assert_eq!(game.subtitles.channels[0].color, 31);
        }
    }
}

#[test]
fn chapter_exits_follow_original_tables_and_invalid_chapters_do_nothing() {
    for chapter in 0..=6 {
        for (slot, targets) in [(12, [1, 35, 37, 39, 41]), (14, [4, 5, 6, 7, 8])] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            enter(&mut game);
            locations::dispatch(&mut game, 4, slot).unwrap();
            assert_eq!(
                game.actors.walk_destination,
                targets.get(usize::from(chapter.wrapping_sub(1))).copied()
            );
        }
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    locations::dispatch(&mut game, 4, 13).unwrap();
    assert_eq!(game.actors.walk_destination, Some(10));
}

#[test]
fn chapter_one_trap_is_a_local_animation_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flag_set(0x259, true);
        enter(&mut game);
        locations::dispatch(&mut game, 6, 8).unwrap();
        locations::dispatch(&mut game, 4, 8).unwrap();
        assert_eq!(game.scene.location, 9);
        assert_eq!(game.actors.walk_destination, None);
        assert_eq!(game.actors.walk[9].cur_actor, actor + 1);
        assert!(game.scene.object_drawn(actor + 0x11));
        assert_eq!(game.room.deadlines[0], 1030);
        assert_eq!(game.actors.idle_deadline, 1150);
        game.clock.ticks = 1030;
        loc09::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], 1030);
        game.clock.ticks = 1031;
        loc09::frame(&mut game).unwrap();
        let falling = if actor == 0 { 0x5C } else { 0x5B };
        assert!(game.scene.object_drawn(falling));
        assert_eq!(game.scene.frame[usize::try_from(falling).unwrap()], 0);
        assert_eq!(game.room.deadlines[5], 1081);
        locations::dispatch(&mut game, 4, 13).unwrap();
        assert_eq!(
            game.actors.walk_destination, None,
            "falling sprite blocks the exit"
        );
        game.clock.ticks = 1082;
        loc09::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x5B));
        assert!(!game.scene.object_drawn(0x5C));
        assert!(game.scene.object_drawn(actor + 1));
        locations::dispatch(&mut game, 4, 13).unwrap();
        assert_eq!(game.actors.walk_destination, Some(10));
    }
}

#[test]
fn photograph_sequence_uses_shared_timer_and_preserves_deadline_order() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        game.clock.ticks = 1051;
        loc09::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x259], 1);
        assert!(game.scene.object_drawn(actor + 0x1D));
        assert_eq!(game.room.rental.greeting_deadline, 1101);
        assert_eq!(game.actors.idle_deadline, 1201);
        locations::dispatch(&mut game, 4, 13).unwrap();
        assert_eq!(
            game.actors.walk_destination, None,
            "photograph pose blocks the exit"
        );
        game.clock.ticks = 1101;
        loc09::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x5D));
        game.clock.ticks = 1102;
        loc09::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(actor + 0x1D));
        assert!(game.scene.object_drawn(0x5D));
        assert_eq!(game.actors.walk[9].cur_actor, game.actors.walk[9].actor);
        assert_eq!(game.room.deadlines[4], 1252);
        game.clock.ticks = 1253;
        loc09::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x5D));
        locations::dispatch(&mut game, 4, 13).unwrap();
        assert_eq!(game.actors.walk_destination, Some(10));
        game.enter_location(9).unwrap();
        assert_eq!(
            game.room.deadlines[2], 0,
            "photograph is not rearmed on reentry"
        );
    }
}

#[test]
fn kitchen_pose_precedes_blocking_room_change_and_returns_to_remaining_checks() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x5F] = 2;
    game.items.cursors[0x26] = 1;
    game.flag_set(0x259, true);
    enter(&mut game);
    game.clock.ticks = 1021;
    loc09::frame(&mut game).unwrap();
    assert!(game.scene.object_drawn(0x22));
    assert_eq!(game.room.deadlines[1], 1051);
    assert_eq!(game.scene.location, 9);
    locations::dispatch(&mut game, 4, 13).unwrap();
    assert_eq!(
        game.actors.walk_destination, None,
        "kitchen pose blocks the other exit"
    );
    game.clock.ticks = 1052;
    game.room.deadlines[2] = 1;
    loc09::frame(&mut game).unwrap();
    assert!(game.is_blocked());
    assert_eq!(game.scene.location, 20);
    assert_eq!(game.flags[0x3D], 1);
    assert_eq!(
        game.room.deadlines[2], 0,
        "room loader resets this before the caller tail"
    );
    for _ in 0..40 {
        if !game.is_blocked() {
            break;
        }
        game.tick().unwrap();
    }
    assert!(!game.is_blocked());
    assert_eq!(game.scene.location, 20);
}

#[test]
fn pig_collection_wraps_byte_count_and_enters_room_nineteen_only_at_three() {
    for count in [0, 1, 2, 3, 255] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x65] = 6;
        game.flags[0x97] = count;
        enter(&mut game);
        assert!(game.scene.object_drawn(0x5F));
        assert_eq!(game.scene.hotspots[9][15].enabled, 1);
        locations::dispatch(&mut game, 6, 15).unwrap();
        assert_eq!(game.flags[0x97], count.wrapping_add(1));
        assert_eq!(game.flags[0xAC], 1);
        assert_eq!(game.scene.hotspots[9][15].enabled, 0);
        assert_eq!(game.scene.objects[9][0x5F].drawn, 0);
        assert_eq!(game.input.cursor, 9);
        assert!(game.items.cursors[9] == 0);
        assert_eq!(game.scene.location, if count == 2 { 19 } else { 9 });
        assert_eq!(game.flags[0x65], if count == 2 { 7 } else { 6 });
    }
}

#[test]
fn room_lines_match_original_cp437_bytes() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    for (slot, cursor, displacement) in [
        (0, 7, 0x4B0A4),
        (2, 7, 0x4B0C8),
        (3, 5, 0x4B0E4),
        (3, 7, 0x4B11C),
        (4, 7, 0x4B13C),
        (5, 7, 0x4B160),
        (6, 7, 0x4B17C),
        (7, 7, 0x4B198),
        (8, 7, 0x4B1C0),
        (9, 7, 0x4B1F0),
        (10, 7, 0x4B228),
        (11, 7, 0x4B25C),
        (12, 7, 0x4B290),
        (13, 7, 0x4B2B4),
        (14, 7, 0x4B310),
        (15, 7, 0x4B088),
    ] {
        locations::dispatch(&mut game, cursor, slot).unwrap();
        assert_original_line(&game, displacement);
    }
}

#[test]
fn both_dialogues_extract_original_lines_voices_and_distinct_player_heads() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        for (id, count, prefix, table, color) in [
            (0x11, 14, "ge", 0x83404, 0xD0),
            (0x12, 17, "ot", 0x83490, 0xD0),
        ] {
            let lines = dialogue::read_script(&game.data.exe, table, count).unwrap();
            assert_eq!(dialogue::dialogue_def(id, 0), Some((prefix, table)));
            for line in &lines {
                if line.voc_no == 99 {
                    continue;
                }
                let voice_prefix = if line.npc {
                    prefix
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let voice = format!("{voice_prefix}{id}_{}.voc", line.voc_no);
                // The voice loader uses decimal dialogue IDs.
                let bytes = game
                    .data
                    .voc_bytes(&voice)
                    .unwrap_or_else(|_| panic!("missing {voice}"));
                VocSample::parse(bytes).unwrap();
            }
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(game.dialogue.npc_color, color);
            assert_eq!(game.dialogue.player_talk, actor + 8);
            assert_eq!(game.dialogue.player_listen, actor + 1);
            game.end_dialogue();
        }
    }
}

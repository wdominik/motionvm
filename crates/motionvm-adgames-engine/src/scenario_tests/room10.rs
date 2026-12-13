//! The rear circus wagons (room 10), held to its handler in the disassembly, on
//! the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc10};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 10, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.scene.location = 10;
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
fn original_dispatch_is_unique_and_tables_keep_the_mailbox_and_door_geometry() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FAE9u32), (0x3FCF4, 0x2FDF7u32)] {
        let raw = game.data.exe.va_slice(table, 48 * 4).unwrap();
        let indices: Vec<usize> = raw
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(index, raw)| (u32::from_le_bytes(*raw) == target).then_some(index))
            .collect();
        assert_eq!(indices, [10]);
    }
    assert_eq!(game.scene.overlay.palettes[10], (11, "loc07.pal".into()));
    assert_eq!((game.actors.walk[10].x, game.actors.walk[10].y), (126, 95));
    enter(&mut game);
    for (slot, x, y) in [(4, 265, 105), (6, 40, 95), (10, 230, 110)] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(game.hit_test(), slot);
    }
}

#[test]
fn entry_resets_only_the_original_common_state_and_keeps_hidden_pig_quirks() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    for object in [0x50, 0x58, 0x56, 0x57, 0x5C, 0x55] {
        game.scene.show_object(object);
    }
    game.flags[0x3E..=0x3F].fill(1);
    game.scene.enable_slot(0);
    game.scene.enable_slot(1);
    game.scene.enable_slot(8);
    game.scene.disable_slot(9);
    game.scene.disable_slot(10);
    enter(&mut game);
    for object in [0x50, 0x58, 0x56, 0x57] {
        assert!(!game.scene.object_drawn(object));
    }
    assert!(game.scene.object_drawn(0x55));
    assert!(game.scene.object_drawn(0x5C));
    assert_eq!(&game.flags[0x3E..=0x3F], &[0, 0]);
    assert_eq!(game.scene.hotspots[10][0].enabled, 0);
    for slot in [1, 8, 9, 10] {
        assert_eq!(game.scene.hotspots[10][slot].enabled, 1);
    }
}

#[test]
fn chapter_one_entry_uses_the_exact_item_and_leaves_mailbox_flags_untouched() {
    for enabled in [false, true] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.items.cursors[0x2A] = u8::from(enabled);
        enter(&mut game);
        assert!(game.scene.object_drawn(0x51));
        assert_eq!(&game.flags[0x42..=0x46], &[0; 5]);
        if enabled {
            assert_original_line(&game, 0x4B33C);
        } else {
            assert!(game.subtitles.channels[0].text.is_empty());
        }
        locations::dispatch(&mut game, 6, 2).unwrap();
        assert_eq!(&game.flags[0x42..=0x46], &[0; 5]);
        assert!(game.scene.object_drawn(0x51));
    }
}

#[test]
fn chapter_two_alfred_visibility_and_mailbox_initialization_are_independent() {
    for stage in [0, 1, 2, 3, 255] {
        for initialized in [false, true] {
            let Some(mut game) = fixture(2, 0) else {
                return;
            };
            game.flags[0xA1] = stage;
            game.flag_set(0x41, initialized);
            game.scene.show_object(0x51);
            enter(&mut game);
            assert_eq!(game.scene.object_drawn(0x58), (1..3).contains(&stage));
            assert_eq!(
                game.scene.hotspots[10][0].enabled,
                i16::from((1..3).contains(&stage))
            );
            assert!(game.flag(0x41));
            assert_eq!(game.flag(0x45), !initialized);
            assert_eq!(game.scene.object_drawn(0x54), !initialized);
            assert_eq!(game.scene.object_drawn(0x51), initialized);
        }
    }
}

#[test]
fn later_chapter_entry_preserves_nonexclusive_mailbox_bytes() {
    let Some(mut third) = fixture(3, 0) else {
        return;
    };
    third.flags[0x40..=0x46].fill(1);
    enter(&mut third);
    assert_eq!(&third.flags[0x40..=0x46], &[1, 1, 0, 1, 1, 1, 1]);
    for initialized in [false, true] {
        for stage in [4, 5, 6] {
            let Some(mut game) = fixture(5, 0) else {
                return;
            };
            game.flag_set(0x41, initialized);
            game.flags[0xA4] = stage;
            game.flag_set(0x40, true);
            game.flag_set(0x44, true);
            enter(&mut game);
            let fires = !initialized && stage == 5;
            assert_eq!(game.flag(0x40), !fires);
            assert_eq!(game.flag(0x44), !fires);
            assert_eq!(game.flag(0x45), fires);
            assert_eq!(game.flag(0x46), fires);
            assert_eq!(game.scene.object_drawn(0x54), fires);
        }
    }
}

#[test]
fn doors_require_open_state_and_exits_keep_exact_rooms_and_sides() {
    for (slot, flag, object, target, side) in [(4, 0x3E, 0x56, 21, 1), (6, 0x3F, 0x57, 25, 2)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 1);
        assert!(game.scene.object_drawn(object));
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 0);
        assert!(!game.scene.object_drawn(object));
        locations::dispatch(&mut game, 6, slot).unwrap();
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(target));
        assert_eq!(
            game.actors.companion,
            game.actors.player_object_base + if side == 2 { 0x14 } else { 0x13 }
        );
    }
    for (slot, target) in [(9, 11), (10, 9), (11, 14)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(target));
        assert_eq!(game.actors.companion, game.actors.player_object_base + 0x13);
    }
    for chapter in [0, 1, 2, 5, 255] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        enter(&mut game);
        locations::dispatch(&mut game, 4, 7).unwrap();
        if chapter == 1 {
            assert_eq!(game.actors.walk_destination, None);
            assert_original_line(&game, 0x4B5C8);
        } else {
            assert_eq!(game.actors.walk_destination, Some(24));
            assert_eq!(game.actors.companion, game.actors.player_object_base + 0x13);
        }
    }
}

#[test]
fn mailbox_toggles_take_the_first_true_branch_and_do_not_disable_letter_on_close() {
    for (active, hidden, shown, new, enable) in [
        (0x42, 0x51, 0x52, 0x43, false),
        (0x43, 0x52, 0x51, 0x42, false),
        (0x44, 0x53, 0x52, 0x43, false),
        (0x45, 0x54, 0x55, 0x46, true),
        (0x46, 0x55, 0x54, 0x45, false),
    ] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        enter(&mut game);
        game.flags[active..=0x46].fill(1);
        game.scene.show_object(hidden);
        locations::dispatch(&mut game, 6, 2).unwrap();
        assert_eq!(game.flags[active], 0);
        assert_eq!(game.flags[new], 1);
        assert!(!game.scene.object_drawn(hidden));
        assert!(game.scene.object_drawn(shown));
        assert_eq!(game.scene.hotspots[10][1].enabled, i16::from(enable));
    }
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    enter(&mut game);
    locations::dispatch(&mut game, 6, 2).unwrap();
    assert_eq!(game.scene.hotspots[10][1].enabled, 1);
    locations::dispatch(&mut game, 6, 2).unwrap();
    assert_eq!(
        game.scene.hotspots[10][1].enabled, 1,
        "closing keeps the slot enabled"
    );
}

#[test]
fn letter_pickup_uses_the_reach_pose_and_protagonist_specific_script_or_line() {
    for actor in [0, 0x24] {
        for chapter in [2, 5] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            enter(&mut game);
            game.scene.enable_slot(1);
            game.scene.show_object(0x55);
            locations::dispatch(&mut game, 6, 1).unwrap();
            assert!(game.items.cursors[0x3C] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.walk[10].cur_actor, actor + 0x0F);
            assert_eq!(game.actors.swap_actor, actor + 0x19);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(game.scene.hotspots[10][1].enabled, 0);
            assert!(!game.scene.object_drawn(0x55));
            assert!(game.scene.object_drawn(0x51));
            assert!(game.flag(0x40));
            assert!(game.flag(0x44));
            assert!(!game.flag(0x46));
            if chapter == 5 {
                assert_eq!(game.dialogue.item, 0);
                assert_eq!(game.room.deadlines[4], 0);
                assert_original_line(&game, if actor == 0 { 0x4B3EC } else { 0x4B438 });
            } else {
                assert_eq!(game.dialogue.item, 0x8E);
                assert_eq!(game.room.deadlines[4], 1150);
                assert_eq!(game.dialogue.player_talk, actor + 0x20);
                assert_eq!(game.dialogue.player_listen, actor + 2);
                assert!(game.scene.object_drawn(0x50));
                let typ = usize::try_from(
                    game.scene.objects[10][usize::try_from(actor + 0x20).unwrap()].typ,
                )
                .unwrap();
                let (_, x, y) = game.scene.types[typ].slots[0];
                assert_eq!((i32::from(x), i32::from(y)), (126, 95));
            }
        }
    }
}

#[test]
fn alfred_talk_gate_and_hat_animation_keep_distinct_state_changes() {
    for stage in [0, 1, 2, 3, 255] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        enter(&mut game);
        game.flags[0xA1] = stage;
        locations::dispatch(&mut game, 5, 0).unwrap();
        if stage < 3 {
            assert_eq!(game.dialogue.item, 0x13);
            assert_eq!(game.flags[0xA1], 2);
        } else {
            assert_eq!(game.dialogue.item, 0);
            assert_eq!(game.flags[0xA1], stage);
            assert_original_line(&game, 0x4B368);
        }
    }
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    enter(&mut game);
    game.items.cursors[0x2E] = 1;
    locations::dispatch(&mut game, 0x2E, 0).unwrap();
    assert_eq!(game.room.deadlines[1], 1050);
    assert_eq!(game.actors.idle_deadline, 1150);
    assert_eq!(game.flags[0xA1], 3);
    assert!(
        game.items.cursors[0x2E] != 0,
        "removal belongs to the later frame body"
    );
    assert!(!game.scene.object_drawn(0x58));
    assert!(game.scene.object_drawn(0x59));
    assert_eq!(game.dialogue.item, 0);
}

#[test]
fn hat_deadlines_are_strict_and_start_the_original_conversation_before_pose_timers() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        enter(&mut game);
        game.items.cursors[0x2E] = 1;
        locations::dispatch(&mut game, 0x2E, 0).unwrap();
        game.clock.ticks = 1050;
        loc10::frame(&mut game);
        assert!(game.items.cursors[0x2E] != 0);
        assert_eq!(game.room.deadlines[1], 1050);
        game.clock.ticks = 1051;
        loc10::frame(&mut game);
        assert!(game.items.cursors[0x2E] == 0);
        assert!(game.items.cursors[6] == 0);
        assert_eq!(game.input.cursor, 6);
        assert_eq!(game.actors.walk[10].cur_actor, actor + 1);
        assert_eq!(game.dialogue.item, 0x14);
        assert_eq!(game.room.deadlines[2], 1071);
        assert!(game.scene.object_drawn(0x58));
        game.end_dialogue();
        game.clock.ticks = 1071;
        loc10::frame(&mut game);
        assert_eq!(game.room.deadlines[2], 1071);
        game.scene.frame[0x59] = 7;
        game.clock.ticks = 1072;
        loc10::frame(&mut game);
        assert!(!game.scene.object_drawn(0x58));
        assert!(game.scene.object_drawn(0x59));
        assert_eq!(game.scene.frame[0x59], 0);
        assert_eq!(game.room.deadlines[3], 1092);
        game.clock.ticks = 1093;
        loc10::frame(&mut game);
        assert!(!game.scene.object_drawn(0x59));
        assert!(game.scene.object_drawn(0x58));
    }
}

#[test]
fn frame_continues_after_starting_dialogue_and_obeys_signed_deadline_comparison() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    enter(&mut game);
    game.scene.show_object(0x50);
    game.room.deadlines[1..=4].fill(999);
    loc10::frame(&mut game);
    assert_eq!(game.dialogue.item, 0x14);
    assert_eq!(
        game.room.deadlines[2], 1020,
        "first timer replaces the already due second timer"
    );
    assert_eq!(
        game.room.deadlines[3], 0,
        "third timer still executes after dialogue starts"
    );
    assert_eq!(game.room.deadlines[4], 0);
    assert!(!game.scene.object_drawn(0x50));
    game.scene.show_object(0x50);
    game.room.deadlines[4] = 0x7FFF_FFFF;
    game.clock.ticks = 0x8000_0000;
    loc10::frame(&mut game);
    assert!(
        game.scene.object_drawn(0x50),
        "signed-positive deadline is not before signed-negative now"
    );
    game.room.deadlines[4] = 0xFFFF_FFF0;
    game.clock.ticks = 0;
    loc10::frame(&mut game);
    assert!(!game.scene.object_drawn(0x50));
}

#[test]
fn pig_count_wraps_and_only_the_third_collection_enters_the_office() {
    for count in [0u8, 1, 2, 3, 255] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x65] = 6;
        game.flags[0x97] = count;
        enter(&mut game);
        assert!(game.scene.object_drawn(0x5C));
        assert_eq!(game.scene.hotspots[10][8].enabled, 1);
        locations::dispatch(&mut game, 6, 8).unwrap();
        assert_eq!(game.flags[0x97], count.wrapping_add(1));
        assert_eq!(game.flags[0xAD], 1);
        assert_eq!(game.scene.objects[10][0x5C].drawn, 0);
        assert_eq!(game.scene.hotspots[10][8].enabled, 0);
        assert!(game.items.cursors[9] == 0);
        assert_eq!(game.scene.location, if count == 2 { 19 } else { 10 });
        assert_eq!(game.flags[0x65], if count == 2 { 7 } else { 6 });
    }
}

#[test]
fn narrator_responses_match_original_bytes_and_busy_input_precedes_color_changes() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    for (slot, offset) in [
        (0, 0x4B390),
        (1, 0x4B3AC),
        (3, 0x4B530),
        (4, 0x4B55C),
        (5, 0x4B588),
        (6, 0x4B5A8),
        (7, 0x4B5F8),
        (8, 0x4B088),
        (9, 0x4B648),
        (10, 0x4B628),
        (11, 0x4B664),
        (12, 0x4B6D4),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_original_line(&game, offset);
    }
    for (flags, offset) in [
        ([0, 0, 0, 0, 0], 0x4B4F4),
        ([0, 0, 0, 1, 1], 0x4B4C8),
        ([0, 0, 1, 1, 1], 0x4B4A4),
        ([0, 1, 1, 1, 1], 0x4B484),
        ([1, 1, 1, 1, 1], 0x4B484),
    ] {
        game.flags[0x42..=0x46].copy_from_slice(&flags);
        locations::dispatch(&mut game, 7, 2).unwrap();
        assert_original_line(&game, offset);
    }
    game.subtitles.channels[0].color = 7;
    game.actors.arrival_deadline = 1100;
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert_eq!(game.subtitles.channels[0].color, 7);
    assert_eq!(game.flags[0x3E], 0);
}

#[test]
fn dialogue_records_voices_and_player_variants_follow_original_setup_counts() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        for (id, count, prefix, table, talk, listen) in [
            (0x13, 7, "al", 0x83548, 8, 1),
            (0x14, 16, "al", 0x83590, 8, 1),
            (
                0x8E,
                6,
                "fr",
                if actor == 0 { 0x8603C } else { 0x86078 },
                0x20,
                2,
            ),
        ] {
            assert_eq!(dialogue::dialogue_def(id, actor), Some((prefix, table)));
            let lines = dialogue::read_script(&game.data.exe, table, count).unwrap();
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
                let name = format!("{voice_prefix}{id}_{}.voc", line.voc_no);
                VocSample::parse(
                    game.data
                        .voc_bytes(&name)
                        .unwrap_or_else(|_| panic!("missing {name}")),
                )
                .unwrap();
            }
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(game.dialogue.player_talk, actor + talk);
            assert_eq!(game.dialogue.player_listen, actor + listen);
            assert_eq!(game.dialogue.npc_color, 0xD0);
            if id == 0x8E {
                assert_eq!(game.dialogue.npc_idle_a, 0);
                assert_eq!(game.dialogue.npc_talk_a, 0);
                assert!(game.dialogue.lines.iter().all(|line| !line.npc));
            } else {
                assert_eq!(
                    (game.dialogue.npc_talk_a, game.dialogue.npc_talk_b),
                    (0x5A, 0x5B)
                );
                assert_eq!(
                    (game.dialogue.npc_idle_a, game.dialogue.npc_listen_a),
                    (0x58, 0x58)
                );
            }
            game.end_dialogue();
        }
    }
}

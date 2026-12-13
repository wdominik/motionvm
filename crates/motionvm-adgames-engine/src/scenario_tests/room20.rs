//! The kitchen's branches, run on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc20};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game assets");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 20, true).unwrap();
    game.boot.phase = Phase::Play;
    game.boot_state_post();
    game.scene.location = 20;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
}

fn position(game: &Game, object: usize) -> (i16, i16) {
    let sprite = &game.scene.types[usize::try_from(
        game.scene.objects[usize::try_from(game.scene.location).unwrap()][object].typ,
    )
    .unwrap()];
    (sprite.slots[0].1, sprite.slots[0].2)
}

fn assert_line(game: &Game, text: u32) {
    let expected: Vec<u8> = game
        .data
        .exe
        .data_disp_string(text)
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
fn kitchen_dispatch_and_chapter_table_are_read_from_original_bytes() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB75_u32), (0x3FCF4, 0x2FE3D_u32)] {
        let raw = game.data.exe.va_slice(table, 48 * 4).unwrap();
        let matching: Vec<usize> = raw
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(index, bytes)| (u32::from_le_bytes(*bytes) == target).then_some(index))
            .collect();
        assert_eq!(matching, [20]);
    }
    let branches: Vec<u32> = game
        .data
        .exe
        .va_slice(0x29A6C, 20)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
        .collect();
    assert_eq!(branches, [0x29BFD, 0x29CD9, 0x29D27, 0x29E17, 0x29D9E]);
    assert_eq!(game.scene.overlay.palettes[20], (21, "loc17.pal".into()));
}

#[test]
fn entry_preserves_cabinet_contents_and_hotspot_reset_omissions() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    game.flags[0x5A] = 1;
    for object in 0x48..=0x65 {
        game.scene.show_object(object);
    }
    for slot in [0, 1, 2, 3, 4, 10] {
        game.scene.enable_slot(slot);
    }
    enter(&mut game);
    for object in (0x48..=0x4E)
        .chain(0x51..=0x5B)
        .chain([0x5E, 0x5F, 0x60, 0x61, 0x65])
    {
        assert!(!game.scene.object_drawn(object), "object {object:#x}");
    }
    for object in [0x5C, 0x5D, 0x64] {
        assert!(game.scene.object_drawn(object), "object {object:#x}");
    }
    for slot in [0, 4, 10] {
        assert_eq!(game.scene.hotspots[20][slot].enabled, 0);
    }
    for slot in [1, 2, 3] {
        assert_eq!(game.scene.hotspots[20][slot].enabled, 1);
    }
    assert_eq!(game.flags[0x5E], 1);
}

#[test]
fn first_chapter_entry_distinguishes_walk_in_position_only_and_no_walk() {
    for actor in [0, 0x24] {
        let Some(mut first) = fixture(1, actor) else {
            return;
        };
        enter(&mut first);
        assert_eq!(first.flags[0x5F], 1);
        assert_eq!(first.room.deadlines[2], 1040);
        assert!(first.scene.object_drawn(0x51));
        assert!(first.scene.object_drawn(0x58));
        assert_eq!(first.actors.idle_deadline, 1150);

        let Some(mut returning) = fixture(1, actor) else {
            return;
        };
        returning.flags[0x3D] = 1;
        returning.actors.walk[20].actor = actor + 2;
        returning.actors.walk[20].cur_actor = actor + 6;
        returning.scene.show_object(actor + 6);
        returning.scene.hide_object(actor + 2);
        returning.actors.companion = actor + 0x22;
        enter(&mut returning);
        assert_eq!(returning.flags[0x5F], 4);
        assert_eq!(returning.room.deadlines[2], 0);
        assert_eq!(returning.actors.walk[20].cur_actor, actor + 2);
        assert!(
            returning.scene.object_drawn(actor + 6),
            "no implicit old-actor hide"
        );
        assert!(
            !returning.scene.object_drawn(actor + 2),
            "placement is not show"
        );
        assert_eq!(returning.actors.companion, actor + 0x22);
        assert_eq!(returning.actors.idle_deadline, 1150);

        let Some(mut completed) = fixture(1, actor) else {
            return;
        };
        completed.flags[0x5F] = 5;
        completed.actors.walk[20].cur_x = 17;
        completed.actors.walk[20].cur_y = 23;
        completed.actors.idle_deadline = 777;
        enter(&mut completed);
        assert_eq!(
            (
                completed.actors.walk[20].cur_x,
                completed.actors.walk[20].cur_y
            ),
            (17, 23)
        );
        assert_eq!(completed.actors.idle_deadline, 777);
        assert!(!completed.scene.object_drawn(0x51));
    }
}

#[test]
fn cook_dialogues_use_exact_chapter_and_one_shot_gates() {
    for (chapter, flag, scene) in [(2, 0xA1, 0x3A), (5, 0x5B, 0x3E)] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        enter(&mut game);
        assert!(game.scene.object_drawn(0x51));
        assert_eq!(game.scene.hotspots[20][1].enabled, 1);
        loc20::handle(&mut game, 5, 1).unwrap();
        assert_eq!(game.flags[flag], 1);
        assert_eq!(game.dialogue.item, scene);
        assert_eq!(game.room.deadlines[4], 1020);
        game.end_dialogue();
        game.clock.ticks = 1100;
        loc20::handle(&mut game, 5, 1).unwrap();
        assert_eq!(game.flags[0x11], 0);
        assert_eq!(
            game.room.deadlines[4], 1020,
            "repeat cannot rearm departure"
        );
    }
    for chapter in [0, 1, 3, 4, 6] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc20::handle(&mut game, 5, 1).unwrap();
        assert_eq!(game.flags[0x11], 0);
        assert_eq!(game.room.deadlines[4], 0);
    }
}

#[test]
fn all_look_lines_are_original_cp437_and_busy_precedes_color_changes() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4DB94),
        (1, 0x4DBB0),
        (2, 0x4DBE0),
        (3, 0x4DC10),
        (4, 0x4DC78),
        (5, 0x4DD38),
        (6, 0x4DD68),
        (7, 0x4DD9C),
        (8, 0x4DF04),
        (9, 0x4DEC4),
        (10, 0x4DD1C),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    game.subtitles.channel_clear(0);
    locations::dispatch(&mut game, 5, 9).unwrap();
    assert!(
        game.subtitles.channels[0].text.is_empty(),
        "oven talk has no default branch"
    );
    game.subtitles.channels[0].color = 3;
    game.actors.arrival_deadline = 1001;
    locations::dispatch(&mut game, 7, 0).unwrap();
    assert_eq!(game.subtitles.channels[0].color, 3);
    assert!(game.subtitles.channels[0].text.is_empty());
}

#[test]
fn cabinets_reveal_only_uncollected_contents_and_close_their_hotspots() {
    for (slot, door, content, item_slot, flag) in
        [(6, 0x61, 0x5D, 3, 0x5D), (7, 0x5F, 0x5C, 2, 0x5C)]
    {
        for taken in [false, true] {
            let Some(mut game) = fixture(4, 0) else {
                return;
            };
            enter(&mut game);
            game.flag_set(flag, taken);
            loc20::handle(&mut game, 6, slot).unwrap();
            assert!(game.scene.object_drawn(door));
            assert_eq!(game.scene.object_drawn(content), !taken);
            assert_eq!(
                game.scene.hotspots[20][item_slot].enabled,
                i16::from(!taken)
            );
            if slot == 7 {
                assert!(game.scene.object_drawn(0x60));
            }
            loc20::handle(&mut game, 6, slot).unwrap();
            assert!(!game.scene.object_drawn(door));
            assert!(!game.scene.object_drawn(content));
            assert_eq!(game.scene.hotspots[20][item_slot].enabled, 0);
            if slot == 7 {
                assert!(!game.scene.object_drawn(0x60));
            }
        }
    }
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    enter(&mut game);
    loc20::handle(&mut game, 6, 5).unwrap();
    assert!(game.scene.object_drawn(0x5E));
    loc20::handle(&mut game, 6, 5).unwrap();
    assert!(!game.scene.object_drawn(0x5E));
}

#[test]
fn pickups_preserve_explicit_offsets_direction_and_return_pose() {
    for actor in [0, 0x24] {
        for (slot, cursor, flag, dx, reach, still) in [
            (2, 0x36, 0x5C, 90, 0x0E, 0x19),
            (3, 0x38, 0x5D, 30, 0x0E, 0x19),
            (4, 0x44, 0x5B, 0, 0x0D, 0x1A),
            (10, 0x30, 0x5A, 0, 0x0F, 0x19),
        ] {
            let Some(mut game) = fixture(5, actor) else {
                return;
            };
            enter(&mut game);
            game.flags[0x5B] = 1;
            game.flags[0x5E] = 0;
            game.actors.walk[20].cur_x = 120;
            game.actors.walk[20].cur_y = 90;
            loc20::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[cursor] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.flags[flag], if slot == 4 { 2 } else { 1 });
            assert_eq!(game.actors.walk[20].cur_actor, actor + reach);
            assert_eq!(game.actors.swap_actor, actor + still);
            assert_eq!(
                position(&game, usize::try_from(actor + reach).unwrap()),
                (120 + dx, 90)
            );
            assert_eq!(
                position(&game, usize::try_from(actor + still).unwrap()),
                (120 + dx, 90)
            );
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(
                game.scene.hotspots[20][usize::try_from(slot).unwrap()].enabled,
                0
            );
        }
    }
}

#[test]
fn meal_permission_and_closed_exit_gate_sugar_pickup() {
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    enter(&mut game);
    loc20::handle(&mut game, 6, 4).unwrap();
    assert_line(&game, 0x4DCB0);
    assert!(game.items.cursors[0x44] == 0);
    loc20::handle(&mut game, 6, 10).unwrap();
    assert!(game.items.cursors[0x30] == 0);
    assert_eq!(game.flags[0x5A], 0);
    loc20::handle(&mut game, 6, 8).unwrap();
    assert_eq!(game.flags[0x5E], 0);
    assert!(!game.scene.object_drawn(0x64));
    loc20::handle(&mut game, 4, 8).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    loc20::handle(&mut game, 6, 10).unwrap();
    assert!(game.items.cursors[0x30] != 0);
    game.actors.actor_swap_deadline = 0;
    loc20::handle(&mut game, 6, 8).unwrap();
    loc20::handle(&mut game, 4, 8).unwrap();
    assert_eq!(game.actors.walk_destination, Some(9));
}

#[test]
fn first_pan_sequence_keeps_strict_deadlines_and_returns_immediately_to_yard() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        game.clock.ticks = 1040;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[2], 1040);
        game.clock.ticks = 1041;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[2], 0);
        assert_eq!(game.dialogue.item, 0x38);
        assert_eq!(game.room.deadlines[3], 1071);
        game.end_dialogue();
        let pose = if actor == 0 { 0x55 } else { 0x56 };
        game.scene.frame[pose] = 19;
        game.scene.show_object(i32::try_from(pose).unwrap());
        game.scene.frame[pose] = 19;
        game.clock.ticks = 1071;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.scene.frame[pose], 19);
        game.clock.ticks = 1072;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.scene.frame[pose], 0, "explicit frame reset");
        assert_eq!(game.room.deadlines[1], 1102);
        game.clock.ticks = 1102;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.scene.location, 20);
        game.room.deadlines[4] = 1;
        game.room.deadlines[5] = 1;
        game.clock.ticks = 1103;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.scene.location, 9);
        assert_eq!(game.flags[0x5F], 2);
        assert!(game.is_blocked());
        assert_eq!(
            game.room.deadlines[5], 0,
            "room loader resets the pending later check"
        );
    }
}

#[test]
fn return_pan_sequence_requires_both_pose_words_zero_and_then_starts_departure() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flags[0x3D] = 1;
        enter(&mut game);
        game.scene.objects[20][0x53].drawn = 2;
        loc20::frame(&mut game).unwrap();
        assert_eq!(
            game.room.deadlines[1], 0,
            "the program checks the raw value for zero"
        );
        game.scene.objects[20][0x53].drawn = 0;
        loc20::frame(&mut game).unwrap();
        let pose = if actor == 0 { 0x53 } else { 0x54 };
        assert!(game.scene.object_drawn(pose));
        assert_eq!(game.actors.walk[20].cur_actor, actor + 2);
        assert_eq!(game.room.deadlines[1], 1030);
        game.clock.ticks = 1031;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x5F], 5);
        assert_eq!(game.dialogue.item, 0x39);
        assert_eq!(game.room.deadlines[4], 1051);
        assert!(!game.scene.object_drawn(pose));
        game.end_dialogue();
        game.clock.ticks = 1051;
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[4], 1051);
        game.clock.ticks = 1052;
        loc20::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x57));
        assert_eq!(game.scene.hotspots[20][1].enabled, 0);
        assert_eq!(game.scene.frame[0x57], 0);
        game.flags[0x5E] = 0;
        for frame in [21, u16::MAX] {
            game.scene.frame[0x57] = frame;
            loc20::frame(&mut game).unwrap();
            assert!(game.scene.object_drawn(0x57));
        }
        game.scene.frame[0x57] = 22;
        loc20::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x57));
        assert!(game.scene.object_drawn(0x64));
        assert_eq!(game.flags[0x5E], 1);
    }
}

#[test]
fn third_chapter_story_chooses_both_original_followup_scenes() {
    for variant in [0, 1, 2] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0xA2] = 15;
        game.flags[0x25] = variant;
        enter(&mut game);
        assert_eq!(game.flags[0xA2], 16);
        assert_eq!(game.flags[0x47], 2);
        assert_eq!(game.dialogue.item, 0x3B);
        assert_eq!(game.scene.hotspots[20][0].enabled, 1);
        game.end_dialogue();
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x47], 3);
        assert_eq!(game.dialogue.item, if variant == 0 { 0x3C } else { 0x3D });
        game.end_dialogue();
        loc20::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x47], 5);
        assert_eq!(game.scene.location, 20);
    }
}

#[test]
fn story_room_transition_resumes_the_tail_without_repeating_the_head() {
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.flags[0x47] = 3;
    game.flags[0x80] = 4;
    loc20::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 13);
    assert!(game.is_blocked());
    assert_eq!(game.flags[0x47], 5);
    // This value would start another story scene if completion reran the
    // function head. A due destination timer proves the actual tail runs.
    game.flags[0x47] = 2;
    game.room.deadlines[2] = 1;
    for _ in 0..100 {
        if !game.is_blocked() {
            break;
        }
        game.tick().unwrap();
    }
    assert!(!game.is_blocked());
    assert_eq!(game.flags[0x47], 2);
    assert_eq!(game.room.deadlines[2], 0);
    assert_eq!(game.dialogue.item, 0x38);
    assert!(game.room.deadlines[3] > game.clock.ticks);
}

#[test]
fn mixture_checks_original_prerequisites_and_never_fabricates_child_success() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.items.cursors[0x31] = 1;
    loc20::handle(&mut game, 0x31, 9).unwrap();
    assert_line(&game, 0x4DE2C);
    game.flags[0xC4] = 1;
    loc20::handle(&mut game, 0x31, 9).unwrap();
    assert_line(&game, 0x4DDE4);
    game.items.cursors[0x2F] = 1;
    let mut flags = game.flags;
    flags[0x24D] = 1;
    let items = game.items.cursors;
    loc20::handle(&mut game, 0x31, 9).unwrap();
    assert!(game.is_blocked());
    assert_eq!(game.flags, flags);
    assert_eq!(game.items.cursors, items);
    assert_eq!(game.scene.location, 20);
    assert_eq!(game.room.deadlines[5], 0);
    loc20::handle(&mut game, 6, 9).unwrap();
    assert_line(&game, 0x4DE78);
}

#[test]
fn all_seven_dialogues_read_original_tables_and_sprite_sets() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        for (id, table, count) in [
            (0x38, 0x8404C, 1),
            (0x39, 0x84058, 6),
            (0x3A, 0x84094, 12),
            (0x3B, 0x8410C, 11),
            (0x3C, 0x8417C, 8),
            (0x3D, 0x841CC, 14),
            (0x3E, 0x84258, 8),
        ] {
            assert_eq!(dialogue::dialogue_def(id, actor), Some(("ge", table)));
            let setup = dialogue::item_setup(id).unwrap();
            assert_eq!(setup.lines, count);
            assert_eq!(setup.player_talk_offset, 9);
            assert_eq!(setup.player_listen_offset, 2);
            assert_eq!(setup.npc_color, 0xD0);
            let stove = (0x3B..=0x3D).contains(&id);
            assert_eq!(setup.npc_idle_a, if stove { 0x59 } else { 0x51 });
            assert_eq!(setup.npc_idle_b, if stove { 0x5B } else { 0x58 });
            assert_eq!(setup.npc_talk_a, if stove { 0x5A } else { 0x52 });
            let script = dialogue::read_script(&game.data.exe, table, count).unwrap();
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            for (index, (actual, original)) in game.dialogue.lines.iter().zip(script).enumerate() {
                assert_eq!(actual.text, original.text);
                assert_eq!(actual.voc_no, original.voc_no);
                assert_eq!(actual.npc, original.npc);
                let record = &raw[index * 10..index * 10 + 10];
                let text = u32::from_le_bytes(record[6..10].try_into().unwrap());
                let expected: Vec<u8> = game
                    .data
                    .exe
                    .data_disp_string(text)
                    .unwrap()
                    .chars()
                    .map(|ch| u8::try_from(ch).unwrap())
                    .collect();
                let actual_bytes: Vec<u8> =
                    actual.text.chars().map(crate::video::to_cp437).collect();
                assert_eq!(actual_bytes, expected, "scene {id:#x}, line {index}");
                if actual.voc_no != 99 {
                    let prefix = if actual.npc {
                        "ge"
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    let voice = format!("{prefix}{id}_{}.voc", actual.voc_no);
                    let bytes = game
                        .data
                        .voc_bytes(&voice)
                        .unwrap_or_else(|error| panic!("{voice}: {error}"));
                    VocSample::parse(bytes).unwrap();
                }
            }
            game.end_dialogue();
        }
    }
}

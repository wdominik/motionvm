//! Bluff's wagon (room 25), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc25};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game assets");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 25, true).unwrap();
    game.boot.phase = Phase::Play;
    game.boot_state_post();
    game.scene.location = 25;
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

fn assert_line(game: &Game, displacement: u32) {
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

fn position(game: &Game, object: usize) -> (i16, i16) {
    let sprite = &game.scene.types[usize::try_from(game.scene.objects[25][object].typ).unwrap()];
    (sprite.slots[0].1, sprite.slots[0].2)
}

#[test]
fn original_dispatch_chapter_and_busy_tables_identify_this_handler() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FBBB_u32), (0x3FCF4, 0x2FE60_u32)] {
        let matches: Vec<usize> = game
            .data
            .exe
            .va_slice(table, 48 * 4)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(index, bytes)| (u32::from_le_bytes(*bytes) == target).then_some(index))
            .collect();
        assert_eq!(matches, [25]);
    }
    let branches: Vec<u32> = game
        .data
        .exe
        .va_slice(0x2E614, 16)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
        .collect();
    assert_eq!(branches, [0x2E798, 0x2E7D5, 0x2E815, 0x2E862]);
    let busy: Vec<u32> = game
        .data
        .exe
        .va_slice(0x8667C, 12)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes))
        .collect();
    assert_eq!(busy, [0x55, 0x1D, 2]);
    assert_eq!(game.scene.overlay.palettes[25], (26, "loc22.pal".into()));
    assert_eq!(game.scene.hotspots[25][9].polygon, 272);
    assert!(crate::overlay::hit_polygon(
        &game.scene.overlay.polygons[272],
        145,
        55
    ));
}

#[test]
fn entry_preserves_door_byte_hidden_bag_contents_and_persistent_timer() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    game.flags[0x6A] = 2;
    game.room.rental.greeting_deadline = 777;
    for object in 0x50..=0x5E {
        game.scene.show_object(object);
    }
    game.scene.frame[0x58] = 7;
    for slot in 1..=4 {
        game.scene.enable_slot(slot);
    }
    enter(&mut game);
    assert_eq!(game.flags[0x6A], 2);
    assert_eq!(game.room.rental.greeting_deadline, 777);
    assert_eq!(game.room.deadlines[0], 1010);
    assert_eq!(game.room.deadlines[2], 0);
    for object in [0x51, 0x53, 0x54, 0x56, 0x58, 0x5A, 0x5C] {
        assert!(!game.scene.object_drawn(object), "object {object:#x}");
    }
    for object in [0x50, 0x52, 0x55, 0x5D, 0x5E] {
        assert!(
            game.scene.object_drawn(object),
            "preserved/shown {object:#x}"
        );
    }
    assert_eq!(game.scene.frame[0x58], 0);
    assert_eq!(game.scene.hotspots[25][1].enabled, 1);
    for hotspot in &game.scene.hotspots[25][2..=4] {
        assert_eq!(hotspot.enabled, 0);
    }
    assert_eq!(game.actors.idle_deadline, 1150);
}

#[test]
fn chapter_entry_gates_and_independent_puzzle_timer_follow_original_branches() {
    for actor in [0, 0x24] {
        for (chapter, stage, expected, pose, blink) in [
            (1, 0, true, 0x58, true),
            (2, 4, false, 0x5A, false),
            (2, 5, true, 0x5A, false),
            (2, 6, true, 0x5A, false),
            (3, 4, true, 0x58, true),
            (3, 5, false, 0x58, false),
            (3, 6, true, 0x58, true),
            (5, 0, false, 0x58, false),
        ] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.flags[if chapter == 2 { 0xA1 } else { 0x9C }] = stage;
            enter(&mut game);
            assert_eq!(game.scene.hotspots[25][3].enabled, i16::from(expected));
            assert_eq!(game.scene.object_drawn(pose), expected);
            assert_eq!(game.room.deadlines[2], if blink { 1065 } else { 0 });
            assert_eq!(
                game.room.deadlines[3],
                if chapter == 2 && stage == 5 { 1040 } else { 0 }
            );
        }
        for chapter in [0, 1, 3, 4, 5] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.flags[0xA1] = 5;
            enter(&mut game);
            assert_eq!(
                game.room.deadlines[3], 1040,
                "puzzle timer is independent of chapter"
            );
        }
        for stage in [3, 4, 5, 255] {
            for first in [false, true] {
                for second in [false, true] {
                    let Some(mut game) = fixture(4, actor) else {
                        return;
                    };
                    game.flags[0xA3] = stage;
                    game.items.cursors[0x19] = u8::from(first);
                    game.items.cursors[0x41] = u8::from(second);
                    enter(&mut game);
                    let bluff = stage >= 4 && first && second;
                    assert_eq!(game.scene.object_drawn(0x58), bluff);
                    assert_eq!(game.scene.hotspots[25][3].enabled, i16::from(bluff));
                    assert_eq!(game.scene.object_drawn(0x5C), bluff && stage == 4);
                    assert_eq!(
                        game.scene.hotspots[25][4].enabled,
                        i16::from(bluff && stage == 4)
                    );
                }
            }
        }
    }
}

#[test]
fn busy_objects_are_relative_raw_words_and_precede_color_setup() {
    for actor in [0, 0x24] {
        for gate in 0..5 {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.subtitles.channels[0].color = 3;
            match gate {
                0 => game.actors.arrival_deadline = 1,
                1 => game.actors.walk_deadline = 1,
                2 => game.actors.actor_swap_deadline = 1,
                3 => {
                    game.scene.objects[25][0x55].typ = -1;
                    game.scene.objects[25][0x55].drawn = 1;
                }
                _ => game.scene.objects[25][usize::try_from(actor + 0x1D).unwrap()].drawn = 1,
            }
            locations::dispatch(&mut game, 7, 0).unwrap();
            assert!(game.subtitles.channels[0].text.is_empty());
            assert_eq!(game.subtitles.channels[0].color, 3);
        }
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.objects[25][0x55].drawn = 2;
        game.scene.objects[25][usize::try_from(actor + 0x1D).unwrap()].drawn = 2;
        locations::dispatch(&mut game, 7, 0).unwrap();
        assert_line(&game, 0x4EF30);
        assert_eq!(game.subtitles.channels[0].color, 0xE0);
    }
}

#[test]
fn every_look_line_uses_original_cp437_and_unsupported_items_do_nothing() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4EF30),
        (1, 0x4F1C4),
        (2, 0x4EF50),
        (3, 0x4F010),
        (4, 0x4F15C),
        (5, 0x4F094),
        (6, 0x4F0B4),
        (7, 0x4F0D8),
        (8, 0x4F0FC),
        (9, 0x4A434),
        (10, 0x4F120),
        (11, 0x4EF70),
    ] {
        loc25::handle(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    game.subtitles.channel_clear(0);
    loc25::handle(&mut game, 0x11, 3).unwrap();
    assert!(game.subtitles.channels[0].text.is_empty());
    assert_eq!(game.room.deadlines[1], 0);
}

#[test]
fn curtain_and_bag_interlock_preserves_raw_zero_and_one_tests() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    loc25::handle(&mut game, 6, 11).unwrap();
    assert_line(&game, 0x4EFD0);
    assert!(game.scene.object_drawn(0x5E));
    assert_eq!(game.scene.hotspots[25][2].enabled, 0);

    game.flags[0x10] = 2;
    loc25::handle(&mut game, 6, 11).unwrap();
    assert!(!game.scene.object_drawn(0x5E));
    assert!(game.scene.object_drawn(0x54));
    assert_eq!(game.scene.hotspots[25][2].enabled, 1);
    loc25::handle(&mut game, 6, 2).unwrap();
    assert!(game.scene.object_drawn(0x53));
    assert!(game.scene.object_drawn(0x52));
    assert_eq!(game.scene.hotspots[25][1].enabled, 1);
    loc25::handle(&mut game, 6, 11).unwrap();
    assert_line(&game, 0x4EF94);
    assert!(!game.scene.object_drawn(0x5E));

    game.scene.objects[25][0x53].drawn = 2;
    loc25::handle(&mut game, 6, 11).unwrap();
    assert!(
        game.scene.object_drawn(0x5E),
        "only raw bag word 1 blocks curtain"
    );
    loc25::handle(&mut game, 6, 2).unwrap();
    assert_eq!(
        game.scene.objects[25][0x53].drawn, 0,
        "any nonzero bag word closes"
    );
    assert!(!game.scene.object_drawn(0x52));
    assert_eq!(game.scene.hotspots[25][1].enabled, 0);
    game.items.cursors[0x1C] = 1;
    loc25::handle(&mut game, 6, 2).unwrap();
    assert!(game.scene.object_drawn(0x53));
    assert!(!game.scene.object_drawn(0x52));
    assert_eq!(game.scene.hotspots[25][1].enabled, 0);
}

#[test]
fn bluff_talk_uses_chapter_scenes_and_sets_first_greeting_only_on_generic_path() {
    for (chapter, greeted, scene, result) in [
        (1, 0, 0x58, 1),
        (1, 1, 0x59, 1),
        (2, 0, 0x5A, 0),
        (3, 0, 0x5B, 0),
        (4, 0, 0x58, 1),
        (5, 2, 0x59, 2),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xC7] = greeted;
        game.scene.show_object(0x56);
        loc25::handle(&mut game, 5, 3).unwrap();
        assert_eq!(game.dialogue.item, scene);
        assert_eq!(game.flags[0xC7], result);
        assert!(!game.scene.object_drawn(0x56));
    }
}

#[test]
fn offer_consumes_item_only_in_chapter_four_and_arms_the_pose_chain() {
    for chapter in [0, 1, 2, 3, 4, 5] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.input.cursor = 0x10;
        game.items.cursors[0x10] = 1;
        game.room.deadlines[2] = 1065;
        loc25::handle(&mut game, 0x10, 3).unwrap();
        if chapter == 4 {
            assert_line(&game, 0x4F03C);
            assert!(game.items.cursors[0x10] == 0);
            assert_eq!(game.input.cursor, 0);
            assert_eq!(game.room.deadlines[2], 0);
            assert_eq!(game.room.deadlines[1], 1030);
            assert!(game.scene.object_drawn(0x55));
        } else {
            assert_line(&game, 0x4F068);
            assert!(game.items.cursors[0x10] != 0);
            assert_eq!(game.input.cursor, 0x10);
            assert_eq!(game.room.deadlines[1], 0);
            assert_eq!(game.room.deadlines[2], 1065);
        }
    }
}

#[test]
fn item_pickups_use_distinct_coordinates_flags_and_reach_sides() {
    for actor in [0, 0x24] {
        for (slot, item, pose, x, y, text) in [
            (4, 0x3E, 0x0D, 114, 38, 0x4F194),
            (1, 0x1C, 0x0C, 144, 53, 0x4F1DC),
        ] {
            let Some(mut game) = fixture(4, actor) else {
                return;
            };
            game.actors.walk[25].cur_x = 144;
            game.actors.walk[25].cur_y = 53;
            loc25::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.walk[25].cur_actor, actor + pose);
            assert_eq!(
                position(&game, usize::try_from(actor + pose).unwrap()),
                (x, y)
            );
            assert_eq!(
                position(&game, usize::try_from(actor + 0x1A).unwrap()),
                (x, y)
            );
            assert_eq!(game.actors.swap_actor, actor + 0x1A);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(
                game.scene.hotspots[25][usize::try_from(slot).unwrap()].enabled,
                0
            );
            assert_line(&game, text);
            if slot == 4 {
                assert_eq!(game.flags[0xA3], 5);
                assert!(!game.scene.object_drawn(0x5C));
            } else {
                assert_eq!(game.flags[0x6B], 1);
                assert!(!game.scene.object_drawn(0x52));
            }
        }
    }
}

#[test]
fn automatic_close_fires_at_equality_and_forcibly_replaces_the_sample() {
    for sound in [0, 1] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[2] = sound;
        game.flags[0x6A] = 1;
        game.scene.show_object(0x5D);
        game.room.deadlines[0] = 1010;
        game.mixer.lock().unwrap().play_voc(VocSample {
            rate: 22_050,
            pcm: vec![255; 1000],
        });
        game.clock.ticks = 1009;
        loc25::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], 1010);
        assert!(game.scene.object_drawn(0x5D));
        game.clock.ticks = 1010;
        loc25::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], 0);
        assert_eq!(game.flags[0x6A], 0);
        assert!(!game.scene.object_drawn(0x5D));
        let mut actual = [0.0; 128];
        game.mixer.lock().unwrap().fill(&mut actual);
        let mut expected = [0.0; 128];
        if sound != 0 {
            let mut mixer = Mixer::new(22_050);
            mixer.play_voc(VocSample::parse(game.data.voc_bytes("DOOR2.VOC").unwrap()).unwrap());
            mixer.fill(&mut expected);
        }
        assert_eq!(
            actual, expected,
            "forced replacement is not skipped by an active sample"
        );
    }
}

#[test]
fn pose_chain_preserves_stored_actor_and_rearms_later_timers_before_their_checks() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(4, actor) else {
            return;
        };
        game.actors.walk[25].cur_actor = actor + 2;
        game.actors.walk[25].cur_x = 144;
        game.actors.walk[25].cur_y = 53;
        game.scene.show_object(actor + 2);
        game.room.deadlines[1] = 1000;
        game.room.deadlines[4] = 999;
        loc25::frame(&mut game).unwrap();
        assert_eq!(
            game.room.deadlines[1], 1000,
            "strict equality does not take pose timer"
        );
        game.end_dialogue();
        game.room.deadlines[4] = 999;
        game.clock.ticks = 1001;
        loc25::frame(&mut game).unwrap();
        assert_eq!(
            game.room.deadlines[4], 1041,
            "pose branch overwrites already-due next timer"
        );
        assert_eq!(game.actors.walk[25].cur_actor, actor + 2);
        assert!(game.scene.object_drawn(actor + 0x1D));
        assert_eq!(
            position(&game, usize::try_from(actor + 0x1D).unwrap()),
            (144, 53)
        );
        assert_eq!(game.flags[0x257], 1);
        game.clock.ticks = 1041;
        loc25::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[4], 1041);
        game.clock.ticks = 1042;
        game.room.rental.greeting_deadline = 1;
        game.room.deadlines[2] = 1;
        loc25::frame(&mut game).unwrap();
        assert_eq!(game.room.rental.greeting_deadline, 1142);
        assert_eq!(game.room.deadlines[2], 1107);
        assert_eq!(game.dialogue.item, 0x5C);
        assert!(!game.scene.object_drawn(actor + 0x1D));
        assert!(game.scene.object_drawn(0x50));
        assert!(!game.scene.object_drawn(0x55));
        game.end_dialogue();
        game.room.deadlines[2] = 0;
        game.clock.ticks = 1142;
        loc25::frame(&mut game).unwrap();
        assert!(game.scene.object_drawn(0x50));
        game.clock.ticks = 1143;
        loc25::frame(&mut game).unwrap();
        assert!(!game.scene.object_drawn(0x50));
        assert_eq!(game.room.rental.greeting_deadline, 0);
    }
}

#[test]
fn animation_timer_resets_already_drawn_frames_and_precedes_puzzle_dialogue() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    game.scene.show_object(0x58);
    game.scene.show_object(0x56);
    game.scene.frame[0x56] = 9;
    game.room.deadlines[2] = 1000;
    loc25::frame(&mut game).unwrap();
    assert_eq!(game.scene.frame[0x56], 9);
    game.clock.ticks = 1001;
    loc25::frame(&mut game).unwrap();
    assert_eq!(game.scene.frame[0x56], 0);
    assert!(!game.scene.object_drawn(0x58));
    assert_eq!(game.room.deadlines[2], 1066);
    game.scene.objects[25][0x58].drawn = 2;
    game.scene.frame[0x58] = 8;
    game.room.deadlines[2] = 1000;
    game.room.deadlines[3] = 1000;
    loc25::frame(&mut game).unwrap();
    assert_eq!(game.scene.frame[0x58], 0);
    assert!(!game.scene.object_drawn(0x56));
    assert_eq!(game.room.deadlines[3], 0);
    assert_eq!(game.dialogue.item, 0x5A);
}

#[test]
fn exit_requires_open_door_and_preserves_the_walk_destination() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    game.clock.ticks = game.room.deadlines[0];
    loc25::frame(&mut game).unwrap();
    loc25::handle(&mut game, 4, 9).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    loc25::handle(&mut game, 6, 9).unwrap();
    assert_eq!(game.flags[0x6A], 1);
    assert!(game.scene.object_drawn(0x5D));
    assert_eq!(
        game.room.deadlines[0], 0,
        "manual opening does not rearm automatic close"
    );
    loc25::handle(&mut game, 4, 9).unwrap();
    assert_eq!(game.actors.walk_destination, Some(10));
    game.clock.ticks = game.actors.walk_deadline.wrapping_add(1);
    game.frame_step().unwrap();
    assert_eq!(game.scene.location, 10);
    assert!(game.is_blocked());
}

#[test]
fn all_five_dialogues_match_53_original_records_and_both_protagonist_voices() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (id, table, count) in [
            (0x58, 0x84BEC, 6),
            (0x59, 0x84C28, 19),
            (0x5A, 0x84CE8, 6),
            (0x5B, 0x84D24, 8),
            (0x5C, 0x84D74, 14),
        ] {
            assert_eq!(dialogue::dialogue_def(id, actor), Some(("bl", table)));
            let setup = dialogue::item_setup(id).unwrap();
            assert_eq!(setup.lines, count);
            assert_eq!(
                (setup.player_talk_offset, setup.player_listen_offset),
                (8, 1)
            );
            assert_eq!((setup.npc_idle_a, setup.npc_idle_b), (0x58, 0));
            assert_eq!((setup.npc_talk_a, setup.npc_talk_b), (0x5B, 0x59));
            assert_eq!((setup.npc_listen_a, setup.npc_listen_b), (0x5A, 0));
            assert_eq!(setup.npc_color, 0xD0);
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(
                (game.dialogue.player_talk, game.dialogue.player_listen),
                (actor + 8, actor + 1)
            );
            for (index, line) in game.dialogue.lines.iter().enumerate() {
                let record = &raw[index * 10..index * 10 + 10];
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(record[0..4].try_into().unwrap())
                );
                assert_eq!(line.npc, record[4] != 0);
                let text = u32::from_le_bytes(record[6..10].try_into().unwrap());
                let original: Vec<u8> = game
                    .data
                    .exe
                    .data_disp_string(text)
                    .unwrap()
                    .chars()
                    .map(|ch| u8::try_from(ch).unwrap())
                    .collect();
                assert_eq!(
                    line.text
                        .chars()
                        .map(crate::video::to_cp437)
                        .collect::<Vec<_>>(),
                    original
                );
                if line.voc_no != 99 {
                    let prefix = if line.npc {
                        "bl"
                    } else if actor == 0 {
                        "fr"
                    } else {
                        "je"
                    };
                    let voice = format!("{prefix}{id}_{}.voc", line.voc_no);
                    VocSample::parse(game.data.voc_bytes(&voice).unwrap()).unwrap();
                }
            }
            game.end_dialogue();
        }
    }
}

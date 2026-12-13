//! The dressing room (room 16), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc16};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 16, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 16;
    game.clock.ticks = 1000;
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    Some(game)
}

fn enter(game: &mut Game) {
    locations::dispatch(game, -1, -1).unwrap();
}

fn finish_transition(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("room entry exceeded 100 callback intervals");
}

fn original_line(game: &Game, displacement: u32) {
    let expected: Vec<_> = game
        .data
        .exe
        .data_disp_string(displacement)
        .unwrap()
        .chars()
        .map(|ch| u8::try_from(ch).unwrap())
        .collect();
    let actual: Vec<_> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, expected);
}

fn pose(game: &Game, object: i32) -> (i16, i16) {
    let typ = game.scene.objects[usize::try_from(game.scene.location).unwrap()]
        [usize::try_from(object).unwrap()]
    .typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
    (x, y)
}

#[test]
fn exact_dispatch_tables_boundaries_and_original_resources_match() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FB3D_u32), (0x3FCF4, 0x2FE21_u32)] {
        let indices: Vec<_> = game
            .data
            .exe
            .va_slice(table, 192)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, bytes)| (u32::from_le_bytes(*bytes) == target).then_some(i))
            .collect();
        assert_eq!(indices, [16]);
    }
    let chapter_targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x25A8C, 16)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) + 0x10000)
        .collect();
    assert_eq!(chapter_targets, [0x25B0A, 0x25BE7, 0x25C3F, 0x25CFF]);
    assert_eq!(game.data.exe.va_slice(0x264BF, 1).unwrap(), [0xC3]);
    assert_eq!(game.data.exe.va_slice(0x267DB, 1).unwrap(), [0xC3]);
    assert_eq!(
        game.data.exe.va_slice(0x86624, 8).unwrap(),
        [255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[16], (17, "loc13.pal".into()));
    assert_eq!(
        (
            game.actors.walk[16].selector,
            game.actors.walk[16].x,
            game.actors.walk[16].y
        ),
        (1, 158, 80)
    );
    assert_eq!(
        (
            game.scene.objects[16][0x50].typ,
            game.scene.objects[16][0x5F].typ
        ),
        (251, 266)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E50, 4).unwrap(),
        [0x14, 0x85, 4, 0]
    );
    assert!(XmiSong::parse(game.data.files_bytes("ZOFF17.XMI").unwrap()).is_ok());
    for (slot, x, y) in [(4, 290, 150), (5, 194, 65), (6, 170, 60)] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(game.hit_test(), slot);
    }
}

#[test]
fn entry_resets_only_two_doors_and_preserves_unwritten_chapter_state() {
    for chapter in [0, 1, 2, 3, 4, 5, 255] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0x60] = 1;
        game.items.cursors[0x12] = 1;
        game.items.cursors[0x1F] = 1;
        game.flags[0x50] = 7;
        game.flags[0x51] = 9;
        for object in [0x50, 0x51, 0x5A, 0x5B, 0x5C, 0x5F] {
            game.scene.show_object(object);
        }
        game.scene.enable_slot(2);
        game.scene.enable_slot(3);
        game.scene.enable_slot(12);
        enter(&mut game);
        assert_eq!((game.flags[0x50], game.flags[0x51]), (0, 0));
        assert!(!game.scene.object_drawn(0x51));
        assert!(!game.scene.object_drawn(0x5F));
        assert!(
            game.scene.object_drawn(0x50),
            "owned photograph is not hidden on re-entry"
        );
        assert!(game.scene.object_drawn(0x5A));
        assert!(game.scene.object_drawn(0x5B));
        assert_eq!(game.scene.hotspots[16][2].enabled, 1);
        assert_eq!(game.scene.hotspots[16][3].enabled, 1);
        assert_eq!(game.scene.object_drawn(0x5C), chapter != 4);
        assert_eq!(game.scene.hotspots[16][12].enabled, i16::from(chapter != 4));
    }
}

#[test]
fn first_chapter_helper_requires_popcorn_second_visit_and_uncollected_radio() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x60] = 1;
    enter(&mut game);
    assert_eq!(game.flags[0xD8], 0);
    assert_eq!(game.room.scene_deadline, 0);
    game.items.cursors[0x29] = 1;
    enter(&mut game);
    assert_eq!(game.flags[0xD8], 1);
    assert_eq!(game.room.scene_deadline, 0);
    enter(&mut game);
    assert_eq!(game.room.scene_deadline, 1050);
    assert_eq!(game.scheduled_scene(), 0x96);
    assert_eq!(&game.flags[0xB8..0xBC], &16_u32.to_le_bytes());
    game.room.scene_deadline = 0;
    game.flags[0xD4] = 1;
    enter(&mut game);
    assert_eq!(game.room.scene_deadline, 0);
}

#[test]
fn second_chapter_castor_oil_requires_unsigned_stage_five_and_untaken_flag() {
    for (stage, taken, visible) in [(4, 0, false), (5, 0, true), (255, 0, true), (5, 1, false)] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.flags[0xA1] = stage;
        game.flags[0x52] = taken;
        game.scene.hide_object(0x5A);
        enter(&mut game);
        assert_eq!(game.scene.object_drawn(0x5A), visible);
        assert_eq!(game.scene.hotspots[16][2].enabled, i16::from(visible));
    }
}

#[test]
fn third_chapter_glove_and_mask_gates_preserve_the_original_helper_conditions() {
    for (choice, owned, glove) in [
        (0, false, true),
        (2, false, false),
        (255, false, true),
        (0, true, false),
    ] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x25] = choice;
        game.items.cursors[0x1F] = u8::from(owned);
        enter(&mut game);
        assert_eq!(game.scene.object_drawn(0x5B), glove);
        assert_eq!(game.scene.hotspots[16][3].enabled, i16::from(glove));
    }
    for stage in [0, 1, 2, 3, 4, 255] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.scene.hide_object(0x5C);
        game.flags[0x80] = stage;
        enter(&mut game);
        assert_eq!(game.scene.object_drawn(0x5C), stage >= 2);
        assert_eq!(game.scene.hotspots[16][12].enabled, i16::from(stage >= 2));
        assert_eq!(
            game.room.scene_deadline,
            if stage >= 2 && stage != 4 { 1060 } else { 0 }
        );
        if game.room.scene_deadline != 0 {
            assert_eq!(game.scheduled_scene(), 0x9A);
            assert_eq!(&game.flags[0xB8..0xBC], &16_u32.to_le_bytes());
        }
    }
}

#[test]
fn busy_deadlines_reject_click_before_colors_but_drawn_objects_do_not_gate() {
    for timer in 0..3 {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        match timer {
            0 => game.actors.walk_deadline = 1,
            1 => game.actors.arrival_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        game.subtitles.channels[0].color = 9;
        loc16::handle(&mut game, 6, 4).unwrap();
        assert_eq!(game.flags[0x50], 0);
        assert_eq!(game.subtitles.channels[0].color, 9);
    }
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    for object in &mut game.scene.objects[16] {
        object.drawn = 1;
    }
    loc16::handle(&mut game, 6, 4).unwrap();
    assert_eq!(game.flags[0x50], 1);
    assert_eq!(game.subtitles.channels[0].color, 0xE0);
}

#[test]
fn both_doors_require_open_flags_and_use_distinct_walk_sides() {
    for (slot, flag, object, room, companion) in
        [(4, 0x50, 0x51, 14, 0x13), (6, 0x51, 0x5F, 17, 0x14)]
    {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        loc16::handle(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        loc16::handle(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 1);
        assert!(game.scene.object_drawn(object));
        loc16::handle(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 0);
        assert!(!game.scene.object_drawn(object));
        loc16::handle(&mut game, 6, slot).unwrap();
        loc16::handle(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(room));
        assert_eq!(game.actors.walk_deadline, 1035);
        assert_eq!(game.actors.companion, companion);
    }
}

#[test]
fn first_visit_scene_and_automatic_return_keep_strict_deadlines_and_blocking_tail() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    assert!(game.scene.object_drawn(0x52));
    assert_eq!(game.scene.hotspots[16][0].enabled, 1);
    assert_eq!(game.room.deadlines[3], 1050);
    game.clock.ticks = 1050;
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0);
    game.clock.ticks = 1051;
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x2D);
    assert_eq!(game.room.deadlines[2], 1071);
    game.clock.ticks = 1071;
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 16);
    game.clock.ticks = 1072;
    game.room.deadlines[1] = 1;
    game.room.deadlines[4] = 1;
    loc16::frame(&mut game).unwrap();
    assert_eq!(
        game.scene.location, 14,
        "mouse polling does not add a fade before loading"
    );
    assert!(game.is_blocked());
    assert_eq!((game.room.deadlines[1], game.room.deadlines[4]), (0, 0));
    finish_transition(&mut game);
    assert_eq!(game.scene.location, 14);
    assert_eq!(game.flags[0xD4], 0, "tail must see room-loader resets");
    assert!(game.items.cursors[0x2A] == 0);
}

#[test]
fn three_pickups_use_explicit_original_reach_coordinates_for_both_protagonists() {
    for actor in [0, 0x24] {
        for (slot, item, object, y, text) in [
            (1, 0x12, 0x50, 80, None),
            (2, 0x2D, 0x5A, 70, Some(0x4C9F8)),
            (3, 0x1F, 0x5B, 70, Some(0x4CA78)),
        ] {
            let Some(mut game) = fixture(3, actor) else {
                return;
            };
            game.actors.walk[16].cur_x = 158;
            game.actors.walk[16].cur_y = 80;
            game.scene.show_object(object);
            game.scene.enable_slot(usize::try_from(slot).unwrap());
            loc16::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(game.actors.walk[16].cur_actor, actor + 0x0D);
            assert_eq!(pose(&game, actor + 0x0D), (108, y));
            assert_eq!(pose(&game, actor + 0x1A), (108, y));
            assert!(!game.scene.object_drawn(object));
            assert_eq!(
                game.scene.hotspots[16][usize::try_from(slot).unwrap()].enabled,
                0
            );
            if let Some(text) = text {
                original_line(&game, text);
            }
            if slot == 2 {
                assert_eq!((game.flags[0x52], game.flags[0x262]), (1, 1));
            }
        }
    }
}

#[test]
fn lamp_uses_drawn_exactly_one_and_preserves_unwritten_taken_branch_state() {
    for (drawn, taken) in [(1, 0), (0, 0), (2, 0), (0, 1)] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.scene.objects[16][0x5E].drawn = drawn;
        game.flags[0xD4] = taken;
        game.scene.show_object(0x5D);
        game.scene.enable_slot(9);
        loc16::handle(&mut game, 6, 5).unwrap();
        assert_eq!(game.scene.object_drawn(0x5E), drawn != 1);
        assert_eq!(game.scene.object_drawn(0x5D), drawn != 1);
        assert_eq!(game.scene.hotspots[16][9].enabled, i16::from(drawn != 1));
        if drawn == 0 && taken == 1 {
            assert!(
                game.scene.object_drawn(0x5D),
                "taken branch does not hide prior radio sprite"
            );
        }
    }
}

#[test]
fn radio_pickup_uses_live_stage_and_exact_animation_timers() {
    for actor in [0, 0x24] {
        for stage in [0, 1, 2, 255] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            game.flags[0x65] = stage;
            game.items.cursors[0x2A] = u8::from(stage != 0);
            game.scene.frame[0x58] = 8;
            game.scene.frame[0x59] = 8;
            game.scene.show_object(0x5D);
            game.scene.enable_slot(9);
            loc16::handle(&mut game, 6, 9).unwrap();
            let pose = if actor == 0 { 0x58 } else { 0x59 };
            assert_eq!(game.scene.frame[pose], 0);
            assert!(game.scene.object_drawn(i32::try_from(pose).unwrap()));
            assert_eq!(
                (game.room.deadlines[1], game.actors.idle_deadline),
                (1040, 1150)
            );
            game.clock.ticks = 1040;
            loc16::frame(&mut game).unwrap();
            assert_eq!(game.flags[0xD4], 0);
            game.clock.ticks = 1041;
            loc16::frame(&mut game).unwrap();
            assert_eq!(game.flags[0xD4], 1);
            assert_eq!(game.flags[0x65], if stage == 0 { 1 } else { 2 });
            assert_eq!(game.items.cursors[0x2A] != 0, stage == 0);
            assert_eq!(game.items.cursors[0x4E] != 0, stage != 0);
            assert_eq!(game.input.cursor, 2);
            assert!(
                game.items.cursors[2] == 0,
                "ordinary selection does not grant cursor2"
            );
            assert_eq!(game.dialogue.item, 0x89);
            assert_eq!(game.room.deadlines[4], 1061);
            assert!(!game.scene.object_drawn(0x5D));
            assert_eq!(game.scene.hotspots[16][9].enabled, 0);
            let parrot = if actor == 0 { 0x56 } else { 0x57 };
            assert!(game.scene.object_drawn(parrot));
            game.clock.ticks = 1061;
            loc16::frame(&mut game).unwrap();
            assert!(game.scene.object_drawn(parrot));
            game.clock.ticks = 1062;
            loc16::frame(&mut game).unwrap();
            assert!(!game.scene.object_drawn(0x56));
            assert!(!game.scene.object_drawn(0x57));
        }
    }
}

#[test]
fn shoe_polish_preserves_item_and_enters_arena_only_at_exact_show_stage_five() {
    for stage in [4, 5, 6] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x47] = stage;
        game.flags[0x80] = 2;
        game.items.cursors[0x16] = 1;
        loc16::handle(&mut game, 7, 12).unwrap();
        original_line(&game, 0x4CC44);
        loc16::handle(&mut game, 0x16, 12).unwrap();
        assert_eq!(game.flags[0x80], 4);
        assert!(game.items.cursors[0x16] != 0);
        assert_eq!(game.input.cursor, 6);
        assert!(game.items.cursors[6] == 0);
        assert_eq!(game.scene.location, if stage == 5 { 13 } else { 16 });
        if stage != 5 {
            loc16::handle(&mut game, 7, 12).unwrap();
            original_line(&game, 0x4CC04);
        }
    }
}

#[test]
fn helper_cleanup_precedes_new_helper_and_timers_use_signed_comparisons() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for object in 0x48..=0x4E {
        game.scene.show_object(object);
    }
    game.flags[0xCC] = 1;
    game.room.scene_deadline = 1000;
    game.set_scheduled_scene(0x96);
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.flags[0xCC], 0);
    assert!(
        game.scene.objects[16][0x48..=0x4E]
            .iter()
            .all(|o| o.drawn == 0)
    );
    game.clock.ticks = 1001;
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x96);
    assert_eq!(game.flags[0xCC], 1);
    assert_eq!(game.flags[0xB2], 1);
    game.scene.show_object(0x48);
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.flags[0xCC], 0);
    assert!(!game.scene.object_drawn(0x48));
    game.room.deadlines[4] = 1;
    game.clock.ticks = 0x8000_0000;
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[4], 1);
    game.room.deadlines[4] = 0x8000_0000;
    game.clock.ticks = 1;
    loc16::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[4], 0);
}

#[test]
fn every_look_and_specific_talk_uses_original_strings() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    let texts = [
        0x4C95C, 0x4C988, 0x4C9A4, 0x4CA34, 0x4CA9C, 0x4CAD0, 0x4CAF8, 0x4CB30, 0x4CB64, 0x4CB9C,
        0x4CBBC, 0x4CCD8,
    ];
    for (slot, text) in texts.into_iter().enumerate() {
        loc16::handle(&mut game, 7, i32::try_from(slot).unwrap()).unwrap();
        original_line(&game, text);
    }
    for (slot, cursor, text) in [(0, 5, 0x4C928), (12, 5, 0x4CBE4), (12, 6, 0x4CC84)] {
        loc16::handle(&mut game, cursor, slot).unwrap();
        original_line(&game, text);
    }
    let previous = game.subtitles.channels[0].text.clone();
    loc16::handle(&mut game, 0x30, 5).unwrap();
    assert_eq!(game.subtitles.channels[0].text, previous);
}

#[test]
fn all_four_scenes_keep_counts_sprites_trailing_bytes_and_voice_aliases() {
    for actor in [0, 0x24] {
        for (scene, table, count, prefix, voice) in [
            (0x2D, 0x83AB8, 4, "al", 0x2D),
            (0x89, 0x86000, 6, "pa", 0x89),
            // Corrected exact runner leaf 0x1C5FE; the former row selected
            // logical scene0x95's preceding table and voice.
            (0x96, 0x8635C, 3, "ot", 0x97),
            (0x9A, 0x86400, 5, "ot", 0x9B),
        ] {
            let Some(mut game) = fixture(2, actor) else {
                return;
            };
            assert_eq!(dialogue::dialogue_def(scene, actor), Some((prefix, table)));
            assert_eq!(dialogue::voice_id(scene), voice);
            game.start_item(scene);
            assert_eq!(game.dialogue.line_count, count);
            let (talk, listen) = if scene >= 0x96 { (9, 2) } else { (8, 1) };
            assert_eq!(
                (game.dialogue.player_talk, game.dialogue.player_listen),
                (actor + talk, actor + listen)
            );
            let (idle, npc_talk, second, color) = match scene {
                0x2D => (0x52, 0x53, 0x55, 0xD0),
                0x89 => (0, 0, 0, 0xD0),
                _ => (0x49, 0x4C, 0, 0xD7),
            };
            assert_eq!(
                (
                    game.dialogue.npc_idle_a,
                    game.dialogue.npc_talk_a,
                    game.dialogue.npc_talk_b,
                    game.dialogue.npc_color
                ),
                (idle, npc_talk, second, color)
            );
            assert_eq!(game.dialogue.npc_listen_a, idle);
            assert_eq!(
                game.dialogue.trailing_speaker,
                dialogue::read_speaker_byte(&game.data.exe, table, count).unwrap()
            );
            for line in &game.dialogue.lines {
                if line.voc_no == 99 {
                    continue;
                }
                let speaker = if line.npc {
                    prefix
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let name = format!("{speaker}{voice}_{}.voc", line.voc_no);
                assert!(
                    !VocSample::parse(game.data.voc_bytes(&name).unwrap())
                        .unwrap()
                        .pcm
                        .is_empty(),
                    "{name}"
                );
            }
            game.end_dialogue();
            assert_eq!(game.flags[0x11], 0);
            if idle != 0 {
                assert!(game.scene.object_drawn(idle));
            }
        }
    }
}

#[test]
fn backstage_round_trip_runs_real_walk_deadlines_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.flags[0x60] = 1; // The sweeping encounter is already complete.
        game.scene.location = 14;
        locations::dispatch(&mut game, -1, -1).unwrap();
        locations::dispatch(&mut game, 6, 3).unwrap();
        locations::dispatch(&mut game, 4, 3).unwrap();
        assert_eq!(game.actors.walk_destination, Some(16));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 16 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 16);
        assert!(!game.is_blocked());
        locations::dispatch(&mut game, 6, 4).unwrap();
        locations::dispatch(&mut game, 4, 4).unwrap();
        assert_eq!(game.actors.walk_destination, Some(14));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 14 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 14);
        assert!(!game.is_blocked());
    }
}

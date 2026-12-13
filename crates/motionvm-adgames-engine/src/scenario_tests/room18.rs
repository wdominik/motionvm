//! The ticket office (room 18), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc18};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 18, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 18;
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
    let typ = game.scene.objects[18][usize::try_from(object).unwrap()].typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
    (x, y)
}

fn assert_voice_assets(game: &Game, scene: u32, prefix: &str, actor: i32) {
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
        let name = format!("{speaker}{}_{}.voc", dialogue::voice_id(scene), line.voc_no);
        assert!(
            !VocSample::parse(game.data.voc_bytes(&name).unwrap())
                .unwrap()
                .pcm
                .is_empty(),
            "{name}"
        );
    }
}

#[test]
fn dispatch_table_bounds_and_shipping_resources_identify_room18() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FB59_u32), (0x3FCF4, 0x2FE2F_u32)] {
        let indices: Vec<_> = game
            .data
            .exe
            .va_slice(table, 192)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, b)| (u32::from_le_bytes(*b) == target).then_some(i))
            .collect();
        assert_eq!(indices, [18]);
    }
    assert_eq!(game.data.exe.va_slice(0x28844, 1).unwrap(), [0xC3]);
    assert_eq!(game.data.exe.va_slice(0x288E2, 1).unwrap(), [0xC3]);
    let targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x27F40, 20)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(targets, [0x284D2, 0x284DE, 0x284EA, 0x284F6, 0x28502]);
    assert_eq!(
        game.data.exe.va_slice(0x86634, 8).unwrap(),
        [255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[18], (19, "loc15.pal".into()));
    assert_eq!(
        (
            game.actors.walk[18].selector,
            game.actors.walk[18].x,
            game.actors.walk[18].y
        ),
        (2, 115, 50)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E58, 4).unwrap(),
        [0x2C, 0x85, 4, 0]
    );
    assert!(XmiSong::parse(game.data.files_bytes("ZOFF34.XMI").unwrap()).is_ok());
    game.input.mouse_x = 310;
    game.input.mouse_y = 150;
    assert_eq!(game.hit_test(), 9);
    game.scene.location = 4;
    game.input.mouse_x = 140;
    game.input.mouse_y = 100;
    assert_eq!(game.hit_test(), 1);
}

#[test]
fn entry_preserves_door_flag_and_previous_companion_branch_until_explicit_writes() {
    for actor in [0, 0x24] {
        for gate in [0, 1, 255] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.flags[0x57] = 7;
            game.flags[0x60] = gate;
            game.scene.show_object(0x5B);
            game.scene.show_object(0x5D);
            game.scene.show_object(0x52);
            game.scene.show_object(0x53);
            game.scene.enable_slot(0);
            game.scene.enable_slot(1);
            enter(&mut game);
            assert_eq!(game.flags[0x57], 7);
            assert_eq!(game.room.deadlines[0], 1010);
            assert!(game.scene.object_drawn(0x50));
            assert!(!game.scene.object_drawn(0x5B));
            assert!(!game.scene.object_drawn(0x5D));
            assert!(game.scene.object_drawn(0x52));
            assert!(game.scene.object_drawn(0x53));
            assert_eq!(
                (
                    game.scene.hotspots[18][0].enabled,
                    game.scene.hotspots[18][1].enabled
                ),
                (1, 1)
            );
        }
    }
}

#[test]
fn companion_entry_selects_the_other_protagonist_and_chapter_five_removes_both() {
    for actor in [0, 0x24] {
        for chapter in [1, 5] {
            let Some(mut game) = fixture(chapter, actor) else {
                return;
            };
            game.flags[0x60] = 1;
            game.scene.hide_object(0x52);
            game.scene.hide_object(0x53);
            game.scene.disable_slot(0);
            game.scene.disable_slot(1);
            enter(&mut game);
            let (object, slot) = if actor == 0 { (0x53, 1) } else { (0x52, 0) };
            assert_eq!(game.scene.object_drawn(object), chapter != 5);
            assert_eq!(
                game.scene.hotspots[18][slot].enabled,
                i16::from(chapter != 5)
            );
            if chapter == 5 {
                assert!(!game.scene.object_drawn(0x52));
                assert!(!game.scene.object_drawn(0x53));
            }
        }
    }
}

#[test]
fn chapter_two_requires_both_exact_gate_values_before_advancing_stage() {
    for (chapter, stage, gate, armed) in [
        (2, 3, 1, true),
        (2, 2, 1, false),
        (2, 4, 1, false),
        (2, 3, 0, false),
        (2, 3, 2, false),
        (1, 3, 1, false),
        (5, 3, 1, false),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xA1] = stage;
        game.flags[0x4C] = gate;
        enter(&mut game);
        assert_eq!(game.room.deadlines[1], if armed { 1040 } else { 0 });
        assert_eq!(game.scene.object_drawn(0x5B), armed);
        assert_eq!(game.flags[0xA1], if armed { 4 } else { stage });
    }
}

#[test]
fn automatic_door_closes_at_equality_and_replaces_voc_even_when_sound_is_disabled() {
    for mode in [0, 1] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.flags[2] = mode;
        game.flags[0x57] = 1;
        game.room.deadlines[0] = 1010;
        game.scene.show_object(0x50);
        game.mixer.lock().unwrap().play_voc(VocSample {
            rate: 22_050,
            pcm: vec![255; 1000],
        });
        game.clock.ticks = 1009;
        loc18::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], 1010);
        game.clock.ticks = 1010;
        loc18::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], 0);
        assert_eq!(game.flags[0x57], 0);
        assert!(!game.scene.object_drawn(0x50));
        let mut actual = [0.0; 128];
        game.mixer.lock().unwrap().fill(&mut actual);
        let mut expected = [0.0; 128];
        if mode != 0 {
            let mut mixer = Mixer::new(22_050);
            mixer.play_voc(VocSample::parse(game.data.voc_bytes("DOOR2.VOC").unwrap()).unwrap());
            mixer.fill(&mut expected);
        }
        assert_eq!(
            actual, expected,
            "automatic closure is forced replacement, not idle-only sound2"
        );
    }
}

#[test]
fn scene_timer_is_strict_restores_default_actor_and_follows_the_door_branch() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.flags[0xA1] = 3;
        game.flags[0x4C] = 1;
        enter(&mut game);
        game.room.deadlines[0] = 1040;
        game.actors.walk[18].cur_actor = actor + 0x0D;
        game.scene.show_object(actor + 0x0D);
        game.clock.ticks = 1040;
        loc18::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], 0);
        assert_eq!(game.room.deadlines[1], 1040);
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks = 1041;
        loc18::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], 0);
        assert_eq!(game.dialogue.item, 0x30);
        assert!(!game.scene.object_drawn(actor + 0x0D));
        assert_eq!(game.actors.walk[18].cur_actor, game.actors.walk[18].actor);
        assert_eq!(game.dialogue.actor, game.actors.walk[18].actor);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[0] = 1;
    game.room.deadlines[1] = 1;
    game.clock.ticks = 0x8000_0000;
    loc18::frame(&mut game).unwrap();
    assert_eq!((game.room.deadlines[0], game.room.deadlines[1]), (1, 1));
    game.room.deadlines[0] = 0x8000_0000;
    game.room.deadlines[1] = 0x8000_0000;
    game.clock.ticks = 1;
    loc18::frame(&mut game).unwrap();
    assert_eq!((game.room.deadlines[0], game.room.deadlines[1]), (0, 0));
}

#[test]
fn only_shared_busy_timers_block_clicks_before_channel_colors() {
    for timer in 0..3 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.subtitles.channels[0].color = 7;
        match timer {
            0 => game.actors.walk_deadline = 1,
            1 => game.actors.arrival_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        loc18::handle(&mut game, 6, 9).unwrap();
        assert_eq!(game.flags[0x57], 0);
        assert_eq!(game.subtitles.channels[0].color, 7);
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for object in &mut game.scene.objects[18] {
        object.drawn = 1;
    }
    loc18::handle(&mut game, 6, 9).unwrap();
    assert_eq!(game.flags[0x57], 1);
}

#[test]
fn door_walk_is_gated_and_routes_each_valid_chapter_to_its_yard() {
    for chapter in [0, 1, 2, 3, 4, 5, 6, 255] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        loc18::handle(&mut game, 4, 9).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        loc18::handle(&mut game, 6, 9).unwrap();
        assert_eq!(game.flags[0x57], 1);
        loc18::handle(&mut game, 4, 9).unwrap();
        assert_eq!(
            game.actors.walk_destination,
            if (1..=5).contains(&chapter) {
                Some(u32::from(chapter) + 3)
            } else {
                None
            }
        );
        if game.actors.walk_destination.is_some() {
            assert_eq!(game.actors.walk_deadline, 1035);
            assert_eq!(game.actors.companion, 0x13);
        }
    }
}

#[test]
fn sugar_hand_exchange_removes_only_offered_item_and_grants_brush_with_the_original_pose() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.items.cursors[0x47] = 1;
        game.items.cursors[0x46] = 1;
        game.scene.enable_slot(6);
        game.scene.show_object(0x58);
        loc18::handle(&mut game, 0x47, 6).unwrap();
        assert_line(&game, 0x4D6A4);
        assert_eq!(game.flags[0x56], 1);
        assert!(game.items.cursors[0x47] == 0);
        assert!(game.items.cursors[0x18] != 0);
        assert!(game.items.cursors[0x46] != 0);
        assert_eq!(game.input.cursor, 2);
        assert_eq!(
            game.items.cursors[2], 0,
            "17D4B skips cursor2 below FIRST_ITEM10"
        );
        assert_eq!(game.actors.actor_swap_deadline, 1010);
        assert_eq!(game.actors.walk[18].cur_actor, actor + 0x0D);
        assert_eq!(pose(&game, actor + 0x0D), (115, 50));
        assert_eq!(pose(&game, actor + 0x1A), (115, 50));
        assert_eq!(game.scene.hotspots[18][6].enabled, 0);
        assert!(!game.scene.object_drawn(0x58));
    }
}

#[test]
fn locket_and_tickets_use_distinct_original_reach_directions() {
    for actor in [0, 0x24] {
        for (slot, item, object, reach, still) in
            [(7, 0x46, 0x5F, 0x0D, 0x1A), (8, 0x40, 0x51, 0x0F, 0x19)]
        {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            game.scene.enable_slot(usize::try_from(slot).unwrap());
            game.scene.show_object(object);
            loc18::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.walk[18].cur_actor, actor + reach);
            assert_eq!(pose(&game, actor + reach), (115, 50));
            assert_eq!(pose(&game, actor + still), (115, 50));
            assert!(!game.scene.object_drawn(object));
            assert_eq!(
                game.scene.hotspots[18][usize::try_from(slot).unwrap()].enabled,
                0
            );
            if slot == 8 {
                assert_line(&game, 0x4D718);
            }
        }
    }
}

#[test]
fn safe_requires_exact_stage_two_and_closes_only_drawn_value_one() {
    for drawn in [0, 1, 2] {
        for stage in [0, 1, 2, 3] {
            let Some(mut game) = fixture(1, 0) else {
                return;
            };
            game.scene.objects[18][0x60].drawn = drawn;
            game.flags[0xC6] = stage;
            game.scene.hide_object(0x5F);
            game.scene.disable_slot(7);
            loc18::handle(&mut game, 6, 12).unwrap();
            if drawn == 1 {
                assert!(!game.scene.object_drawn(0x60));
                assert!(!game.scene.object_drawn(0x5F));
                assert_eq!(game.scene.hotspots[18][7].enabled, 0);
            } else if stage == 2 {
                assert!(game.scene.object_drawn(0x60));
                assert!(game.scene.object_drawn(0x5F));
                assert_eq!(game.scene.hotspots[18][7].enabled, 1);
                assert_line(&game, 0x4D810);
            } else {
                assert_eq!(game.scene.objects[18][0x60].drawn, drawn);
                assert_line(&game, 0x4D850);
            }
        }
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0xC6] = 2;
    game.items.cursors[0x46] = 1;
    game.scene.show_object(0x5F);
    game.scene.enable_slot(7);
    game.scene.hide_object(0x60);
    loc18::handle(&mut game, 6, 12).unwrap();
    assert!(game.scene.object_drawn(0x5F));
    assert_eq!(
        game.scene.hotspots[18][7].enabled, 1,
        "owned item branch does not erase prior state"
    );
}

#[test]
fn cabinet_closes_every_nonzero_drawn_value_and_taken_branch_leaves_content_state() {
    for drawn in [0, 1, 2, -1] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.scene.objects[18][0x59].drawn = drawn;
        game.scene.show_object(0x58);
        game.scene.enable_slot(6);
        loc18::handle(&mut game, 6, 13).unwrap();
        assert_eq!(game.scene.object_drawn(0x59), drawn == 0);
        assert_eq!(game.scene.object_drawn(0x58), drawn == 0);
        assert_eq!(game.scene.hotspots[18][6].enabled, i16::from(drawn == 0));
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x56] = 1;
    game.scene.hide_object(0x59);
    game.scene.show_object(0x58);
    game.scene.enable_slot(6);
    loc18::handle(&mut game, 6, 13).unwrap();
    assert!(game.scene.object_drawn(0x58));
    assert_eq!(game.scene.hotspots[18][6].enabled, 1);
}

#[test]
fn every_look_preserves_its_original_pointer_text_and_unmatched_items_do_nothing() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    let texts = [
        0x4D4E4, 0x4D528, 0x4D578, 0x4D598, 0x4D5D0, 0x4D5F4, 0x4D634, 0x4D6C8, 0x4D6F4, 0x4D748,
        0x4D768, 0x4D7A4, 0x4D7F0, 0x4D888,
    ];
    for (slot, text) in texts.into_iter().enumerate() {
        loc18::handle(&mut game, 7, i32::try_from(slot).unwrap()).unwrap();
        assert_line(&game, text);
    }
    loc18::handle(&mut game, 6, 6).unwrap();
    assert_line(&game, 0x4D664);
    let line = game.subtitles.channels[0].text.clone();
    loc18::handle(&mut game, 0x46, 6).unwrap();
    assert_eq!(game.subtitles.channels[0].text, line);
}

#[test]
fn companion_dialogue_uses_protagonist_dependent_absolute_npc_sets_and_voice_prefixes() {
    for actor in [0, 0x24] {
        for slot in [0, 1] {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            loc18::handle(&mut game, 5, slot).unwrap();
            let (prefix, idle, talk, second) = if actor == 0 {
                ("je", 0x53, 0x55, 0x57)
            } else {
                ("fr", 0x52, 0x54, 0x56)
            };
            assert_eq!(dialogue::dialogue_def(0x2F, actor), Some((prefix, 0x83B78)));
            assert_eq!(game.dialogue.line_count, 5);
            assert_eq!(game.dialogue.prefix, prefix);
            assert_eq!(
                (game.dialogue.player_talk, game.dialogue.player_listen),
                (actor + 8, actor + 1)
            );
            assert_eq!(
                (game.dialogue.npc_idle_a, game.dialogue.npc_idle_b),
                (idle, 0)
            );
            assert_eq!(
                (game.dialogue.npc_talk_a, game.dialogue.npc_talk_b),
                (talk, second)
            );
            assert_eq!(
                (game.dialogue.npc_listen_a, game.dialogue.npc_listen_b),
                (idle, 0)
            );
            assert_eq!(
                (game.dialogue.player_color, game.dialogue.npc_color),
                (0xA7, 0xD0)
            );
            assert_eq!(game.dialogue.trailing_speaker, 0);
            assert_voice_assets(&game, 0x2F, prefix, actor);
            game.scene.show_object(talk);
            game.scene.show_object(second);
            game.end_dialogue();
            assert!(!game.scene.object_drawn(talk));
            assert!(!game.scene.object_drawn(second));
            assert!(game.scene.object_drawn(idle));
        }
    }
}

#[test]
fn sabrina_scene_keeps_nine_records_text_continuations_and_original_sprite_teardown() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        game.start_item(0x30);
        assert_eq!(dialogue::dialogue_def(0x30, actor), Some(("sa", 0x83BAC)));
        assert_eq!(game.dialogue.line_count, 9);
        assert_eq!(
            game.dialogue
                .lines
                .iter()
                .filter(|l| l.voc_no == 99)
                .count(),
            2
        );
        assert_eq!(
            (game.dialogue.player_talk, game.dialogue.player_listen),
            (actor + 9, actor + 2)
        );
        assert_eq!(
            (
                game.dialogue.npc_idle_a,
                game.dialogue.npc_talk_a,
                game.dialogue.npc_talk_b
            ),
            (0x5B, 0x5C, 0x5E)
        );
        assert_eq!(
            (game.dialogue.npc_listen_a, game.dialogue.npc_listen_b),
            (0x5B, 0)
        );
        assert_eq!(game.dialogue.trailing_speaker, 0);
        assert_voice_assets(&game, 0x30, "sa", actor);
        game.scene.show_object(0x5C);
        game.scene.show_object(0x5E);
        game.end_dialogue();
        assert!(!game.scene.object_drawn(0x5C));
        assert!(!game.scene.object_drawn(0x5E));
        assert!(game.scene.object_drawn(0x5B));
    }
}

#[test]
fn yard_round_trip_uses_real_walk_and_entry_completion_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.location = 4;
        game.flags[0x92] = 1;
        locations::dispatch(&mut game, -1, -1).unwrap();
        locations::dispatch(&mut game, 6, 1).unwrap();
        locations::dispatch(&mut game, 4, 1).unwrap();
        assert_eq!(game.actors.walk_destination, Some(18));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 18 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 18);
        assert!(!game.is_blocked());
        // Run the first post-entry frame, including the overdue automatic close.
        for _ in 0..3 {
            game.tick().unwrap();
        }
        assert_eq!(game.flags[0x57], 0);
        locations::dispatch(&mut game, 6, 9).unwrap();
        locations::dispatch(&mut game, 4, 9).unwrap();
        assert_eq!(game.actors.walk_destination, Some(4));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 4 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 4);
        assert!(!game.is_blocked());
    }
}

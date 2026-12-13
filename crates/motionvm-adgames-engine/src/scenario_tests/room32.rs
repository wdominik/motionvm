//! Viktor's workshop (room 32), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc32};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 32, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 32;
    game.actors.walk[32].cur_actor = game.actors.walk[32].actor;
    game.flags[0x10] = 1;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

fn assert_line(game: &Game, address: u32) {
    let expected: Vec<_> = game
        .data
        .exe
        .data_disp_string(address)
        .unwrap()
        .chars()
        .map(|c| u8::try_from(c).unwrap())
        .collect();
    let actual: Vec<_> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual, expected);
}

fn assert_sample(game: &Game, name: Option<&str>) {
    let mut actual = [0.0; 128];
    game.mixer.lock().unwrap().fill(&mut actual);
    let mut expected = [0.0; 128];
    let mut mixer = Mixer::new(22_050);
    if let Some(name) = name {
        mixer.play_voc(VocSample::parse(game.data.voc_bytes(name).unwrap()).unwrap());
    }
    mixer.fill(&mut expected);
    assert_eq!(actual, expected);
}

fn wait_ready(game: &mut Game, room: u32) {
    for _ in 0..150 {
        if game.scene.location == room && !game.is_blocked() && !game.actors.busy() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("movement did not finish in room {room}");
}

#[test]
fn inline_dispatch_bounds_and_resources_are_exact() {
    let Some(mut game) = fixture(0) else { return };
    for (table, target) in [(0x3F968, 0x2FC1D_u32), (0x3FCF4, 0x2FE91_u32)] {
        let selected: Vec<_> = game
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
        assert_eq!(selected, [32]);
    }
    for address in [0x3404D, 0x3FEC1, 0x3407B] {
        assert_eq!(game.data.exe.va_slice(address, 1).unwrap(), [0xC3]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x86708, 8).unwrap(),
        [255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[32], (33, "loc29.pal".into()));
    assert_eq!(
        (
            game.actors.walk[32].selector,
            game.actors.walk[32].x,
            game.actors.walk[32].y
        ),
        (2, 136, 67)
    );
    assert_eq!(
        game.data.exe.va_slice(0x10E90, 4).unwrap(),
        [0xA4, 0x85, 4, 0]
    );
    assert!(XmiSong::parse(game.data.files_bytes("ZOFF29.XMI").unwrap()).is_ok());
    for (slot, x, y) in [
        (4, 260, 100),
        (10, 278, 150),
        (11, 244, 58),
        (12, 230, 58),
        (13, 188, 65),
    ] {
        game.input.mouse_x = x;
        game.input.mouse_y = y;
        assert_eq!(
            game.scene.hotspots[32][slot].polygon,
            332 + i16::try_from(slot).unwrap()
        );
        assert_eq!(game.hit_test(), i32::try_from(slot).unwrap());
    }
}

#[test]
fn entry_preserves_unwritten_state_and_hides_exact_increment_before_store_range() {
    for actor in [0, 0x24] {
        for (chapter, stage) in [(1, 10), (2, 10), (3, 9), (3, 10), (3, 11), (4, 10), (5, 10)] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x10] = chapter;
            game.flags[0xA2] = stage;
            game.flags[0x8A] = 7;
            game.flags[0x7B] = 15;
            game.flags[0x7C] = 2;
            game.room.deadlines = [777; 9];
            for object in &mut game.scene.objects[32][0x50..=0x61] {
                object.drawn = 2;
            }
            for hotspot in &mut game.scene.hotspots[32] {
                hotspot.enabled = 7;
            }
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.room.deadlines[0], 1010);
            assert_eq!(game.room.deadlines[1..], [777; 8]);
            assert_eq!((game.flags[0x7B], game.flags[0x7C]), (15, 2));
            assert_eq!(game.scene.hotspots[32][13].enabled, 1);
            assert!(game.scene.object_drawn(0x60));
            assert_eq!(game.scene.objects[32][0x5F].drawn, 2);
            assert_eq!(game.scene.objects[32][0x61].drawn, 2);
            assert_eq!(game.scene.objects[32][0x5C].drawn, i16::from(chapter == 4));
            assert_eq!(game.scene.objects[32][0x5D].drawn, 0);
            assert_eq!(game.scene.objects[32][0x5E].drawn, 0);
            let tooth = chapter == 3 && stage == 10;
            assert_eq!(game.flags[0x8A], if tooth { 99 } else { 7 });
            assert_eq!(
                game.scene.hotspots[32][3].enabled,
                if tooth { 1 } else { 7 }
            );
            assert_eq!(
                game.scene.objects[32][0x52].drawn,
                if tooth { 1 } else { 2 }
            );
            assert_eq!(
                game.scene.hotspots[32][0].enabled,
                if chapter == 4 { 1 } else { 7 }
            );
            assert_eq!(
                game.scene.hotspots[32][9].enabled,
                if chapter == 4 { 0 } else { 7 }
            );
        }
    }
}

#[test]
fn shared_busy_gate_precedes_colors_but_no_workshop_object_blocks_clicks() {
    let Some(mut game) = fixture(0) else { return };
    game.subtitles.channels[0].color = 17;
    game.actors.actor_swap_deadline = 999;
    loc32::handle(&mut game, 0x48, 4).unwrap();
    assert_eq!(game.subtitles.channels[0].color, 17);
    assert_eq!(game.flags[0x7B], 0);
    game.actors.actor_swap_deadline = 0;
    for object in &mut game.scene.objects[32][0x50..=0x61] {
        object.drawn = 1;
    }
    loc32::handle(&mut game, 0x48, 4).unwrap();
    assert_eq!(game.flags[0x7B], 1);
    assert_eq!(
        (
            game.subtitles.channels[0].color,
            game.subtitles.channels[0].cardinal_outline,
            game.subtitles.channels[0].diagonal_outline
        ),
        (0xE0, 0x99, 0x80)
    );
}

#[test]
fn automatic_door_uses_inclusive_signed_deadline_and_forced_audio() {
    for (deadline, ticks, due) in [
        (1001, 1000, false),
        (1000, 1000, true),
        (999, 1000, true),
        (0, 1000, false),
        (0x8000_0000, 0x7FFF_FFFF, true),
        (0x7FFF_FFFF, 0x8000_0000, false),
    ] {
        let Some(mut game) = fixture(0) else { return };
        game.room.deadlines[0] = deadline;
        game.clock.ticks = ticks;
        game.flags[0x7C] = 2;
        game.scene.show_object(0x60);
        loc32::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[0], if due { 0 } else { deadline });
        assert_eq!(game.flags[0x7C], if due { 0 } else { 2 });
        assert_eq!(game.scene.object_drawn(0x60), !due);
    }
    for mode in [0_u32, 1, 0x100] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[2] = 1;
        game.play_sample("MELOD.VOC");
        game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
        game.room.deadlines[0] = 1000;
        loc32::frame(&mut game).unwrap();
        assert_sample(&game, (mode != 0).then_some("DOOR2.VOC"));
    }
}

#[test]
fn parts_increment_byte_without_deduplication_and_preserve_completed_stage() {
    for (slot, item, object, enabled_slot) in [(4, 0x48, 0x50, 1), (10, 0x11, 0x51, 2)] {
        for (before, after) in [(0, 1), (1, 2), (10, 11), (14, 15), (15, 15), (255, 0)] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0x7B] = before;
            game.input.cursor = item;
            // Dispatch does not recheck whether this offered item exists.
            game.items.cursors[usize::try_from(item).unwrap()] = 0;
            game.scene.objects[32][object].drawn = 1;
            loc32::handle(&mut game, item, slot).unwrap();
            assert_eq!(game.flags[0x7B], after);
            assert_eq!(game.input.cursor, 0);
            assert!(game.items.cursors[usize::try_from(item).unwrap()] == 0);
            assert_eq!(game.scene.objects[32][object].drawn, 1);
            assert_eq!(game.scene.hotspots[32][enabled_slot].enabled, 1);
        }
    }
}

#[test]
fn pickups_preserve_direction_side_coordinates_and_story_writes() {
    for actor in [0, 0x24] {
        for (slot, item, object, pose, still, line) in [
            (2, 0x11, 0x51, 0x0E, 0x19, 0x5040C),
            (3, 0x17, 0x52, 0x0F, 0x19, 0x506D4),
            (8, 0x0E, 0x61, 0x0D, 0x1A, 0x5062C),
        ] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x10] = 4;
            game.flags[0xA2] = 8;
            game.flags[0x7B] = 10;
            game.actors.walk[32].cur_x = 151;
            game.actors.walk[32].cur_y = 98;
            game.scene.hotspots[32][usize::try_from(slot).unwrap()].enabled = 1;
            game.scene.show_object(object);
            loc32::handle(&mut game, 6, slot).unwrap();
            assert_eq!(game.input.cursor, 2);
            assert!(game.items.cursors[item] != 0);
            assert_eq!(
                game.items.cursors[2], 0,
                "17D4B skips cursor2 below FIRST_ITEM10"
            );
            assert!(!game.scene.object_drawn(object));
            assert_eq!(
                game.scene.hotspots[32][usize::try_from(slot).unwrap()].enabled,
                0
            );
            assert_eq!(game.flags[0x7B], 10);
            assert_eq!(game.flags[0xA2], if slot == 3 { 11 } else { 8 });
            assert_eq!(game.actors.walk[32].cur_actor, actor + pose);
            assert_eq!(game.actors.swap_actor, actor + still);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            for id in [actor + pose, actor + still] {
                let typ = game.scene.objects[32][usize::try_from(id).unwrap()].typ;
                let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
                assert_eq!((x, y), (151, 98));
            }
            assert_line(&game, line);
        }
    }
}

#[test]
fn clock_container_is_only_taken_in_chapter_four() {
    for chapter in [0, 1, 2, 3, 5, 255] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0x10] = chapter;
        game.items.cursors[0x0E] = 0;
        loc32::handle(&mut game, 6, 8).unwrap();
        assert!(game.items.cursors[0x0E] == 0);
        assert_eq!(game.actors.actor_swap_deadline, 0);
        assert_eq!(game.scene.hotspots[32][8].enabled, 1);
        assert!(game.scene.object_drawn(0x61));
        assert_line(&game, 0x5066C);
    }
}

#[test]
fn closing_levers_use_original_non_ascii_filename_and_preserve_stage() {
    for (slot, object) in [(11, 0x53), (12, 0x54)] {
        for mode in [0_u32, 1, 0x100] {
            let Some(mut game) = fixture(0) else { return };
            let name = game.data.exe.data_disp_string(0x505A0).unwrap();
            assert_eq!(
                name.chars()
                    .map(|c| u8::try_from(c).unwrap())
                    .collect::<Vec<_>>(),
                b"MII\x99\x99P.VOC"
            );
            let record = game.data.files.find(&name).unwrap();
            assert_eq!(record.ndx_offset, 0xAE0);
            assert_eq!(&record.name_raw[..10], b"mii\x99\x99p.voc");
            assert!(
                !VocSample::parse(game.data.voc_bytes(&name).unwrap())
                    .unwrap()
                    .pcm
                    .is_empty()
            );
            game.flags[0x7B] = 10;
            game.flags[2] = 1;
            game.play_sample("MELOD.VOC");
            game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
            game.scene.show_object(object);
            game.scene.hotspots[36][8].enabled = 7;
            loc32::handle(&mut game, 6, slot).unwrap();
            assert_eq!(game.flags[0x7B], 10);
            assert!(!game.scene.object_drawn(object));
            assert_eq!(game.scene.hotspots[36][8].enabled, 7);
            assert_sample(&game, (mode != 0).then_some(name.as_str()));
        }
    }
}

#[test]
fn newly_shown_levers_set_ten_except_completed_fifteen() {
    for (slot, object) in [(11, 0x53), (12, 0x54)] {
        for (stage, drawn) in [(0, 0), (1, 2), (9, -1), (15, 0), (255, 2)] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[2] = 1;
            game.flags[0x7B] = stage;
            game.scene.objects[32][object].drawn = drawn;
            loc32::handle(&mut game, 6, slot).unwrap();
            assert_eq!(game.scene.objects[32][object].drawn, 1);
            assert_eq!(game.flags[0x7B], if stage == 15 { 15 } else { 10 });
            assert_sample(&game, Some("UOHVOX.VOC"));
        }
    }
}

#[test]
fn stage_ten_requires_both_parts_drawn_exactly_one_and_keeps_failed_lever_shown() {
    for slot in [11, 12] {
        for (gear, cable) in [(0, 1), (1, 0), (2, 1), (1, -1)] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[0x7B] = 10;
            game.scene.objects[32][0x50].drawn = gear;
            game.scene.objects[32][0x51].drawn = cable;
            game.scene.hotspots[36][8].enabled = 7;
            loc32::handle(&mut game, 6, slot).unwrap();
            assert_eq!(game.flags[0x7B], 10);
            assert!(
                game.scene
                    .object_drawn(if slot == 11 { 0x53 } else { 0x54 })
            );
            assert_eq!(
                (
                    game.scene.objects[32][0x50].drawn,
                    game.scene.objects[32][0x51].drawn
                ),
                (gear, cable)
            );
            assert_eq!(game.scene.hotspots[36][8].enabled, 7);
            assert_line(&game, 0x505C4);
        }
    }
}

#[test]
fn left_success_performs_exact_cross_room_alias_and_right_success_does_not() {
    for slot in [11, 12] {
        let Some(mut game) = fixture(0) else { return };
        assert_eq!(
            game.data.exe.va_slice(0x33D8E, 6).unwrap(),
            [0x8D, 0x86, 0x40, 1, 0, 0]
        );
        assert_eq!(
            game.data.exe.va_slice(0x33D9B, 9).unwrap(),
            [0x66, 0xC7, 0x80, 0xF2, 0x50, 0, 0, 0, 0]
        );
        let address = 0x550F0 + 32 * 72 + 0x140 + 2;
        assert_eq!(address, 0x550F0 + 36 * 72 + 8 * 4 + 2);
        assert_eq!(
            game.data.exe.va_slice(address - 2, 4).unwrap(),
            [255, 255, 0, 0]
        );
        for row in &mut game.scene.hotspots {
            for hotspot in row {
                hotspot.enabled = 7;
            }
        }
        game.flags[0x7B] = 10;
        game.scene.show_object(0x50);
        game.scene.show_object(0x51);
        loc32::handle(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[0x7B], 15);
        assert!(!game.scene.object_drawn(0x50));
        assert!(game.scene.object_drawn(0x51));
        for (room, row) in game.scene.hotspots.iter().enumerate() {
            for (index, hotspot) in row.iter().enumerate() {
                let expected = if slot == 12 && room == 36 && index == 8 {
                    0
                } else {
                    7
                };
                assert_eq!(hotspot.enabled, expected, "room{room} slot{index}");
            }
        }
        assert_line(&game, 0x504DC);
    }
}

#[test]
fn lever_success_replaces_speech_with_melody_even_when_sound_is_muted() {
    for slot in [11, 12] {
        for mode in [0_u32, 1, 0x100] {
            let Some(mut game) = fixture(0) else { return };
            game.flags[2..6].copy_from_slice(&mode.to_le_bytes());
            game.flags[6] = 1;
            game.flags[0x7B] = 10;
            game.scene.show_object(0x50);
            game.scene.show_object(0x51);
            loc32::handle(&mut game, 6, slot).unwrap();
            assert_line(&game, 0x504DC);
            assert_sample(&game, (mode != 0).then_some("MELOD.VOC"));
        }
    }
}

#[test]
fn footswitch_uses_walk_verb_without_moving_and_preserves_busy_speech() {
    for (gear, cable) in [(0, 1), (1, 0), (2, 1), (1, 2), (1, 1)] {
        let Some(mut game) = fixture(0) else { return };
        game.scene.objects[32][0x50].drawn = gear;
        game.scene.objects[32][0x51].drawn = cable;
        game.flags[0x7B] = 4;
        loc32::handle(&mut game, 4, 10).unwrap();
        let success = gear == 1 && cable == 1;
        assert_eq!(game.flags[0x7B], if success { 15 } else { 4 });
        assert_eq!(game.actors.walk_destination, None);
        assert_eq!(game.actors.walk_deadline, 0);
        assert_line(&game, if success { 0x504DC } else { 0x504F4 });
    }
    for speech in [0, 1] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[2] = 1;
        game.flags[6] = speech;
        game.scene.show_object(0x50);
        game.scene.show_object(0x51);
        loc32::handle(&mut game, 4, 10).unwrap();
        assert_sample(
            &game,
            Some(if speech == 1 {
                "SP629.VOC"
            } else {
                "FXHUB.VOC"
            }),
        );
    }
}

#[test]
fn hypnosis_retains_item_and_scene67_preserves_original_lines_sprites_and_voices() {
    for actor in [0, 0x24] {
        for stage in [0, 10, 15, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x7B] = stage;
            game.items.cursors[0x1C] = 1;
            game.input.cursor = 0x1C;
            game.scene.show_object(0x5C);
            loc32::handle(&mut game, 0x1C, 0).unwrap();
            assert_eq!(game.flags[0x7B], if stage == 15 { 15 } else { 1 });
            assert!(game.items.cursors[0x1C] != 0);
            assert_eq!(game.input.cursor, 0x1C);
            assert_eq!(dialogue::dialogue_def(0x67, actor), Some(("ot", 0x85104)));
            assert_eq!(game.dialogue.line_count, 9);
            assert_eq!(game.dialogue.lines.len(), 9);
            assert_eq!(game.dialogue.trailing_speaker, 0);
            assert_eq!(
                (game.dialogue.player_talk, game.dialogue.player_listen),
                (actor + 10, actor + 3)
            );
            assert_eq!(
                (game.dialogue.player_color, game.dialogue.npc_color),
                (0xA7, 0xD0)
            );
            assert_eq!(
                [
                    game.dialogue.npc_idle_a,
                    game.dialogue.npc_idle_b,
                    game.dialogue.npc_talk_a,
                    game.dialogue.npc_talk_b,
                    game.dialogue.npc_listen_a,
                    game.dialogue.npc_listen_b
                ],
                [0x5C, 0, 0x5D, 0x5F, 0x5E, 0]
            );
            for (i, line) in game.dialogue.lines.iter().enumerate() {
                assert_eq!(line.voc_no, u32::try_from(i + 1).unwrap());
                assert_eq!(line.npc, i % 2 == 1);
                let prefix = if line.npc {
                    "OT"
                } else if actor == 0 {
                    "FR"
                } else {
                    "JE"
                };
                let name = format!("{prefix}103_{}.VOC", line.voc_no);
                assert!(
                    !VocSample::parse(game.data.voc_bytes(&name).unwrap())
                        .unwrap()
                        .pcm
                        .is_empty()
                );
            }
            game.end_dialogue();
            assert_eq!(game.flags[0x11], 0);
            assert!(game.scene.object_drawn(0x5C));
            assert!(!game.scene.object_drawn(0x5D));
            assert!(!game.scene.object_drawn(0x5F));
        }
    }
}

#[test]
fn every_original_look_line_and_footswitch_use_are_preserved() {
    let Some(mut game) = fixture(0) else { return };
    for (slot, text) in [
        0x503A0, 0x503C8, 0x503EC, 0x506A0, 0x5042C, 0x5044C, 0x50468, 0x5048C, 0x50610, 0x504B4,
        0x50538, 0x5058C, 0x505F0, 0x4A434,
    ]
    .into_iter()
    .enumerate()
    {
        loc32::handle(&mut game, 7, i32::try_from(slot).unwrap()).unwrap();
        assert_line(&game, text);
    }
    loc32::handle(&mut game, 6, 10).unwrap();
    assert_line(&game, 0x50558);
}

#[test]
fn door_toggle_and_actual_hall_round_trip_use_the_room_handlers_for_both_actors() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x10] = 3;
        game.enter_location(31).unwrap();
        wait_ready(&mut game, 31);
        locations::dispatch(&mut game, 6, 5).unwrap();
        assert_eq!(game.flags[0x7A], 1);
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, Some(32));
        wait_ready(&mut game, 32);
        assert_eq!(game.flags[0x7C], 0);
        assert_eq!(game.room.deadlines[0], 0);
        locations::dispatch(&mut game, 4, 13).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, 13).unwrap();
        assert_eq!(game.flags[0x7C], 1);
        assert!(game.scene.object_drawn(0x60));
        locations::dispatch(&mut game, 6, 13).unwrap();
        assert_eq!(game.flags[0x7C], 0);
        assert!(!game.scene.object_drawn(0x60));
        locations::dispatch(&mut game, 6, 13).unwrap();
        locations::dispatch(&mut game, 4, 13).unwrap();
        assert_eq!(game.actors.walk_destination, Some(31));
        assert_eq!(game.actors.companion, actor + 0x14);
        wait_ready(&mut game, 31);
        assert_eq!(game.flags[0x7A], 0);
        assert!(!game.scene.object_drawn(0x50));
    }
}

//! The lion room (room 15), held to its handler in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc15};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 15, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 15;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.flags[0x10] = chapter;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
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
    assert_eq!(
        game.subtitles.channels[0]
            .text
            .chars()
            .map(crate::video::to_cp437)
            .collect::<Vec<_>>(),
        expected
    );
}

#[test]
fn dispatch_resource_and_polygon_bytes_identify_room_and_return_route() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB2F_u32), (0x3FCF4, 0x2FE1A_u32)] {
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
        assert_eq!(selected, [15]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x86618, 12).unwrap(),
        [81, 0, 0, 0, 82, 0, 0, 0, 2, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[15], (16, "loc12.pal".into()));
    assert_eq!(
        (
            game.actors.walk[15].selector,
            game.actors.walk[15].actor,
            game.actors.walk[15].x,
            game.actors.walk[15].y
        ),
        (2, 2, 34, 41)
    );
    assert_eq!(game.scene.hotspots[15][4].polygon, 133);
    assert!(crate::overlay::hit_polygon(
        &game.scene.overlay.polygons[133],
        50,
        60
    ));
    // These four DWORDs belong to room16's switch, not room15's frame code.
    let targets: Vec<_> = game
        .data
        .exe
        .va_slice(0x25A8C, 16)
        .unwrap()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b) + 0x10000)
        .collect();
    assert_eq!(targets, [0x25B0A, 0x25BE7, 0x25C3F, 0x25CFF]);
}

#[test]
fn entry_loop_hides_51_through_5b_and_resets_only_two_explicit_frames() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0x65] = 6;
    game.scene.frame.fill(77);
    for object in &mut game.scene.objects[15][0x50..=0x5D] {
        object.drawn = 2;
    }
    for slot in &mut game.scene.hotspots[15][..4] {
        slot.enabled = 2;
    }
    game.room.deadlines[2] = 777;
    game.flags[0x4E] = 255;
    locations::dispatch(&mut game, -1, -1).unwrap();
    assert_eq!(game.scene.objects[15][0x50].drawn, 2);
    for (i, object) in game.scene.objects[15][0x51..=0x5B].iter().enumerate() {
        assert_eq!(object.drawn, 0);
        assert_eq!(game.scene.frame[0x51 + i], if i < 2 { 0 } else { 77 });
    }
    for object in [0x5C, 0x5D] {
        assert_eq!(game.scene.objects[15][object].drawn, 1);
        assert_eq!(game.scene.frame[object], 77);
    }
    for slot in &game.scene.hotspots[15][..3] {
        assert_eq!(slot.enabled, 0);
    }
    assert_eq!(game.scene.hotspots[15][3].enabled, 2);
    assert_eq!(
        (
            game.room.deadlines[2],
            game.flags[0x4E],
            game.actors.idle_deadline
        ),
        (777, 1, 1150)
    );
}

#[test]
fn first_chapter_gate_compares_exact_byte_six_and_other_chapters_preserve_timer() {
    for (chapter, state, shown, deadline) in [
        (1, 0, true, 1050),
        (1, 5, true, 1050),
        (1, 6, false, 777),
        (1, 255, true, 1050),
        (0, 6, true, 777),
        (2, 6, true, 777),
        (4, 6, true, 777),
        (5, 6, true, 777),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0x65] = state;
        game.room.deadlines[2] = 777;
        locations::dispatch(&mut game, -1, -1).unwrap();
        for object in [0x53, 0x54, 0x58] {
            assert_eq!(game.scene.object_drawn(object), shown);
        }
        for slot in &game.scene.hotspots[15][..3] {
            assert_eq!(slot.enabled, i16::from(shown));
        }
        assert_eq!(game.room.deadlines[2], deadline);
    }
}

#[test]
fn third_chapter_item_and_absence_gates_preserve_unmentioned_slot_and_object() {
    for item in [false, true] {
        for state in [0, 1, 2, 3, 255] {
            let Some(mut game) = fixture(3, 0) else {
                return;
            };
            game.items.cursors[0x10] = u8::from(item);
            game.flags[0xA2] = state;
            game.scene.objects[15][0x50].drawn = 2;
            game.scene.hotspots[15][3].enabled = 2;
            game.room.deadlines[2] = 777;
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.scene.objects[15][0x50].drawn, if item { 2 } else { 1 });
            assert_eq!(game.scene.hotspots[15][3].enabled, if item { 2 } else { 1 });
            let absent = matches!(state, 1 | 2);
            for object in [0x53, 0x54, 0x58] {
                assert_eq!(game.scene.object_drawn(object), !absent);
            }
            assert_eq!(game.room.deadlines[2], 777);
            if absent {
                assert_line(&game, 0x4C620);
                assert_eq!(
                    (
                        game.subtitles.channels[0].color,
                        game.subtitles.channels[0].cardinal_outline,
                        game.subtitles.channels[0].diagonal_outline
                    ),
                    (0xE0, 0x99, 0x80)
                );
            }
        }
    }
}

#[test]
fn absolute_animation_objects_and_walk_timers_block_before_colors() {
    for actor in [0, 0x24] {
        for which in 0..5 {
            let Some(mut game) = fixture(1, actor) else {
                return;
            };
            match which {
                0 => game.actors.arrival_deadline = 1,
                1 => game.actors.walk_deadline = 1,
                2 => game.actors.actor_swap_deadline = 1,
                3 => game.scene.objects[15][0x51].drawn = 1,
                _ => game.scene.objects[15][0x52].drawn = 1,
            }
            game.subtitles.channels[0].color = 11;
            game.subtitles.channels[0].cardinal_outline = 12;
            game.subtitles.channels[0].diagonal_outline = 13;
            locations::dispatch(&mut game, 6, 4).unwrap();
            assert_eq!(game.flags[0x4E], 0);
            assert_eq!(
                (
                    game.subtitles.channels[0].color,
                    game.subtitles.channels[0].cardinal_outline,
                    game.subtitles.channels[0].diagonal_outline
                ),
                (11, 12, 13)
            );
        }
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.objects[15][0x51].drawn = 2;
        game.scene.objects[15][0x52].drawn = 2;
        game.flags[0xDD] = 1;
        locations::dispatch(&mut game, 6, 4).unwrap();
        assert_eq!(game.flags[0x4E], 1);
    }
}

#[test]
fn explicit_lines_and_conditional_lion_description_match_original_bytes() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4C65C),
        (1, 0x4C67C),
        (2, 0x4C6A0),
        (3, 0x4C6C4),
        (4, 0x4C740),
        (5, 0x4C764),
        (6, 0x4C79C),
        (7, 0x4C7BC),
        (8, 0x4C7D8),
        (9, 0x4C808),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for state in [0, 1, 2, 3, 255] {
        game.flags[0xA2] = state;
        locations::dispatch(&mut game, 7, 10).unwrap();
        assert_line(
            &game,
            if matches!(state, 1 | 2) {
                0x4C854
            } else {
                0x4C89C
            },
        );
    }
    for (cursor, text) in [(4, 0x4C834), (6, 0x4C8C8)] {
        locations::dispatch(&mut game, cursor, 10).unwrap();
        assert_line(&game, text);
        assert_eq!(game.actors.walk_destination, None);
    }
}

#[test]
fn both_picture_look_branches_increment_only_zero_and_one() {
    for slot in [6, 7] {
        for before in [0, 1, 2, 3, 255] {
            let Some(mut game) = fixture(0, 0) else {
                return;
            };
            game.flags[0xC6] = before;
            locations::dispatch(&mut game, 7, slot).unwrap();
            assert_eq!(
                game.flags[0xC6],
                if before < 2 { before + 1 } else { before }
            );
            let saved = game.flags[0xC6];
            locations::dispatch(&mut game, 5, slot).unwrap();
            assert_eq!(game.flags[0xC6], saved);
        }
    }
}

#[test]
fn pickup_uses_current_coordinates_and_exact_reach_and_arrival_poses() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        game.actors.walk[15].cur_x = 123;
        game.actors.walk[15].cur_y = 87;
        game.scene.enable_slot(3);
        game.scene.show_object(0x50);
        locations::dispatch(&mut game, 6, 3).unwrap();
        assert_eq!(game.flags[0x261], 1);
        assert!(game.items.cursors[0x10] != 0);
        assert_eq!(game.input.cursor, 2);
        assert_eq!(
            (
                game.actors.walk[15].cur_actor,
                game.actors.swap_actor,
                game.actors.actor_swap_deadline
            ),
            (actor + 0xC, actor + 0x1A, 1010)
        );
        for object in [actor + 0xC, actor + 0x1A] {
            let kind =
                usize::try_from(game.scene.objects[15][usize::try_from(object).unwrap()].typ)
                    .unwrap();
            let (_, x, y) = game.scene.types[kind].slots[0];
            assert_eq!((x, y), (123, 87));
        }
        assert!(!game.scene.object_drawn(0x50));
        assert_eq!(game.scene.hotspots[15][3].enabled, 0);
        assert_line(&game, 0x4C6FC);
    }
}

#[test]
fn return_door_reopens_on_entry_and_nonzero_bytes_allow_the_correct_side() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    locations::dispatch(&mut game, -1, -1).unwrap();
    assert_eq!(game.flags[0x4E], 1);
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert_eq!(game.flags[0x4E], 0);
    assert!(!game.scene.object_drawn(0x5C));
    locations::dispatch(&mut game, 4, 4).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    locations::dispatch(&mut game, 6, 4).unwrap();
    assert!(game.scene.object_drawn(0x5C));
    game.flags[0x4E] = 255;
    locations::dispatch(&mut game, 4, 4).unwrap();
    assert_eq!(
        (
            game.actors.walk_destination,
            game.actors.companion,
            game.actors.walk_deadline
        ),
        (Some(14), 0x14, 1035)
    );
}

#[test]
fn offering_item_4f_consumes_it_without_an_extra_chapter_gate() {
    for chapter in [1, 3, 5] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.items.cursors[0x4F] = 1;
        game.input.cursor = 0x4F;
        game.flags[0xA2] = 255;
        for object in [0x53, 0x54, 0x58] {
            game.scene.hide_object(object);
        }
        for slot in 0..=2 {
            game.scene.disable_slot(slot);
        }
        locations::dispatch(&mut game, 0x4F, 10).unwrap();
        assert!(game.items.cursors[0x4F] == 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.flags[0xA2], 3);
        assert_line(&game, 0x4C8F8);
        for object in [0x53, 0x54, 0x58] {
            assert!(game.scene.object_drawn(object));
        }
        for slot in &game.scene.hotspots[15][..3] {
            assert_eq!(slot.enabled, 1);
        }
        assert_eq!((game.room.deadlines[2], game.room.deadlines[3]), (0, 0));
    }
}

#[test]
fn timed_greeting_and_actor_specific_animation_obey_strict_deadlines() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        locations::dispatch(&mut game, -1, -1).unwrap();
        game.clock.ticks = 1050;
        loc15::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks = 1051;
        loc15::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.deadlines[2],
                game.room.deadlines[3],
                game.dialogue.item
            ),
            (0, 1081, 0x2B)
        );
        assert_eq!(game.dialogue.actor, actor + 2);
        game.clock.ticks = 1081;
        loc15::frame(&mut game).unwrap();
        assert_eq!(game.room.deadlines[1], 0);
        game.clock.ticks = 1082;
        loc15::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.deadlines[3],
                game.room.deadlines[1],
                game.actors.idle_deadline
            ),
            (0, 1132, 1282)
        );
        assert!(!game.scene.object_drawn(0x54));
        assert!(!game.scene.object_drawn(0x5D));
        assert!(
            game.scene
                .object_drawn(if actor == 0 { 0x51 } else { 0x52 })
        );
    }
}

#[test]
fn frame_timer_order_preserves_a_new_greeting_deadline_and_chapter_gate() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.room.deadlines[2] = 999;
    game.room.deadlines[3] = 999;
    loc15::frame(&mut game).unwrap();
    assert_eq!(
        (
            game.room.deadlines[1],
            game.room.deadlines[2],
            game.room.deadlines[3]
        ),
        (1050, 0, 1030)
    );
    assert_eq!(game.dialogue.item, 0x2B);
    assert!(game.scene.object_drawn(0x51));
    let Some(mut game) = fixture(3, 0) else {
        return;
    };
    game.room.deadlines[3] = 999;
    loc15::frame(&mut game).unwrap();
    assert_eq!((game.room.deadlines[3], game.room.deadlines[1]), (999, 0));
    game.room.deadlines[2] = 999;
    loc15::frame(&mut game).unwrap();
    assert_eq!((game.room.deadlines[3], game.dialogue.item), (1030, 0x2B));
}

#[test]
fn signed_frame_threshold_hides_actor_before_return_deadline_and_loads_once() {
    for frame in [0, 14, 15, 0xFFFF] {
        let Some(mut game) = fixture(0, 0) else {
            return;
        };
        let actor = game.actors.walk[15].actor;
        game.actors.walk[15].cur_actor = actor;
        game.scene.show_object(actor);
        game.room.deadlines[1] = 1000;
        game.scene.frame[0x51] = frame;
        loc15::frame(&mut game).unwrap();
        assert_eq!(
            game.scene.object_drawn(actor),
            (crate::num::signed_word(frame)) < 15
        );
        assert!(!game.is_blocked());
        assert_eq!(game.room.deadlines[1], 1000);
    }
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    game.room.deadlines[1] = 999;
    game.scene.frame[0x52] = 15;
    loc15::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 14);
    assert_eq!(game.room.deadlines[1], 0);
    assert!(game.is_blocked());
    let mut beam = VgaClock::default();
    let mut edges = 0;
    while edges < 133 {
        let (units, event) = beam.next_event();
        beam.events_for(units);
        game.advance_hardware(units, |_, _| {}).unwrap();
        if event == VgaEvent::Retrace {
            edges += 1;
        }
        assert_eq!(game.is_blocked(), edges < 133);
    }
    assert_eq!(game.scene.location, 14);
    assert_eq!(game.scene.frame[0x51], 0);
}

#[test]
fn all_four_dialogue_records_and_six_original_voices_match_the_scene_setup() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        assert_eq!(dialogue::dialogue_def(0x2B, actor), Some(("sc", 0x83A90)));
        assert_eq!(dialogue::voice_id(0x2B), 0x2B);
        let raw = game.data.exe.va_slice(0x83A90, 40).unwrap().to_vec();
        game.start_item(0x2B);
        assert_eq!(game.dialogue.lines.len(), 4);
        assert_eq!(
            (
                game.dialogue.player_talk,
                game.dialogue.player_listen,
                game.dialogue.player_color
            ),
            (actor + 9, actor + 2, 0xA7)
        );
        assert_eq!(
            (
                game.dialogue.npc_idle_a,
                game.dialogue.npc_idle_b,
                game.dialogue.npc_talk_a,
                game.dialogue.npc_talk_b,
                game.dialogue.npc_listen_a,
                game.dialogue.npc_listen_b,
                game.dialogue.npc_color
            ),
            (0x54, 0, 0x57, 0x55, 0x54, 0, 0xD0)
        );
        for (line, row) in game.dialogue.lines.iter().zip(raw.as_chunks::<10>().0) {
            assert_eq!(
                line.voc_no,
                u32::from_le_bytes(row[..4].try_into().unwrap())
            );
            assert_eq!(line.npc, row[4] == 1);
            let expected = game
                .data
                .exe
                .data_disp_string(u32::from_le_bytes(row[6..].try_into().unwrap()))
                .unwrap();
            assert_eq!(
                line.text
                    .chars()
                    .map(crate::video::to_cp437)
                    .collect::<Vec<_>>(),
                expected
                    .chars()
                    .map(|ch| u8::try_from(ch).unwrap())
                    .collect::<Vec<_>>()
            );
            let prefix = if line.npc {
                "sc"
            } else if actor == 0 {
                "fr"
            } else {
                "je"
            };
            VocSample::parse(
                game.data
                    .voc_bytes(&format!("{prefix}43_{}.voc", line.voc_no))
                    .unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn global_dispatch_defers_lion_animation_until_greeting_dialogue_ends() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    locations::dispatch(&mut game, -1, -1).unwrap();
    game.clock.ticks = 1051;
    game.frame_step().unwrap();
    assert_eq!((game.dialogue.item, game.room.deadlines[3]), (0x2B, 1081));
    assert!(game.flag(0x11));

    // 0x18688..0x18696 selects dialogue OR the walk/room branch.
    // Advancing the counter beyond rt3 does not dispatch room15 while locked.
    game.clock.ticks = 1200;
    game.frame_step().unwrap();
    assert!(game.flag(0x11));
    assert_eq!((game.room.deadlines[3], game.room.deadlines[1]), (1081, 0));
    assert!(!game.scene.object_drawn(0x51));

    game.end_dialogue();
    game.clock.ticks = 1201;
    game.frame_step().unwrap();
    assert_eq!((game.room.deadlines[3], game.room.deadlines[1]), (0, 1251));
    assert!(game.scene.object_drawn(0x51));
}

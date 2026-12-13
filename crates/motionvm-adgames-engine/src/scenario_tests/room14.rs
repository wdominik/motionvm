//! The backstage passage (room 14), held to its handler in the disassembly, on
//! the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc14};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 14, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 14;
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
fn dispatch_resources_and_route_polygons_identify_the_passage() {
    let Some(game) = fixture(1, 0) else { return };
    for (table, target) in [(0x3F968, 0x2FB21_u32), (0x3FCF4, 0x2FE13_u32)] {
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
        assert_eq!(selected, [14]);
    }
    assert_eq!(
        game.data.exe.va_slice(0x86610, 8).unwrap(),
        [255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[14], (15, "loc11.pal".into()));
    assert_eq!(
        (
            game.actors.walk[14].selector,
            game.actors.walk[14].actor,
            game.actors.walk[14].x,
            game.actors.walk[14].y
        ),
        (1, 1, 107, 52)
    );
    for (room, slot, polygon, x, y) in [
        (13, 4, 119, 160, 60),
        (14, 2, 123, 78, 65),
        (14, 3, 124, 260, 70),
        (14, 4, 125, 160, 60),
        (14, 5, 126, 20, 180),
    ] {
        assert_eq!(game.scene.hotspots[room][slot].polygon, polygon);
        assert!(crate::overlay::hit_polygon(
            &game.scene.overlay.polygons[usize::try_from(polygon).unwrap()],
            x,
            y
        ));
    }
}

#[test]
fn entry_resets_only_the_expected_doors_and_preserves_unmentioned_state() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for object in &mut game.scene.objects[14][0x50..=0x57] {
        object.drawn = 2;
    }
    game.flags[0x4B] = 2;
    game.flags[0x4D] = 255;
    game.flags[0xDD] = 2;
    game.scene.hotspots[14][0].enabled = 2;
    game.scene.hotspots[14][7].enabled = 2;
    game.room.deadlines = [777; 9];
    locations::dispatch(&mut game, -1, -1).unwrap();
    for object in [0x50, 0x51, 0x54, 0x56, 0x57] {
        assert_eq!(game.scene.objects[14][object].drawn, 0);
    }
    for object in [0x52, 0x53, 0x55] {
        assert_eq!(game.scene.objects[14][object].drawn, 2);
    }
    assert_eq!(
        (game.flags[0x4B], game.flags[0x4D], game.flags[0xDD]),
        (0, 0, 2)
    );
    assert_eq!(
        (
            game.scene.hotspots[14][0].enabled,
            game.scene.hotspots[14][7].enabled
        ),
        (0, 2)
    );
    assert_eq!(game.room.deadlines, [777; 9]);
    assert_eq!(game.actors.idle_deadline, 1150);
    assert_eq!(game.actors.walk[14].cur_actor, 1);
}

#[test]
fn chapter_two_entry_uses_unsigned_stage_below_five() {
    for stage in [0, 4, 5, 255] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.flags[0xA1] = stage;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.scene.object_drawn(0x51), stage < 5);
        assert_eq!(game.scene.hotspots[14][0].enabled, i16::from(stage < 5));
        assert_eq!(game.dialogue.item, 0);
    }
}

#[test]
fn third_chapter_entry_starts_scene_before_music_and_walk_in() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(3, actor) else {
            return;
        };
        game.flags[0x9C] = 3;
        game.flags[2] = 2;
        game.flags[6] = 2;
        game.mixer.lock().unwrap().music_enabled = true;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(
            (game.flags[0x9C], game.scene.hotspots[14][0].enabled),
            (4, 0)
        );
        assert!(game.scene.object_drawn(0x51));
        assert_eq!(game.dialogue.item, 0x2A);
        assert_eq!(
            game.dialogue.actor,
            actor + 2,
            "scene setup precedes walk-in resetting current actor"
        );
        assert_eq!(game.actors.walk[14].cur_actor, actor + 1);
        assert!(
            game.mixer.lock().unwrap().music_playing(),
            "music call follows scene setup's music stop"
        );
    }
    for state in [0, 4, 5, 255] {
        let Some(mut game) = fixture(3, 0) else {
            return;
        };
        game.flags[0x9C] = state;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(game.flags[0x9C], state);
        assert_eq!(game.scene.object_drawn(0x51), state == 5);
        assert_eq!(game.scene.hotspots[14][0].enabled, i16::from(state == 5));
        assert_eq!(game.dialogue.item, 0);
    }
}

#[test]
fn final_chapter_photo_gate_has_no_reset_else_branch() {
    for complete in [0, 1, 255] {
        let Some(mut game) = fixture(5, 0) else {
            return;
        };
        game.flags[0x25C] = complete;
        game.scene.objects[14][0x55].drawn = 2;
        game.scene.hotspots[14][7].enabled = 2;
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(
            game.scene.objects[14][0x55].drawn,
            if complete == 0 { 1 } else { 2 }
        );
        assert_eq!(
            game.scene.hotspots[14][7].enabled,
            if complete == 0 { 1 } else { 2 }
        );
    }
}

#[test]
fn busy_deadlines_precede_colors_without_a_show_lock_gate() {
    for which in 0..3 {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        match which {
            0 => game.actors.arrival_deadline = 1,
            1 => game.actors.walk_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        game.subtitles.channels[0].color = 11;
        game.subtitles.channels[0].cardinal_outline = 12;
        game.subtitles.channels[0].diagonal_outline = 13;
        locations::dispatch(&mut game, 6, 2).unwrap();
        assert_eq!(game.flags[0x4B], 0);
        assert_eq!(
            (
                game.subtitles.channels[0].color,
                game.subtitles.channels[0].cardinal_outline,
                game.subtitles.channels[0].diagonal_outline
            ),
            (11, 12, 13)
        );
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.flags[0xDD] = 1;
    game.scene.objects[14][0x1E].drawn = 1;
    locations::dispatch(&mut game, 6, 2).unwrap();
    assert_eq!(game.flags[0x4B], 1);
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
fn every_explicit_look_uses_original_cp437_bytes_and_unlisted_slots_do_nothing() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (slot, text) in [
        (0, 0x4C4A4),
        (1, 0x4C4C8),
        (2, 0x4C500),
        (3, 0x4C524),
        (4, 0x4A434),
        (5, 0x4C558),
        (7, 0x4C57C),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
    }
    for (slot, cursor) in [(0, 4), (1, 4), (6, 7), (7, 4), (7, 5), (17, 6), (2, 0x43)] {
        let before = game.subtitles.channels[0].text.clone();
        locations::dispatch(&mut game, cursor, slot).unwrap();
        assert_eq!(game.subtitles.channels[0].text, before);
        assert_eq!(game.actors.walk_destination, None);
    }
}

#[test]
fn magic_talk_gates_arm_the_original_dialogue_and_deadline() {
    for chapter in [0, 1, 2, 3, 5] {
        for stage in [4, 5] {
            let Some(mut game) = fixture(chapter, 0) else {
                return;
            };
            game.flags[0x9C] = stage;
            locations::dispatch(&mut game, 5, 0).unwrap();
            match chapter {
                2 => {
                    assert_eq!(
                        (game.dialogue.item, game.room.deadlines[1], game.flags[0x4C]),
                        (0x29, 1020, 1)
                    );
                    assert_eq!(game.room.deadlines[2], 0);
                }
                3 if stage == 5 => {
                    assert_eq!(
                        (game.dialogue.item, game.room.deadlines[2], game.flags[0xDD]),
                        (0x1BC, 1030, 1)
                    );
                    assert_eq!(game.room.deadlines[1], 0);
                }
                _ => {
                    assert_eq!(game.dialogue.item, 0);
                    assert_eq!((game.room.deadlines[1], game.room.deadlines[2]), (0, 0));
                }
            }
        }
    }
}

#[test]
fn nonzero_door_bytes_allow_walks_to_the_expected_sides() {
    for (slot, flag, object, dest, side) in [(2, 0x4B, 0x56, 15, 2), (3, 0x4D, 0x57, 16, 1)] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, None);
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 1);
        assert!(game.scene.object_drawn(object));
        game.flags[flag] = 255;
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_eq!(game.flags[flag], 0);
        assert!(!game.scene.object_drawn(object));
        game.flags[flag] = 2;
        locations::dispatch(&mut game, 4, slot).unwrap();
        assert_eq!(game.actors.walk_destination, Some(dest));
        assert_eq!(game.actors.walk_deadline, 1035);
        assert_eq!(game.actors.companion, if side == 2 { 0x14 } else { 0x13 });
    }
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    locations::dispatch(&mut game, 4, 4).unwrap();
    assert_eq!(game.actors.walk_destination, Some(10));
    assert_eq!(game.actors.companion, 0x13);
}

#[test]
fn curtain_uses_raw_drawn_equality_and_show_preserves_a_nonzero_frame() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    game.scene.objects[14][0x54].drawn = 2;
    game.scene.frame[0x54] = 7;
    locations::dispatch(&mut game, 4, 5).unwrap();
    assert_eq!(game.actors.walk_destination, None);
    assert_line(&game, 0x4C0D8);
    locations::dispatch(&mut game, 6, 5).unwrap();
    assert_eq!(game.scene.objects[14][0x54].drawn, 1);
    assert_eq!(game.scene.frame[0x54], 7);
    locations::dispatch(&mut game, 6, 5).unwrap();
    assert_eq!(game.scene.objects[14][0x54].drawn, 0);
    locations::dispatch(&mut game, 6, 5).unwrap();
    assert_eq!(game.scene.frame[0x54], 0);
    locations::dispatch(&mut game, 4, 5).unwrap();
    assert_eq!(game.actors.walk_destination, Some(13));
    assert_eq!(game.actors.companion, 0x13);
}

#[test]
fn photograph_pickup_is_immediate_and_combination_selects_cursor_two() {
    for other_half in [false, true] {
        let Some(mut game) = fixture(5, 0) else {
            return;
        };
        game.items.cursors[0x42] = u8::from(other_half);
        game.items.cursors[2] = 0;
        game.scene.show_object(0x55);
        game.scene.enable_slot(7);
        locations::dispatch(&mut game, 6, 7).unwrap();
        assert!(!game.scene.object_drawn(0x55));
        assert_eq!(game.scene.hotspots[14][7].enabled, 0);
        assert_eq!(
            (
                game.actors.arrival_deadline,
                game.actors.actor_swap_deadline
            ),
            (0, 0)
        );
        assert!(game.items.cursors[2] == 0);
        if other_half {
            assert_eq!(
                (game.flags[0x25C], game.input.cursor, game.room.deadlines[6]),
                (1, 2, 1150)
            );
            assert!(game.items.cursors[0x42] == 0);
            assert!(game.items.cursors[0x43] == 0);
            assert!(game.items.cursors[0x4A] != 0);
            assert!(game.scene.object_drawn(0x50));
            assert_line(&game, 0x4C59C);
        } else {
            assert_eq!(
                (game.flags[0x25C], game.input.cursor, game.room.deadlines[6]),
                (0, 0x43, 0)
            );
            assert!(game.items.cursors[0x43] != 0);
            assert!(game.items.cursors[0x4A] == 0);
        }
    }
}

#[test]
fn photograph_timer_is_nonzero_and_strictly_signed_before_current_tick() {
    for (deadline, ticks, expired) in [
        (0, 1000, false),
        (1000, 1000, false),
        (999, 1000, true),
        (0xFFFF_FFFF, 0, true),
        (1, 0xFFFF_FFFF, false),
    ] {
        let Some(mut game) = fixture(1, 0) else {
            return;
        };
        game.scene.show_object(0x50);
        game.room.deadlines[6] = deadline;
        game.clock.ticks = ticks;
        loc14::frame(&mut game).unwrap();
        assert_eq!(game.scene.object_drawn(0x50), !expired);
        assert_eq!(game.room.deadlines[6], if expired { 0 } else { deadline });
    }
}

#[test]
fn room_entries_suspend_twice_in_source_order_and_reset_destination_timers() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    game.flags[0x9C] = 4;
    game.room.deadlines[2] = 999;
    game.room.deadlines[1] = 999;
    game.room.deadlines[6] = 999;
    game.scene.show_object(0x50);
    loc14::frame(&mut game).unwrap();
    assert_eq!(game.scene.objects[14][0x50].drawn, 0);
    assert_eq!(game.scene.location, 13);
    assert_eq!(game.room.deadlines[1], 0);
    assert_eq!(game.flags[0x9C], 4);
    assert!(game.is_blocked());
    let mut beam = VgaClock::default();
    let mut edges = 0;
    while edges < 266 {
        let (units, event) = beam.next_event();
        beam.events_for(units);
        game.advance_hardware(units, |_, _| {}).unwrap();
        if event == VgaEvent::Retrace {
            edges += 1;
        }
        assert_eq!(game.flags[0x9C], if edges < 133 { 4 } else { 5 });
        assert_eq!(
            game.is_blocked(),
            edges < 266,
            "two room fades each require 64+1+68 retraces at edge {edges}"
        );
    }
    assert_eq!(game.scene.location, 13);
    assert_eq!(game.room.deadlines[1], 0);
}

#[test]
fn continuation_tails_do_not_restart_prior_timer_checks_or_run_external_early() {
    let Some(mut game) = fixture(0, 0) else {
        return;
    };
    game.scene.show_object(0x50);
    game.room.deadlines[6] = 999;
    game.room.deadlines[2] = 999;
    loc14::frame_after_timer_entry(&mut game).unwrap();
    assert_eq!((game.room.deadlines[6], game.room.deadlines[2]), (999, 999));
    assert!(game.scene.object_drawn(0x50));
    assert!(!game.is_blocked());
    game.flags[0x9C] = 4;
    game.room.deadlines[1] = 1000;
    loc14::frame_after_story_entry(&mut game).unwrap();
    assert_eq!(game.flags[0x9C], 4);
    assert!(!game.is_blocked());
    game.clock.ticks = 1001;
    loc14::frame_after_story_entry(&mut game).unwrap();
    assert_eq!(
        game.room.deadlines[1], 0,
        "deadline is cleared before the blocking launcher"
    );
    assert_eq!(game.flags[0x24A], 1);
    assert_eq!(
        game.pending_child(),
        Some(crate::children::session::ChildLaunch::Memory)
    );
    assert!(game.is_blocked());
}

#[test]
fn forty_two_dialogue_records_preserve_voice_666_alias_and_one_missing_frank_line() {
    let mut missing = BTreeSet::new();
    let mut voices = BTreeSet::new();
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(2, actor) else {
            return;
        };
        for (id, table, count, voice_id) in [
            (0x29, 0x838E8, 33, 0x29),
            (0x2A, 0x83A34, 3, 0x2A),
            (0x1BC, 0x83A54, 6, 0x29A),
        ] {
            assert_eq!(dialogue::dialogue_def(id, actor), Some(("bl", table)));
            assert_eq!(dialogue::voice_id(id), voice_id);
            let raw = game.data.exe.va_slice(table, count * 10).unwrap().to_vec();
            game.start_item(id);
            assert_eq!(game.dialogue.lines.len(), count);
            assert_eq!(
                (
                    game.dialogue.player_talk,
                    game.dialogue.player_listen,
                    game.dialogue.player_color
                ),
                (actor + 8, actor + 1, 0xA7)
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
                (0x51, 0, 0x52, 0x53, 0x51, 0, 0xD0)
            );
            for (i, line) in game.dialogue.lines.iter().enumerate() {
                let row = &raw[i * 10..i * 10 + 10];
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
                        .map(|ch| u8::try_from(ch).unwrap())
                        .collect::<Vec<_>>()
                );
                if line.voc_no == 99 {
                    continue;
                }
                let prefix = if line.npc {
                    "bl"
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let name = format!("{prefix}{voice_id}_{}.voc", line.voc_no);
                voices.insert(name.clone());
                match game.data.voc_bytes(&name) {
                    Ok(bytes) => {
                        VocSample::parse(bytes).unwrap();
                    }
                    Err(_) => {
                        missing.insert(name);
                    }
                }
            }
            game.end_dialogue();
        }
    }
    assert_eq!(voices.len(), 55);
    assert_eq!(missing, BTreeSet::from(["fr41_24.voc".to_string()]));
}

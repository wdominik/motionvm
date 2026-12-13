//! Room 22, held to its handler in the disassembly.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc22};
use motionvm_adgames_formats::{voc::VocSample, xmi::XmiSong};
use std::sync::{Arc, Mutex};

fn fixture(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping game resources");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 22, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.scene.location = 22;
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
    panic!("room transition exceeded 100 callback intervals");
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

fn position(game: &Game, object: i32) -> (i16, i16) {
    let typ = game.scene.objects[usize::try_from(game.scene.location).unwrap()]
        [usize::try_from(object).unwrap()]
    .typ;
    let (_, x, y) = game.scene.types[usize::try_from(typ).unwrap()].slots[0];
    (x, y)
}

#[test]
fn source_dispatch_resources_busy_list_and_exit_polygons_match() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    for (table, target) in [(0x3F968, 0x2FB91_u32), (0x3FCF4, 0x2FE4B_u32)] {
        let selected: Vec<_> = game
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
        assert_eq!(selected, [22]);
    }
    assert_eq!(game.data.exe.va_slice(0x2BFD5, 1).unwrap(), [0xC3]);
    assert_eq!(game.data.exe.va_slice(0x2C50F, 1).unwrap(), [0xC3]);
    assert_eq!(
        game.data.exe.va_slice(0x86658, 12).unwrap(),
        [0x5A, 0, 0, 0, 0x59, 0, 0, 0, 2, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[22], (23, "loc19.pal".into()));
    assert_eq!(
        (
            game.actors.walk[22].selector,
            game.actors.walk[22].x,
            game.actors.walk[22].y
        ),
        (2, 82, 91)
    );
    assert_eq!(game.scene.objects[22][0x50].typ, 370);
    assert_eq!(game.scene.objects[22][0x60].typ, 386);
    assert_eq!(
        game.data.exe.va_slice(0x10E68, 4).unwrap(),
        [0x50, 0x85, 4, 0]
    );
    assert_eq!(
        game.data.exe.data_disp_string(0x48550).unwrap(),
        "ZOFF22.XMI"
    );
    game.input.mouse_x = 50;
    game.input.mouse_y = 140;
    assert_eq!(game.hit_test(), 0);
    game.scene.location = 21;
    game.input.mouse_x = 20;
    game.input.mouse_y = 70;
    assert_eq!(game.hit_test(), 9);
}

#[test]
fn entry_preserves_original_hidden_range_and_branch_hotspot_omissions() {
    for (chapter, poison, mask, mask_stage, gate, expected) in [
        (1, 0, false, 0, 0, vec![0x52, 0x5D]),
        (2, 4, false, 0, 0, vec![0x52, 0x5D]),
        (2, 5, false, 0, 0, vec![0x57]),
        (3, 8, false, 0, 0, vec![0x57]),
        (3, 9, false, 0, 0, vec![0x52, 0x5D]),
        (3, 255, false, 0, 0, vec![0x52, 0x5D]),
        (4, 6, false, 0, 0, vec![0x56]),
        (4, 0, true, 10, 3, vec![]),
        (4, 0, true, 10, 2, vec![0x52]),
        (5, 6, false, 0, 0, vec![0x52]),
    ] {
        let Some(mut game) = fixture(chapter, 0) else {
            return;
        };
        game.flags[0xA1] = poison;
        game.flags[0xA3] = mask_stage;
        game.flags[0x9D] = gate;
        game.items.cursors[0x15] = u8::from(mask);
        game.scene.hotspots[22][9].enabled = 0;
        game.scene.hotspots[22][11].enabled = 1;
        game.scene.hotspots[22][12].enabled = 7;
        for object in &mut game.scene.objects[22][0x52..=0x60] {
            object.drawn = 1;
        }
        enter(&mut game);
        for object in 0x52..=0x60 {
            assert_eq!(
                game.scene.object_drawn(object),
                expected.contains(&object),
                "chapter{chapter},poison{poison},object{object:#x}"
            );
        }
        assert!(game.scene.object_drawn(0x50));
        assert!(game.scene.object_drawn(0x51));
        assert_eq!(game.scene.hotspots[22][3].enabled, 0);
        assert_eq!(
            game.scene.hotspots[22][11].enabled, 1,
            "entry never clears slot11"
        );
        assert_eq!(
            game.scene.hotspots[22][12].enabled,
            if chapter == 4 && !mask {
                7
            } else if expected.is_empty() || expected == [0x57] {
                0
            } else {
                1
            }
        );
        assert_eq!(game.room.deadlines, [0; 9]);
        assert_eq!(game.dialogue.item, 0);
    }
    let Some(mut taken) = fixture(1, 0) else {
        return;
    };
    taken.flags[0x62] = 1;
    taken.scene.enable_slot(9);
    enter(&mut taken);
    assert!(!taken.scene.object_drawn(0x5D));
    assert_eq!(
        taken.scene.hotspots[22][9].enabled, 1,
        "taken branch omits disable"
    );
}

#[test]
fn normal_entry_round_trip_uses_real_walk_timers_and_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        game.scene.location = 21;
        enter(&mut game);
        locations::dispatch(&mut game, 4, 9).unwrap();
        assert_eq!(game.actors.walk_destination, Some(22));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 22 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 22);
        assert!(!game.is_blocked());
        assert_eq!(game.actors.walk_deadline, 0);
        assert_eq!(game.dialogue.item, 0);
        assert_eq!(game.room.deadlines, [0; 9]);
        assert_eq!(game.actors.walk[22].cur_actor, actor + 0x14);
        locations::dispatch(&mut game, 4, 0).unwrap();
        assert_eq!(game.actors.walk_destination, Some(21));
        for _ in 0..100 {
            game.tick().unwrap();
            if game.scene.location == 21 && !game.is_blocked() {
                break;
            }
        }
        assert_eq!(game.scene.location, 21);
        assert!(!game.is_blocked());
        assert_eq!(game.actors.walk_deadline, 0);
        assert_eq!(game.flags[0x60], 0);
        assert_eq!(game.flags[0x99], 3);
        assert_eq!(game.dialogue.item, 0);
    }
}

#[test]
fn busy_objects_are_absolute_exact_one_and_checked_before_text_colors() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        for object in [0x59, 0x5A] {
            game.scene.objects[22][object].drawn = 1;
            game.subtitles.channels[0].color = 3;
            loc22::handle(&mut game, 6, 8).unwrap();
            assert!(!game.scene.object_drawn(0x5E));
            assert_eq!(game.subtitles.channels[0].color, 3);
            game.scene.objects[22][object].drawn = 2;
            loc22::handle(&mut game, 6, 8).unwrap();
            assert!(game.scene.object_drawn(0x5E));
            game.scene.hide_object(0x5E);
            game.scene.objects[22][object].drawn = 0;
        }
        for timer in 0..3 {
            game.actors.walk_deadline = u32::from(timer == 0);
            game.actors.arrival_deadline = u32::from(timer == 1);
            game.actors.actor_swap_deadline = u32::from(timer == 2);
            loc22::handle(&mut game, 6, 8).unwrap();
            assert!(!game.scene.object_drawn(0x5E));
        }
    }
}

#[test]
fn drawers_toggle_and_letter_selects_directly_only_on_first_opening() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    for (slot, object) in [(6, 0x5F), (8, 0x5E)] {
        game.scene.objects[22][object].drawn = 2;
        loc22::handle(&mut game, 6, slot).unwrap();
        assert_eq!(game.scene.objects[22][object].drawn, 1);
        loc22::handle(&mut game, 6, slot).unwrap();
        assert_eq!(game.scene.objects[22][object].drawn, 0);
    }
    loc22::handle(&mut game, 6, 7).unwrap();
    assert!(game.items.cursors[0x33] != 0);
    assert_eq!(game.input.cursor, 0x33);
    assert_eq!(game.actors.actor_swap_deadline, 0);
    assert_original_line(&game, 0x4E31C);
    loc22::handle(&mut game, 6, 7).unwrap();
    game.input.cursor = 6;
    game.subtitles.channels[0].text.clear();
    loc22::handle(&mut game, 6, 7).unwrap();
    assert_eq!(game.input.cursor, 6);
    assert!(game.subtitles.channels[0].text.is_empty());
}

#[test]
fn hat_checks_serge_instead_of_hat_visibility_and_uses_offset_pickup_position() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        game.scene.objects[22][0x52].drawn = 2;
        loc22::handle(&mut game, 6, 9).unwrap();
        assert!(game.items.cursors[0x2E] == 0);
        game.scene.objects[22][0x52].drawn = 1;
        game.scene.hide_object(0x5D);
        game.actors.walk[22].cur_x = 101;
        game.actors.walk[22].cur_y = 90;
        loc22::handle(&mut game, 6, 9).unwrap();
        assert!(game.items.cursors[0x2E] != 0);
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.flags[0x62], 1);
        assert_eq!(game.scene.hotspots[22][9].enabled, 0);
        assert_eq!(position(&game, actor + 0xF), (131, 75));
        assert_eq!(position(&game, actor + 0x19), (131, 75));
        assert_eq!(game.actors.actor_swap_deadline, game.clock.ticks + 10);
        assert_original_line(&game, 0x4E4A8);
    }
}

#[test]
fn first_conversation_waits_strictly_then_loads_sitting_room_without_extra_fade() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        enter(&mut game);
        loc22::handle(&mut game, 5, 12).unwrap();
        assert_eq!(game.room.deadlines[1], 1048);
        assert!(game.scene.object_drawn(0x53));
        assert!(!game.scene.object_drawn(0x52));
        game.clock.ticks = 1048;
        loc22::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks += 1;
        loc22::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x4B);
        assert_eq!(game.flags[0x60], 1);
        assert!(!game.is_blocked());
        game.frame_step().unwrap();
        assert!(!game.is_blocked(), "dialogue lock suppresses room frame");
        game.end_dialogue();
        game.room.deadlines[2] = 1;
        loc22::frame(&mut game).unwrap();
        assert!(game.is_blocked());
        assert_eq!(game.scene.location, 21, "0x40342 only samples the mouse");
        assert_eq!(game.flags[0x60], 0x48, "room entry precedes its fade wait");
        assert_eq!(
            game.room.deadlines[2], 0,
            "room loading resets local deadlines"
        );
        assert_eq!(
            game.scene.objects[22][0x5A].drawn, 0,
            "no remaining room-22 tail"
        );
        assert_eq!(game.room.deadlines[3], game.clock.ticks + 35);
        finish_transition(&mut game);
        assert_eq!(game.scene.location, 21);
        assert_eq!(game.flags[0x60], 0x48);
        assert_ne!(
            game.room.deadlines[3], 0,
            "entry arms the original sitting-room deadline"
        );
        assert_eq!(game.actors.walk[21].cur_actor, actor + 1);
        assert_eq!(game.dialogue.item, 0);
        game.clock.ticks = game.room.deadlines[3];
        locations::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0, "the sitting-room deadline is strict");
        game.clock.ticks += 1;
        locations::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item, 0x3F);
        assert_eq!(game.flags[0x60], 2);
    }
}

#[test]
fn pig_conversation_overrides_companion_gate_then_restores_floating_pose() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    game.flags[0x60] = 10;
    game.flags[0x65] = 2;
    loc22::handle(&mut game, 5, 12).unwrap();
    game.clock.ticks = game.room.deadlines[1] + 1;
    loc22::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x4C);
    assert_eq!(game.flags[0x65], 3);
    assert_eq!(game.flags[0xDC], 1);
    assert_eq!(game.flags[0x60], 10);
    assert_eq!(game.room.deadlines[5], game.clock.ticks + 20);
    game.end_dialogue();
    game.clock.ticks = game.room.deadlines[5];
    loc22::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x52));
    game.clock.ticks += 1;
    loc22::frame(&mut game).unwrap();
    assert!(game.scene.object_drawn(0x52));
    assert!(!game.scene.object_drawn(0x55));
    assert_eq!(game.scene.hotspots[22][12].enabled, 1);
}

#[test]
fn later_chapter_talk_uses_exact_gate_and_preserves_fall_sprite_at_scene_start() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    enter(&mut game);
    game.flags[0x60] = 3;
    loc22::handle(&mut game, 5, 12).unwrap();
    assert_original_line(&game, 0x4E1F0);
    assert_eq!(game.room.deadlines[1], 0);
    game.flags[0x60] = 0;
    loc22::handle(&mut game, 5, 12).unwrap();
    game.clock.ticks = game.room.deadlines[1] + 1;
    loc22::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x4D);
    assert!(
        game.scene.object_drawn(0x53),
        "only chapter1 branch hides falling sprite"
    );
    assert_eq!(game.flags[0x60], 0);
    assert_eq!(game.room.deadlines[5], 0);
}

#[test]
fn sick_serge_stage_uses_unsigned_maximum_and_fourth_chapter_talk_is_gated() {
    let Some(mut game) = fixture(2, 0) else {
        return;
    };
    enter(&mut game);
    for (initial, expected) in [(0, 6), (5, 6), (6, 6), (255, 255)] {
        game.flags[0xA1] = initial;
        loc22::handle(&mut game, 5, 10).unwrap();
        assert_eq!(game.flags[0xA1], expected);
        assert_eq!(game.dialogue.item, 0x4E);
        game.end_dialogue();
    }
    loc22::handle(&mut game, 5, 11).unwrap();
    assert_eq!(game.dialogue.item, 0);
    assert_eq!(game.room.deadlines[2], 0);
}

#[test]
fn mask_animation_chain_preserves_due_timer_while_companion_gate_blocks_it() {
    let Some(mut game) = fixture(4, 0) else {
        return;
    };
    enter(&mut game);
    loc22::handle(&mut game, 5, 11).unwrap();
    assert_eq!(game.dialogue.item, 0x4F);
    assert_eq!(game.flags[0xA3], 2);
    game.end_dialogue();
    game.clock.ticks = game.room.deadlines[2];
    loc22::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x5A));
    game.clock.ticks += 1;
    loc22::frame(&mut game).unwrap();
    assert!(game.scene.object_drawn(0x5A));
    assert_eq!(game.scene.hotspots[22][11].enabled, 0);
    game.clock.ticks = game.room.deadlines[3] + 1;
    loc22::frame(&mut game).unwrap();
    assert!(!game.scene.object_drawn(0x5A));
    assert!(game.scene.object_drawn(0x59));
    game.clock.ticks = game.actors.companion_departure_deadline + 1;
    loc22::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x50);
    assert_eq!(game.room.viktor_deadline, game.clock.ticks + 20);
    game.end_dialogue();
    game.flags[0x60] = 2;
    game.clock.ticks = game.room.viktor_deadline + 1;
    let deadline = game.room.viktor_deadline;
    loc22::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, deadline);
    assert!(game.items.cursors[0x15] == 0);
    game.flags[0x60] = 3;
    loc22::frame(&mut game).unwrap();
    assert_eq!(game.room.viktor_deadline, 0);
    assert!(game.items.cursors[0x15] != 0);
    assert_eq!(game.input.cursor, 0x15);
    assert!(game.scene.object_drawn(0x52));
    assert!(!game.scene.object_drawn(0x54));
    assert!(!game.scene.object_drawn(0x55));
}

#[test]
fn mask_grant_at_2c3ac_preserves_nonzero_item_bytes_and_finishes_the_sequence() {
    for existing in [0, 1, 2, 255] {
        let Some(mut game) = fixture(4, 0) else {
            return;
        };
        game.flags[0x60] = 3;
        game.items.cursors[0x15] = existing;
        game.room.viktor_deadline = game.clock.ticks;
        loc22::frame(&mut game).unwrap();
        assert_eq!(game.items.cursors[0x15], existing);
        assert_eq!(game.room.viktor_deadline, game.clock.ticks);
        game.clock.ticks += 1;
        loc22::frame(&mut game).unwrap();
        assert_eq!(game.items.cursors[0x15], existing.max(1));
        assert_eq!(game.room.viktor_deadline, 0);
        assert_eq!(game.input.cursor, 0x15);
        assert_eq!(game.scene.hotspots[22][11].enabled, 0);
        assert_eq!(game.scene.hotspots[22][12].enabled, 1);
        assert!(game.scene.object_drawn(0x52));
    }
}

#[test]
fn final_chapter_photo_sequence_grants_half_then_blocks_a_second_request() {
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    enter(&mut game);
    loc22::handle(&mut game, 5, 12).unwrap();
    assert_eq!(game.room.rental.greeting_deadline, 1048);
    assert_eq!(game.room.deadlines[1], 0);
    game.clock.ticks = 1049;
    loc22::frame(&mut game).unwrap();
    assert_eq!(game.dialogue.item, 0x48);
    assert!(!game.scene.object_drawn(0x53));
    assert_eq!(game.room.deadlines[4], 1069);
    game.end_dialogue();
    game.clock.ticks = 1069;
    loc22::frame(&mut game).unwrap();
    assert!(game.items.cursors[0x42] == 0);
    game.clock.ticks = 1070;
    loc22::frame(&mut game).unwrap();
    assert!(game.items.cursors[0x42] != 0);
    assert_eq!(game.input.cursor, 0x42);
    assert_eq!(game.flags[0x25C], 0);
    loc22::handle(&mut game, 5, 12).unwrap();
    assert_eq!(game.room.rental.greeting_deadline, 0);
    assert_original_line(&game, 0x4E1CC);
}

#[test]
fn both_photo_halves_merge_and_cursor_two_selection_preserves_its_enable_byte() {
    let Some(mut game) = fixture(5, 0) else {
        return;
    };
    enter(&mut game);
    game.items.cursors[0x43] = 1;
    game.items.cursors[2] = 0;
    game.room.deadlines[4] = game.clock.ticks - 1;
    loc22::frame(&mut game).unwrap();
    assert!(game.items.cursors[0x42] == 0);
    assert!(game.items.cursors[0x43] == 0);
    assert!(game.items.cursors[0x4A] != 0);
    assert_eq!(game.flags[0x25C], 1);
    assert_eq!(game.input.cursor, 2);
    assert!(
        game.items.cursors[2] == 0,
        "cursor 2 falls below threshold 10"
    );
    assert_original_line(&game, 0x4E4CC);
    assert!(game.scene.object_drawn(0x52));
}

#[test]
fn timers_use_signed_strict_order_and_zero_inactivity() {
    for (deadline, ticks, due) in [
        (0, 1, false),
        (1000, 1000, false),
        (999, 1000, true),
        (0x8000_0001, 0x7FFF_FFFF, true),
        (0x7FFF_FFFF, 0x8000_0000, false),
    ] {
        let Some(mut game) = fixture(2, 0) else {
            return;
        };
        game.room.deadlines[1] = deadline;
        game.clock.ticks = ticks;
        loc22::frame(&mut game).unwrap();
        assert_eq!(game.dialogue.item == 0x4D, due);
        assert_eq!(game.room.deadlines[1], if due { 0 } else { deadline });
    }
}

#[test]
fn every_look_line_matches_original_cp437_bytes() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    enter(&mut game);
    for (slot, displacement) in [
        (0, 0x4E458),
        (1, 0x4E430),
        (2, 0x4E408),
        (3, 0x4E3C0),
        (4, 0x4E39C),
        (5, 0x4E378),
        (6, 0x4E358),
        (7, 0x4E2E4),
        (8, 0x4E2C0),
        (9, 0x4E484),
        (10, 0x4E26C),
        (11, 0x4E248),
        (12, 0x4E220),
        (13, 0x4E29C),
    ] {
        loc22::handle(&mut game, 7, slot).unwrap();
        assert_original_line(&game, displacement);
    }
}

#[test]
fn all_seven_scene_counts_heads_and_original_voice_variants_are_valid() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, actor) else {
            return;
        };
        for (id, table, count, idle, talk, talk_b) in [
            (0x48, 0x84490, 5, 0x55, 0x54, 0x5C),
            (0x4B, 0x84604, 8, 0x55, 0x54, 0x5C),
            (0x4C, 0x84654, 17, 0x55, 0x54, 0x5C),
            (0x4D, 0x84700, 6, 0x55, 0x54, 0x5C),
            (0x4E, 0x8473C, 19, 0x57, 0x58, 0x5B),
            (0x4F, 0x847FC, 7, 0x56, 0x56, 0),
            (0x50, 0x84844, 34, 0x55, 0x54, 0x5C),
        ] {
            assert_eq!(dialogue::item_setup(id).unwrap().lines, count);
            assert_eq!(dialogue::dialogue_def(id, actor), Some(("se", table)));
            let lines = dialogue::read_script(&game.data.exe, table, count).unwrap();
            for line in lines {
                assert!(!line.text.is_empty());
                if line.voc_no == 99 {
                    continue;
                }
                let prefix = if line.npc {
                    "se"
                } else if actor == 0 {
                    "fr"
                } else {
                    "je"
                };
                let name = format!("{prefix}{id}_{}.voc", line.voc_no);
                VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap();
            }
            game.start_item(id);
            assert_eq!(
                game.dialogue.player_talk,
                actor + if id == 0x4E { 10 } else { 9 }
            );
            assert_eq!(
                game.dialogue.player_listen,
                actor + if id == 0x4E { 3 } else { 2 }
            );
            assert_eq!(
                (game.dialogue.npc_idle_a, game.dialogue.npc_idle_b),
                (idle, 0)
            );
            assert_eq!(
                (game.dialogue.npc_talk_a, game.dialogue.npc_talk_b),
                (talk, talk_b)
            );
            assert_eq!(
                (game.dialogue.npc_listen_a, game.dialogue.npc_listen_b),
                (idle, 0)
            );
            assert_eq!(game.dialogue.npc_color, 0xD0);
        }
    }
}

#[test]
fn room_music_uses_shared_sitting_room_track_not_room_index_plus_one() {
    let Some(mut game) = fixture(1, 0) else {
        return;
    };
    let control = |name: &str| {
        let mut mixer = Mixer::new(22_050);
        mixer.fm_setup = game.mixer.lock().unwrap().fm_setup.clone();
        mixer.play_xmi(XmiSong::parse(game.data.files_bytes(name).unwrap()).unwrap());
        let mut samples = vec![0.0; 44_100];
        mixer.fill(&mut samples);
        samples
    };
    let correct = control("ZOFF22.XMI");
    let next = control("ZOFF23.XMI");
    assert_ne!(correct, next);
    game.flags[2] = 2;
    enter(&mut game);
    let mut actual = vec![0.0; 44_100];
    game.mixer.lock().unwrap().fill(&mut actual);
    assert_eq!(actual, correct);
}

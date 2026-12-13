//! The rental's handler and frame, held to the original's `0x1E1EC` and `0x1E85C`.

use super::*;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use std::sync::{Arc, Mutex};

fn finish_blocking(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().expect("blocking room transition");
    }
    panic!("room transition did not finish");
}

fn fixture(actor_base: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("shipping data");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 3, true).expect("game");
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor_base;
    game.boot_state_post();
    game.flag_set(flags::RENTAL_GREETED, true);
    game.enter_location(3).expect("rental entry");
    finish_blocking(&mut game);
    game.flags[6] = 0;
    game.flags[0x0E] = 4;
    Some(game)
}

fn object_position(game: &Game, object: usize) -> (i16, i16) {
    let sprite_type = usize::try_from(game.scene.objects[3][object].typ).unwrap();
    let (_, x, y) = game.scene.types[sprite_type].slots[0];
    (x, y)
}

#[test]
fn click_style_is_set_after_busy_rejection_even_without_a_matching_hotspot() {
    let Some(mut game) = fixture(0) else { return };
    game.actors.walk_deadline = 0;
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.subtitles.channels[0].color = 0x42;
    game.subtitles.channels[0].cardinal_outline = -2;
    game.subtitles.channels[0].diagonal_outline = 0x23;
    game.subtitles.channels[0].seed = 321;
    game.subtitles.channels[0].countdown = 123;
    game.actors.walk_deadline = 1;
    handle(&mut game, 7, 2);
    let channel = &game.subtitles.channels[0];
    assert_eq!(
        (
            channel.color,
            channel.cardinal_outline,
            channel.diagonal_outline
        ),
        (0x42, -2, 0x23)
    );
    assert_eq!((channel.seed, channel.countdown), (321, 123));
    game.actors.walk_deadline = 0;
    // 1E289..1E298 runs before the first slot comparison at1E29D.
    handle(&mut game, 99, -1);
    let channel = &game.subtitles.channels[0];
    assert_eq!(
        (
            channel.color,
            channel.cardinal_outline,
            channel.diagonal_outline
        ),
        (0xE0, 0x99, 0x80)
    );
    assert_eq!((channel.seed, channel.countdown), (321, 123));
}

#[test]
fn active_greeting_and_inspection_poses_block_clicks_only_for_drawn_word_one() {
    for actor_base in [0, 0x24] {
        let Some(mut game) = fixture(actor_base) else {
            return;
        };
        game.actors.walk_deadline = 0;
        game.actors.arrival_deadline = 0;
        game.actors.actor_swap_deadline = 0;
        for pose in [0x20, 0x1E] {
            for drawn in [0, 1, 2, -1] {
                for offset in [0x20, 0x1E] {
                    game.scene.objects[3][usize::try_from(actor_base + offset).unwrap()].drawn = 0;
                }
                game.scene.objects[3][usize::try_from(actor_base + pose).unwrap()].drawn = drawn;
                game.subtitles.channels[0].color = 0x42;
                game.subtitles.channels[0].cardinal_outline = -2;
                game.subtitles.channels[0].diagonal_outline = 0x23;
                game.subtitles.channels[0].text = "unchanged line".to_owned();
                game.subtitles.channels[0].countdown = 123;
                game.flag_set(DOOR, false);
                game.scene.hide_object(0x58);

                handle(&mut game, 7, 2);
                let channel = &game.subtitles.channels[0];
                if drawn == 1 {
                    assert_eq!(channel.text, "unchanged line");
                    assert_eq!(channel.countdown, 123);
                    assert_eq!(
                        (
                            channel.color,
                            channel.cardinal_outline,
                            channel.diagonal_outline
                        ),
                        (0x42, -2, 0x23)
                    );
                } else {
                    crate::content_tests::assert_text(
                        &(channel.text),
                        0x9ABBC,
                        39,
                        0xE9B6F1D16AFBE5C7,
                    );
                    assert_eq!(
                        (
                            channel.color,
                            channel.cardinal_outline,
                            channel.diagonal_outline
                        ),
                        (0xE0, 0x99, 0x80)
                    );
                }
                handle(&mut game, 6, 5);
                assert_eq!(game.flag(DOOR), drawn != 1);
                assert_eq!(game.scene.object_drawn(0x58), drawn != 1);
            }
        }
    }
}

#[test]
fn inactive_protagonist_poses_do_not_block_rental_clicks() {
    for actor_base in [0, 0x24] {
        let Some(mut game) = fixture(actor_base) else {
            return;
        };
        game.actors.walk_deadline = 0;
        game.actors.arrival_deadline = 0;
        game.actors.actor_swap_deadline = 0;
        for pose in [0x20, 0x1E] {
            game.scene.objects[3][usize::try_from(actor_base + pose).unwrap()].drawn = 0;
            game.scene.objects[3][usize::try_from(0x24 - actor_base + pose).unwrap()].drawn = 1;
        }
        handle(&mut game, 7, 2);
        crate::content_tests::assert_text(
            &(game.subtitles.channels[0].text),
            0x9ABBC,
            39,
            0xE9B6F1D16AFBE5C7,
        );
    }
}

#[test]
fn greeting_resets_an_already_drawn_pose_before_showing_it() {
    for actor_base in [0, 0x24] {
        let Some(mut game) = fixture(actor_base) else {
            return;
        };
        game.room.deadlines.fill(0);
        game.clock.ticks = 101;
        game.room.deadlines[GREETING_TIMER] = 100;
        game.actors.walk[3].cur_actor = actor_base + 2;
        let pose = actor_base + 0x1E;
        game.scene.show_object(pose);
        let index = usize::try_from(pose).unwrap();
        game.scene.frame[index] = 7;
        assert!(game.scene.object_drawn(pose));
        frame(&mut game);
        assert_eq!(
            game.scene.frame[index], 0,
            "1EC06 unconditionally writes a WORD zero"
        );
        assert!(game.scene.object_drawn(pose));
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 2);
        assert_eq!(game.room.rental.greeting_deadline, 141);
    }
}

#[test]
fn departure_thresholds_compare_signed_frame_words() {
    let Some(mut game) = fixture(0) else { return };
    game.room.deadlines.fill(0);
    game.clock.ticks = 100;
    for raw_frame in [0xFFFF_u16, 0x8000, 16, 17, 20, 21, 0x7FFF] {
        game.flags[DEPARTING] = 2; // The phase gate accepts any nonzero byte.
        game.flags[flags::RENTAL_CLERK_LEFT] = 0;
        game.flags[DEPARTURE_REQUESTED] = 0;
        game.room.rental.departure_deadline = 0;
        game.room.rental.door_deadline = 0;
        game.scene.hide_object(0x58);
        game.scene.show_object(0x55);
        game.scene.frame[0x55] = raw_frame;
        frame(&mut game);
        let signed_frame = crate::num::signed_word(raw_frame);
        assert_eq!(
            game.scene.object_drawn(0x58),
            signed_frame >= 17,
            "frame {raw_frame:#06X}"
        );
        assert_eq!(
            game.flags[flags::RENTAL_CLERK_LEFT],
            u8::from(signed_frame >= 21)
        );
        assert_eq!(
            game.flags[DEPARTING],
            if signed_frame >= 21 { 0 } else { 2 }
        );
        assert_eq!(
            game.room.rental.door_deadline,
            if signed_frame >= 21 { 110 } else { 0 }
        );
    }
}

#[test]
fn rental_dialogues_read_original_tables_and_resolve_both_players_voices() {
    let Some(game) = fixture(0) else { return };
    assert_eq!(game.data.exe.data_disp_string(0x4A36C).unwrap(), "re");
    for (id, count) in [(0x0D, 4), (0x0E, 5)] {
        let setup = dialogue::item_setup(id).unwrap();
        let (prefix, table) = dialogue::dialogue_def(id, 0).unwrap();
        assert_eq!(setup.lines, count);
        assert_eq!(setup.npc_color, 0xB7);
        let lines = dialogue::read_script(&game.data.exe, table, count).unwrap();
        for line in lines {
            assert!(!line.text.is_empty());
            if line.voc_no == 99 {
                continue;
            }
            for player_prefix in ["fr", "je"] {
                let voice_prefix = if line.npc { prefix } else { player_prefix };
                let name = format!("{voice_prefix}{id}_{}.voc", line.voc_no);
                assert!(game.data.voc_bytes(&name).is_ok(), "missing {name}");
            }
        }
    }
}

#[test]
fn conversation_gate_and_departure_wait_for_dialogue_completion() {
    for actor_base in [0, 0x24] {
        let Some(mut game) = fixture(actor_base) else {
            return;
        };
        game.actors.walk[3].cur_x = 230;
        game.actors.walk[3].cur_y = 90;
        handle(&mut game, 5, 9);
        assert_eq!(game.dialogue.item, 0x0D);
        assert!(game.flag(TALKED));
        assert!(!game.flag(DEPARTURE_REQUESTED));
        game.end_dialogue();
        game.flags[flags::WARDEN_BUSY] = 1;
        handle(&mut game, 5, 9);
        assert_eq!(game.dialogue.item, 0x0E);
        assert!(game.flag(DEPARTURE_REQUESTED));
        for _ in 0..100 {
            game.clock.ticks += 1;
            game.frame_step().unwrap();
            assert_eq!(game.room.rental.departure_deadline, 0);
            if game.flags[0x11] == 0 {
                break;
            }
        }
        assert_eq!(game.flags[0x11], 0, "dialogue must finish");
        game.clock.ticks += 1;
        game.frame_step().unwrap();
        assert_eq!(game.room.rental.departure_deadline, game.clock.ticks + 25);
        assert_eq!(game.actors.arrival_deadline, game.clock.ticks + 30);
        assert_eq!(game.actors.idle_deadline, game.clock.ticks + 150);
        assert_eq!(
            (game.actors.walk[3].cur_x, game.actors.walk[3].cur_y),
            (160, 100)
        );
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x11);
        assert_eq!(
            object_position(&game, usize::try_from(actor_base + 0x11).unwrap()),
            (230, 90)
        );
        game.clock.ticks = game.room.rental.departure_deadline;
        frame(&mut game);
        assert!(!game.flag(DEPARTING));
        game.clock.ticks += 1;
        frame(&mut game);
        assert!(game.flag(DEPARTING));
        assert!(game.scene.object_drawn(0x55));
        assert_eq!(game.scene.hotspots[3][9].enabled, 0);
        game.scene.frame[0x55] = 17;
        frame(&mut game);
        assert!(game.scene.object_drawn(0x58));
        game.scene.frame[0x55] = 21;
        frame(&mut game);
        assert!(game.flag(flags::RENTAL_CLERK_LEFT));
        assert!(!game.flag(DEPARTING));
        assert!(!game.scene.object_drawn(0x55));
        game.clock.ticks = game.room.rental.door_deadline;
        frame(&mut game);
        assert!(game.scene.object_drawn(0x58));
        game.clock.ticks += 1;
        frame(&mut game);
        assert!(!game.scene.object_drawn(0x58));
    }
}

#[test]
fn car_door_and_earring_preserve_hotspots_and_explicit_reach_coordinates() {
    for actor_base in [0, 0x24] {
        let Some(mut game) = fixture(actor_base) else {
            return;
        };
        handle(&mut game, 6, 4);
        crate::content_tests::assert_text(
            &(game.subtitles.channels[0].text),
            0x9AC58,
            46,
            0xC3CF174E6E4B6363,
        );
        game.flag_set(flags::RENTAL_CLERK_LEFT, true);
        handle(&mut game, 6, 4);
        assert_eq!(game.scene.hotspots[3][4].enabled, 0);
        assert_eq!(game.scene.hotspots[3][10].enabled, 1);
        assert_eq!(game.scene.hotspots[3][3].enabled, 1);
        assert!(game.scene.object_drawn(0x51));
        handle(&mut game, 6, 10);
        assert_eq!(game.scene.hotspots[3][3].enabled, 0);
        assert!(!game.scene.object_drawn(0x51));
        handle(&mut game, 6, 4);
        let walk = game.actors.walk[3];
        handle(&mut game, 6, 3);
        assert!(game.flag(EARRING_TAKEN));
        assert!(game.items.cursors[0x27] != 0);
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.actors.swap_actor, actor_base + 0x1A);
        assert_eq!(game.actors.actor_swap_deadline, game.clock.ticks + 10);
        let reach = usize::try_from(actor_base + 0x0D).unwrap();
        let expected_position = (
            i16::try_from(walk.cur_x - 60).unwrap(),
            i16::try_from(walk.cur_y - 10).unwrap(),
        );
        assert_eq!(object_position(&game, reach), expected_position);
        assert_eq!(
            object_position(&game, usize::try_from(game.actors.swap_actor).unwrap()),
            expected_position
        );
        assert!(!game.scene.object_drawn(0x51));
        // The pickup does not disable the earring hotspot.
        assert_eq!(game.scene.hotspots[3][3].enabled, 1);
    }
}

#[test]
fn entry_greeting_blink_and_inspection_have_distinct_deadlines() {
    let Some(mut game) = fixture(0) else { return };
    game.flag_set(flags::RENTAL_GREETED, false);
    game.room.rental.blink_deadline = 1;
    game.room.rental.departure_deadline = 1000;
    let entered_at = game.clock.ticks;
    game.enter_location(3).unwrap();
    assert_eq!(game.room.rental.blink_deadline, 0);
    assert_eq!(game.room.rental.departure_deadline, 1000);
    game.room.rental.departure_deadline = 0;
    assert_eq!(game.room.deadlines[GREETING_TIMER], entered_at + 50);
    assert_eq!(game.room.deadlines[ENTRY_DOOR_TIMER], entered_at + 10);
    finish_blocking(&mut game);
    game.frame_step().unwrap();
    assert!(
        !game.scene.object_drawn(0x58),
        "door deadline elapsed during entry"
    );
    // Isolate the strict boundary with a freshly armed door deadline.
    game.scene.show_object(0x58);
    let door_deadline = game.clock.ticks + 10;
    game.room.deadlines[ENTRY_DOOR_TIMER] = door_deadline;
    game.clock.ticks = door_deadline;
    frame(&mut game);
    assert!(game.scene.object_drawn(0x58));
    game.clock.ticks = door_deadline + 1;
    frame(&mut game);
    assert!(!game.scene.object_drawn(0x58));
    game.clock.ticks = entered_at + 50;
    frame(&mut game);
    assert!(!game.flag(flags::RENTAL_GREETED));
    game.clock.ticks = entered_at + 51;
    frame(&mut game);
    assert!(game.flag(flags::RENTAL_GREETED));
    assert!(game.scene.object_drawn(0x1E));
    assert_eq!(game.room.rental.greeting_deadline, entered_at + 91);
    game.clock.ticks = entered_at + 91;
    frame(&mut game);
    assert!(game.scene.object_drawn(0x1E));
    game.clock.ticks = entered_at + 92;
    frame(&mut game);
    assert!(!game.scene.object_drawn(0x1E));
    assert!(game.scene.object_drawn(0x57));
    game.clock.ticks = entered_at + 242;
    frame(&mut game);
    assert!(game.scene.object_drawn(0x57));
    game.clock.ticks = entered_at + 243;
    frame(&mut game);
    assert!(!game.scene.object_drawn(0x57));
    game.flag_set(flags::RENTAL_CLERK_LEFT, true);
    handle(&mut game, 7, 7);
    assert!(game.scene.object_drawn(0x20));
    let inspection_end = game.clock.ticks + 72;
    assert_eq!(game.room.rental.inspection_deadline, inspection_end);
    game.clock.ticks = inspection_end;
    frame(&mut game);
    assert!(game.scene.object_drawn(0x20));
    game.clock.ticks += 1;
    frame(&mut game);
    assert!(!game.scene.object_drawn(0x20));
    assert!(game.scene.object_drawn(0x50));
    game.enter_location(3).unwrap();
    finish_blocking(&mut game);
    assert_eq!(
        game.room.deadlines[GREETING_TIMER], 0,
        "greeting is one-shot"
    );
}

#[test]
fn shared_movement_waits_thirty_ticks_and_pickup_restores_explicit_position() {
    for actor_base in [0, 0x24] {
        let Some(mut game) = fixture(actor_base) else {
            return;
        };
        game.clock.ticks = 100;
        game.actors.walk[3].cur_x = 100;
        game.actors.walk[3].cur_y = 70;
        game.walk_within(200, 90);
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x12);
        let moving = usize::try_from(actor_base + 0x12).unwrap();
        assert_eq!(object_position(&game, moving), (100, 70));
        assert_eq!(game.actors.arrival_deadline, 130);
        for _ in 0..29 {
            game.tick().unwrap();
        }
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x12);
        assert!(game.actors.busy());
        game.tick().unwrap();
        // IRQ delivery alone does not call 0x19760. This room test
        // explicitly resumes its timer consumer at tick 130.
        game.frame_step().unwrap();
        let arrived = usize::try_from(actor_base + 0x13).unwrap();
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x13);
        assert_eq!(object_position(&game, arrived), (200, 90));
        assert_eq!(game.actors.arrival_deadline, 0);
        assert!(!game.actors.busy());

        game.grab_item_at(0x27, 2, 1, 140, 80);
        let reach = usize::try_from(actor_base + 0x0E).unwrap();
        let restored = usize::try_from(actor_base + 0x19).unwrap();
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x0E);
        assert_eq!(object_position(&game, reach), (140, 80));
        assert_eq!(object_position(&game, restored), (140, 80));
        assert!(game.items.cursors[0x27] != 0);
        assert_eq!(game.items.cursors[2], 0);
        assert_eq!(game.input.cursor, 2);
        for _ in 0..9 {
            game.tick().unwrap();
        }
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x0E);
        game.tick().unwrap();
        game.frame_step().unwrap();
        assert_eq!(game.actors.walk[3].cur_actor, actor_base + 0x19);
        assert_eq!(object_position(&game, restored), (140, 80));
        assert_eq!(game.actors.actor_swap_deadline, 0);
        // Picking up at an offset changes pose coordinates, not the
        // stored walk destination used by later interactions.
        assert_eq!(
            (game.actors.walk[3].cur_x, game.actors.walk[3].cur_y),
            (200, 90)
        );
    }
}

//! The city rooms 40 to 43, held to their handlers in the disassembly, on the
//! shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::dos_clock::{DosClock, DosTime};
use crate::game::Phase;
use crate::locations::{self, loc40, loc41, loc42, loc43};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(room: u32, actor: i32) -> Option<Game> {
    let data = GameData::load(&motionvm_adgames_testutil::game_data()?).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), room, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = room;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[usize::try_from(room).unwrap()].cur_actor =
        game.actors.walk[usize::try_from(room).unwrap()].actor;
    game.flags[2..10].fill(0);
    game.clock.ticks = 1000;
    game.clock.dos_clock = DosClock::starting_at(DosTime::parse("12:00:00").unwrap());
    Some(game)
}

fn assert_line(game: &Game, displacement: u32) {
    let expected = game.data.exe.data_disp_string(displacement).unwrap();
    let actual: Vec<_> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(
        actual,
        expected
            .chars()
            .map(|ch| u8::try_from(ch).unwrap())
            .collect::<Vec<_>>()
    );
}

fn assert_voice(game: &Game, name: &str) {
    let sample = VocSample::parse(game.data.voc_bytes(name).unwrap()).unwrap();
    let frames = sample.pcm.len() * 22_050 / usize::try_from(sample.rate).unwrap() + 4;
    let mut expected = vec![0.0; frames * 2];
    let mut actual = vec![0.0; frames * 2];
    let mut mixer = Mixer::new(22_050);
    mixer.play_voc(sample);
    mixer.fill(&mut expected);
    let mut live = game.mixer.lock().unwrap();
    live.fill(&mut actual);
    assert_eq!(actual, expected, "complete voice {name}");
    assert!(!live.voc_playing());
}

fn wait_ready(game: &mut Game, room: u32) {
    for _ in 0..180 {
        if game.scene.location == room && !game.actors.busy() && !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("movement did not reach room {room}");
}

#[test]
fn dispatcher_targets_and_busy_arrays_match_shipping_bytes() {
    let Some(game) = fixture(40, 0) else { return };
    for (room, click, frame) in [
        (40, 0x2FC8D_u32, 0x2FEEC_u32),
        (41, 0x2FC9B, 0x2FF2A),
        (42, 0x2FCA9, 0x2FEF3),
        (43, 0x2FCB7, 0x2FF17),
    ] {
        for (table, target) in [(0x3F968, click), (0x3FCF4, frame)] {
            assert_eq!(
                game.data.exe.va_slice(table + room * 4, 4).unwrap(),
                target.to_le_bytes()
            );
        }
    }
    for address in [0x86750, 0x86758, 0x86760] {
        assert_eq!(
            game.data.exe.va_slice(address, 8).unwrap(),
            [255, 255, 255, 255, 1, 0, 0, 0]
        );
    }
    assert_eq!(
        game.data.exe.va_slice(0x86768, 12).unwrap(),
        [0x1E, 0, 0, 0, 0x52, 0, 0, 0, 2, 0, 0, 0]
    );
    assert_eq!(game.data.exe.va_slice(0x3FF2A, 2).unwrap(), [0x5D, 0xC3]);
}

#[test]
fn entries_preserve_the_original_omissions_and_hide_only_explicit_objects() {
    for actor in [0, 0x24] {
        for room in 40..=43 {
            let Some(mut game) = fixture(room, actor) else {
                return;
            };
            game.flags[0x8D..=0x91].fill(7);
            game.room.deadlines[1] = 777;
            for object in &mut game.scene.objects[usize::try_from(room).unwrap()][0x50..=0x62] {
                object.drawn = 2;
            }
            locations::dispatch(&mut game, -1, -1).unwrap();
            assert_eq!(game.room.deadlines[1], 777);
            assert_eq!(game.flags[0x8D], 7);
            match room {
                40 => assert!(
                    game.scene.objects[40][0x50..=0x62]
                        .iter()
                        .all(|o| o.drawn == 2)
                ),
                41 => {
                    assert_eq!(&game.flags[0x8E..=0x8F], &[0, 0]);
                    assert_eq!(
                        (
                            game.scene.objects[41][0x50].drawn,
                            game.scene.objects[41][0x51].drawn
                        ),
                        (0, 0)
                    );
                }
                42 => {
                    for id in [0x56, 0x59, 0x5D, 0x5E, 0x5F, 0x60, 0x61, 0x62] {
                        assert_eq!(game.scene.objects[42][id].drawn, 0);
                    }
                    assert_eq!(
                        (
                            game.scene.hotspots[42][1].enabled,
                            game.scene.hotspots[42][2].enabled
                        ),
                        (0, 0)
                    );
                    assert_eq!(game.scene.objects[42][0x5B].drawn, 2);
                    assert_eq!(game.scene.objects[42][0x5C].drawn, 2);
                }
                43 => {
                    assert_eq!(game.room.deadlines[0], 1010);
                    assert_eq!(game.flags[0x90], 7);
                    assert_eq!(
                        (
                            game.scene.objects[43][0x57].drawn,
                            game.scene.objects[43][0x51].drawn
                        ),
                        (1, 0)
                    );
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn common_busy_guards_precede_colors_and_locker_room_never_sets_colors() {
    for room in 40..=43 {
        for timer in 0..3 {
            let Some(mut game) = fixture(room, 0) else {
                return;
            };
            game.subtitles.channels[0].color = 17;
            match timer {
                0 => game.actors.walk_deadline = 1,
                1 => game.actors.arrival_deadline = 1,
                _ => game.actors.actor_swap_deadline = 1,
            }
            locations::dispatch(&mut game, 7, 0).unwrap();
            assert_eq!(game.subtitles.channels[0].color, 17);
            assert!(game.subtitles.channels[0].text.is_empty());
        }
        let Some(mut game) = fixture(room, 0) else {
            return;
        };
        game.subtitles.channels[0].color = 17;
        locations::dispatch(&mut game, 7, 0).unwrap();
        assert_eq!(
            game.subtitles.channels[0].color,
            if room == 42 { 17 } else { 0xE0 }
        );
    }
    for actor in [0, 0x24] {
        for id in [actor + 0x1E, 0x52] {
            for value in [0, 1, 2, -1] {
                let Some(mut game) = fixture(43, actor) else {
                    return;
                };
                game.scene.objects[43][usize::try_from(id).unwrap()].drawn = value;
                loc43::handle(&mut game, 7, 0).unwrap();
                assert_eq!(game.subtitles.channels[0].text.is_empty(), value == 1);
            }
        }
    }
}

#[test]
fn ordinary_look_branches_read_original_text_without_rewriting() {
    let rows = [
        (
            40,
            &[
                0x51A6C, 0x51A6C, 0x51B58, 0x51B90, 0x51BBC, 0, 0x51CF0, 0x51D24, 0x51D44,
            ][..],
        ),
        (
            41,
            &[
                0x51D88, 0x51EEC, 0x51DB0, 0x51F24, 0x51DCC, 0x51E44, 0x51E64, 0x51E84, 0x51EC4,
            ][..],
        ),
        (
            42,
            &[
                0x51F50, 0x51F6C, 0x51FB0, 0x521D8, 0x52218, 0x52000, 0x52054, 0x5209C, 0x520DC,
                0x52110, 0x52124, 0x4E878, 0x5217C, 0x521A8,
            ][..],
        ),
        (
            43,
            &[
                0x52258, 0x522C8, 0x522EC, 0x5231C, 0x52348, 0x4A434, 0x52394,
            ][..],
        ),
    ];
    for (room, texts) in rows {
        let Some(mut game) = fixture(room, 0) else {
            return;
        };
        for (slot, &text) in texts.iter().enumerate() {
            if text == 0 {
                continue;
            }
            locations::dispatch(&mut game, 7, i32::try_from(slot).unwrap()).unwrap();
            assert_line(&game, text);
        }
        let old = game.subtitles.channels[0].text.clone();
        locations::dispatch(&mut game, 99, 99).unwrap();
        assert_eq!(game.subtitles.channels[0].text, old);
    }
}

#[test]
fn machinery_button_sequence_preserves_all_byte_states_and_deadline_equality() {
    let Some(mut game) = fixture(40, 0) else {
        return;
    };
    for state in 0..=u8::MAX {
        for slot in 2..=4 {
            game.flags[0x8D] = state;
            game.room.deadlines[1] = 777;
            loc40::handle(&mut game, 6, slot).unwrap();
            let expected = if state >= 3 {
                state
            } else {
                match slot {
                    2 => u8::from(state == 0),
                    3 if state == 2 => 3,
                    4 if state == 1 => 2,
                    _ => 0,
                }
            };
            assert_eq!(game.flags[0x8D], expected, "state={state}, slot={slot}");
            assert_eq!(
                game.room.deadlines[1],
                if state == 2 && slot == 3 { 1010 } else { 777 }
            );
            assert_eq!(game.room.deadlines[2], 1006);
        }
    }
    game.room.deadlines[1] = 1000;
    game.room.deadlines[2] = 1000;
    loc40::frame(&mut game).unwrap();
    assert_eq!(
        (game.room.deadlines[1], game.room.deadlines[2]),
        (1000, 1000)
    );
    game.clock.ticks = 1001;
    loc40::frame(&mut game).unwrap();
    assert_eq!((game.room.deadlines[1], game.room.deadlines[2]), (0, 0));
    for object in &game.scene.objects[40][0x50..=0x54] {
        assert_eq!(object.drawn, 0);
    }
    for id in [0x55, 0x56] {
        assert_eq!(game.scene.objects[40][id].drawn, 1);
    }
    game.room.deadlines[1] = u32::MAX;
    game.clock.ticks = 0;
    loc40::frame(&mut game).unwrap();
    assert_eq!(game.room.deadlines[1], 0);
}

#[test]
fn machinery_component_pickup_requires_completed_sequence_and_absent_item() {
    for actor in [0, 0x24] {
        for state in [0, 2, 3, 255] {
            for owned in [false, true] {
                let Some(mut game) = fixture(40, actor) else {
                    return;
                };
                game.flags[0x8D] = state;
                game.items.cursors[0x52] = u8::from(owned);
                game.scene.objects[40][0x55].drawn = 1;
                game.scene.hotspots[40][0].enabled = 1;
                loc40::handle(&mut game, 6, 0).unwrap();
                if state >= 3 && !owned {
                    assert!(game.items.cursors[0x52] != 0);
                    assert_eq!(
                        (game.input.cursor, game.actors.actor_swap_deadline),
                        (2, 1010)
                    );
                    assert_eq!(game.scene.objects[40][0x55].drawn, 0);
                    assert_eq!(game.scene.hotspots[40][0].enabled, 0);
                    assert_eq!(game.actors.walk[40].cur_actor, actor + 0x0F);
                } else {
                    assert_eq!(game.items.cursors[0x52] != 0, owned);
                    assert_eq!(game.scene.objects[40][0x55].drawn, 1);
                    if state < 3 {
                        assert_line(&game, 0x51ABC);
                    }
                }
            }
        }
    }
}

#[test]
fn machinery_container_uses_exact_drawn_word_and_consumes_only_on_open_branch() {
    for drawn in [0, 1, 2, -1] {
        let Some(mut game) = fixture(40, 0) else {
            return;
        };
        game.scene.objects[40][0x57].drawn = drawn;
        game.items.cursors[0x2F] = 1;
        game.input.cursor = 0x2F;
        loc40::handle(&mut game, 7, 5).unwrap();
        assert_line(&game, if drawn == 1 { 0x51C04 } else { 0x51C8C });
        loc40::handle(&mut game, 0x2F, 5).unwrap();
        assert_eq!(game.items.cursors[0x2F] != 0, drawn != 1);
        assert_eq!(game.input.cursor, if drawn == 1 { 0 } else { 0x2F });
        if drawn == 1 {
            assert_line(&game, 0x51CC8);
        }
        loc40::handle(&mut game, 6, 5).unwrap();
        assert_eq!(
            game.scene.objects[40][0x57].drawn,
            if drawn == 1 { 0 } else { 1 }
        );
    }
}

#[test]
fn street_door_flags_use_nonzero_and_story_gate_is_unsigned_five() {
    for actor in [0, 0x24] {
        for (slot, flag, object, destination) in [(1, 0x8E, 0x50, 0), (3, 0x8F, 0x51, 43)] {
            for state in [0, 1, 2, 255] {
                let Some(mut game) = fixture(41, actor) else {
                    return;
                };
                game.flags[flag] = state;
                loc41::handle(&mut game, 4, slot).unwrap();
                assert_eq!(game.actors.walk_deadline != 0, state != 0);
                if state != 0 {
                    assert_eq!(game.actors.walk_destination, Some(destination));
                }
                game.actors.walk_deadline = 0;
                loc41::handle(&mut game, 6, slot).unwrap();
                assert_eq!(game.flags[flag], u8::from(state == 0));
                assert_eq!(game.scene.objects[41][object].drawn, i16::from(state == 0));
            }
        }
        for state in [0, 4, 5, 255] {
            let Some(mut game) = fixture(41, actor) else {
                return;
            };
            game.flags[0xA4] = state;
            loc41::handle(&mut game, 4, 5).unwrap();
            if state >= 5 {
                assert_eq!(game.actors.walk_destination, Some(42));
            } else {
                assert_eq!(game.actors.walk_deadline, 0);
                assert_line(&game, 0x51E18);
            }
        }
    }
}

#[test]
fn lockers_preserve_the_launch_boundary_without_success_side_effects() {
    for slot in 5..=10 {
        for flag in [0, 1, 2, 255] {
            for drawn in [0, 1, 2] {
                let Some(mut game) = fixture(42, 0) else {
                    return;
                };
                game.flags[0xA5 + usize::try_from(slot - 5).unwrap()] = flag;
                let object = usize::try_from(0x5D + slot - 5).unwrap();
                game.scene.objects[42][object].drawn = drawn;
                let result = loc42::handle(&mut game, 6, slot);
                if slot == 5 && drawn == 1 {
                    assert!(result.is_ok());
                    assert_eq!(game.scene.objects[42][object].drawn, 0);
                } else if flag == 1 {
                    assert!(result.is_ok());
                    assert_eq!(game.scene.objects[42][object].drawn, 1);
                } else {
                    result.unwrap();
                    assert!(game.is_blocked());
                    assert_eq!(
                        game.pending_child(),
                        Some(crate::children::session::ChildLaunch::Mastermind)
                    );
                    assert_eq!(game.flags[0x24F], 1);
                    assert_eq!(game.scene.objects[42][object].drawn, drawn);
                }
                assert_eq!(game.flags[0xA5 + usize::try_from(slot - 5).unwrap()], flag);
            }
        }
    }
}

#[test]
fn locker_return_tails_accept_only_one_and_preserve_actor_dependent_rewards() {
    for actor in [0, 0x24] {
        for slot in 5..=10 {
            for result in [-1, 0, 1, 2, 11] {
                let Some(mut game) = fixture(42, actor) else {
                    return;
                };
                loc42::complete_locker(&mut game, slot, result).unwrap();
                assert_eq!(
                    game.flags[0xA5 + usize::try_from(slot - 5).unwrap()],
                    u8::from(result == 1)
                );
                if result != 1 {
                    assert_eq!(game.dialogue.item, 0);
                    continue;
                }
                assert_eq!(
                    game.scene.objects[42][usize::try_from(0x5D + slot - 5).unwrap()].drawn,
                    1
                );
                match slot {
                    7 => {
                        assert_eq!(game.scene.objects[42][0x5C].drawn, 1);
                        assert_eq!(game.scene.hotspots[42][3].enabled, 1);
                    }
                    8 => {
                        assert_eq!(game.scene.objects[42][0x5B].drawn, 1);
                        assert_eq!(game.scene.hotspots[42][4].enabled, 1);
                    }
                    9 => {
                        assert_eq!(game.flags[0xA4], 7);
                        assert_eq!(game.dialogue.item, 0x85);
                        assert_eq!(
                            game.scene.hotspots[42][if actor == 0 { 2 } else { 1 }].enabled,
                            1
                        );
                        assert_eq!(
                            game.dialogue.npc_idle_a,
                            if actor == 0 { 0x59 } else { 0x56 }
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn locker_pickups_keep_original_direction_and_speech_helper_side_effects() {
    for actor in [0, 0x24] {
        for (slot, item, side) in [(3, 0x3D, 0), (4, 0x39, 1)] {
            let Some(mut game) = fixture(42, actor) else {
                return;
            };
            loc42::handle(&mut game, 6, slot).unwrap();
            assert!(game.items.cursors[item] != 0);
            assert_eq!(
                game.scene.hotspots[42][usize::try_from(slot).unwrap()].enabled,
                0
            );
            assert_eq!(
                game.actors.walk[42].cur_actor,
                actor + if side == 0 { 0x0D } else { 0x0C }
            );
            assert_eq!(game.flags[0xD5], u8::from(slot == 4));
        }
    }
    for (slot, voice) in [(1, "JE140C_1.VOC"), (2, "FR140C_1.VOC")] {
        let Some(mut game) = fixture(42, 0) else {
            return;
        };
        game.flags[6] = 1;
        loc42::handle(&mut game, 7, slot).unwrap();
        assert_ne!(game.dialogue.voc_started, 0);
        assert_voice(&game, voice);
    }
}

#[test]
fn photo_shop_conversation_and_payment_keep_exact_byte_gates() {
    for state in [0, 1, 2, 3, 255] {
        for held in [false, true] {
            let Some(mut game) = fixture(43, 0) else {
                return;
            };
            game.flags[0x91] = state;
            game.items.cursors[0x3B] = u8::from(held);
            loc43::handle(&mut game, 5, 1).unwrap();
            if state < 2 {
                assert_eq!(game.dialogue.item, 0x86);
                assert_eq!(game.flags[0x91], if state == 1 && held { 2 } else { 1 });
                assert_eq!(game.flags[0xA4], if state == 1 && held { 3 } else { 0 });
            } else {
                assert_line(&game, 0x52298);
                assert_eq!(game.flags[0x91], state);
            }
        }
        let Some(mut game) = fixture(43, 0) else {
            return;
        };
        game.flags[0x91] = state;
        game.input.cursor = 0x26;
        game.items.cursors[0x26] = 1;
        loc43::handle(&mut game, 0x26, 1).unwrap();
        if state == 0 {
            assert_eq!(game.input.cursor, 0x26);
            assert!(game.items.cursors[0x26] != 0);
        } else {
            assert_eq!(game.input.cursor, 0);
            assert!(game.items.cursors[0x26] == 0);
            assert_eq!(
                (game.flags[0x91], game.flags[0xA4], game.dialogue.item),
                (2, 4, 0x88)
            );
        }
    }
}

#[test]
fn photo_shop_attempt_requires_exact_story_four_and_configures_the_channel() {
    for state in [0, 3, 4, 5, 255] {
        let Some(mut game) = fixture(43, 0) else {
            return;
        };
        game.flags[0xA4] = state;
        game.items.cursors[0x3B] = 1;
        game.input.cursor = 0x3B;
        loc43::handle(&mut game, 0x3B, 6).unwrap();
        if state != 4 {
            assert_line(&game, 0x52438);
            assert!(game.items.cursors[0x3B] != 0);
            continue;
        }
        assert!(game.items.cursors[0x3B] == 0);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(
            (
                game.flags[0xA4],
                game.flags[0x91],
                game.flags[0x255],
                game.flags[0x41]
            ),
            (5, 3, 1, 1)
        );
        assert_eq!(
            (game.room.deadlines[2], game.actors.idle_deadline),
            (1070, 1500)
        );
        let c = &game.subtitles.channels[1];
        assert_eq!(
            (
                c.color,
                c.cardinal_outline,
                c.diagonal_outline,
                c.x,
                c.y,
                c.wrap,
                c.centered,
                c.seed,
                c.countdown
            ),
            (0xA7, 0x99, 0x80, 0, 0xAA, 0x13F, 1, 100, 100)
        );
        let expected = game.data.exe.data_disp_string(0x523D8).unwrap();
        assert_eq!(
            c.raw_text[..expected.chars().count()].to_vec(),
            expected
                .chars()
                .map(|c| u8::try_from(c).unwrap())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn photo_shop_frame_preserves_inclusive_door_and_strict_pose_timers() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(43, actor) else {
            return;
        };
        game.room.deadlines[0] = 1000;
        game.flags[0x90] = 1;
        game.room.deadlines[2] = 1000;
        let original_actor = game.actors.walk[43].actor;
        loc43::frame(&mut game).unwrap();
        assert_eq!(
            (
                game.room.deadlines[0],
                game.flags[0x90],
                game.room.deadlines[2]
            ),
            (0, 0, 1000)
        );
        game.clock.ticks = 1001;
        loc43::frame(&mut game).unwrap();
        assert_eq!(game.room.rental.greeting_deadline, 1041);
        assert_eq!(
            game.scene.objects[43][usize::try_from(actor + 0x1E).unwrap()].drawn,
            1
        );
        assert_eq!(game.actors.walk[43].cur_actor, original_actor);
        game.clock.ticks = 1041;
        loc43::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x25F], 0);
        game.clock.ticks = 1042;
        loc43::frame(&mut game).unwrap();
        assert_eq!(game.flags[0x25F], 1);
        assert_eq!(game.room.rental.greeting_deadline, 0);
        assert_eq!(game.room.deadlines[1], 1192);
        assert_eq!(game.scene.objects[43][0x52].drawn, 0);
        assert_eq!(game.scene.objects[43][0x51].drawn, 1);
        game.clock.ticks = 1192;
        loc43::frame(&mut game).unwrap();
        assert_eq!(game.scene.objects[43][0x51].drawn, 1);
        game.clock.ticks = 1193;
        loc43::frame(&mut game).unwrap();
        assert_eq!(game.scene.objects[43][0x51].drawn, 0);
    }
}

#[test]
fn new_dialogue_tables_setups_and_all_voice_resources_match_original_records() {
    for actor in [0, 0x24] {
        for (scene, room, address, count, prefix) in [
            (0x84, 42, 0x85E40, 11, "wa"),
            (0x85, 42, 0x85EB0, 9, if actor == 0 { "je" } else { "fr" }),
            (0x86, 43, 0x85F0C, 9, "hi"),
            (0x88, 43, 0x85FB8, 7, "hi"),
        ] {
            let Some(mut game) = fixture(room, actor) else {
                return;
            };
            game.start_item(scene);
            assert_eq!(
                dialogue::dialogue_def(scene, actor),
                Some((prefix, address))
            );
            assert_eq!(game.dialogue.item, scene);
            assert_eq!(game.dialogue.lines.len(), count);
            for (index, line) in game.dialogue.lines.iter().enumerate() {
                let raw = game
                    .data
                    .exe
                    .va_slice(address + u32::try_from(index).unwrap() * 10, 10)
                    .unwrap();
                assert_eq!(
                    line.voc_no,
                    u32::from_le_bytes(raw[..4].try_into().unwrap())
                );
                assert_eq!(line.npc, raw[4] == 1);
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
                let name = format!("{voice_prefix}{scene}_{}.voc", line.voc_no);
                VocSample::parse(
                    game.data
                        .voc_bytes(&name)
                        .unwrap_or_else(|_| panic!("missing {name}")),
                )
                .unwrap();
            }
            assert_eq!(
                game.dialogue.player_talk,
                actor + if scene == 0x84 { 9 } else { 8 }
            );
            assert_eq!(
                game.dialogue.player_listen,
                actor + if scene == 0x84 { 2 } else { 1 }
            );
        }
    }
}

#[test]
fn real_street_shop_and_locker_round_trips_work_for_both_actors() {
    for actor in [0, 0x24] {
        for destination in [42, 43] {
            let Some(mut game) = fixture(41, actor) else {
                return;
            };
            locations::dispatch(&mut game, -1, -1).unwrap();
            wait_ready(&mut game, 41);
            if destination == 43 {
                locations::dispatch(&mut game, 6, 3).unwrap();
                locations::dispatch(&mut game, 4, 3).unwrap();
            } else {
                game.flags[0xA4] = 5;
                locations::dispatch(&mut game, 4, 5).unwrap();
            }
            wait_ready(&mut game, destination);
            if destination == 43 {
                for _ in 0..12 {
                    game.tick().unwrap();
                }
                assert_eq!(game.flags[0x90], 0);
                locations::dispatch(&mut game, 6, 5).unwrap();
                locations::dispatch(&mut game, 4, 5).unwrap();
            } else {
                locations::dispatch(&mut game, 4, 11).unwrap();
            }
            wait_ready(&mut game, 41);
        }
    }
}

#[test]
fn dialogues_defer_room_frames_and_resume_timers_after_return() {
    for actor in [0, 0x24] {
        for (room, scene) in [(42, 0x84), (42, 0x85), (43, 0x86), (43, 0x88)] {
            let Some(mut game) = fixture(room, actor) else {
                return;
            };
            game.start_item(scene);
            game.room.deadlines[1] = 999;
            game.scene.objects[usize::try_from(room).unwrap()][0x53].drawn = 1;
            game.scene.objects[usize::try_from(room).unwrap()][0x51].drawn = 1;
            game.frame_step().unwrap();
            assert_eq!(game.room.deadlines[1], 999);
            game.end_dialogue();
            game.frame_step().unwrap();
            assert_eq!(game.room.deadlines[1], 0);
            if room == 42 {
                assert_eq!(game.scene.objects[42][0x53].drawn, 0);
                assert_eq!(game.scene.objects[42][0x51].drawn, 1);
            } else {
                assert_eq!(game.scene.objects[43][0x51].drawn, 0);
            }
        }
    }
}

#[test]
fn machinery_exit_runs_real_walk_and_returns_through_the_adjacent_street() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(40, actor) else {
            return;
        };
        locations::dispatch(&mut game, -1, -1).unwrap();
        wait_ready(&mut game, 40);
        locations::dispatch(&mut game, 4, 7).unwrap();
        wait_ready(&mut game, 39);
        // `0x37176` selects room 40 from room 39's slot 3 Walk branch.
        locations::dispatch(&mut game, 4, 3).unwrap();
        wait_ready(&mut game, 40);
    }
}

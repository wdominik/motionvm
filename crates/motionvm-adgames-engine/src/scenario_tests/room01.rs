//! The street, held to its handler in the disassembly.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc01, loc04, loc12};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 1, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 36 } else { 0 };
    game.boot_state_post();
    game.scene.location = 1;
    game.clock.ticks = 1000;
    game.flags[2..10].fill(0);
    game.flags[0x0E] = 4;
    game.flags[0x10] = 1;
    ready(&mut game);
    Some(game)
}

fn ready(game: &mut Game) {
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.actors.walk_deadline = 0;
    game.actors.walk_destination = None;
    game.flags[0x11] = 0;
}

fn position(game: &Game, object: i32) -> (i16, i16) {
    let kind = usize::try_from(
        game.scene.objects[usize::try_from(game.scene.location).unwrap()]
            [usize::try_from(object).unwrap()]
        .typ,
    )
    .unwrap();
    let (_, x, y) = game.scene.types[kind].slots[0];
    (x, y)
}

#[test]
fn coin_pickup_grants_the_item_at_each_actors_coordinates() {
    for actor in [0, 36] {
        for previous in [0, 2, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.items.cursors[0x28] = previous;
            loc01::handle(&mut game, 6, 7);
            assert_eq!(game.items.cursors[0x28], previous.max(1));
            assert_eq!(game.flags[0x2D], 1);
            assert_eq!(game.scene.objects[1][0x53].drawn, 0);
            assert_eq!(game.input.cursor, 2);
            assert_eq!(game.actors.actor_swap_deadline, 1010);
            assert_eq!(game.actors.swap_actor, actor + 0x1A);
            assert_eq!(game.actors.walk[1].cur_actor, actor + 0x0C);
            let expected = (if actor == 0 { 67 } else { 100 }, 77);
            assert_eq!(position(&game, actor + 0x0C), expected);
            assert_eq!(position(&game, actor + 0x1A), expected);
            crate::content_tests::assert_text(
                &(game.subtitles.channels[0].text),
                0x9A72C,
                33,
                0x8ED2755304EAB90E,
            );
        }
    }
}

#[test]
fn repeated_coin_use_calls_the_default_response_without_regranting() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x2D] = 2;
    game.input.cursor = 6;
    loc01::handle(&mut game, 6, 7);
    assert_eq!(game.items.cursors[0x28], 0);
    assert_eq!(game.actors.actor_swap_deadline, 0);
    assert_eq!(game.flags[0x2D], 2);
    assert_eq!(game.input.cursor, 6);
    assert!(
        game.data
            .responses
            .use_failure
            .iter()
            .any(|response| response.text == game.subtitles.channels[0].text)
    );
}

#[test]
fn helmet_requires_the_entry_gate_and_preserves_nonzero_item_bytes() {
    for actor in [0, 36] {
        for allowed in [0, 1, 2] {
            for taken in [0, 1, 2] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.flags[0x93] = allowed;
                game.flags[0x2E] = taken;
                game.items.cursors[0x26] = 2;
                game.scene.objects[1][0x52].drawn = 1;
                game.scene.enable_slot(9);
                loc01::handle(&mut game, 6, 9);
                assert_eq!(game.items.cursors[0x26], 2);
                if allowed != 0 && taken == 0 {
                    assert_eq!(game.flags[0x2E], 1);
                    assert_eq!(game.scene.objects[1][0x52].drawn, 0);
                    assert_eq!(game.scene.hotspots[1][9].enabled, 0);
                    assert_eq!(game.input.cursor, 2);
                    assert_eq!(game.actors.actor_swap_deadline, 1010);
                    assert_eq!(position(&game, actor + 0x0C), (148, 90));
                    assert_eq!(position(&game, actor + 0x1A), (148, 90));
                } else {
                    assert_eq!(game.flags[0x2E], taken);
                    assert_eq!(game.scene.objects[1][0x52].drawn, 1);
                    assert_eq!(game.scene.hotspots[1][9].enabled, 1);
                    assert_eq!(game.dialogue.item, 8);
                    assert_eq!(game.actors.actor_swap_deadline, 0);
                }
            }
        }
    }
}

#[test]
fn returning_after_the_rental_clerk_leaves_unlocks_the_helmet() {
    for actor in [0, 36] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x37] = 2;
        for object in &mut game.scene.objects[1][0x55..=0x58] {
            object.drawn = 1;
        }
        game.scene.enable_slot(0);
        loc01::handle(&mut game, -1, -1);
        assert_eq!(game.flags[0x93], 1);
        assert_eq!(game.scene.hotspots[1][0].enabled, 0);
        assert!(
            game.scene.objects[1][0x55..=0x58]
                .iter()
                .all(|object| object.drawn == 0)
        );
        ready(&mut game);
        loc01::handle(&mut game, 6, 9);
        assert_eq!(game.items.cursors[0x26], 1);
    }
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x93] = 2;
    game.scene.objects[1][0x58].drawn = 1;
    game.scene.enable_slot(0);
    loc01::handle(&mut game, -1, -1);
    assert_eq!(game.flags[0x93], 2, "false entry branch preserves the gate");
    assert_eq!(game.scene.hotspots[1][0].enabled, 1);
    assert_eq!(game.scene.objects[1][0x58].drawn, 1);
}

#[test]
fn companion_entry_uses_a_distinct_unsaved_deadline_and_exact_two_flag_gate() {
    for actor in [0, 36] {
        for companion_stage in [0, 1, 255] {
            for circus_visit in [0, 1, 255] {
                let Some(mut game) = fixture(actor) else {
                    return;
                };
                game.flags[0x60] = companion_stage;
                game.flags[0x99] = circus_visit;
                game.actors.companion_idle_deadline = 123;
                game.actors.companion_departure_deadline = 456;
                let companion = game.actors.other_player_object_base;
                loc01::handle(&mut game, -1, -1);
                if companion_stage == 0 && circus_visit == 0 {
                    assert_eq!(game.actors.companion_idle_deadline, 1110);
                    assert_eq!(game.scene.hotspots[1][14].enabled, 1);
                    assert_eq!(
                        game.scene.objects[1][usize::try_from(companion + 2).unwrap()].drawn,
                        1
                    );
                    for offset in [6, 11, 2] {
                        assert_eq!(position(&game, companion + offset), (53, 64));
                    }
                    assert_eq!(&game.flags[0xBC..0xC0], &(companion + 2).to_le_bytes());
                } else {
                    assert_eq!(game.actors.companion_idle_deadline, 123);
                    assert_eq!(game.scene.hotspots[1][14].enabled, 0);
                    assert_eq!(
                        game.scene.objects[1][usize::try_from(companion + 2).unwrap()].drawn,
                        0
                    );
                }
                assert_eq!(game.actors.companion_departure_deadline, 456);
            }
        }
    }
}

#[test]
fn busy_clicks_preserve_colors_and_idle_cursors_do_not_become_verbs() {
    let Some(mut game) = fixture(0) else { return };
    game.subtitles.channels[0].color = 17;
    game.subtitles.channels[0].cardinal_outline = 18;
    game.subtitles.channels[0].diagonal_outline = 19;
    game.actors.arrival_deadline = 99;
    locations::dispatch(&mut game, 6, 7).unwrap();
    assert_eq!(
        (
            game.subtitles.channels[0].color,
            game.subtitles.channels[0].cardinal_outline,
            game.subtitles.channels[0].diagonal_outline
        ),
        (17, 18, 19)
    );
    assert_eq!(game.flags[0x2D], 0);
    ready(&mut game);
    for cursor in [0, 1, 2, 3, 10, -2] {
        loc01::handle(&mut game, cursor, 7);
        assert_eq!(game.flags[0x2D], 0);
        assert_eq!(game.items.cursors[0x28], 0);
    }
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
fn acquired_street_items_reach_the_actual_chapter_one_consumer_gates() {
    let Some(mut game) = fixture(0) else { return };
    loc01::handle(&mut game, 6, 7);
    ready(&mut game);
    game.scene.location = 12;
    loc12::handle(&mut game, 5, 0).unwrap();
    assert_eq!(game.dialogue.item, 0x16);
    assert_eq!(game.flags[0x96], 1);
    assert_eq!(
        game.items.cursors[0x28], 1,
        "Alfred does not consume the coin"
    );

    ready(&mut game);
    game.scene.location = 1;
    game.flags[0x37] = 1;
    loc01::handle(&mut game, -1, -1);
    ready(&mut game);
    loc01::handle(&mut game, 6, 9);
    // These other prerequisites are explicitly prepared: this is not a full
    // story traversal claim. The helmet itself is acquired through the street.
    game.flags[0x60] = 12;
    game.flags[0x30] = 1;
    game.flags[0x31] = 3;
    game.flags[0xDC] = 1;
    game.items.cursors[0x1E] = 1;
    game.scene.location = 4;
    loc04::handle(&mut game, -1, -1).unwrap();
    assert_eq!(game.flags[0xA0], 10);
    assert_eq!(game.flags[0x31], 4);
    assert_eq!(game.room.deadlines[5], 1040);
}

#[test]
fn street_frame_keeps_strict_transition_priority_and_inclusive_warden_deadlines() {
    let Some(mut game) = fixture(0) else { return };
    game.room.deadlines[1] = 1000;
    game.room.warden_deadline = 1000;
    game.room.blink_phase = 0;
    loc01::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 1);
    assert_eq!(game.room.deadlines[1], 1000);
    assert_eq!(game.room.warden_deadline, 1025);
    assert_eq!(game.room.blink_phase, 1);
    game.flags[0xCC] = 1;
    game.clock.ticks = 1001;
    loc01::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 29);
    assert_eq!(game.flags[0xCC], 1, "transition returns before cleanup");
}

#[test]
fn each_street_door_requires_opening_and_retains_its_original_destination() {
    for actor in [0, 36] {
        for (slot, flag, object, destination) in
            [(2, 0x29, 0x50, 0), (4, 0x2A, 0x51, 3), (6, 0x2B, 0x5A, 2)]
        {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            loc01::handle(&mut game, 4, slot);
            assert_eq!(game.actors.walk_destination, None);
            crate::content_tests::assert_text(
                &(game.subtitles.channels[0].text),
                0x9A5D0,
                50,
                0xB8859B097B25E077,
            );
            loc01::handle(&mut game, 6, slot);
            assert_eq!(game.flags[flag], 1);
            assert_eq!(game.scene.objects[1][object].drawn, 1);
            loc01::handle(&mut game, 4, slot);
            assert_eq!(game.actors.walk_destination, Some(destination));
            ready(&mut game);
            loc01::handle(&mut game, 6, slot);
            assert_eq!(game.flags[flag], 0);
            assert_eq!(game.scene.objects[1][object].drawn, 0);
        }
        let Some(mut game) = fixture(actor) else {
            return;
        };
        loc01::handle(&mut game, 4, 10);
        assert_eq!(game.actors.walk_destination, Some(4));
    }
}

#[test]
fn street_entry_uses_signed_strict_scheduling_and_exact_pig_stage() {
    for deadline in [0, 999, 1000, 1001, u32::MAX] {
        for pig_stage in [0, 4, 5] {
            let Some(mut game) = fixture(0) else { return };
            game.room.scheduled_scene_deadline = deadline;
            game.room.scene_deadline = 555;
            game.room.deadlines[1] = 666;
            game.flags[0x65] = pig_stage;
            game.flags[0x29..=0x2B].fill(2);
            loc01::handle(&mut game, -1, -1);
            let due = matches!(deadline, 999 | u32::MAX);
            assert_eq!(
                game.room.scheduled_scene_deadline,
                if due { 0 } else { deadline }
            );
            assert_eq!(game.room.scene_deadline, if due { 1060 } else { 555 });
            assert_eq!(
                game.room.deadlines[1],
                if pig_stage == 4 { 1020 } else { 666 }
            );
            assert_eq!(game.flags[0x65], if pig_stage == 4 { 5 } else { pig_stage });
            assert_eq!(&game.flags[0x29..=0x2B], &[0, 0, 0]);
            for object in [0x50, 0x51, 0x5A] {
                assert_eq!(game.scene.objects[1][object].drawn, 0);
            }
        }
    }
}

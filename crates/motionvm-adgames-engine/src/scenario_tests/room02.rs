//! The shop, held to its handler in the disassembly.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc02};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22050))), 2, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.scene.location = 2;
    game.clock.ticks = 1000;
    game.flags[2..10].fill(0);
    game.actors.walk[2].cur_actor = actor + 1;
    game.actors.walk[2].cur_x = 123;
    game.actors.walk[2].cur_y = 81;
    game.actors.arrival_deadline = 0;
    game.actors.actor_swap_deadline = 0;
    game.actors.walk_deadline = 0;
    Some(game)
}

#[test]
fn busy_clicks_preserve_the_channel_before_the_color_call() {
    let Some(mut game) = fixture(0) else { return };
    assert_eq!(
        game.data.exe.va_slice(0x865BC, 8).unwrap(),
        &[255, 255, 255, 255, 1, 0, 0, 0]
    );
    for timer in 0..3 {
        game.subtitles.channels[0].color = 17;
        game.subtitles.channels[0].cardinal_outline = 18;
        game.subtitles.channels[0].diagonal_outline = 19;
        game.actors.arrival_deadline = u32::from(timer == 0);
        game.actors.walk_deadline = u32::from(timer == 1);
        game.actors.actor_swap_deadline = u32::from(timer == 2);
        locations::dispatch(&mut game, 6, 0).unwrap();
        assert_eq!(
            (
                game.subtitles.channels[0].color,
                game.subtitles.channels[0].cardinal_outline,
                game.subtitles.channels[0].diagonal_outline
            ),
            (17, 18, 19)
        );
        assert_eq!(game.flags[0x2F], 0);
    }
    game.actors.actor_swap_deadline = 0;
    locations::dispatch(&mut game, 0, -1).unwrap();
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
fn entry_preserves_the_door_flag_and_leaves_the_bill_and_stage_objects_visible() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x2F] = 7;
    game.flags[0x30] = 1;
    game.flags[0x31] = 3;
    game.flags[0x32] = 1;
    game.scene.show_object(0x51);
    game.scene.show_object(0x59);
    game.scene.disable_slot(7);
    loc02::handle(&mut game, -1, -1);
    assert_eq!(game.room.deadlines[0], 1010);
    assert_eq!(game.flags[0x2F], 7);
    assert!(
        game.scene.object_drawn(0x51),
        "a taken bill is not explicitly hidden on entry"
    );
    assert!(
        game.scene.object_drawn(0x59),
        "stage3 shows56 without explicitly hiding59"
    );
    assert!(game.scene.object_drawn(0x56));
    assert_eq!(game.scene.hotspots[2][7].enabled, 0);
    for id in [0x53, 0x54, 0x55] {
        assert!(!game.scene.object_drawn(id));
    }
}

#[test]
fn bill_requires_stage_three_and_grants_the_source_cursor_to_both_actors() {
    for actor in [0, 0x24] {
        for stage in [0, 1, 2, 3, 4, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x31] = stage;
            game.scene.enable_slot(2);
            game.scene.enable_slot(3);
            loc02::handle(&mut game, 6, 2);
            assert_eq!(game.items.cursors[0x53], u8::from(stage == 3));
            assert_eq!(game.flags[0x30], u8::from(stage == 3));
            if stage == 3 {
                assert_eq!(game.room.deadlines[1], 1100);
                assert_eq!(game.scene.hotspots[2][2].enabled, 0);
                assert_eq!(game.scene.hotspots[2][3].enabled, 0);
                assert_eq!(game.actors.walk[2].cur_actor, actor + 0x0F);
                let (_, x, y) = game.scene.types[usize::try_from(
                    game.scene.objects[2][usize::try_from(actor + 0x0F).unwrap()].typ,
                )
                .unwrap()]
                .slots[0];
                assert_eq!((x, y), (123, 81));
                assert_eq!(game.input.cursor, 2);
            } else {
                assert_eq!(game.room.deadlines[1], 0);
                assert_eq!(game.scene.hotspots[2][2].enabled, 1);
                assert_eq!(game.actors.actor_swap_deadline, 0);
            }
        }
    }
}

#[test]
fn sweets_use_nonzero_gate_and_preserve_already_nonzero_inventory_bytes() {
    for actor in [0, 0x24] {
        for gate in [0, 1, 2, 255] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            game.flags[0x32] = gate;
            game.scene.enable_slot(7);
            loc02::handle(&mut game, 6, 7);
            assert_eq!(game.items.cursors[0x1E], u8::from(gate != 0));
            assert_eq!(game.scene.hotspots[2][7].enabled, i16::from(gate == 0));
            assert_eq!(
                game.flags[0x32], gate,
                "the pickup does not clear its authorization"
            );
            if gate != 0 {
                assert_eq!(game.actors.walk[2].cur_actor, actor + 0x0C);
                game.actors.actor_swap_deadline = 0;
                game.items.cursors[0x1E] = 2;
                loc02::handle(&mut game, 6, 7);
                assert_eq!(game.items.cursors[0x1E], 2);
            }
        }
    }
}

#[test]
fn conversation_progression_uses_unsigned_stage_and_exact_cross_room_gate() {
    for (stage, pig, requirement, next, scene) in [
        (0, 0, 0, 1, Some(9)),
        (1, 0, 1, 1, None),
        (1, 1, 2, 1, None),
        (1, 255, 1, 2, Some(10)),
        (2, 0, 0, 3, Some(11)),
        (3, 0, 0, 3, None),
        (255, 1, 1, 255, None),
    ] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0x31] = stage;
        game.flags[0x65] = pig;
        game.flags[0xDC] = requirement;
        loc02::handle(&mut game, 5, 4);
        assert_eq!(game.flags[0x31], next);
        assert_eq!(game.flags[0x11] != 0, scene.is_some());
        if let Some(id) = scene {
            assert_eq!(game.dialogue.item, id);
        }
        assert_eq!(game.room.deadlines[2], if stage == 2 { 1020 } else { 0 });
    }
}

#[test]
fn payment_consumes_the_exact_item_and_starts_the_real_scene() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.items.cursors[0x40] = 2;
        game.items.cursors[0x3F] = 1;
        game.input.cursor = 0x40;
        loc02::handle(&mut game, 0x40, 4);
        assert_eq!(game.items.cursors[0x40], 0);
        assert_eq!(game.items.cursors[0x3F], 1);
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.dialogue.item, 12);
        assert_eq!(game.flags[0x32], 1);
    }
}

#[test]
fn frame_distinguishes_inclusive_door_and_strict_flash_wake_deadlines() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x2F] = 1;
    game.flags[0x31] = 3;
    game.room.deadlines[..3].fill(1000);
    for id in [0x50, 0x57, 0x59] {
        game.scene.show_object(id);
    }
    game.scene.hide_object(0x56);
    loc02::frame(&mut game);
    assert_eq!(game.room.deadlines[..3], [0, 1000, 1000]);
    assert_eq!(game.flags[0x2F], 0);
    assert!(!game.scene.object_drawn(0x50));
    assert!(game.scene.object_drawn(0x57));
    assert!(game.scene.object_drawn(0x59));
    assert!(!game.scene.object_drawn(0x56));
    game.clock.ticks += 1;
    loc02::frame(&mut game);
    assert_eq!(game.room.deadlines[..3], [0; 3]);
    assert!(!game.scene.object_drawn(0x57));
    assert!(!game.scene.object_drawn(0x59));
    assert!(game.scene.object_drawn(0x56));
}

#[test]
fn blink_keeps_signed_comparison_and_stage_reset_without_inventing_a_hide() {
    let Some(mut game) = fixture(0) else { return };
    game.clock.ticks = 0;
    game.room.blink_deadline = u32::MAX;
    loc02::frame(&mut game);
    assert_eq!(game.room.blink_deadline, 4);
    assert_eq!(game.room.blink_phase, 1);
    assert!(game.scene.object_drawn(0x55));
    game.clock.ticks = 4;
    loc02::frame(&mut game);
    assert_eq!(game.room.blink_deadline, 84);
    assert_eq!(game.room.blink_phase, 0);
    assert!(!game.scene.object_drawn(0x55));
    game.flags[0x31] = 2;
    game.scene.show_object(0x55);
    game.room.blink_phase = 1;
    loc02::frame(&mut game);
    assert_eq!(game.room.blink_phase, 0);
    assert!(
        game.scene.object_drawn(0x55),
        "the stage reset does not hide the blink object"
    );
}

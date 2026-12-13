//! The circus entrance (rooms 4 to 8) and its shared routines `0x1ED0C` and
//! `0x1F4E4`, held to the disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::dialogue;
use crate::game::Phase;
use crate::locations::{self, loc04};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn new_game(chapter: u8, actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mixer = Arc::new(Mutex::new(Mixer::new(22050)));
    let mut game = Game::new(data, mixer, 4, true).unwrap();
    game.boot.phase = Phase::Play;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = if actor == 0 { 0x24 } else { 0 };
    game.boot_state_post();
    game.room.scheduled_scene_deadline = 0;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.flags[0xE] = 4;
    game.flags[0x10] = chapter;
    game.flags[0x92] = 1;
    game.flags[0x94] = 1;
    Some(game)
}

fn finish_transition(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().expect("room transition");
    }
    panic!("room transition did not return");
}

fn fixture(room: u32, chapter: u8, actor: i32) -> Option<Game> {
    let mut game = new_game(chapter, actor)?;
    game.enter_location(room).unwrap();
    finish_transition(&mut game);
    Some(game)
}

fn position(game: &Game, object: usize) -> (i16, i16) {
    let typ = usize::try_from(
        game.scene.objects[usize::try_from(game.scene.location).unwrap()][object].typ,
    )
    .unwrap();
    let (_, x, y) = game.scene.types[typ].slots[0];
    (x, y)
}

fn assert_narrator_text(game: &Game, displacement: u32) {
    // data_disp_string preserves each original byte as a scalar; compare
    // CP437 bytes instead of treating that byte-preserving view as UTF-8.
    let original = game.data.exe.data_disp_string(displacement).unwrap();
    let original_bytes: Vec<u8> = original
        .chars()
        .map(|byte| u8::try_from(byte).unwrap())
        .collect();
    let actual_bytes: Vec<u8> = game.subtitles.channels[0]
        .text
        .chars()
        .map(crate::video::to_cp437)
        .collect();
    assert_eq!(actual_bytes, original_bytes);
}

fn next_frame(game: &mut Game) {
    assert!(!game.is_blocked());
    game.clock.ticks += 1;
    game.frame_step().unwrap();
}

#[test]
fn all_five_rooms_share_logic_but_keep_original_mutable_rows() {
    let Some(mut game) = new_game(2, 0) else {
        return;
    };
    for room in 4..=8 {
        game.enter_location(room).unwrap();
        finish_transition(&mut game);
        let row = usize::try_from(room).unwrap();
        assert_eq!(
            game.scene.overlay.palettes[row],
            (u16::try_from(room + 1).unwrap(), "loc05.pal".into())
        );
        assert_eq!(
            game.scene.hotspots[row][4].enabled, 1,
            "raw hidden-pig hotspot"
        );
        assert_eq!(game.scene.hotspots[row][9].enabled, 0);
        assert_eq!(game.scene.objects[row][0x57].typ, -1);
        assert!(!game.scene.object_drawn(0x56));
        assert!(!game.scene.object_drawn(0x52));
        game.scene.disable_slot(4);
        locations::dispatch(&mut game, 6, 1).unwrap();
        assert_eq!(game.flags[0x39], 1);
        assert!(game.scene.object_drawn(0x50));
    }
    assert!(
        game.scene.hotspots[4..=8]
            .iter()
            .all(|row| row[4].enabled == 0)
    );
}

#[test]
fn chapter_one_companion_and_exact_show_call_gates_match_entry_branches() {
    for actor in [0, 0x24] {
        let companion = if actor == 0 { 0x26 } else { 2 };
        let Some(mut game) = new_game(1, actor) else {
            return;
        };
        game.enter_location(4).unwrap();
        assert_eq!(game.flags[0x99], 1);
        assert!(game.scene.object_drawn(companion));
        assert_eq!(
            position(&game, usize::try_from(companion).unwrap()),
            (108, 78)
        );
        game.flags[0x99] = 2;
        game.enter_location(4).unwrap();
        assert!(!game.scene.object_drawn(companion));
        assert!(
            game.scene.object_drawn(actor + 2),
            "walk-in restores the active actor"
        );
        game.flags[0x60] = 1;
        game.scene.show_object(companion);
        game.enter_location(4).unwrap();
        assert!(!game.scene.object_drawn(companion));
    }
    for missing in 0..5 {
        let Some(mut game) = new_game(1, 0) else {
            return;
        };
        game.flags[0x60] = 1;
        game.flags[0x30] = 1;
        game.flags[0x31] = 3;
        game.flags[0xDC] = 1;
        game.items.cursors[38] = 1;
        game.items.cursors[30] = 1;
        match missing {
            0 => game.flags[0x31] = 2,
            1 => game.flags[0xDC] = 2, // Exact 1, not merely nonzero.
            2 => game.items.cursors[38] = 0,
            3 => game.items.cursors[30] = 0,
            _ => {}
        }
        game.clock.ticks = 100;
        game.enter_location(4).unwrap();
        if missing == 4 {
            assert_eq!(game.flags[0x31], 4);
            assert_eq!(game.flags[0xA0], 10);
            assert_eq!(game.room.deadlines[5], 140);
            assert!(game.scene.object_drawn(0x52));
            assert!(game.scene.object_drawn(0x54));
        } else {
            assert_eq!(game.room.deadlines[5], 0);
            assert_eq!(game.flags[0xA0], 0);
        }
    }
}

#[test]
fn later_chapter_license_and_pig_entry_conditions_preserve_raw_quirks() {
    for (chapter, variant, owned, enabled) in [
        (3, 1, false, 0),
        (4, 0, false, 0),
        (4, 1, false, 1),
        (5, 2, false, 1),
        (5, 1, true, 0),
    ] {
        let Some(mut game) = new_game(chapter, 0) else {
            return;
        };
        game.flags[0x25] = variant;
        game.items.cursors[80] = u8::from(owned);
        game.enter_location(7).unwrap();
        assert_eq!(game.scene.hotspots[7][9].enabled, enabled);
        assert!(
            !game.scene.object_drawn(0x57),
            "original type -1 is not replaced"
        );
    }
    for (stage, taken, shown) in [(5, false, false), (6, false, true), (6, true, false)] {
        let Some(mut game) = new_game(2, 0) else {
            return;
        };
        game.flags[0x65] = stage;
        game.flag_set(0xAB, taken);
        game.enter_location(5).unwrap();
        assert_eq!(game.scene.object_drawn(0x56), shown);
        assert_eq!(
            game.scene.hotspots[5][4].enabled, 1,
            "entry does not add a hidden-object gate"
        );
    }
}

#[test]
fn door_walk_routes_and_chapter_city_exits_preserve_destinations_and_sides() {
    let Some(mut game) = fixture(4, 1, 0) else {
        return;
    };
    loc04::handle(&mut game, 4, 1).unwrap();
    assert_eq!(
        game.actors.walk_destination, None,
        "closed door does nothing"
    );
    loc04::handle(&mut game, 6, 1).unwrap();
    assert!(game.scene.object_drawn(0x50));
    loc04::handle(&mut game, 4, 1).unwrap();
    assert_eq!(
        (game.actors.walk_destination, game.actors.companion),
        (Some(18), 0x13)
    );
    game.actors.walk_destination = None;
    game.actors.walk_deadline = 0; // Reset the busy deadline between route checks.
    loc04::handle(&mut game, 6, 1).unwrap();
    assert_eq!(game.flags[0x39], 0);
    assert!(!game.scene.object_drawn(0x50));
    for (slot, destination, side_pose) in [(2, 11, 0x13), (3, 12, 0x14), (6, 9, 0x14)] {
        loc04::handle(&mut game, 4, slot).unwrap();
        assert_eq!(
            (game.actors.walk_destination, game.actors.companion),
            (Some(destination), side_pose)
        );
        assert_eq!(game.actors.walk_deadline, game.clock.ticks + 35);
        game.actors.walk_destination = None;
        game.actors.walk_deadline = 0; // Reset the busy deadline between route checks.
    }
    for (chapter, destination) in [(1, 1), (2, 35), (3, 37), (4, 39), (5, 41)] {
        game.flags[0x10] = chapter;
        loc04::handle(&mut game, 4, 5).unwrap();
        assert_eq!(
            (game.actors.walk_destination, game.actors.companion),
            (Some(destination), 0x13)
        );
        game.actors.walk_destination = None;
        game.actors.walk_deadline = 0; // Reset the busy deadline between route checks.
    }
    for chapter in [0, 6, 255] {
        game.flags[0x10] = chapter;
        loc04::handle(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, None);
    }
}

#[test]
fn look_default_and_unhandled_cursor_branches_are_distinct() {
    let Some(mut game) = fixture(4, 1, 0) else {
        return;
    };
    for (slot, displacement, voice) in [
        (0, 0x4AE98, "SP168.VOC"),
        (1, 0x4AEB0, "SP169.VOC"),
        (2, 0x4AF68, "SP171.VOC"),
        (3, 0x4AF8C, "SP172.VOC"),
        (4, 0x4B088, "SP195.VOC"),
        (5, 0x4AFB8, "SP173.VOC"),
        (6, 0x4AFDC, "SP174.VOC"),
        (9, 0x4AF44, "SP179.VOC"),
    ] {
        loc04::handle(&mut game, 7, slot).unwrap();
        assert_narrator_text(&game, displacement);
        VocSample::parse(game.data.voc_bytes(voice).unwrap()).unwrap();
    }
    for (slot, cursor) in [
        (0, 5),
        (1, 5),
        (2, 5),
        (3, 5),
        (5, 5),
        (6, 5),
        (9, 5),
        (0, 6),
        (2, 6),
        (3, 6),
        (5, 6),
        (6, 6),
    ] {
        game.subtitles.channel_clear(0);
        loc04::handle(&mut game, cursor, slot).unwrap();
        assert!(
            !game.subtitles.channels[0].text.is_empty(),
            "default response for {slot}/{cursor}"
        );
    }
    for (slot, cursor) in [(4, 5), (7, 5), (8, 6), (0, 3), (5, 0), (9, 80)] {
        game.subtitles.channel_clear(0);
        loc04::handle(&mut game, cursor, slot).unwrap();
        assert!(game.subtitles.channels[0].text.is_empty());
        assert_eq!(game.actors.walk_destination, None);
    }
    game.subtitles.channels[0].color = 3;
    game.actors.arrival_deadline = game.clock.ticks + 1;
    locations::dispatch(&mut game, 6, 1).unwrap();
    assert_eq!(game.flags[0x39], 0);
    assert_eq!(
        game.subtitles.channels[0].color, 3,
        "busy returns before color setup"
    );
}

#[test]
fn license_pickup_uses_current_position_then_restores_the_pose() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(7, 4, actor) else {
            return;
        };
        game.actors.walk[7].cur_x = 137;
        game.actors.walk[7].cur_y = 93;
        game.scene.enable_slot(9);
        loc04::handle(&mut game, 6, 9).unwrap();
        assert!(game.items.cursors[80] != 0);
        assert_eq!(game.input.cursor, 2);
        assert_eq!(game.scene.hotspots[7][9].enabled, 0);
        assert_eq!(game.actors.walk[7].cur_actor, actor + 0x0C);
        assert_eq!(game.actors.swap_actor, actor + 0x1A);
        assert_eq!(
            position(&game, usize::try_from(actor + 0x0C).unwrap()),
            (137, 93)
        );
        assert_eq!(
            position(&game, usize::try_from(actor + 0x1A).unwrap()),
            (137, 93)
        );
        assert_eq!(game.actors.actor_swap_deadline, game.clock.ticks + 10);
        assert_narrator_text(&game, 0x4AEE8);
        for _ in 0..10 {
            game.tick().unwrap();
        }
        // The IRQ only advances the clock; 0x19760 consumes the due swap
        // when the frame resumes after its retrace wait.
        game.frame_step().unwrap();
        assert_eq!(game.actors.walk[7].cur_actor, actor + 0x1A);
        assert_eq!(game.actors.actor_swap_deadline, 0);
    }
}

#[test]
fn pig_counts_include_the_third_pig_transition_and_byte_wrapping() {
    for (previous, next, expected) in [
        (0, 1, Some(0x4AFFC)),
        (1, 2, Some(0x4B020)),
        (2, 3, None),
        (3, 4, None),
        (255, 0, None),
    ] {
        let Some(mut game) = fixture(4, 1, 0) else {
            return;
        };
        game.flags[0x97] = previous;
        game.subtitles.channel_clear(0);
        loc04::handle(&mut game, 6, 4).unwrap();
        // The third collection synchronously enters room 19. Its chapter-one
        // entry at 0x28A36 consumes count 3 and writes 4 before either fade.
        assert_eq!(game.flags[0x97], if next == 3 { 4 } else { next });
        assert_eq!(game.flags[0xAB], 1);
        assert_eq!(game.scene.hotspots[4][4].enabled, 0);
        assert!(game.items.cursors[9] == 0);
        assert_eq!(game.input.cursor, 9);
        if next == 3 {
            assert_eq!(game.scene.location, 19);
            assert!(game.flag(0xB2));
            assert_eq!(game.room.deadlines[5], game.clock.ticks + 70);
            assert_eq!(game.flags[0x65], 7);
            assert!(game.is_blocked());
        } else {
            assert_eq!(game.scene.location, 4);
            assert!(!game.scene.object_drawn(0x56));
            if let Some(text) = expected {
                assert_narrator_text(&game, text);
            } else {
                assert!(game.subtitles.channels[0].text.is_empty());
            }
        }
    }
}

#[test]
fn external_puzzle_gate_starts_the_child_without_fabricating_a_result() {
    let Some(mut game) = fixture(5, 2, 0) else {
        return;
    };
    game.flags[0xA1] = 4;
    game.flags[0x4C] = 1;
    locations::dispatch(&mut game, 4, 5).unwrap();
    assert!(game.is_blocked());
    assert_eq!(game.flags[0xA1], 4);
    assert_eq!(game.flags[0x249], 1, "source launcher attempt marker");
    assert_eq!(game.scene.location, 5);
    assert_eq!(game.actors.walk_destination, None);
    let Some(mut game) = fixture(5, 2, 0) else {
        return;
    };
    game.flags[0xA1] = 4;
    game.flags[0x4C] = 1;
    game.flags[0x249] = 1;
    locations::dispatch(&mut game, 4, 5).unwrap();
    assert_eq!(
        game.actors.walk_destination,
        Some(35),
        "completed puzzle takes the regular exit"
    );
}

#[test]
fn sabrina_scenes_read_original_records_and_both_player_voice_variants() {
    let Some(game) = fixture(4, 1, 0) else { return };
    for (id, count, table) in [(15, 7, 0x83394), (16, 4, 0x833DC)] {
        let setup = dialogue::item_setup(id).unwrap();
        assert_eq!(setup.lines, count);
        assert_eq!((setup.npc_idle_a, setup.npc_idle_b), (0x52, 0x54));
        assert_eq!((setup.npc_talk_a, setup.npc_talk_b), (0x54, 0x53));
        assert_eq!((setup.npc_listen_a, setup.npc_listen_b), (0x52, 0x54));
        assert_eq!(setup.npc_color, 0xD7);
        assert_eq!(dialogue::dialogue_def(id, 0), Some(("sa", table)));
        for line in dialogue::read_script(&game.data.exe, table, count).unwrap() {
            if line.voc_no == 99 {
                continue;
            }
            for player in ["fr", "je"] {
                let prefix = if line.npc { "sa" } else { player };
                let name = format!("{prefix}{id}_{}.voc", line.voc_no);
                VocSample::parse(game.data.voc_bytes(&name).unwrap()).unwrap();
            }
        }
    }
}

#[test]
fn missing_continuation_voice_keeps_the_sample_loader_delay() {
    for speech_mode in [0, 1, 2] {
        let Some(mut game) = fixture(4, 1, 0) else {
            return;
        };
        game.flags[6] = speech_mode;
        assert!(game.data.voc_bytes("SA15_99.VOC").is_err());
        game.start_item(15);
        game.dialogue.line_cursor = 5; // Original subtitle-continuation record.
        game.clock.ticks = 100;
        game.frame_step().unwrap();
        assert_eq!(game.dialogue.current_voc, 99);
        assert_eq!(game.dialogue.line_cursor, 6);
        assert_eq!(game.dialogue.voc_started, 0);
        if speech_mode == 0 {
            assert_eq!(game.dialogue.line_deadline, 103);
            assert_eq!(game.dialogue.mouth_deadline, 102);
        } else {
            // 0x1A10B calls 0x127D0 even for VOC99. Missing-file fallback
            // 0x1282B/0x1282E overrides the preliminary continuation timing.
            assert_eq!(game.dialogue.line_deadline, 125);
            assert_eq!(game.dialogue.mouth_deadline, 25, "literal value");
            game.clock.ticks = 125;
            game.frame_step().unwrap();
            assert_eq!(game.dialogue.line_cursor, 6, "strict line deadline");
            game.clock.ticks = 126;
            game.frame_step().unwrap();
            assert_eq!(game.dialogue.current_voc, 6);
            assert_eq!(game.dialogue.line_cursor, 7);
        }
    }
}

#[test]
fn greeting_waits_for_strict_deadline_then_departure_reaches_frame_thirteen() {
    let Some(mut game) = new_game(1, 0) else {
        return;
    };
    game.flags[0x92] = 0;
    game.flags[0x94] = 0;
    game.enter_location(4).unwrap();
    assert_eq!(game.room.deadlines[1], 50);
    finish_transition(&mut game);
    game.clock.ticks = 50;
    game.frame_step().unwrap();
    assert_eq!(game.flags[0x11], 0);
    next_frame(&mut game);
    assert_eq!(game.dialogue.item, 15);
    assert_eq!(game.room.deadlines[4], 101);
    assert_eq!(game.room.deadlines[1], 0);
    let mut seen = Vec::new();
    for _ in 0..100 {
        next_frame(&mut game);
        let line = game.subtitles.channels[1].text.clone();
        if !line.is_empty() && seen.last() != Some(&line) {
            seen.push(line);
        }
        if game.flags[0x11] == 0 {
            break;
        }
    }
    assert_eq!(seen.len(), 7);
    crate::content_tests::assert_text(&(seen[0]), 0x887EC, 29, 0xE8EE498A47F63665);
    assert_eq!(game.flags[0x92], 0);
    game.clock.ticks = 101;
    loc04::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x92], 0, "equality is not due");
    game.clock.ticks = 102;
    loc04::frame(&mut game).unwrap();
    assert_eq!(game.flags[0x92], 1);
    assert!(game.scene.object_drawn(0x55));
    for _ in 0..30 {
        next_frame(&mut game);
        if game.flags[0x94] != 0 {
            break;
        }
    }
    assert_eq!(
        game.flags[0x94], 1,
        "repeated show must not reset animation"
    );
    assert!(!game.scene.object_drawn(0x55));
    assert_eq!(game.scene.frame[0x55], 0);
    assert_eq!(game.scene.hotspots[4][7].enabled, 0);
}

#[test]
fn departure_threshold_sign_extends_the_original_frame_word() {
    let Some(mut game) = new_game(1, 0) else {
        return;
    };
    game.scene.location = 4;
    // Raw negative frame reachability is unproven; this is a source-width
    // regression, not a state the story is known to reach.
    for (raw, departed) in [
        (0, false),
        (12, false),
        (13, true),
        (0x7FFF, true),
        (0x8000, false),
        (0xFFFF, false),
    ] {
        game.flags[0x92] = 0;
        game.flags[0x94] = 0;
        game.scene.objects[4][0x55].drawn = 1;
        game.scene.frame[0x55] = raw;
        loc04::frame_after_transition(&mut game).unwrap();
        assert_eq!(game.flags[0x94], u8::from(departed), "raw word {raw:#06X}");
        assert_eq!(game.scene.objects[4][0x55].drawn, i16::from(!departed));
        assert_eq!(game.scene.frame[0x55], if departed { 0 } else { raw });
    }
    assert_eq!(
        game.data.exe.va_slice(0x1F6A2, 10).unwrap(),
        &[0x66, 0x83, 0x3D, 0xD6, 0x96, 0x06, 0, 0x0D, 0x7C, 0x28],
        "the threshold uses CMP WORD followed by signed JL"
    );
}

#[test]
fn ordered_timers_and_room_change_continuation_keep_the_original_control_flow() {
    let Some(mut game) = fixture(4, 1, 0) else {
        return;
    };
    game.flags[0x92] = 0;
    game.room.deadlines[4] = game.clock.ticks;
    game.room.deadlines[1] = game.clock.ticks;
    next_frame(&mut game);
    assert_eq!(game.flags[0x92], 1);
    assert_eq!(game.room.deadlines[1], 0);
    assert_eq!(
        game.flags[0x11], 0,
        "departure check precedes greeting check"
    );

    game.room.deadlines[5] = game.clock.ticks;
    next_frame(&mut game);
    assert_eq!(game.dialogue.item, 16);
    assert_eq!(game.room.room_transition_deadline, game.clock.ticks + 20);
    for _ in 0..100 {
        next_frame(&mut game);
        assert_eq!(
            game.scene.location, 4,
            "scene 16 owns its finishing iteration"
        );
        if game.flags[0x11] == 0 {
            break;
        }
    }
    assert_eq!(game.flags[0x11], 0);
    game.clock.ticks = game.room.room_transition_deadline;
    loc04::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 4);
    game.clock.ticks += 1;
    game.flags[0x94] = 0;
    loc04::frame(&mut game).unwrap();
    assert_eq!(game.scene.location, 13);
    assert!(game.is_blocked());
    assert_eq!(game.room.room_transition_deadline, 0);
    // The original call continues at 0x1F526 after room-entry fades return.
    game.scene.hotspots[13][7].enabled = 1;
    finish_transition(&mut game);
    assert_eq!(
        game.scene.hotspots[13][7].enabled, 0,
        "post-call tail uses the new room"
    );
    game.room.room_transition_deadline = game.clock.ticks + 500;
    game.enter_location(4).unwrap();
    assert_eq!(
        game.room.room_transition_deadline, 0,
        "room loader resets shared deadline"
    );
}

#[test]
fn ordinary_street_hotspot_reaches_entrance_and_returns_to_the_street() {
    let Some(mut game) = fixture(1, 1, 0) else {
        return;
    };
    game.input.cursor = 0;
    let point = (0..200)
        .find_map(|y| {
            (0..320).find_map(|x| {
                game.input.mouse_x = x;
                game.input.mouse_y = y;
                (game.hit_test() == 10).then_some((x, y))
            })
        })
        .expect("original street circus-exit hotspot");
    game.input.mouse_x = point.0;
    game.input.mouse_y = point.1;
    game.frame_step().unwrap();
    assert_eq!(game.input.cursor, 4);
    game.left_click().unwrap();
    assert_eq!(game.actors.walk_destination, Some(4));
    assert_eq!(game.actors.companion, 0x14);
    for _ in 0..100 {
        game.tick().unwrap();
        if game.scene.location == 4 && !game.is_blocked() {
            break;
        }
    }
    assert_eq!(game.scene.location, 4);
    assert!(!game.is_blocked());
    locations::dispatch(&mut game, 4, 5).unwrap();
    assert_eq!(game.actors.walk_destination, Some(1));
    for _ in 0..100 {
        game.tick().unwrap();
        if game.scene.location == 1 && !game.is_blocked() {
            break;
        }
    }
    assert_eq!(game.scene.location, 1);
    assert!(!game.is_blocked());
    assert!(
        !game.scene.object_drawn(0x26),
        "the companion stays at the circus"
    );
    assert_eq!(game.scene.hotspots[1][14].enabled, 0);
}

#[test]
fn street_companion_visibility_requires_both_original_entry_gates_to_be_zero() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(1, 1, actor) else {
            return;
        };
        let companion = game.actors.other_player_object_base + 2;
        assert!(game.scene.object_drawn(companion));
        assert_eq!(game.scene.hotspots[1][14].enabled, 1);
        for (story_gate, entrance_stage) in [(1, 0), (0, 1), (2, 3)] {
            game.flags[0x60] = story_gate;
            game.flags[0x99] = entrance_stage;
            game.scene.show_object(companion);
            game.scene.enable_slot(14);
            game.enter_location(1).unwrap();
            finish_transition(&mut game);
            assert!(!game.scene.object_drawn(companion));
            assert_eq!(game.scene.hotspots[1][14].enabled, 0);
        }
    }
}

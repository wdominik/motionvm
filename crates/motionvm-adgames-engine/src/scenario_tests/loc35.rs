//! The chapter-two city street (room 35), held to its handler in the
//! disassembly, on the shipped assets.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::locations::{self, loc35};
use crate::timing::{VgaClock, VgaEvent};
use motionvm_adgames_formats::voc::VocSample;
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 35, true).unwrap();
    game.boot.phase = Phase::Play;
    game.scene.location = 35;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.boot_state_post();
    game.actors.walk[35].cur_actor = game.actors.walk[35].actor;
    game.flags[0x10] = 2;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.clock.ticks = 1000;
    Some(game)
}

fn assert_line(game: &Game, displacement: u32) {
    let expected = game.data.exe.data_disp_string(displacement).unwrap();
    assert_eq!(
        game.subtitles.channels[0]
            .text
            .chars()
            .map(crate::video::to_cp437)
            .collect::<Vec<_>>(),
        expected
            .chars()
            .map(|ch| u8::try_from(ch).unwrap())
            .collect::<Vec<_>>()
    );
}

#[test]
fn original_dispatch_has_no_room_frame_callback() {
    let Some(game) = fixture(0) else { return };
    for (table, target, expected_indices) in [
        (0x3F968, 0x2FC47_u32, vec![35]),
        (0x3FCF4, 0x2FF2A_u32, vec![35, 41, 44, 46]),
    ] {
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
        assert_eq!(indices, expected_indices);
    }
    assert_eq!(game.data.exe.va_slice(0x3FF2A, 2).unwrap(), [0x5D, 0xC3]);
    assert_eq!(
        game.data.exe.va_slice(0x86728, 8).unwrap(),
        [255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(game.scene.overlay.palettes[35], (36, "loc32.pal".into()));
    assert_eq!(
        (
            game.actors.walk[35].selector,
            game.actors.walk[35].x,
            game.actors.walk[35].y
        ),
        (2, 109, 85)
    );
    for (slot, hotspot) in game.scene.hotspots[35][..9].iter().enumerate() {
        assert_eq!(hotspot.polygon, 375 + i16::try_from(slot).unwrap());
    }
    for hotspot in &game.scene.hotspots[35][9..17] {
        assert_eq!(hotspot.polygon, -1);
    }
    assert_eq!(game.scene.hotspots[35][17].polygon, 485);
}

#[test]
fn entry_closes_only_both_doors_and_keeps_story_and_local_deadlines() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        game.flags[0x84] = 2;
        game.flags[0x85] = 255;
        game.flags[0xA1] = 4;
        game.flags[0x249] = 2;
        game.room.deadlines = [777; 9];
        for object in &mut game.scene.objects[35][0x50..=0x53] {
            object.drawn = 2;
        }
        locations::dispatch(&mut game, -1, -1).unwrap();
        assert_eq!(&game.flags[0x84..=0x85], &[0, 0]);
        assert_eq!((game.flags[0xA1], game.flags[0x249]), (4, 2));
        assert_eq!(game.room.deadlines, [777; 9]);
        assert_eq!(game.scene.objects[35][0x50].drawn, 2);
        assert_eq!(game.scene.objects[35][0x53].drawn, 2);
        assert!(!game.scene.object_drawn(0x51));
        assert!(!game.scene.object_drawn(0x52));
        assert_eq!(game.actors.walk[35].cur_actor, actor + 2);
        assert_eq!(
            (game.actors.walk[35].cur_x, game.actors.walk[35].cur_y),
            (109, 85)
        );
        assert_eq!(game.actors.idle_deadline, 1150);
    }
}

#[test]
fn shared_busy_timers_precede_colors_without_object_or_dialogue_gate() {
    for timer in 0..3 {
        let Some(mut game) = fixture(0) else { return };
        match timer {
            0 => game.actors.arrival_deadline = 1,
            1 => game.actors.walk_deadline = 1,
            _ => game.actors.actor_swap_deadline = 1,
        }
        game.subtitles.channels[0].color = 12;
        game.subtitles.channels[0].cardinal_outline = 13;
        game.subtitles.channels[0].diagonal_outline = 14;
        locations::dispatch(&mut game, 6, 1).unwrap();
        assert_eq!(game.flags[0x84], 0);
        assert_eq!(
            (
                game.subtitles.channels[0].color,
                game.subtitles.channels[0].cardinal_outline,
                game.subtitles.channels[0].diagonal_outline
            ),
            (12, 13, 14)
        );
    }
    let Some(mut game) = fixture(0) else { return };
    game.flags[0x11] = 1;
    game.room.deadlines = [1; 9];
    for object in &mut game.scene.objects[35] {
        object.drawn = 1;
    }
    loc35::handle(&mut game, 6, 1).unwrap();
    assert_eq!(game.flags[0x84], 1);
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
fn all_look_lines_and_voice_resources_follow_original_pointers() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[6] = 1;
    for (slot, text, voice) in [
        (0, 0x50FF0, "SP690.VOC"),
        (1, 0x510F4, "SP697.VOC"),
        (2, 0x51038, "SP691.VOC"),
        (3, 0x5111C, "SP698.VOC"),
        (4, 0x51054, "SP692.VOC"),
        (5, 0x51078, "SP693.VOC"),
        (6, 0x51090, "694.VOC"),
        (7, 0x510B8, "SP695.VOC"),
        (8, 0x510D8, "SP696.VOC"),
    ] {
        locations::dispatch(&mut game, 7, slot).unwrap();
        assert_line(&game, text);
        let mut expected = Mixer::new(22_050);
        if let Ok(bytes) = game.data.voc_bytes(voice) {
            expected.play_voc(VocSample::parse(bytes).unwrap());
        } else {
            assert_eq!(voice, "694.VOC", "ordinary voice resource must exist");
            assert!(game.data.voc_bytes("SP694.VOC").is_ok());
        }
        let mut expected_pcm = [0.0; 128];
        let mut actual_pcm = [0.0; 128];
        expected.fill(&mut expected_pcm);
        game.mixer.lock().unwrap().fill(&mut actual_pcm);
        assert_eq!(actual_pcm, expected_pcm, "slot {slot}, voice {voice}");
    }
    assert_eq!(game.data.exe.va_slice(0xA1088, 8).unwrap(), b"694.VOC\0");
}

#[test]
fn shared_talk_and_use_cover_only_handled_slots() {
    let Some(mut game) = fixture(0) else { return };
    for slot in 0..=8 {
        game.subtitles.channels[0].set_text("sentinel");
        locations::dispatch(&mut game, 5, slot).unwrap();
        assert_ne!(game.subtitles.channels[0].text, "sentinel");
    }
    for slot in [0, 2, 4, 5, 6, 7, 8] {
        game.subtitles.channels[0].set_text("sentinel");
        locations::dispatch(&mut game, 6, slot).unwrap();
        assert_ne!(game.subtitles.channels[0].text, "sentinel");
        assert_eq!(&game.flags[0x84..=0x85], &[0, 0]);
    }
    for slot in [-1, 9, 17, 18] {
        for cursor in [4, 5, 6, 7, 0x2B] {
            game.subtitles.channels[0].set_text("sentinel");
            locations::dispatch(&mut game, cursor, slot).unwrap();
            assert_eq!(game.subtitles.channels[0].text, "sentinel");
            assert_eq!(game.actors.walk_destination, None);
        }
    }
}

#[test]
fn doors_accept_any_nonzero_flag_but_preserve_side_one_for_bank_and_shop() {
    for actor in [0, 0x24] {
        for (slot, flag, object, destination) in [(1, 0x84, 0x51, 0), (3, 0x85, 0x52, 36)] {
            let Some(mut game) = fixture(actor) else {
                return;
            };
            locations::dispatch(&mut game, 4, slot).unwrap();
            assert_eq!(game.actors.walk_destination, None);
            for value in [0, 1, 2, 255] {
                game.flags[flag] = value;
                locations::dispatch(&mut game, 6, slot).unwrap();
                assert_eq!(game.flags[flag], u8::from(value == 0));
                assert_eq!(game.scene.object_drawn(object), value == 0);
            }
            game.flags[flag] = 2;
            locations::dispatch(&mut game, 4, slot).unwrap();
            assert_eq!(game.actors.walk_destination, Some(destination));
            assert_eq!(game.actors.companion, actor + 0x13);
            assert_eq!(game.actors.walk_deadline, 1035);
        }
    }
}

#[test]
fn ordinary_circus_exit_requires_each_exact_puzzle_predicate_to_be_absent() {
    for (flag, value) in [
        (0xA1, 0),
        (0xA1, 3),
        (0xA1, 5),
        (0x10, 1),
        (0x10, 3),
        (0x4C, 0),
        (0x4C, 2),
        (0x249, 1),
        (0x249, 2),
    ] {
        let Some(mut game) = fixture(0) else { return };
        game.flags[0xA1] = 4;
        game.flags[0x4C] = 1;
        game.flags[0x249] = 0;
        game.flags[flag] = value;
        let flags = game.flags;
        locations::dispatch(&mut game, 4, 7).unwrap();
        assert_eq!(game.actors.walk_destination, Some(5));
        assert_eq!(game.actors.companion, 0x14);
        assert_eq!(game.flags, flags);
    }
}

#[test]
fn exact_puzzle_gate_starts_the_child_without_fabricating_a_result() {
    let Some(mut game) = fixture(0) else { return };
    game.flags[0xA1] = 4;
    game.flags[0x4C] = 1;
    game.flags[0x249] = 0;
    game.input.cursor = 4;
    let inventory = game.items.cursors;
    locations::dispatch(&mut game, 4, 7).unwrap();
    // Launcher 0x1AF5B marks attempt[1] before the child has a result.
    assert_eq!((game.flags[0xA1], game.flags[0x249]), (4, 1));
    assert_eq!(game.items.cursors, inventory);
    assert_eq!((game.scene.location, game.input.cursor), (35, 4));
    assert_eq!(
        (game.actors.walk_destination, game.actors.walk_deadline),
        (None, 0)
    );
    assert!(game.is_blocked());
    assert!(!game.mixer.lock().unwrap().voc_playing());
}

#[test]
fn frame_dispatch_preserves_due_timers_and_door_objects() {
    let Some(mut game) = fixture(0) else { return };
    game.room.deadlines = [1; 9];
    game.flags[0x84] = 2;
    game.flags[0x85] = 255;
    game.scene.objects[35][0x51].drawn = 2;
    game.scene.objects[35][0x52].drawn = -1;
    game.scene.frame[0x51] = 99;
    let flags = game.flags;
    locations::frame(&mut game).unwrap();
    assert_eq!(game.flags, flags);
    assert_eq!(game.room.deadlines, [1; 9]);
    assert_eq!(game.scene.objects[35][0x51].drawn, 2);
    assert_eq!(game.scene.objects[35][0x52].drawn, -1);
    assert_eq!(game.scene.frame[0x51], 99);
    assert_eq!(game.actors.walk_destination, None);
}

#[test]
fn chapter_two_bank_roundtrip_completes_room_waits_for_both_actors() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        locations::dispatch(&mut game, 6, 1).unwrap();
        locations::dispatch(&mut game, 4, 1).unwrap();
        game.clock.ticks = game.actors.walk_deadline;
        game.frame_step().unwrap();
        assert_eq!(game.scene.location, 0);
        assert_eq!(game.actors.walk[0].cur_actor, actor + 0x13);
        assert!(game.scene.object_drawn(0x54));
        let mut beam = VgaClock::default();
        finish_room_entry(&mut game, &mut beam);
        locations::dispatch(&mut game, 6, 5).unwrap();
        locations::dispatch(&mut game, 4, 5).unwrap();
        assert_eq!(game.actors.walk_destination, Some(35));
        game.clock.ticks = game.actors.walk_deadline;
        game.frame_step().unwrap();
        assert_eq!(game.scene.location, 35);
        assert_eq!(game.actors.walk[35].cur_actor, actor + 0x14);
        finish_room_entry(&mut game, &mut beam);
        assert_eq!(&game.flags[0x84..=0x85], &[0, 0]);
        assert_eq!(game.actors.walk_destination, None);
    }
}

fn finish_room_entry(game: &mut Game, beam: &mut VgaClock) {
    let mut edges = 0;
    while edges < 133 {
        let (units, event) = beam.next_event();
        beam.events_for(units);
        game.advance_hardware(units, |_, _| {}).unwrap();
        if event == VgaEvent::Retrace {
            edges += 1;
        }
        if edges < 133 {
            assert!(game.is_blocked());
        }
    }
    assert!(!game.is_blocked());
}

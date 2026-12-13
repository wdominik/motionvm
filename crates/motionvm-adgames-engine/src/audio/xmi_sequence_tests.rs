//! Verify pending-note allocation and callback order against a32sbfm.dll
//! `0x12F0D..0x12F66` and `0x131CC..0x13241`, including SUB/JNL overflow.

use super::XmiSequence;
use motionvm_adgames_formats::xmi::{MidiEvent, XmiSong};

fn note(key: u8, duration: u32) -> MidiEvent {
    MidiEvent {
        delay: 0,
        status: 0x92,
        data1: key,
        data2: 100,
        duration,
    }
}

fn sequence(events: Vec<MidiEvent>) -> XmiSequence {
    XmiSequence::new(XmiSong {
        track_count: 1,
        events,
    })
}

#[test]
fn allocation_uses_the_first_free_slot_in_ascending_order() {
    // REPNE SCASB at `0x12F1A` starts at `[esi+0x158]` every time.
    let mut player = sequence(vec![]);
    player.insert_note(note(60, 1));
    player.insert_note(note(61, 5));
    player.insert_note(note(62, 1));
    player.expire_notes(&mut |_| {});
    player.insert_note(note(63, 5));
    player.insert_note(note(64, 5));
    assert_eq!(
        player.notes[..3].iter().map(|n| n.key).collect::<Vec<_>>(),
        [63, 61, 64]
    );
}

#[test]
fn stopping_zoff02_sends_channel_four_off_before_channel_five() {
    // The original's writes 325/326 follow `0x137E6` -> `0x12A3F`, not `0x131CC` expiry.
    let Some(data) = crate::audio::load_game_data() else {
        return;
    };
    let bytes = data.files_bytes("zoff02.xmi").unwrap();
    assert_eq!(&bytes[0x12F..0x137], &[0x91, 86, 98, 23, 0x92, 89, 69, 15]);
    let mut player = XmiSequence::new(XmiSong::parse(bytes).unwrap());
    player.advance(931.0, &mut |_| {});
    assert_eq!(player.notes[0].channel, 0xFF);
    assert_eq!(player.active_notes, 2);
    assert_eq!(
        player.notes[1..=2]
            .iter()
            .map(|note| (note.channel, note.key, note.countdown))
            .collect::<Vec<_>>(),
        [(1, 86, 20), (2, 89, 12)]
    );
    let mut sent = Vec::new();
    player.stop(&mut |event| sent.push((event.status, event.data1)));
    assert_eq!(sent, [(0x81, 86), (0x82, 89)]);
    assert_eq!(player.active_notes, 0);
    assert!(player.notes.iter().all(|note| note.channel == 0xFF));
    player.stop(&mut |event| sent.push((event.status, event.data1)));
    assert_eq!(sent.len(), 2);
}

#[test]
fn a_full_table_replaces_slot_zero_without_sending_the_displaced_note_off() {
    // `0x12F1C`/`0x12F1E`/`0x12F2A`: on failure EDI-EAX is zero;
    // `0x12F20` does not increment the active count, but `0x12F66` sends on.
    let mut events: Vec<_> = (0..32).map(|key| note(key, 1)).collect();
    events.push(note(60, 1));
    events.push(note(61, 1));
    let mut player = sequence(events);
    let mut sent = Vec::new();
    player.advance(0.0, &mut |event| sent.push(event));
    assert_eq!(sent.len(), 34);
    assert!(sent.iter().all(|event| event.status == 0x92));
    assert_eq!(
        player
            .notes
            .iter()
            .filter(|note| note.channel != 0xFF)
            .count(),
        32
    );
    assert_eq!(player.notes[0].key, 61);
    sent.clear();
    player.advance(1.0, &mut |event| sent.push(event));
    assert_eq!(
        sent.iter().map(|event| event.data1).collect::<Vec<_>>(),
        std::iter::once(61).chain(1..32).collect::<Vec<_>>()
    );
    assert!(sent.iter().all(|event| event.status == 0x82));
    assert!(player.notes.iter().all(|note| note.channel == 0xFF));
}

#[test]
fn same_tick_expiry_uses_slot_order_before_stream_note_ons() {
    // Reusing slot 0 reverses insertion age; `0x131F7` frees it and
    // `0x1321A` sends its off before slot 1, then `0x13241` reads the stream.
    let mut reused = note(62, 2);
    reused.delay = 1;
    let mut next = note(63, 1);
    next.delay = 2;
    let mut player = sequence(vec![note(60, 1), note(61, 3), reused, next, note(64, 1)]);
    let mut sent = Vec::new();
    player.advance(2.0, &mut |_| {});
    player.advance(1.0, &mut |event| sent.push((event.status, event.data1)));
    assert_eq!(sent, [(0x82, 62), (0x82, 61), (0x92, 63), (0x92, 64)]);
    assert_eq!(player.notes[0].key, 63);
    assert_eq!(player.notes[1].key, 64);
}

#[test]
fn signed_note_countdown_expires_on_the_original_subtract_branch() {
    // `0x12F30` seeds duration - 1; JNL at `0x131F2` tests SF == OF.
    for (duration, ticks) in [
        (0, 1),
        (1, 1),
        (2, 2),
        (0x7FFF_FFFF, 0x7FFF_FFFF),
        (0x8000_0000, 0x8000_0000),
        (0x8000_0001, 1),
        (0xFFFF_FFFF, 1),
    ] {
        let mut player = sequence(vec![]);
        player.insert_note(note(60, duration));
        let seed = player.notes[0].countdown;
        assert_eq!(u64::from(u32::try_from(seed).unwrap_or(0)) + 1, ticks);
        let mut sent = Vec::new();
        player.expire_notes(&mut |event| sent.push(event));
        assert_eq!(!sent.is_empty(), ticks == 1, "duration {duration:#010x}");
        if ticks > 1 {
            assert_eq!(player.notes[0].countdown, seed - 1);
            player.notes[0].countdown = 0;
            player.expire_notes(&mut |event| sent.push(event));
            assert_eq!(sent.len(), 1);
        }
    }
}

#[test]
fn wrapped_duration_expires_before_a_later_stream_event() {
    // VLQ wrapping is decoded into 2; expiry at `0x1321A` precedes `0x13241`.
    let mut program = note(7, 0);
    program.status = 0xC2;
    program.delay = 2;
    let mut player = sequence(vec![note(60, 2), program]);
    player.advance(1.0, &mut |_| {});
    let mut sent = Vec::new();
    player.advance(1.0, &mut |event| sent.push(event.status));
    assert_eq!(sent, [0x82, 0xC2]);
}

#[test]
fn negative_countdown_waits_for_the_next_callback_before_expiring() {
    // `0x12F44` stores INT_MIN; SUB/JNL at `0x131EA` expires it next tick.
    let mut player = sequence(vec![note(60, 0x8000_0001)]);
    let mut sent = Vec::new();
    player.advance(0.5, &mut |event| sent.push(event.status));
    assert_eq!(sent, [0x92]);
    player.advance(0.5, &mut |event| sent.push(event.status));
    assert_eq!(sent, [0x92, 0x82]);
}

#[test]
fn velocity_zero_still_occupies_a_pending_note_slot() {
    // `0x12F36..0x12F66` does not gate velocity; `0x12428` converts zero to off.
    let mut event = note(60, 1);
    event.data2 = 0;
    let mut player = sequence(vec![event]);
    let mut sent = Vec::new();
    player.advance(0.0, &mut |event| sent.push(event.status));
    assert!(player.notes[0].channel != 0xFF);
    player.advance(1.0, &mut |event| sent.push(event.status));
    assert_eq!(sent, [0x92, 0x82]);
}

#[test]
fn loop_jumps_preserve_pending_slots_across_iterations() {
    let mut start = note(116, 0);
    start.status = 0xB2;
    let mut end = start;
    end.data1 = 117;
    end.delay = 1;
    let mut player = sequence(vec![start, note(60, 3), end]);
    player.advance(2.0, &mut |_| {});
    assert_eq!(
        player
            .notes
            .iter()
            .filter(|note| note.channel != 0xFF)
            .count(),
        3
    );
    let mut sent = Vec::new();
    player.advance(1.0, &mut |event| sent.push(event.status));
    assert_eq!(sent, [0x82, 0x92]);
    assert_eq!(
        player
            .notes
            .iter()
            .filter(|note| note.channel != 0xFF)
            .count(),
        3
    );
}

#[test]
fn playback_keeps_long_waits_exact_beyond_dword_and_float_integer_ranges() {
    for ticks in [(1u64 << 32) + 1, (1u64 << 53) + 1, u64::MAX] {
        let mut event = note(60, 1);
        event.delay = ticks;
        let mut player = sequence(vec![event]);
        player.advance(0.5, &mut |_| panic!("long wait dispatches early"));
        assert_eq!(player.wait, ticks);
        player.advance(0.5, &mut |_| panic!("long wait dispatches early"));
        assert_eq!(player.wait, ticks - 1);
        player.advance(1.0, &mut |_| panic!("long wait dispatches early"));
        assert_eq!(player.wait, ticks - 2);
    }
}

#[test]
fn playback_carries_fractional_time_into_the_next_event_wait() {
    let mut first = note(60, 5);
    first.delay = 1;
    let mut next = first;
    next.delay = 2;
    let mut player = sequence(vec![first, next]);
    player.advance(1.25, &mut |_| {});
    assert_eq!(player.wait, 2);
    player.advance(1.5, &mut |_| {});
    assert_eq!(player.wait, 1);
    player.advance(0.25, &mut |_| {});
    assert_eq!(player.wait, 0);
}

#[test]
fn the_final_slot_counts_down_to_zero_when_the_scan_count_is_exhausted() {
    // `0x131F2` jumps to `0x131E1` with ECX=0: REPE preserves SUB's ZF,
    // revisiting slot 31 until zero even though earlier timers decrement once.
    let mut player = sequence((0..32).map(|key| note(key, 10)).collect());
    player.advance(1.0, &mut |_| {});
    assert_eq!(player.notes[0].countdown, 8);
    assert_eq!(player.notes[31].countdown, 0);
    assert_eq!(player.active_notes, 32);
    let mut sent = Vec::new();
    player.advance(1.0, &mut |event| sent.push((event.status, event.data1)));
    assert_eq!(sent[0], (0x82, 31));
    assert_eq!(sent[1..], [(0xFF, 31); 31]);
    assert_eq!(player.active_notes, 0);
    assert_eq!(player.notes[0].countdown, 7);
    player.advance(1.0, &mut |_| panic!("zero active count skips the scan"));
    assert_eq!(player.notes[0].countdown, 7);
}

#[test]
fn exhausted_scan_preserves_subtract_overflow_on_the_freed_final_slot() {
    // INT_MIN expires at `0x131F2`; the repeated tail SUB then reaches zero
    // through positive values, leaving the remaining active count intact.
    let mut player = sequence((0..32).map(|key| note(key, 10)).collect());
    player.advance(0.0, &mut |_| {});
    player.notes[31].countdown = i32::MIN;
    let mut sent = Vec::new();
    player.advance(1.0, &mut |event| sent.push(event.status));
    assert_eq!(sent, [0x82]);
    assert_eq!(player.active_notes, 31);
    assert_eq!(player.notes[31].countdown, 0);
}

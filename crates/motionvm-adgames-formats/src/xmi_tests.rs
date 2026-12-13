//! Verify XMI delay bytes, DWORD VLQs, and signed expiry against a32sbfm.dll.
//! Evidence: `0x13244`/`0x13234`/`0x1317F`, `0x12EE7..0x12EF3`, and
//! `0x12F30`/`0x12F44`/`0x131EA`/`0x131F2` in the shipped `a32sbfm.dll`.

use super::{Cursor, parse_evnt, read_note_duration};

#[test]
fn each_zero_delay_byte_waits_for_a_subsequent_callback() {
    // `0x13234..0x1323C` leaves dispatch after every byte, even zero;
    // the signed decrement at `0x1317F` resumes dispatch on the next tick.
    let events = parse_evnt(&[0, 0, 0xC0, 7]);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].delay, 2);
}

#[test]
fn consecutive_delay_bytes_preserve_waits_beyond_a_dword() {
    // `0x13234` reloads the word for each byte; `0x1317F` counts each one down.
    let count = (1u64 << 32) / 127 + 1;
    let mut body = vec![127; usize::try_from(count).unwrap()];
    body.extend_from_slice(&[0xC0, 7]);
    let events = parse_evnt(&body);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].delay, count * 127);
    assert!(events[0].delay > u64::from(u32::MAX));
}

#[test]
fn note_duration_vlq_wraps_during_dword_shift_or_decoding() {
    // `0x12EE7..0x12EF3`: 2^32 + 2 becomes 2 in EBX, before scheduling.
    let encoded = [0x90, 0x80, 0x80, 0x80, 0x02];
    let mut cursor = Cursor::new(&encoded, 0);
    assert_eq!(read_note_duration(&mut cursor), 2);
    assert!(cursor.is_empty());
    // An arbitrarily long VLQ retains only EBX's last 32 bits as it decodes.
    let mut longer = vec![0xFF; 20];
    longer.extend_from_slice(&encoded);
    assert_eq!(read_note_duration(&mut Cursor::new(&longer, 0)), 2);
}

#[test]
fn note_events_preserve_wrapped_durations_and_stream_order() {
    let events = parse_evnt(&[
        0x90, 60, 100, 0x90, 0x80, 0x80, 0x80, 2, 2, 0xC0, 7, 0x90, 61, 0, 1,
    ]);
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].duration, 2);
    assert_eq!((events[1].delay, events[1].status), (2, 0xC0));
    assert_eq!((events[2].data2, events[2].duration), (0, 1));
}

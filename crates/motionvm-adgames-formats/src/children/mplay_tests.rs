//! Verifies MPLAY TOK/LAY widths, signed fields, termination, and opaque bytes.

use super::{Belt, Program, Wire};

#[test]
fn wire_and_belt_records_preserve_signed_endpoints_raw_flags_and_padding() {
    let wire = [
        0xff, 0xff, 0x34, 0x12, 0xfe, 0x03, 0x81, 0xff, 0x7f, 0x80, 0x01, 0x02, 0x03, 0x04, 0x05,
        0xaa,
    ];
    let decoded = Wire::from_bytes(wire);
    assert_eq!(decoded.components, [-1, 0x1234]);
    assert_eq!(decoded.fixed, 0x81);
    assert_eq!(decoded.reserved, 0xaa);
    assert_eq!(decoded.to_bytes(), wire);
    let belt = [0x80, 0x99, 0xfe, 0xff, 0x01, 0x02, 0xff, 0x03];
    assert_eq!(Belt::from_bytes(belt).to_bytes(), belt);
}

#[test]
fn tok_word_entry_is_zero_extended_and_any_negative_length_terminates_records() {
    let mut bytes = vec![1, 0, 0x40, 0x9c];
    bytes.extend_from_slice(&[0; 48]);
    bytes.push(0);
    bytes.extend_from_slice(&(-2i16).to_le_bytes());
    bytes.extend_from_slice(&[0; 116]);
    bytes.push(0xab);
    let parsed = Program::parse(&bytes).unwrap();
    assert_eq!(parsed.components[0].initial_pc, 40_000);
    assert_eq!(parsed.terminator, -2);
    assert_eq!(parsed.trailing, [0xab]);
    assert!(Program::parse(&bytes[..bytes.len() - 3]).is_err());
}

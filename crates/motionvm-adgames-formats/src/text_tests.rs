//! Verifies the CP437 table, control bytes, and German glyphs.

use super::*;

#[test]
fn every_byte_survives_text_conversion() {
    for byte in 0..=u8::MAX {
        assert_eq!(encode_char(decode_byte(byte)), byte);
    }
}

#[test]
fn original_control_bytes_and_german_glyphs_are_preserved() {
    assert_eq!(decode_byte(0), '\0');
    assert_eq!(decode_byte(13), '\r');
    assert_eq!(decode_byte(0x81), 'ü');
    assert_eq!(decode_byte(0x94), 'ö');
    assert_eq!(decode_byte(0xE1), 'ß');
    assert_eq!(decode_byte(0xB3), '│');
    assert_eq!(encode_char('🙂'), b'?');
}

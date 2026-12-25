//! The keyboard, as a PARSEC program reads it: one keystroke at a time out
//! of the BIOS's type-ahead buffer.
//!
//! What arrives is the contract's [`KeyPress`] — the physical key, the
//! layout's character, the modifiers — and what the game is handed is the
//! one integer its module reads: the character where the
//! key types one, and `100h` plus the scan code where it does not. That is
//! the two halves of the word INT 16h AH=00 answers (AL the character, AH
//! the scan code), folded into one the way a Turbo-C program of its
//! day folds them. Escape is 27, Enter 13, Tab 9 and Backspace 8 —
//! the characters the BIOS gives those keys — and Shift-Tab, which the BIOS
//! reports as scan code `0Fh` without a character, is `10Fh`. What the game
//! makes of the integer is its library's reading: Dunkle Schatten's
//! `179Eh:0611h` turns Escape into `100h`, Enter into `101h`, Tab into `105h`
//! and Shift-Tab into `106h`.
//!
//! The scan codes are the US set-1 codes, the set every PC BIOS of the time
//! answers with: `48h`, `50h`, `4Bh` and `4Dh` for the four arrows.
//!
//! **Before the BIOS.** A program can take keys at the keyboard interrupt,
//! before the BIOS buffers them, and `XP01.EXE`'s pointer library does: a
//! key it has a slot for moves the pointer or presses a button and never
//! becomes a keystroke (`titles::parsec1994::keyboard`). So each key is
//! offered there first, by its make code ([`scan`]), and only a key the
//! program leaves alone reaches this buffer.
//!
//! A key that types nothing and has no code here — a function key, Home, a
//! bare modifier — is not delivered: the game reads none, and inventing one
//! would put a way through a game that the game does not know about.
//!
//! Host presses reach the active program immediately. Its private ring
//! waits for the library's event poll; a frame alone consumes nothing.

use crate::num;

use motionvm_playable::{Key, KeyPress};

/// The integer the game is handed for `press`, or `None` for a press the
/// game does not read.
pub(crate) fn code(press: &KeyPress) -> Option<i32> {
    let scan = |s: i32| Some(0x100 + s);
    match press.key {
        Key::Escape => Some(27),
        Key::Tab if press.shift => scan(0x0F),
        Key::Tab => Some(9),
        Key::Enter => Some(13),
        Key::Space => Some(i32::from(b' ')),
        Key::Backspace => Some(8),
        Key::Up => scan(0x48),
        Key::Down => scan(0x50),
        Key::Left => scan(0x4B),
        Key::Right => scan(0x4D),
        _ => press.text.map(|c| num::signed32(u32::from(c))),
    }
}

/// The make code a key sends, in the US set-1 codes every PC keyboard
/// controller of the time hands port `60h`, or `None` for a key the
/// contract names without one. A key on the grey block (the arrows, Home,
/// End, the page keys, Insert, Delete) sends the same code behind an `E0h`
/// prefix, which a program reading the port takes or passes as a prefix.
pub(crate) fn scan(key: Key) -> Option<u8> {
    const LETTERS: &[u8; 26] = &[
        0x1E, 0x30, 0x2E, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18,
        0x19, 0x10, 0x13, 0x1F, 0x14, 0x16, 0x2F, 0x11, 0x2D, 0x15, 0x2C,
    ];
    Some(match key {
        Key::Letter(c @ b'A'..=b'Z') => LETTERS[usize::from(c - b'A')],
        Key::Digit(0) => 0x0B,
        Key::Digit(d @ 1..=9) => d + 1,
        Key::Function(f @ 1..=10) => 0x3A + f,
        Key::Function(11) => 0x57,
        Key::Function(12) => 0x58,
        Key::Escape => 0x01,
        Key::Backspace => 0x0E,
        Key::Tab => 0x0F,
        Key::Enter => 0x1C,
        Key::Space => 0x39,
        Key::Home => 0x47,
        Key::Up => 0x48,
        Key::PageUp => 0x49,
        Key::KeypadMinus => 0x4A,
        Key::Left => 0x4B,
        Key::Right => 0x4D,
        Key::KeypadPlus => 0x4E,
        Key::End => 0x4F,
        Key::Down => 0x50,
        Key::PageDown => 0x51,
        Key::Insert => 0x52,
        Key::Delete => 0x53,
        _ => return None,
    })
}

/// The word the BIOS puts into its buffer for `press`, for a program that
/// reads the buffer itself: the character low, the scan code high. `None`
/// for a key it has none for. A character typed by a key without a scan
/// code here stands alone, as one typed by its number does.
pub(crate) fn word(press: &KeyPress) -> Option<u16> {
    let code = scan(press.key).unwrap_or(0);
    let (character, code) = match press.key {
        Key::Escape => (27, code),
        Key::Enter => (13, code),
        Key::Backspace => (8, code),
        Key::Space => (b' ', code),
        Key::Tab => (if press.shift { 0 } else { 9 }, code),
        Key::Function(f @ 1..=10) => {
            let first = if press.shift { 0x54 } else { 0x3B };
            (0, first + f - 1)
        }
        Key::Function(_) => return None,
        Key::Home
        | Key::Up
        | Key::PageUp
        | Key::Left
        | Key::Right
        | Key::End
        | Key::Down
        | Key::PageDown
        | Key::Insert
        | Key::Delete => (0, code),
        _ => {
            let character = u8::try_from(press.text?).ok()?;
            if !(0x20..0x7F).contains(&character) {
                return None;
            }
            (character, code)
        }
    };
    Some(u16::from_le_bytes([character, code]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: Key, text: Option<char>, shift: bool) -> KeyPress {
        KeyPress {
            key,
            text,
            shift,
            ctrl: false,
            alt: false,
        }
    }

    /// The four keys the parsec1994 generation's library maps by their full
    /// word arrive as the codes it compares against.
    #[test]
    fn escape_enter_tab_and_shift_tab_keep_their_codes() {
        assert_eq!(code(&press(Key::Escape, None, false)), Some(27));
        assert_eq!(code(&press(Key::Enter, None, false)), Some(13));
        assert_eq!(code(&press(Key::Tab, None, false)), Some(9));
        assert_eq!(code(&press(Key::Tab, None, true)), Some(0x10F));
    }

    /// The words the parsec1993 generation's library tells keys apart by.
    #[test]
    fn a_key_has_the_bios_word() {
        for (key, text, shift, want) in [
            (Key::Escape, None, false, Some(0x011B)),
            (Key::Enter, None, false, Some(0x1C0D)),
            (Key::Backspace, None, false, Some(0x0E08)),
            (Key::Tab, None, false, Some(0x0F09)),
            (Key::Tab, None, true, Some(0x0F00)),
            (Key::Space, Some(' '), false, Some(0x3920)),
            (Key::Function(10), None, false, Some(0x4400)),
            (Key::Function(10), None, true, Some(0x5D00)),
            (Key::Up, None, false, Some(0x4800)),
            (Key::Letter(b'Z'), Some('y'), false, Some(0x2C79)),
            (Key::Other, Some('-'), false, Some(0x002D)),
            (Key::Other, Some('ü'), false, None),
            (Key::Other, None, false, None),
        ] {
            assert_eq!(word(&press(key, text, shift)), want, "{key:?} {shift}");
        }
    }

    #[test]
    fn a_key_without_a_character_is_its_scan_code_over_100h() {
        assert_eq!(code(&press(Key::Up, None, false)), Some(0x148));
        assert_eq!(code(&press(Key::Down, None, false)), Some(0x150));
        assert_eq!(code(&press(Key::Left, None, false)), Some(0x14B));
        assert_eq!(code(&press(Key::Right, None, false)), Some(0x14D));
    }

    /// The character is what the layout typed, not the key's US position:
    /// a German `y` on the key in Z's place is `y`.
    #[test]
    fn a_typing_key_is_its_character() {
        assert_eq!(
            code(&press(Key::Letter(b'Z'), Some('y'), false)),
            Some(i32::from(b'y'))
        );
        assert_eq!(code(&press(Key::Space, Some(' '), false)), Some(0x20));
        // A character past ASCII is handed on as its Unicode value, as the
        // window's translation always did; what a BIOS of the time would
        // answer — CP437, `81h` for `ü` — is not modelled, and the game
        // reads none.
        assert_eq!(code(&press(Key::Other, Some('ü'), false)), Some(0xFC));
        assert_eq!(code(&press(Key::Function(1), None, false)), None);
    }
}

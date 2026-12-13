//! The translation from the contract's input to the engine's, written out
//! press by press.

use super::{child_key, command};
use motionvm_adgames_engine::input::{Action, ChildKey};
use motionvm_playable::{Key, KeyPress};

/// A press of `key` typing `text`, with the modifiers given.
fn press(key: Key, text: Option<char>, ctrl: bool, alt: bool) -> KeyPress {
    KeyPress {
        key,
        text,
        shift: false,
        ctrl,
        alt,
    }
}

#[test]
fn alt_q_quits_and_q_alone_types() {
    assert_eq!(
        command(&press(Key::Letter(b'Q'), Some('œ'), false, true)),
        Some(Action::Quit),
        "Alt+Q is the game's quit, whatever Option makes of the letter"
    );
    assert_eq!(
        command(&press(Key::Letter(b'Q'), Some('q'), false, false)),
        Some(Action::Key('q')),
        "Q alone types a q"
    );
}

#[test]
fn the_function_keys_are_help_inventory_and_saving() {
    for (n, action) in [
        (1, Action::Help),
        (4, Action::Inventory),
        (5, Action::SaveMenu),
    ] {
        assert_eq!(
            command(&press(Key::Function(n), None, false, false)),
            Some(action),
            "F{n}"
        );
    }
    assert_eq!(
        command(&press(Key::Function(2), None, false, false)),
        None,
        "F2 means nothing to the game"
    );
}

#[test]
fn the_named_keys_type_their_control_characters() {
    for (key, typed) in [
        (Key::Escape, '\u{1b}'),
        (Key::Backspace, '\u{8}'),
        (Key::Enter, '\r'),
        (Key::Space, ' '),
    ] {
        assert_eq!(
            command(&press(key, None, false, false)),
            Some(Action::Key(typed)),
            "{key:?}"
        );
    }
}

#[test]
fn with_alt_or_ctrl_held_a_letter_types_nothing() {
    assert_eq!(
        command(&press(Key::Letter(b'A'), Some('a'), true, false)),
        None,
        "Ctrl+A"
    );
    assert_eq!(
        command(&press(Key::Letter(b'A'), Some('å'), false, true)),
        None,
        "Alt+A"
    );
    assert_eq!(
        command(&press(Key::Digit(7), Some('7'), false, false)),
        Some(Action::Key('7')),
        "a digit types itself"
    );
}

#[test]
fn the_child_programs_read_five_keys_held() {
    assert_eq!(child_key(Key::Escape), Some(ChildKey::Escape), "Escape");
    assert_eq!(child_key(Key::Space), Some(ChildKey::Space), "Space");
    assert_eq!(child_key(Key::Letter(b'R')), Some(ChildKey::Restart), "R");
    assert_eq!(child_key(Key::Letter(b'X')), Some(ChildKey::X), "X");
    assert_eq!(child_key(Key::Letter(b'A')), None, "A is not one of them");
}

#[test]
fn ctrl_and_alt_are_held_keys_that_change_only_on_an_edge() {
    use super::modifier_changes;
    let held = |key, held| Action::ChildKey { key, held };
    assert_eq!(
        modifier_changes((false, false), (true, false)).collect::<Vec<_>>(),
        [held(ChildKey::Control, true)],
        "Ctrl goes down"
    );
    assert_eq!(
        modifier_changes((true, false), (true, true)).collect::<Vec<_>>(),
        [held(ChildKey::Alt, true)],
        "Alt goes down while Ctrl stays"
    );
    assert_eq!(
        modifier_changes((true, true), (false, false)).collect::<Vec<_>>(),
        [held(ChildKey::Control, false), held(ChildKey::Alt, false)],
        "both come up"
    );
    assert_eq!(
        modifier_changes((true, false), (true, false)).count(),
        0,
        "Shift alone changes neither"
    );
}

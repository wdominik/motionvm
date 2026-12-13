//! The recorded-input format: what it accepts, what it refuses, and the order
//! one tick's events come in.

use super::parse;
use motionvm_adgames_engine::input::{Action, ChildKey, Event};

fn at(tick: u32, action: Action) -> Event {
    Event { tick, action }
}

#[test]
fn one_ticks_events_keep_their_order_and_keys_have_names() {
    let events = parse("# a comment\n0 move 70 120\n0 click left\n1 key q\n2 key enter").unwrap();
    assert_eq!(
        events,
        [
            at(0, Action::Move { x: 70, y: 120 }),
            at(0, Action::LeftClick),
            at(1, Action::Key('q')),
            at(2, Action::LeftRelease),
            at(2, Action::Key('\r')),
        ]
    );
}

#[test]
fn a_click_lets_go_two_ticks_later_ahead_of_that_ticks_own_events() {
    let events = parse("0 click right\n1 click left\n2 click right\n4 key f4").unwrap();
    assert_eq!(
        events,
        [
            at(0, Action::RightClick),
            at(1, Action::LeftClick),
            at(2, Action::RightRelease),
            at(2, Action::RightClick),
            at(3, Action::LeftRelease),
            at(4, Action::RightRelease),
            at(4, Action::Inventory),
        ]
    );
}

#[test]
fn the_child_programs_keys_are_held_and_let_go() {
    let events = parse("5 keydown space\n9 keyup space\n9 keydown control").unwrap();
    assert_eq!(
        events,
        [
            at(
                5,
                Action::ChildKey {
                    key: ChildKey::Space,
                    held: true
                }
            ),
            at(
                9,
                Action::ChildKey {
                    key: ChildKey::Space,
                    held: false
                }
            ),
            at(
                9,
                Action::ChildKey {
                    key: ChildKey::Control,
                    held: true
                }
            ),
        ]
    );
}

#[test]
fn anything_malformed_is_refused_rather_than_read_as_something_near_it() {
    for text in [
        "2 key q\n1 key u",
        "-1 key q",
        "0 move 320 0",
        "0 move 0 -1",
        "0 click middle",
        "0 key nope",
        "0 key q extra",
        "0 keydown q",
        "0 move 1",
        "0",
        "4294967294 click left",
        "4294967294 click right",
    ] {
        assert!(parse(text).is_err(), "accepted {text:?}");
    }
}

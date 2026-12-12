//! Poll boundaries read in BF XP01 `0x09D49` (frame), `0x09C72` (entry),
//! `0x18340` (event poll) and `0x18943` (flush), shared with DS1's library.

use super::*;
use crate::titles::parsec1994::Api;

#[test]
fn frames_preserve_keys_polls_take_one_mouse_has_priority_and_flush_discards() {
    let Some(mut a) = crate::titles::ds1::adventure_for_test() else {
        return;
    };
    a.keys.interrupt([65, 66, 67]);
    a.frame_pass();
    a.frame_pass();
    a.input_poll();
    assert_eq!(a.input_event, Some(Event::Key(65)));
    assert_eq!(a.word(a.map().input_event), 0xFFFF);
    a.input_buttons = 1;
    a.input_poll();
    assert_eq!(a.input_event, Some(Event::Button(5)));
    a.input_poll();
    assert_eq!(a.input_event, Some(Event::Key(66)));
    a.key_flush();
    a.input_poll();
    assert_eq!(a.input_event, None);
}

#[test]
fn entry_flushes_and_its_second_poll_replaces_the_first_mouse_event() {
    let Some(mut a) = crate::titles::ds1::adventure_for_test() else {
        return;
    };
    a.keys.interrupt([65, 66, 67]);
    a.input_buttons = 1;
    a.finish_entry_tail();
    assert!(a.keys.is_empty());
    assert_eq!(
        a.input_event, None,
        "the first poll takes the click; the second replaces it"
    );
}

#[test]
fn a_key_changes_a_text_only_after_poll_and_dispatch() {
    let Some(mut a) = crate::titles::ds1::adventure_for_test() else {
        return;
    };
    a.tasks.t[0].kind = 4;
    a.tasks.t[0].flags = 0;
    a.tasks.t[0].countdown = 300;
    a.keys.interrupt([65]);
    assert_eq!(a.tasks.t[0].countdown, 300);
    a.input_poll();
    assert_eq!(a.tasks.t[0].countdown, 300);
    a.dispatch();
    assert_eq!(a.tasks.t[0].countdown, 40);
}

/// The host adapter feeds each make/repeat separately. No host step is
/// needed to fill XP00's ring; its poll/flush is the same library as XP01.
fn title_ring<X: super::super::title::host::TitleProgram + Send + 'static>(
    mut game: super::super::install::Install<X>,
) {
    use crate::titles::{Runtime, Start};
    game.start(Start::New).unwrap();
    for key in 0x41..=0x68 {
        game.key(key);
    }
    let lib = game.xp00.program.as_mut().unwrap().lib_mut();
    lib.thaw();
    lib.click(true);
    assert_eq!(lib.poll_event(), Some(Event::Button(5)));
    for key in 0x41..=0x5F {
        assert_eq!(lib.poll_event(), Some(Event::Key(key)));
    }
    assert_eq!(lib.poll_event(), None);
    lib.key(65);
    lib.key(66);
    lib.flush_keys();
    assert_eq!(lib.poll_event(), None);
}

#[test]
fn ds1_title_uses_the_private_ring_at_its_own_polls() {
    if let Some(dir) = motionvm_parsec_testutil::gamedata_ds1() {
        title_ring(crate::titles::ds1::DunkleSchatten::open(&dir).unwrap());
    }
}

#[test]
fn captain_zins_title_uses_the_private_ring_at_its_own_polls() {
    if let Some(dir) = motionvm_parsec_testutil::gamedata_capzins() {
        title_ring(crate::titles::capzins::CaptainZins::open(&dir).unwrap());
    }
}

#[test]
fn bifi2_title_uses_the_private_ring_at_its_own_polls() {
    if let Some(dir) = motionvm_parsec_testutil::gamedata_bifi2() {
        title_ring(crate::titles::bifi2::BiFi2::open(&dir).unwrap());
    }
}

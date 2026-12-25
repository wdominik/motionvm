//! The game's end: the page of the newspaper and the makers' names, and the
//! way there out of the last room.

use motionvm_parsec_testutil::digest::{Digest, Digests};
use motionvm_playable::{Button, Key};

use super::sound::{arrive, go};
use super::{first_turn, host_key};
use crate::titles::Start;
use crate::titles::parsec1993::Api;
use crate::titles::parsec1993::program::Program;
use crate::titles::parsec1993::runtime::sound::Request;

/// `[2F9Ah]`, the room word, and `[21F6h]`, the player's figure.
const ROOM: u16 = 0x2F9A;
const FIGURE: u16 = 0x21F6;
/// What the main loop ends on for the success and for the arrest.
const SUCCESS: u16 = 0xFFFF;
const ARREST: u16 = 0xFFFE;

/// The program at the end of its main loop, which is over with `word`.
fn ending(word: u16, figure: u16) -> Option<Program> {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return None;
    };
    let mut program = crate::titles::telekom2::open(&dir).expect("the program");
    program.choose(Start::New);
    program.past_options();
    program.inner.set_word(ROOM, word);
    program.inner.set_word(FIGURE, figure);
    program.inner.sound.sent.clear();
    Some(program)
}

/// Both ends with both figures, left alone until the names roll and those
/// for a while: every picture with its colors, in order. The page leaves by
/// itself with the end of its song, and a key ends the names.
#[test]
fn both_ends_are_what_they_were() {
    let digests = Digests::of(env!("CARGO_MANIFEST_DIR"), "telekom2-pictures");
    for (word, figure, name) in [
        (SUCCESS, 0, "end_success_him"),
        (SUCCESS, 1, "end_success_her"),
        (ARREST, 0, "end_arrest_him"),
        (ARREST, 1, "end_arrest_her"),
    ] {
        let Some(mut program) = ending(word, figure) else {
            return;
        };
        let mut digest = Digest::new();
        let (mut last, mut steps) = (Vec::new(), 0);
        while program.tick() {
            steps += 1;
            assert!(steps < 40_000, "the end does not end");
            let now = [&program.render().pixels[..], &program.palette().raw[..]].concat();
            if now != last {
                digest.number(steps).bytes(&now);
                last = now;
            }
            if program.inner.names_roll().1 == Some(600) {
                host_key(&mut program, Key::Escape, true);
                host_key(&mut program, Key::Escape, false);
            }
        }
        assert_eq!(program.inner.stopped(), Some(""), "left with a text");
        assert_eq!(program.render().pixels, [0; 64_000]);
        assert!(program.inner.unbuilt_calls().is_empty());
        digests.check(name, digest.value());
    }
}

/// The way a player comes there: room 15 ends the loop once the game is
/// won, its picture goes as from any room, and the page follows. A click
/// takes the page away, and behind the names the run is over.
#[test]
fn the_last_room_leads_to_the_end() {
    let Some(mut program) = ending(0, 0) else {
        return;
    };
    assert!(first_turn(&mut program), "no first room");
    go(&mut program, 15);
    arrive(&mut program, 15);
    for _ in 0..10 {
        assert!(program.tick(), "room 15 ends by itself");
    }
    // `[33BAh]`: what room 15 asks at `0xDAD4`.
    program.inner.set_byte(0x33BA, 0xFF);
    program.inner.sound.sent.clear();
    let (mut steps, mut page, mut names) = (0, 0, 0);
    while program.tick() {
        steps += 1;
        assert!(steps < 20_000, "the end does not end");
        let (at_names, _) = program.inner.names_roll();
        names += u32::from(at_names);
        page += u32::from(!at_names && program.inner.word(ROOM) == SUCCESS);
        // The page's colors are up after 257 retraces, 441 steps.
        if page == 900 || page == 901 {
            program.inner.button_of(Button::Left, page == 900);
        }
    }
    let asked = std::mem::take(&mut program.inner.sound.sent);
    assert!(program.over);
    assert_eq!(program.inner.word(ROOM), SUCCESS);
    assert!(names > 0, "no names");
    // The room's song goes first, and then the two of the end.
    assert!(
        asked.starts_with(&[Request::FadeOut(2000), Request::Stop]),
        "{asked:?}"
    );
    let plays: Vec<_> = asked
        .iter()
        .filter(|a| matches!(a, Request::Play { .. }))
        .collect();
    assert_eq!(
        plays,
        [&Request::Play { loops: 0 }, &Request::Play { loops: -1 }]
    );
    assert!(
        (900..3_000).contains(&page),
        "the click is not taken: {page}"
    );
    assert!(program.inner.unbuilt_calls().is_empty());
    assert!(!program.tick(), "the run goes on");
}

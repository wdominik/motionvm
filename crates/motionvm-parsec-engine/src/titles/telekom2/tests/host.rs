//! The game as a host has it: opened as any game is, and driven through the
//! engine's [`Runtime`] alone, from its title program on.

use std::path::Path;

use motionvm_parsec_testutil::digest::{Digest, Digests};
use motionvm_parsec_testutil::saves_dir;
use motionvm_playable::{Button, Key, KeyPress, LocationRequest};

use crate::titles::Start;
use crate::{Error, Game, Runtime};

/// The game with its saved games under `saves`, not yet started.
fn opened(saves: &Path) -> Option<Game> {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return None;
    };
    let mut game = Game::open(&dir).expect("the game");
    game.set_saves(saves).expect("a directory of its own");
    Some(game)
}

/// The same started past its title program with a new game.
fn begun(saves: &Path) -> Option<Game> {
    let mut game = opened(saves)?;
    game.skip_title(Start::New);
    game.start().expect("a start");
    Some(game)
}

/// What the hand does.
#[derive(Clone, Copy)]
enum Act {
    /// The left button pressed at a place, for half a second.
    Click(i32, i32),
    /// A key struck.
    Strike(Key),
}

fn strike(game: &mut Game, key: Key) {
    let text = match key {
        Key::Letter(c) => Some(char::from(c).to_ascii_lowercase()),
        _ => None,
    };
    let press = KeyPress {
        key,
        text,
        shift: false,
        ctrl: false,
        alt: false,
    };
    game.key_down(&press);
    game.key_up(&press);
}

/// Steps the game `steps` times, acts as `script` has it by the step, and
/// digests every picture that differs from the one before with its colors
/// and its step.
fn play(game: &mut Game, script: &[(u32, Act)], steps: u32) -> u64 {
    let mut digest = Digest::new();
    let mut last = Vec::new();
    let mut up = None;
    for step in 0..steps {
        if up == Some(step) {
            game.button(Button::Left, false);
        }
        for (_, act) in script.iter().filter(|(at, _)| *at == step) {
            match *act {
                Act::Click(x, y) => {
                    game.pointer(x, y);
                    game.button(Button::Left, true);
                    up = Some(step + 60);
                }
                Act::Strike(key) => strike(game, key),
            }
        }
        game.step().expect("a step");
        let frame = game.frame();
        let now = [&frame.pixels.pixels[..], &frame.palette.raw[..]].concat();
        if now != last {
            digest.number(u64::from(step)).bytes(&now);
            last = now;
        }
    }
    digest.value()
}

/// The title program's picture stands and waits for a click; one that comes
/// while it still fades in counts for nothing.
const PICTURE: (u32, Act) = (1_100, Act::Click(160, 20));
/// Steps until the menu that click brings stands.
const MENU: u32 = 1_500;

/// Every screen of the title program, reached by a click on its line of the
/// menu.
#[test]
fn the_title_program_is_what_it_was() {
    let digests = Digests::of(env!("CARGO_MANIFEST_DIR"), "telekom2-pictures");
    for (name, y, steps) in [
        ("title_names", 105, 4_800),
        ("title_story", 125, 4_800),
        ("title_figure", 145, 1_200),
        ("title_no_saved_game", 165, 600),
    ] {
        let saves = saves_dir(&format!("telekom2-{name}"));
        let Some(mut game) = opened(&saves) else {
            return;
        };
        game.start().expect("a start");
        let shown = play(
            &mut game,
            &[PICTURE, (MENU, Act::Click(160, y))],
            MENU + steps,
        );
        assert!(!game.finished());
        digests.check(name, shown);
        assert_eq!(game.diagnostics(), [], "{name}");
    }
}

/// A new game as a player begins one: the figure, a name, the options the
/// game opens with, and the first room. The short saved game it begins
/// from lies in the game's own directory. The escape key in the menu
/// ends the run.
#[test]
fn a_player_begins_a_game() {
    let saves = saves_dir("telekom2-new-game");
    let Some(mut game) = opened(&saves) else {
        return;
    };
    game.start().expect("a start");
    assert!(game.start().is_err(), "started twice");
    let script = [
        PICTURE,
        (MENU, Act::Click(160, 145)),
        (MENU + 600, Act::Click(250, 100)),
        (MENU + 700, Act::Strike(Key::Letter(b'A'))),
        (MENU + 720, Act::Strike(Key::Letter(b'N'))),
        (MENU + 740, Act::Strike(Key::Enter)),
    ];
    play(&mut game, &script, MENU + 1_000);
    let written = std::fs::read(saves.join("telekom2/TK2.SAV")).expect("the file");
    assert_eq!(written.len(), 0x16);
    assert_eq!(&written[2..5], b"an\0");
    assert_eq!(game.start_location(), Some(0));
    play(&mut game, &[(200, Act::Strike(Key::Escape))], 1_200);
    assert!(!game.finished());
    assert_eq!(game.diagnostics(), []);

    let saves = saves_dir("telekom2-quit");
    let mut game = opened(&saves).expect("the files are there");
    game.start().expect("a start");
    play(
        &mut game,
        &[PICTURE, (MENU, Act::Strike(Key::Escape))],
        MENU + 600,
    );
    assert!(game.finished(), "the menu is still up");
}

/// Every room a host asks for by its number, from the first step of the
/// game on: its entry's effect and what it shows for a while after.
#[test]
fn every_room_is_what_it_was() {
    let digests = Digests::of(env!("CARGO_MANIFEST_DIR"), "telekom2-pictures");
    let saves = saves_dir("telekom2-rooms");
    for room in (0..=16).chain(19..=30) {
        let Some(mut game) = begun(&saves) else {
            return;
        };
        game.request_location(LocationRequest::at(room))
            .expect("a room");
        assert_eq!(game.start_location(), Some(room));
        let shown = play(&mut game, &[], 900);
        assert!(!game.finished(), "room {room} ends the game");
        assert_eq!(game.diagnostics(), [], "room {room}");
        digests.check(&format!("room_{room:02}"), shown);
    }
}

/// A number that is no room's is ignored: past the table, a slot without a
/// routine, and the one that applies a saved game.
#[test]
fn a_jump_to_no_room_is_ignored() {
    let saves = saves_dir("telekom2-no-room");
    let Some(mut game) = begun(&saves) else {
        return;
    };
    for none in [-1, 17, 31, 34, 70_000] {
        game.request_location(LocationRequest::at(none))
            .expect("ignored");
        assert_eq!(game.start_location(), Some(0), "{none}");
    }
}

/// A jump out of the title program begins the game, and one in the middle
/// of it leaves the room the player is in, by the way in that is asked for.
#[test]
fn a_jump_leaves_the_title_and_a_room() {
    let saves = saves_dir("telekom2-jump");
    let Some(mut game) = opened(&saves) else {
        return;
    };
    game.start().expect("a start");
    play(&mut game, &[], 300);
    assert_eq!(game.start_location(), None, "the title program runs");
    let at = |location, entry| {
        let mut at = LocationRequest::at(location);
        at.entry = entry;
        at
    };
    game.request_location(at(5, None)).expect("a room");
    assert_eq!(game.start_location(), Some(5));
    play(&mut game, &[], 900);
    // The options are up as the next one comes.
    let before = play(&mut game, &[(0, Act::Strike(Key::Escape))], 300);
    assert_ne!(before, play(&mut game, &[], 1), "no options");
    game.request_location(at(12, Some(1))).expect("a room");
    play(&mut game, &[], 1_200);
    assert_eq!(game.start_location(), Some(12));
    assert!(!game.finished());
    assert_eq!(game.diagnostics(), []);
}

/// The rooms that lead back to where the player came from do so after a
/// jump as well: out of the locker into the room the jump was made in.
#[test]
fn a_jump_leaves_a_way_back() {
    let saves = saves_dir("telekom2-way-back");
    let Some(mut game) = begun(&saves) else {
        return;
    };
    // The first jump comes before any room is entered.
    for (room, from) in [(27, 0), (12, 12), (26, 12), (28, 12), (27, 12)] {
        game.request_location(LocationRequest::at(room))
            .expect("a room");
        play(&mut game, &[], 900);
        assert_eq!(game.start_location(), Some(room));
        if room == 27 {
            // `Zurück`, at the right end of the lowest row.
            play(&mut game, &[(0, Act::Click(203, 93))], 900);
            assert_eq!(game.start_location(), Some(from));
        }
    }
    assert_eq!(game.diagnostics(), []);
}

/// Where the program puts the pointer itself the host's follows, unless the
/// hand has moved on; and a place inside the install is no place for saved
/// games.
#[test]
fn the_host_s_pointer_follows_the_program_s() {
    let saves = saves_dir("telekom2-pointer");
    let Some(mut game) = begun(&saves) else {
        return;
    };
    game.request_location(LocationRequest::at(13))
        .expect("a room");
    // The receptionist asks, and the tabulator goes on to the next answer.
    play(&mut game, &[], 900);
    assert_eq!(game.take_pointer_request(), None);
    strike(&mut game, Key::Tab);
    play(&mut game, &[], 4);
    let asked = game.take_pointer_request().expect("no other answer");
    assert!((0..320).contains(&asked.x) && (128..200).contains(&asked.y));
    assert_eq!(game.take_pointer_request(), None, "asked for twice");
    strike(&mut game, Key::Tab);
    play(&mut game, &[], 4);
    game.pointer(10, 10);
    assert_eq!(game.take_pointer_request(), None, "the hand is elsewhere");
    let install = motionvm_parsec_testutil::gamedata_telekom2().expect("checked");
    assert!(matches!(
        game.set_saves(&install.join("saves")),
        Err(Error::SavesInsideGame)
    ));
}

/// A copy that lacks a file is told so by its name, before it is opened.
#[test]
fn a_missing_file_is_named() {
    let dir = saves_dir("telekom2-missing");
    let resource = dir.join("RESOURCE");
    std::fs::create_dir_all(&resource).expect("a directory");
    let names = [
        "ROOM00.DAT",
        "PANELS.DAT",
        "CMBMOU.DAT",
        "FIGUR0.DAT",
        "FIGUR1.DAT",
        "FIGUR2.DAT",
        "FIGUR3.DAT",
        "DIALOG.DAT",
        "TMENUE.DAT",
        "PMUSIC.DAT",
        "PSAMPL.DAT",
        "PSMDRV.DAT",
    ];
    for name in names {
        std::fs::write(resource.join(name), b"").expect("a file");
    }
    assert_eq!(crate::missing_data(&dir), []);
    for (name, told) in [("DIALOG.DAT", "DIALOG.DAT"), ("FIGUR2.DAT", "FIGUR%.DAT")] {
        std::fs::remove_file(resource.join(name)).expect("the file");
        let missing = crate::missing_data(&dir);
        assert!(missing.iter().any(|(what, _)| *what == told), "{missing:?}");
    }
}

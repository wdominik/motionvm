//! The saved game as a player has it, through the options, and where its
//! file cannot be written.

use std::path::{Path, PathBuf};

use motionvm_playable::{Button, Key};

use super::{first_turn, host_key};
use crate::error::Error;
use crate::titles::Start;
use crate::titles::parsec1993::program::Program;
use crate::titles::parsec1993::{Api, Far};
use crate::titles::telekom2::{logic, save};

/// A directory for the saved game of one test, gone with it.
pub(super) struct Saves(pub(super) PathBuf);

impl Saves {
    pub(super) fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("telekom2-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        Saves(dir)
    }

    pub(super) fn file(&self) -> PathBuf {
        self.0.join("TK2.SAV")
    }
}

impl Drop for Saves {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The rows of the options that save, load and quit, and the two answers
/// of a box.
const SAVE: i32 = 0x4B;
const LOAD: i32 = 0x59;
const QUIT: i32 = 0x67;
const YES: i32 = 60;
const NO: i32 = 76;

/// The program on the files of the game, its saved game in `saves`;
/// `None` without the files.
fn opened(saves: &Path) -> Option<Program> {
    let dir = motionvm_parsec_testutil::gamedata_telekom2()?;
    let mut program = crate::titles::telekom2::open(&dir).expect("the program");
    program.set_saves(saves).expect("a directory of its own");
    program.inner.silent = true;
    Some(program)
}

/// The program in the first turn of `room`, entered at `entry`.
fn in_room(program: &mut Program, room: u16, entry: u16) {
    program.past_options();
    program.inner.set_word(0x2F9A, room);
    program.inner.set_word(0x2F98, entry);
    assert!(first_turn(program), "the program ends ahead of the room");
    assert_eq!(program.inner.word(0x2F9C), room);
}

/// The items the original's run gave, and the one it took.
fn items(program: &mut Program) {
    for item in [2, 7, 9, 0x11, 0x14, 0x16, 0x18, 0x13, 5] {
        program.inner.inv_give(item);
    }
    program.inner.inv_take(0x11);
}

/// A press of the left button at a place, over within a few steps.
fn press(program: &mut Program, x: i32, y: i32) {
    program.inner.pointer_at_hand(x, y);
    for _ in 0..4 {
        program.tick();
    }
    program.inner.button_of(Button::Left, true);
    program.inner.button_of(Button::Left, false);
    for _ in 0..4 {
        program.tick();
    }
}

/// The options asked for with the escape key, and up.
fn options(program: &mut Program) {
    let mut steps = 0;
    while !program.inner.options_dissolved() {
        if !program.inner.options_up() && steps % 20 == 0 {
            host_key(program, Key::Escape, true);
            host_key(program, Key::Escape, false);
        }
        assert!(program.tick(), "the program ends ahead of its options");
        steps += 1;
        assert!(steps < 1_000, "no options come up");
    }
}

/// Saved and left through the options as a player does it, and gone on
/// with in another run: the room, the items and the picture are there. The
/// file is there as soon as the game is saved, whole, and the block it was
/// written from can still be loaded.
#[test]
fn a_player_saves_and_goes_on() {
    let saves = Saves::new("player");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    // There is no file yet.
    program.choose(Start::Continue);
    program.seed(1_000_000);
    in_room(&mut program, 12, 1);
    items(&mut program);
    let list: Vec<u8> = (0x33D0..0x33EB).map(|at| program.inner.byte(at)).collect();
    let place: Vec<u8> = (0x2248..0x225A).map(|at| program.inner.byte(at)).collect();
    options(&mut program);
    press(&mut program, 160, SAVE);
    press(&mut program, 160, YES);
    assert!(!program.inner.options_up(), "the options stay up");
    assert_eq!(program.inner.word(0x26FC), 0, "written again at the end");
    assert_eq!(program.inner.notice(), None);
    let at_once = std::fs::read(saves.file()).expect("not written at once");
    // Another run goes on from it while this one still plays.
    let mut other = opened(&saves.0).expect("the files are there");
    other.choose(Start::Continue);
    other.past_options();
    assert_eq!(other.inner.word(0x2F9A), 12);
    assert_eq!(other.inner.inv_has(0x13), 1);
    // What comes after the saving is gone once the game is loaded again.
    program.inner.inv_give(0x15);
    options(&mut program);
    press(&mut program, 160, LOAD);
    press(&mut program, 160, YES);
    let mut steps = 0;
    while program.inner.inv_has(0x15) == 1 || program.inner.word(0x2F9C) != 12 {
        assert!(program.tick(), "the program ends as it loads");
        steps += 1;
        assert!(steps < 1_000, "the game is not loaded");
    }
    program.inner.inv_give(0x15);
    // Left, and not saved again.
    options(&mut program);
    press(&mut program, 160, QUIT);
    press(&mut program, 160, YES);
    press(&mut program, 160, NO);
    let mut steps = 0;
    while program.tick() {
        steps += 1;
        assert!(steps < 1_000, "the program does not end");
    }
    // The program's own end has no text (`0x06E6`).
    assert_eq!(program.inner.stopped(), Some(""));
    let written = std::fs::read(saves.file()).expect("the file");
    assert_eq!(written, at_once, "written again");
    assert_eq!(written.len(), 0x4AE);
    let calls = program.inner.unbuilt_calls();
    assert!(calls.is_empty(), "{calls:?}");

    let mut program = opened(&saves.0).expect("the files are there");
    program.choose(Start::Continue);
    program.past_options();
    assert_eq!(program.inner.word(0x2F9A), 12);
    let again: Vec<u8> = (0x33D0..0x33EB).map(|at| program.inner.byte(at)).collect();
    assert_eq!(again, list, "other items");
    assert!(
        first_turn(&mut program),
        "the program ends ahead of the room"
    );
    let again: Vec<u8> = (0x2248..0x225A).map(|at| program.inner.byte(at)).collect();
    assert_eq!(again, place, "the figure stands elsewhere");
}

/// Without a file and with nobody to choose, the start stops with the
/// original's text; a directory inside the game's is refused, and a new
/// game leaves a saved one alone.
#[test]
fn the_saved_game_has_a_place_of_its_own() {
    let saves = Saves::new("none");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    // An install of the program's file alone, for a directory inside it.
    let install = Saves::new("install");
    let exe = motionvm_parsec_formats::find_ci(program.inner.root(), "XP01.EXE").expect("there");
    std::fs::copy(exe, install.0.join("XP01.EXE")).expect("a copy");
    let inside = install.0.join("RESOURCE/saves");
    let mut other = crate::titles::telekom2::open(&install.0).expect("the program");
    assert!(matches!(
        other.set_saves(&inside),
        Err(Error::SavesInsideGame)
    ));
    assert!(!inside.exists());
    program.boot();
    assert!(program.over, "it starts without a file");
    eprintln!("stopped: {:?}", program.inner.stopped());
    // A saved game, of which only that it is there counts here.
    let file = vec![0u8; 0x4AE];
    std::fs::write(saves.file(), &file).expect("the file");
    let mut program = opened(&saves.0).expect("the files are there");
    program.choose(Start::New);
    program.past_options();
    assert_eq!(program.inner.word(0x2F9A), 0, "not a new game");
    assert_eq!(std::fs::read(saves.file()).expect("the file"), file);
}

/// Where the file cannot be written the program stops with its own text.
#[test]
fn a_failed_write_is_told() {
    let saves = Saves::new("failed");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    program.choose(Start::New);
    in_room(&mut program, 0, 0);
    assert!(save::run(&mut program.inner, 0x033C));
    std::fs::create_dir(saves.file()).expect("a directory in the file's place");
    assert!(save::run(&mut program.inner, 0x01CA));
    let said = program.inner.stopped().expect("a text").to_owned();
    eprintln!("stopped: {said}");
    assert!(said.contains("\"TK2.SAV\" nicht anlegen"), "{said}");
}

/// Where the game cannot be written as it is saved, it goes on, says so,
/// and can be loaded all the same; the random numbers are not disturbed.
#[test]
fn a_game_goes_on_that_cannot_be_written() {
    let saves = Saves::new("goes-on");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    program.choose(Start::New);
    program.seed(1_000_000);
    in_room(&mut program, 12, 1);
    std::fs::create_dir(saves.file()).expect("a directory in the file's place");
    let numbers = Far {
        off: 0xC,
        seg: 0x1842,
    };
    let block = |program: &mut Program| -> Vec<u8> {
        (0x342A..0x342A + 0x4AE)
            .map(|at| program.inner.byte(at))
            .collect()
    };
    for blocked in [true, false] {
        if !blocked {
            std::fs::remove_dir(saves.file()).expect("the directory gone");
        }
        let before = program.inner.far_word(numbers);
        assert!(save::run(&mut program.inner, 0x033C));
        let taken = block(&mut program);
        program.inner.save_now();
        assert_eq!(block(&mut program), taken, "the block is scrambled");
        assert_eq!(program.inner.far_word(numbers), before, "drawn from");
        assert_eq!(program.inner.stopped(), None);
        let said = program.inner.notice().unwrap_or_default().to_owned();
        assert_eq!(
            said.contains("\"TK2.SAV\" nicht anlegen"),
            blocked,
            "{said}"
        );
        assert_eq!(program.inner.word(0x26FC), u16::from(blocked));
        assert!(program.tick(), "the game does not go on");
    }
    assert_eq!(std::fs::read(saves.file()).expect("the file").len(), 0x4AE);
}

/// A saved game that does not hold is told of, and a new game begins as if
/// none had been there, down to the random numbers; the file stays.
#[test]
fn a_saved_game_that_does_not_hold_begins_anew() {
    let saves = Saves::new("damaged");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    program.choose(Start::New);
    program.seed(1_000_000);
    in_room(&mut program, 12, 1);
    items(&mut program);
    program.inner.save_now();
    let good = std::fs::read(saves.file()).expect("the file");
    let begun = |how: Start| {
        let mut program = opened(&saves.0).expect("the files are there");
        program.choose(how);
        program.boot();
        assert!(!program.over, "the program ends");
        let said = program.inner.notice().map(str::to_owned);
        let state: Vec<u8> = (0x2F98..0x3400).map(|at| program.inner.byte(at)).collect();
        let numbers = Far {
            off: 0xC,
            seg: 0x1842,
        };
        let numbers = [numbers, numbers.at(2)].map(|at| program.inner.far_word(at));
        (said, state, numbers)
    };
    let (said, state, numbers) = begun(Start::New);
    assert_eq!(said, None);
    let mut flipped = good.clone();
    flipped[0x100] ^= 0x40;
    for bad in [flipped, good[..0x200].to_vec(), Vec::new()] {
        std::fs::write(saves.file(), &bad).expect("the file");
        let (said, again, drawn) = begun(Start::Continue);
        let said = said.expect("nothing is said");
        assert!(said.contains("ungültige Daten"), "{said}");
        assert!(again == state, "something of the damaged game is left");
        assert_eq!(drawn, numbers, "drawn from");
        assert_eq!(std::fs::read(saves.file()).expect("the file"), bad);
    }
    std::fs::write(saves.file(), &good).expect("the file");
    let (said, again, _) = begun(Start::Continue);
    assert_eq!(said, None);
    assert!(again != state, "the saved game is not read");
}

/// The clock on the wall of room 15 shows the host's time of day.
#[test]
fn the_clock_on_the_wall_is_the_host_s() {
    use crate::titles::Runtime as _;
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    for (hour, minute) in [(0u64, 0u64), (9, 7), (12, 0), (23, 59)] {
        let mut game = crate::titles::telekom2::Telekommando2::open(&dir).expect("the game");
        game.seed(123_456_789);
        // Half a minute in, away from the edge a tick can fall short of.
        game.time_of_day(((hour * 60 + minute) * 60 + 30) * 1_000_000_000);
        let out = game.game.inner.frame_ptr(8);
        game.game.inner.dos_time(out);
        let told = game.game.inner.far_word(out);
        assert_eq!(u64::from(told >> 8), hour);
        assert_eq!(u64::from(told & 0xFF), minute);
    }
}

/// The BIOS's count goes on with the timer, 65 536 cycles of the chip
/// each, starts over at midnight, and is the time the program is told.
#[test]
fn the_clock_goes_on_through_the_day() {
    let saves = Saves::new("clock");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let count = |program: &mut Program| {
        let [low, high] = [0x46C, 0x46E].map(|off| program.inner.far_word(Far { off, seg: 0 }));
        (u32::from(high) << 16) | u32::from(low)
    };
    program.seed(0x1800B0 + 0x1_0000);
    assert_eq!(count(&mut program), 0x1_0000);
    let out = program.inner.frame_ptr(8);
    program.inner.dos_time(out);
    // 65,536 counts are 3,599.59 seconds.
    assert_eq!(program.inner.far_word(out), 59);
    assert_eq!(program.inner.far_word(out.at(2)), 0x3B3B);
    program.seed(0x1800AF);
    program.inner.dos_time(out);
    assert_eq!(program.inner.far_word(out), 0x173B);
    for _ in 0..7 {
        program.inner.interrupt();
    }
    assert_eq!(count(&mut program), 0, "7 of 9,942 cycles are one count");
    for _ in 0..60 {
        program.inner.interrupt();
    }
    assert_eq!(count(&mut program), 9, "67 are ten, midnight the first");
}

/// The routine room 12 gives the figure is still its routine in another
/// room, and after a game of the original's, where its segment is the one
/// it was loaded at: code 4 clears `[2202h]` as it does in room 12.
#[test]
fn the_figure_keeps_its_routine() {
    let saves = Saves::new("routine");
    let Some(mut program) = opened(&saves.0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    program.choose(Start::New);
    in_room(&mut program, 0, 0);
    let result = logic::RESULT;
    for seg in [0x0CE3, 0x1CE3, 0x0CE3 + 0x0813] {
        program.inner.set_word(result, 23);
        program.inner.set_word(0x3136, 0);
        program.inner.object_call(Far { off: 3, seg }, 4);
        assert_eq!(program.inner.word(result), 0, "segment {seg:04X}h");
        assert_eq!(program.inner.word(0x3136), 2);
    }
    let calls = program.inner.unbuilt_calls();
    assert!(calls.iter().all(|c| c.0 != "object_call"), "{calls:?}");
}

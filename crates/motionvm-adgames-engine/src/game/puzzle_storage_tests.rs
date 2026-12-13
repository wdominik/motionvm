//! Source 0x11332..0x113B4: OLD.PUZ selection at the parent launcher boundary.

use super::*;
use crate::audio::Mixer;
use crate::children::puzzle::{PuzzlePhase, PuzzleState};
use crate::data::GameData;
use crate::data::le::load_le;
use crate::game::Phase;
use crate::save_storage::{MemoryStorage, SaveStorage};
use crate::timing::PIT_INPUT_HZ;
use motionvm_adgames_testutil::game_data;
use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const FRAME_UNITS: u64 = PIT_INPUT_HZ * 800 * 449;

fn fixture() -> Option<Game> {
    let data = GameData::load(&game_data()?).unwrap();
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 5, true).unwrap();
    game.boot.phase = Phase::Play;
    game.flags[2..10].fill(0);
    game.flags[0x10] = 2;
    // Seed 1 chooses the shipped board 3 when opening OLD.PUZ fails. It therefore
    // distinguishes the missing-file branch from the shipping saved board0.
    game.set_bios_ticks(1);
    Some(game)
}

fn launch(game: &mut Game) {
    game.start_child(ChildLaunch::Puzzle, ChildReturn::EntrancePuzzle)
        .unwrap();
    for _ in 0..64 {
        game.retrace().unwrap();
    }
    assert_eq!(game.active_child(), Some(ChildLaunch::Puzzle));
}

fn state(game: &Game) -> PuzzleState {
    let Some(Session::Puzzle(child)) = game.child.call.as_ref().unwrap().session.as_ref() else {
        panic!("expected active PUZZLE");
    };
    child.state()
}

fn frame(game: &mut Game) {
    game.advance_hardware(FRAME_UNITS, |_, _| {}).unwrap();
}

fn random_board() -> Option<Vec<u8>> {
    let exe = load_le(&game_data()?.join("SUB2/PUZZLE.EXE")).unwrap();
    Some(exe.va_slice(0x20010 + 3 * 16, 16).unwrap().to_vec())
}

struct ResourceCopy(PathBuf);

impl ResourceCopy {
    fn without_old_board() -> Option<Self> {
        let data = game_data()?;
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "adgames-puzzle-storage-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        std::fs::create_dir(directory.join("SUB2")).unwrap();
        for name in ["PUZZLE.EXE", "PUZZLE.BMS", "BITMAPS.RSC", "VGA.PAL"] {
            std::fs::copy(
                data.join("SUB2").join(name),
                directory.join("SUB2").join(name),
            )
            .unwrap();
        }
        Some(Self(directory))
    }
}

impl Drop for ResourceCopy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn fresh_puzzle_launch_reads_shipping_old_board_without_seeding_writable_storage() {
    let Some(root) = game_data() else { return };
    let original = std::fs::read(root.join("SUB2/OLD.PUZ")).unwrap();
    let Some(random_board) = random_board() else {
        return;
    };
    assert_ne!(original, random_board);
    let Some(mut game) = fixture() else { return };
    launch(&mut game);
    assert_eq!(state(&game).board.as_slice(), original);
    assert_eq!(state(&game).selected_level, 0);
    assert_eq!(
        game.persistence.storage.read("OLD.PUZ").unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
    assert!(game.take_save_errors().is_empty());
    assert_eq!(std::fs::read(root.join("SUB2/OLD.PUZ")).unwrap(), original);
}

#[test]
fn writable_puzzle_board_has_priority_including_empty_short_and_overlong_reads() {
    let Some(root) = game_data() else { return };
    let mut moved = std::fs::read(root.join("SUB2/OLD.PUZ")).unwrap();
    moved.swap(1, 5);
    let mut overlong = moved.clone();
    overlong.extend_from_slice(&[255, 254]);
    for bytes in [vec![], vec![15, 3, 2], moved, overlong] {
        let mut expected = [0; 16];
        let count = bytes.len().min(16);
        expected[..count].copy_from_slice(&bytes[..count]);
        let Some(mut game) = fixture() else { return };
        let mut storage = MemoryStorage::default();
        storage.files.insert("OLD.PUZ".to_owned(), bytes.clone());
        game.set_save_storage(Box::new(storage));
        launch(&mut game);
        assert_eq!(state(&game).board, expected);
        assert_eq!(state(&game).selected_level, 0);
        assert_eq!(game.persistence.storage.read("OLD.PUZ").unwrap(), bytes);
        assert!(game.take_save_errors().is_empty());
    }
}

#[test]
fn unsupported_saved_tile_error_is_not_replaced_with_a_shipping_or_random_board() {
    let Some(mut game) = fixture() else { return };
    game.persistence.storage.write("OLD.PUZ", &[255]).unwrap();
    game.start_child(ChildLaunch::Puzzle, ChildReturn::EntrancePuzzle)
        .unwrap();
    for _ in 0..63 {
        game.retrace().unwrap();
    }
    let error = game.retrace().unwrap_err();
    assert!(error.to_string().contains("unloaded original sprite"));
    assert_eq!(game.active_child(), None);
    assert_eq!(game.last_child_result(), None);
    assert_eq!(game.persistence.storage.read("OLD.PUZ").unwrap(), [255]);
    assert!(game.take_save_errors().is_empty());
}

#[test]
fn genuinely_absent_old_board_keeps_original_random_initialization_without_error() {
    let Some(resources) = ResourceCopy::without_old_board() else {
        return;
    };
    let Some(mut game) = fixture() else { return };
    game.data.root.clone_from(&resources.0);
    launch(&mut game);
    assert_eq!(state(&game).selected_level, 3);
    let Some(random_board) = random_board() else {
        return;
    };
    assert_eq!(state(&game).board.as_slice(), random_board);
    assert!(game.take_save_errors().is_empty());
}

struct DeniedStorage;

impl SaveStorage for DeniedStorage {
    fn read(&mut self, _: &str) -> io::Result<Vec<u8>> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "blocked test read",
        ))
    }

    fn write(&mut self, _: &str, _: &[u8]) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "blocked test write",
        ))
    }
}

#[test]
fn writable_read_error_is_not_hidden_by_shipping_default_and_keeps_its_diagnostic() {
    let Some(mut game) = fixture() else { return };
    game.set_save_storage(Box::new(DeniedStorage));
    launch(&mut game);
    assert_eq!(state(&game).selected_level, 3);
    let Some(random_board) = random_board() else {
        return;
    };
    assert_eq!(state(&game).board.as_slice(), random_board);
    assert_eq!(game.take_save_errors(), ["read OLD.PUZ: blocked test read"]);
}

#[test]
fn original_resource_read_error_is_reported_and_retains_open_failure_behavior() {
    let Some(resources) = ResourceCopy::without_old_board() else {
        return;
    };
    // A directory at the expected filename deterministically fails fs::read;
    // permissions alone would depend on the test account's privileges.
    std::fs::create_dir(resources.0.join("SUB2/OLD.PUZ")).unwrap();
    let Some(mut game) = fixture() else { return };
    game.data.root.clone_from(&resources.0);
    launch(&mut game);
    let Some(random_board) = random_board() else {
        return;
    };
    assert_eq!(state(&game).board.as_slice(), random_board);
    let errors = game.take_save_errors();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("read original SUB2/OLD.PUZ: "));
}

type Files = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

struct SharedStorage(Files);

impl SaveStorage for SharedStorage {
    fn read(&mut self, name: &str) -> io::Result<Vec<u8>> {
        self.0
            .lock()
            .unwrap()
            .get(name)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, name.to_owned()))
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.0
            .lock()
            .unwrap()
            .insert(name.to_owned(), bytes.to_vec());
        Ok(())
    }
}

#[test]
fn fresh_board_cancellation_persists_the_real_move_and_next_launch_resumes_it() {
    let Some(root) = game_data() else { return };
    let original = std::fs::read(root.join("SUB2/OLD.PUZ")).unwrap();
    let files = Files::default();
    let Some(mut game) = fixture() else { return };
    game.set_save_storage(Box::new(SharedStorage(Arc::clone(&files))));
    launch(&mut game);
    for _ in 0..70 {
        frame(&mut game);
    }
    assert_eq!(state(&game).phase, PuzzlePhase::Running);
    assert_eq!(state(&game).board.as_slice(), original);
    game.input.mouse_x = 98;
    game.input.mouse_y = 39; // Cell1 is adjacent to the shipping blank at cell5.
    game.input.set_mouse_button(1, true);
    frame(&mut game);
    game.input.set_mouse_button(1, false);
    for _ in 0..9 {
        frame(&mut game);
    }
    let mut expected = original.clone();
    expected.swap(1, 5);
    assert_eq!(state(&game).board.as_slice(), expected);
    game.set_child_key(ChildKey::Escape, true);
    game.set_child_key(ChildKey::Escape, false);
    frame(&mut game);
    assert_eq!(state(&game).phase, PuzzlePhase::FadeOut(2));
    assert_eq!(files.lock().unwrap().get("OLD.PUZ"), Some(&expected));
    assert_eq!(std::fs::read(root.join("SUB2/OLD.PUZ")).unwrap(), original);

    let Some(mut resumed) = fixture() else { return };
    resumed.set_save_storage(Box::new(SharedStorage(files)));
    launch(&mut resumed);
    assert_eq!(state(&resumed).board.as_slice(), expected);
    assert!(resumed.take_save_errors().is_empty());
}

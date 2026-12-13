//! Where the test suites find Crazy Circus's files, and the digests they hold
//! its music to.
//!
//! No game data ships with this repository and none can, so every test that
//! needs the program or one of its archives has to be told where a copy of the
//! CD is. One lookup, here, rather than a copy in each suite: copies drift,
//! and a copy that reaches one directory too few answers "no data" on a
//! machine that has it — which reads exactly like a clean skip.
//!
//! These environment variables are read:
//!
//! - `MOTIONVM_GAMEDATA_CRAZY` — the CD's `CRAZY-CD` folder, the one with
//!   `CRAZY.EXE` and the resource archives, named for the game's slug. It
//!   falls back to `../games/CRAZY-CD` beside the workspace, which is where a
//!   checkout next to a copied CD finds it. A machine without the game skips,
//!   it does not fail.
//! - `MOTIONVM_SAVES` — the directory the games' own save directories are
//!   under: the `saves/` the program writes, not `saves/crazy/`, because
//!   that is what the front door is pointed at and it puts the game's slug on
//!   itself. There is no fallback. The saves must come from playing the game.
//! - `MOTIONVM_NO_GAMEDATA` — set to anything non-empty, every lookup here
//!   answers `None` before any of the others is consulted, so the suite runs
//!   the way CI runs it. `just check-nodata`.

use std::path::PathBuf;

pub mod digest;

/// The CD's `CRAZY-CD` folder, or `None` when there is none to test.
///
/// **Panics when `MOTIONVM_GAMEDATA_CRAZY` names a directory without the
/// game.** Answering `None` there would let a mistyped path read as "this
/// machine has no game data": a run that skips everything is
/// indistinguishable from a run that passes everything. An empty value counts
/// as no variable, which is how a recipe forwards "nothing to pass on".
pub fn game_data() -> Option<PathBuf> {
    if no_gamedata() {
        return None;
    }
    let holds = |dir: &PathBuf| dir.join("CRAZY.EXE").is_file();
    match std::env::var("MOTIONVM_GAMEDATA_CRAZY")
        .ok()
        .filter(|s| !s.is_empty())
    {
        Some(set) => {
            let dir = PathBuf::from(set);
            assert!(
                holds(&dir),
                "MOTIONVM_GAMEDATA_CRAZY is set to {} but there is no CRAZY.EXE in it. \
                 Point it at the CD's CRAZY-CD folder, or unset it to let the tests \
                 skip themselves.",
                dir.display(),
            );
            Some(dir)
        }
        None => {
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../games/CRAZY-CD");
            holds(&dir).then_some(dir)
        }
    }
}

/// The program itself, with the same rules as [`game_data`].
pub fn executable() -> Option<PathBuf> {
    Some(game_data()?.join("CRAZY.EXE"))
}

/// The game's own save directory under `MOTIONVM_SAVES` — `crazy/` below
/// the directory named — if one was named.
///
/// Unlike [`game_data`] this has no fallback and does not panic on a wrong
/// path: a savegame is made by playing the game to a particular place, so
/// there is no directory a checkout could be expected to have.
/// `MOTIONVM_NO_GAMEDATA` answers `None` here too.
pub fn saves() -> Option<PathBuf> {
    if no_gamedata() {
        return None;
    }
    let set = std::env::var("MOTIONVM_SAVES")
        .ok()
        .filter(|s| !s.is_empty())?;
    Some(PathBuf::from(set).join("crazy"))
}

/// Whether `MOTIONVM_NO_GAMEDATA` asks for a run with no game data at all.
pub fn no_gamedata() -> bool {
    std::env::var_os("MOTIONVM_NO_GAMEDATA").is_some_and(|v| !v.is_empty())
}

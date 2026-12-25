//! Which PARSEC game a directory holds, of those this engine plays.
//!
//! Identification is by the file the original opens, not by a version
//! string: the games ship packed `XP0n.EXE` binaries and a `RESOURCE/`
//! folder, and each one's room container — `RESOURCE/DSROOM.DAT` for
//! *Dunkle Schatten*, `RESOURCE/CZROOM.DAT` for *Captain Zins*,
//! `RESOURCE/BFROOM.DAT` for *Bi-Fi 2* — is what
//! tells a copy of it from any other directory. *Das Telekommando kehrt
//! zurück* (1993) keeps a file per room instead ([`room_files_1993`]), and
//! the first of them, `RESOURCE/ROOM00.DAT`, tells it. `XP01.EXE` alone
//! does not: every one of them ships one, so it is a name, not a signature.
//!
//! A flattened copy that put the DAT files next to the EXEs still matches:
//! [`resource_dir`] looks in `RESOURCE/` when it exists and in `dir` itself
//! otherwise.

use crate::find_ci;
use std::path::{Path, PathBuf};

/// A PARSEC game this engine plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Title {
    /// *Dunkle Schatten* (1994). `DSROOM.DAT` contains the room resources,
    /// including the RDV playfields.
    DunkleSchatten,
    /// *Captain Zins* (1994). `CZROOM.DAT` contains the room resources, in
    /// the same container as *Dunkle Schatten*'s.
    CaptainZins,
    /// *Bi-Fi 2 - Action in Hollywood* (1994). `BFROOM.DAT` contains the
    /// room resources, in the same container.
    BiFi2,
    /// *Das Telekommando kehrt zurück* (1993). A file per room,
    /// `ROOM00.DAT` and on.
    Telekommando2,
}

impl Title {
    /// Every game, in the order [`identify`] looks for their room containers.
    pub const ALL: [Title; 4] = [
        Self::DunkleSchatten,
        Self::CaptainZins,
        Self::BiFi2,
        Self::Telekommando2,
    ];

    /// The key the game's files are found under, never a word in a
    /// sentence: the folder its install is usually unpacked into, in lower
    /// case. It names the game's save directory (`saves/<slug>/`), its
    /// test data's environment variable (`MOTIONVM_GAMEDATA_<SLUG>`) and
    /// its place in logs and `--help`. The namespace is shared with every
    /// game's slug in the workspace.
    pub fn slug(self) -> &'static str {
        match self {
            Self::DunkleSchatten => "ds1",
            Self::CaptainZins => "capzins",
            Self::BiFi2 => "bifi2",
            Self::Telekommando2 => "telekom2",
        }
    }

    /// The original German title, as the box and the BAT file spell it —
    /// for *Bi-Fi 2*, as its own `LIESMICH.DOK` and `BIFI.DOK` do.
    pub fn name(self) -> &'static str {
        match self {
            Self::DunkleSchatten => "Dunkle Schatten",
            Self::CaptainZins => "Captain Zins",
            Self::BiFi2 => "Bi-Fi 2 - Action in Hollywood",
            Self::Telekommando2 => "Das Telekommando kehrt zurück",
        }
    }

    /// The title without a subtitle — what prose calls it.
    pub fn short(self) -> &'static str {
        match self {
            Self::BiFi2 => "Bi-Fi 2",
            _ => self.name(),
        }
    }

    /// The room container the game ships, in `RESOURCE/`, or its first room
    /// file: the file that identifies a copy.
    pub fn room_file(self) -> &'static str {
        match self {
            Self::DunkleSchatten => "DSROOM.DAT",
            Self::CaptainZins => "CZROOM.DAT",
            Self::BiFi2 => "BFROOM.DAT",
            Self::Telekommando2 => "ROOM00.DAT",
        }
    }

    /// The file that identifies a copy, the way a player is told where to
    /// find it: see [`Title::room_file`].
    pub fn needs(self) -> &'static str {
        match self {
            Self::DunkleSchatten => "RESOURCE/DSROOM.DAT beside XP01.EXE",
            Self::CaptainZins => "RESOURCE/CZROOM.DAT beside XP01.EXE",
            Self::BiFi2 => "RESOURCE/BFROOM.DAT beside XP01.EXE",
            Self::Telekommando2 => "RESOURCE/ROOM00.DAT beside XP01.EXE",
        }
    }

    /// Whether the rooms are files of their own ([`room_files_1993`])
    /// rather than slots of one container.
    pub fn has_room_files(self) -> bool {
        self == Self::Telekommando2
    }
}

/// The `RESOURCE/` subdirectory when present, otherwise `dir` itself.
pub fn resource_dir(dir: &Path) -> PathBuf {
    find_ci_dir(dir, "RESOURCE").unwrap_or_else(|| dir.to_path_buf())
}

/// [`find_ci`] for a directory: the exact name when it is one, otherwise
/// the first differently-cased spelling in byte order.
fn find_ci_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.is_dir() {
        return Some(exact);
    }
    let names = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_owned));
    crate::first_ci(names, name).map(|n| dir.join(n))
}

/// Which game `dir` holds, or `None` when it holds none: the first of
/// [`Title::ALL`] whose [`Title::room_file`] is there.
pub fn identify(dir: &Path) -> Option<Title> {
    let res = resource_dir(dir);
    Title::ALL
        .into_iter()
        .find(|t| find_ci(&res, t.room_file()).is_some())
}

/// The room files of a directory of the 1993 program, by room number:
/// every `ROOMnn.DAT` there is, in order. Empty for any other directory.
///
/// The room loader of *Das Telekommando kehrt zurück* (`0251h:000Eh` in
/// its `XP01.EXE`) takes the name `RESOURCE\ROOM%%.DAT` (`DS:1261h`,
/// `0x2541`) and writes the room number over the two `%` as two decimal
/// digits (`0x2562`–`0x259A`); [`crate::RoomFile::from_1993_file`] reads
/// what it loads.
pub fn room_files_1993(dir: &Path) -> Vec<(u8, PathBuf)> {
    let res = resource_dir(dir);
    (0..100u8)
        .filter_map(|n| Some((n, find_ci(&res, &format!("ROOM{n:02}.DAT"))?)))
        .collect()
}

/// A file from `dir` or its `RESOURCE/` folder, whatever case it is spelled
/// in. Looks in `RESOURCE/` first, then `dir`.
pub fn game_file(dir: &Path, name: &str) -> Option<PathBuf> {
    find_ci(&resource_dir(dir), name).or_else(|| find_ci(dir, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch directory holding empty files of these names.
    fn holding(name: &str, files: &[&str]) -> PathBuf {
        let dir = motionvm_parsec_testutil::saves_dir(&format!("ds1-detect-{name}"));
        for f in files {
            std::fs::write(dir.join(f), b"").expect("a scratch file");
        }
        dir
    }

    #[test]
    fn the_room_container_is_the_game() {
        let dir = holding("one", &["DSROOM.DAT"]);
        assert_eq!(identify(&dir), Some(Title::DunkleSchatten));
        let dir = holding("second", &["CZROOM.DAT"]);
        assert_eq!(identify(&dir), Some(Title::CaptainZins));
        let dir = holding("third", &["BFROOM.DAT"]);
        assert_eq!(identify(&dir), Some(Title::BiFi2));
        let dir = holding("fourth", &["ROOM00.DAT"]);
        assert_eq!(identify(&dir), Some(Title::Telekommando2));
        let dir = holding("none", &["PANELS.DAT"]);
        assert_eq!(identify(&dir), None);
    }

    /// Room files are found by number, and the first of them is the game.
    #[test]
    fn room_files_are_found_by_number() {
        let dir = holding(
            "files",
            &["ROOM00.DAT", "room07.dat", "ROOM7.DAT", "ROOMS.DAT"],
        );
        let found: Vec<u8> = room_files_1993(&dir).into_iter().map(|(n, _)| n).collect();
        assert_eq!(found, [0, 7]);
        assert_eq!(identify(&dir), Some(Title::Telekommando2));
        let dir = holding("later-files", &["ROOM07.DAT"]);
        assert_eq!(identify(&dir), None);
        let dir = holding("container", &["DSROOM.DAT"]);
        assert!(room_files_1993(&dir).is_empty());
    }
}

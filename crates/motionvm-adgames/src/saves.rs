//! The game's save files in a directory of the window's choosing.

use std::io;
use std::path::{Component, Path, PathBuf};

use motionvm_adgames_engine::save_storage::SaveStorage;

/// Save slots, their labels and the puzzle files, each under the name the
/// game gives it, in one directory.
#[derive(Debug)]
pub(crate) struct Directory {
    path: PathBuf,
}

impl Directory {
    /// Saves in `path`, which is made when the first file is written.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Where the file the game calls `name` lives. The game names its files
    /// in lower case; the names are kept upper case, as DOS shows them.
    fn file(&self, name: &str) -> io::Result<PathBuf> {
        let mut parts = Path::new(name).components();
        if !matches!(parts.next(), Some(Component::Normal(_))) || parts.next().is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{name:?} is not a file name"),
            ));
        }
        Ok(self.path.join(name.to_ascii_uppercase()))
    }
}

impl SaveStorage for Directory {
    fn read(&mut self, name: &str) -> io::Result<Vec<u8>> {
        std::fs::read(self.file(name)?)
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let file = self.file(name)?;
        std::fs::create_dir_all(&self.path)?;
        std::fs::write(file, bytes)
    }
}

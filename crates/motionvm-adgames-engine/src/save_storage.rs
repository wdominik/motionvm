//! Storage boundary for slot files and their separate 110-byte index.
//! The engine selects names from the executable; the embedding application
//! selects the storage location and handles filesystem diagnostics.

use std::collections::BTreeMap;
use std::io;

/// Storage for save slots, labels, and puzzle files, which the front door
/// supplies.
pub trait SaveStorage: Send {
    /// Read a complete named file; preserve I/O errors for the engine caller.
    fn read(&mut self, name: &str) -> io::Result<Vec<u8>>;
    /// Write the supplied bytes under the engine-selected filename.
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()>;
}

/// A deterministic default for engine tests and front doors without disk
/// storage.
#[derive(Default)]
pub(crate) struct MemoryStorage {
    pub(crate) files: BTreeMap<String, Vec<u8>>,
}

impl SaveStorage for MemoryStorage {
    fn read(&mut self, name: &str) -> io::Result<Vec<u8>> {
        self.files
            .get(name)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, name.to_owned()))
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.files.insert(name.to_owned(), bytes.to_vec());
        Ok(())
    }
}

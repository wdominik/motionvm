//! The files the program loads whole into a block.

use std::path::{Path, PathBuf};

use motionvm_parsec_formats::{find_ci, lz, p2l};

use super::{Adventure, helpers, paths};
use crate::error::{Error, Result};
use crate::titles::parsec1993::{Api, Far};

/// The descriptor's fields: the file's length, the block's size and the
/// far pointer to the block. The path stands at its start.
const LENGTH: u16 = 0x51;
const SIZE: u16 = 0x55;
const BLOCK: u16 = 0x59;
/// The four bytes a packed file begins with, `DS:02AEh` (`0x173C`).
const PACKED: &[u8; 4] = b"RIB\0";
/// `DS:10EDh`: the text handed to the stop where the file's length is not
/// found (`0x16BC`).
const NOT_FOUND: u16 = 0x10ED;
/// `DS:0FE1h`: the text for a file longer than the block its caller
/// brought (`0x17C1`).
const TOO_LONG: u16 = 0x0FE1;
/// `DS:11D4h`: the text for an archive that is not there, is empty or has
/// no end to its table (`0x1ECD`, `0x1FCF`).
const NO_ARCHIVE: u16 = 0x11D4;
/// `DS:11ADh`: the text for an archive that is packed whole (`0x1F74`).
const NOT_ARCHIVE: u16 = 0x11AD;
/// `DS:11F3h`: the text for an entry the archive does not have (`0x21FD`).
const NO_ENTRY: u16 = 0x11F3;
/// `DS:1062h`: the text for a file that ends too soon (`0x20D8`).
const NOT_READ: u16 = 0x1062;
/// The archive's record: the count of its entries, the file's path and
/// the far pointers to the tables of where an entry begins, how many
/// bytes it has there and how many unpacked, which follow at `+60h`.
const COUNT: u16 = 2;
const PATH: u16 = 4;
const PLACES: u16 = 0x54;
const SIZES: u16 = 0x58;
const WHOLES: u16 = 0x5C;
const TABLES: u16 = 0x60;
/// `DS:108Bh`: the text for a file that cannot be created (`0x1BD5`).
const NOT_CREATED: u16 = 0x108B;
/// The handle DOS gives the first file a program opens.
const HANDLE: u16 = 5;
/// DOS's errors as the library answers them, negated (`0x18217`): a file
/// that is not there, a directory that is not there, a file that may not
/// be written and a handle that names none.
pub(super) const FILE_NOT_FOUND: u16 = 0xFFFE;
const PATH_NOT_FOUND: u16 = 0xFFFD;
const ACCESS_DENIED: u16 = 0xFFFB;
const NO_HANDLE: u16 = 0xFFFA;
/// `DS:0EC3h`: the text for a block the heap does not have (`0x1CF9`).
const NO_MEMORY: u16 = 0x0EC3;

/// The file a DOS path names under `root`, whatever the case of its
/// parts on this file system.
fn resolve(root: &Path, path: &str) -> Option<PathBuf> {
    let (directories, file) = path.rsplit_once('\\').unwrap_or(("", path));
    let mut at = root.to_path_buf();
    for part in directories.split('\\').filter(|p| !p.is_empty()) {
        let mut names: Vec<_> = std::fs::read_dir(&at)
            .ok()?
            .filter_map(|e| e.ok().map(|e| e.file_name()))
            .filter(|n| n.to_string_lossy().eq_ignore_ascii_case(part))
            .collect();
        names.sort();
        at = at.join(names.first()?);
    }
    find_ci(&at, file)
}

impl Adventure {
    /// The string at `text`, as a path's bytes are: one character a byte.
    fn path_at(&mut self, mut text: Far) -> String {
        let mut path = String::new();
        loop {
            let b = self.far_byte(text);
            if b == 0 || path.len() > 0x50 {
                return path;
            }
            path.push(char::from(b));
            text = text.at(1);
        }
    }

    /// `187Ah:0790h(size)` (`0x18F30`–`0x18F6D`): a block of `size` bytes,
    /// null for a size of 0 and where the heap has none. The original
    /// fills the block with the word at `187Ah:0034h`, which the image
    /// has as 0, short of its last three words (`0x18F49`–`0x18F5D`);
    /// here the block is filled whole.
    pub(super) fn allocate(&mut self, size: u16) -> Far {
        if size == 0 {
            return Far::NULL;
        }
        let [fill, _] = self
            .image
            .word(self.build.heap_fill)
            .unwrap_or(0)
            .to_le_bytes();
        self.heap.allocate(u32::from(size), fill)
    }

    /// `00B2h:11BCh(size)` (`0x1CDC`–`0x1D0A`): a cleared block of the
    /// heap, or the stop where the heap answers null.
    pub(super) fn allocate_cleared(&mut self, size: u32) -> Far {
        let block = self.heap.allocate(size, 0);
        if block == Far::NULL {
            let text = self.ds(NO_MEMORY);
            self.stop(text, None);
        }
        block
    }

    /// `00B2h:0B6Dh(descriptor)` (`0x168D`–`0x1829`): brings the file the
    /// descriptor names into memory.
    ///
    /// The file's length goes to the descriptor's `+51h`. A file of more
    /// than eight bytes that begins with `RIB\0` is packed: the double
    /// word after the four bytes is the length the descriptor gets, and
    /// the rest is what is unpacked (`0x174C`–`0x1764`, `0x181E`). A
    /// descriptor with a null block gets a cleared one of that length,
    /// and its size at `+55h` (`0x1788`–`0x179C`); one that brings a
    /// block stops where the length is above the block's size, signed in
    /// its high word (`0x17A1`–`0x17C5`). A file that is not there stops
    /// the program with its path (`0x16A7`–`0x16EA`).
    ///
    /// The original reads through DOS, in pieces of at most `7E00h`
    /// bytes; here the file is read whole.
    pub(super) fn load(&mut self, descriptor: Far) {
        let name = self.path_at(descriptor);
        let read = self.file(&name);
        let Some(bytes) = read else {
            let text = self.ds(NOT_FOUND);
            self.stop(text, Some(descriptor));
            return;
        };
        let packed = bytes.len() > 8 && bytes.starts_with(PACKED);
        let whole = if packed {
            u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])
        } else {
            u32::try_from(bytes.len()).unwrap_or(u32::MAX)
        };
        self.set_far_long(descriptor.at(LENGTH), whole);
        if self.far_pointer(descriptor.at(BLOCK)) == Far::NULL {
            // 0x182A: the size, and the far pointer after it.
            let block = self.allocate_cleared(whole);
            self.set_far_long(descriptor.at(SIZE), whole);
            self.set_far_word(descriptor.at(BLOCK), block.off);
            self.set_far_word(descriptor.at(BLOCK + 2), block.seg);
        } else {
            let size = self.far_long(descriptor.at(SIZE));
            let (whole_high, size_high) = ((whole >> 16).cast_signed(), (size >> 16).cast_signed());
            let above = whole_high > size_high
                || (whole_high == size_high && whole & 0xFFFF > size & 0xFFFF);
            if above {
                let text = self.ds(TOO_LONG);
                self.stop(text, Some(descriptor));
                return;
            }
        }
        let plain = if packed {
            match lz::decompress(&bytes[8..], usize::try_from(whole).unwrap_or(0)) {
                Ok(plain) => plain,
                Err(_) => bytes[8..].to_vec(),
            }
        } else {
            bytes
        };
        let mut at = self.far_pointer(descriptor.at(BLOCK));
        for b in plain {
            self.set_far_byte(at, b);
            at = paths::add(at, 1, 0);
        }
    }

    /// `00B2h:136Bh(name, into)` (`0x1E8B`–`0x21EA`): opens an archive and
    /// answers its record, null where the program stopped.
    ///
    /// The file begins with a double word for each entry, where it begins,
    /// and one of zero; the entries' sizes follow. For `N` of them the
    /// file's first `8 * N + 4` bytes go to the record's `+60h`, and the
    /// `4 * N` behind them take the unpacked lengths. An entry of more than
    /// 8 bytes that begins with `RIB\0` is packed: its place and size are
    /// moved past its first eight bytes, and the double word in them is its
    /// length unpacked (`0x2190`–`0x21D6`).
    ///
    /// The original reads the entries' first bytes one after the other and
    /// keeps the file open; here the file is read whole each time.
    pub(super) fn archive_opened(&mut self, name: Far, into: Far) -> Far {
        let path = self.frame_ptr(0x66);
        paths::make_path(self, name, path, 0x4F); // 0x1E9F
        let named = self.path_at(path);
        let bytes = self.file(&named).unwrap_or_default();
        let long = |at: usize| {
            let word = bytes.get(at..at + 4)?.first_chunk::<4>()?;
            Some(u32::from_le_bytes(*word))
        };
        if bytes.starts_with(PACKED) {
            let text = self.ds(NOT_ARCHIVE);
            self.stop(text, Some(path)); // 0x1F78
            return Far::NULL;
        }
        // 0x1F91: the count goes no further than the first `1400h` bytes.
        let words = bytes.len().min(0x1400) / 4;
        let count = (0..words).position(|i| long(4 * i) == Some(0));
        let Some(count) = count.filter(|&n| n > 0 && bytes.len() > 0xC) else {
            let text = self.ds(NO_ARCHIVE);
            self.stop(text, Some(path)); // 0x1ED1, 0x1FD3
            return Far::NULL;
        };
        let read = 8 * count + 4;
        let Some(tables) = bytes.get(..read) else {
            let text = self.ds(NOT_READ);
            self.stop(text, Some(path)); // 0x20DC
            return Far::NULL;
        };
        let n = u16::try_from(count).unwrap_or(0);
        let block = if into == Far::NULL {
            // 0x203D
            self.allocate_cleared(u32::from(n) * 12 + 4 + u32::from(TABLES))
        } else {
            into
        };
        if block == Far::NULL {
            return block;
        }
        self.set_far_word(block, HANDLE);
        self.set_far_word(block.at(COUNT), n);
        helpers::string_copy(self, path, block.at(PATH), u16::MAX); // 0x2092
        for (at, first) in [(PLACES, 0), (SIZES, n + 1), (WHOLES, 2 * n + 1)] {
            let table = block.at(TABLES).at(first << 2);
            self.set_far_word(block.at(at), table.off);
            self.set_far_word(block.at(at + 2), table.seg);
        }
        for (at, &b) in (0u16..).zip(tables) {
            self.set_far_byte(block.at(TABLES).at(at), b);
        }
        for i in 0..count {
            let (Some(place), Some(size)) = (long(4 * i), long(4 * (count + 1 + i))) else {
                continue;
            };
            let head = usize::try_from(place).ok().and_then(|at| bytes.get(at..));
            let n = u16::try_from(i << 2).unwrap_or(0);
            let packed = size > 8 && head.is_some_and(|head| head.starts_with(PACKED));
            let whole = head.and_then(|head| head.get(4..8)?.first_chunk::<4>().copied());
            if let Some(whole) = whole.filter(|_| packed) {
                for (table, v) in [
                    (PLACES, place.wrapping_add(8)), // 0x219E
                    (SIZES, size - 8),
                    (WHOLES, u32::from_le_bytes(whole)),
                ] {
                    let entry = self.far_pointer(block.at(table)).at(n);
                    self.set_far_long(entry, v);
                }
            } else if size <= 8 {
                let entry = self.far_pointer(block.at(WHOLES)).at(n);
                self.set_far_long(entry, 0); // 0x2116
            }
        }
        block
    }

    /// `00B2h:16CBh(archive, index, into, size)` (`0x21EB`–`0x2372`):
    /// brings entry `index` of an opened archive to `into`, a block of
    /// `size` bytes, or for a null one to a cleared block of the entry's
    /// own length, and answers where it is; null where the program stopped.
    pub(super) fn archive_brought(
        &mut self,
        archive: Far,
        index: u16,
        into: Far,
        size: u32,
    ) -> Far {
        let path = archive.at(PATH);
        if self.far_word(archive.at(COUNT)) < index {
            let text = self.ds(NO_ENTRY);
            self.stop(text, None); // 0x2201
            return Far::NULL;
        }
        let [place, length, whole] = [PLACES, SIZES, WHOLES].map(|table| {
            let entry = self.far_pointer(archive.at(table)).at(index << 2);
            self.far_long(entry)
        });
        let plain = if whole == 0 { length } else { whole }; // 0x22A4
        let named = self.path_at(path);
        let bytes = self.file(&named).and_then(|bytes| {
            let at = usize::try_from(place).ok()?;
            let end = at.checked_add(usize::try_from(length).ok()?)?;
            Some(bytes.get(at..end)?.to_vec())
        });
        let Some(bytes) = bytes else {
            let text = self.ds(NOT_READ);
            self.stop(text, Some(path)); // 0x2333
            return Far::NULL;
        };
        let block = if into == Far::NULL {
            self.allocate_cleared(plain) // 0x22D4
        } else if plain.cast_signed() > size.cast_signed() {
            let text = self.ds(TOO_LONG);
            self.stop(text, Some(path)); // 0x2303
            Far::NULL
        } else {
            into
        };
        if block == Far::NULL {
            return block;
        }
        let unpacked = usize::try_from(whole).ok().filter(|&whole| whole != 0);
        let bytes = match unpacked.map(|whole| lz::decompress(&bytes, whole)) {
            Some(Ok(plain)) => plain, // 0x2362
            _ => bytes,
        };
        let mut at = block;
        for b in bytes {
            self.set_far_byte(at, b);
            at = paths::add(at, 1, 0);
        }
        block
    }

    /// Whether there is a file the program opens by `name`.
    pub(crate) fn has_file(&self, name: &str) -> bool {
        self.file(name).is_some()
    }

    /// The bytes of the file a path of the program names. A path that
    /// begins with the program's own names a file of the install. One
    /// without it is a name the original opens where it was started
    /// (`0x189B`), the saved game: it lies in the directory named for it
    /// and nowhere else, unless a new game was handed over in its place.
    fn file(&self, name: &str) -> Option<Vec<u8>> {
        match name.strip_prefix('\\') {
            Some(rest) => resolve(&self.root, rest),
            None if self.fresh.is_some() => return self.fresh.clone(),
            None => resolve(self.saves.as_ref()?, name),
        }
        .and_then(|p| std::fs::read(p).ok())
    }

    /// `00B2h:1087h(name, block, length)` (`0x1BA7`–`0x1C05`): a file of
    /// this name written with these bytes, where the saved games lie, in
    /// place of the one there; or the text the original ends with.
    pub(crate) fn put_file(&mut self, name: &str, bytes: &[u8]) -> std::result::Result<(), String> {
        let put = self.saves.as_ref().is_some_and(|dir| {
            let at = find_ci(dir, name).unwrap_or_else(|| dir.join(name));
            std::fs::write(at, bytes).is_ok()
        });
        if put {
            return Ok(());
        }
        let text = self.ds(NOT_CREATED);
        Err(self.text_at(text).replacen("%s", name, 1))
    }

    /// `180Fh:003Ah` (`0x1812A`–`0x18160`): a file the program creates,
    /// emptied where it is there, and its handle, or the error. It goes
    /// into the directory of the saved game: a path of the install, which
    /// is not written to, is refused.
    pub(super) fn create(&mut self, path: Far) -> u16 {
        let name = self.path_at(path);
        let Some(dir) = self.saves.as_ref().filter(|_| !name.contains('\\')) else {
            return PATH_NOT_FOUND;
        };
        let at = find_ci(dir, &name).unwrap_or_else(|| dir.join(&name));
        let Ok(file) = std::fs::File::create(at) else {
            return ACCESS_DENIED;
        };
        let handle = (HANDLE..)
            .find(|handle| !self.written.contains_key(handle))
            .unwrap_or(HANDLE);
        self.written.insert(handle, file);
        handle
    }

    /// `180Fh:00BEh` (`0x181AE`–`0x181D0`): `count` bytes written; how many
    /// there were, or the error.
    pub(super) fn write(&mut self, handle: u16, source: Far, count: u16) -> u16 {
        use std::io::Write;
        if count == 0 {
            return 0; // 0x181BC
        }
        let bytes: Vec<u8> = (0..count).map(|i| self.far_byte(source.at(i))).collect();
        let Some(file) = self.written.get_mut(&handle) else {
            return NO_HANDLE;
        };
        if file.write_all(&bytes).is_err() {
            return ACCESS_DENIED;
        }
        count
    }

    /// Resource `n` of the file of the sound drivers.
    pub(crate) fn driver(&self, n: usize) -> Result<Vec<u8>> {
        let bytes = self
            .file("\\RESOURCE\\PSMDRV.DAT")
            .ok_or_else(|| Error::Unexpected("PSMDRV.DAT is not there".into()))?;
        Ok(p2l::driver(&bytes, n)?)
    }

    /// The far pointer stored at `at`.
    fn far_pointer(&mut self, at: Far) -> Far {
        Far {
            off: self.far_word(at),
            seg: self.far_word(at.at(2)),
        }
    }

    /// The double word stored at `at`.
    fn far_long(&mut self, at: Far) -> u32 {
        (u32::from(self.far_word(at.at(2))) << 16) | u32::from(self.far_word(at))
    }

    /// Stores a double word at `at`.
    fn set_far_long(&mut self, at: Far, v: u32) {
        let [a, b, c, d] = v.to_le_bytes();
        self.set_far_word(at, u16::from_le_bytes([a, b]));
        self.set_far_word(at.at(2), u16::from_le_bytes([c, d]));
    }
}

/// The bytes a packed file or entry unpacks to, or the bytes themselves.
pub(super) fn plain(bytes: &[u8]) -> Vec<u8> {
    let whole = bytes
        .get(4..8)
        .filter(|_| bytes.starts_with(PACKED))
        .and_then(|long| long.first_chunk::<4>())
        .and_then(|&long| usize::try_from(u32::from_le_bytes(long)).ok());
    whole
        .and_then(|whole| lz::decompress(&bytes[8..], whole).ok())
        .unwrap_or_else(|| bytes.to_vec())
}

//! The map of marked tiles: routines of segment `1458h`.
//!
//! The original keeps the map at offset 0 of the routines' own segment:
//! `50h` tiles a line and `32h` lines, a byte a tile, a tile four pixels
//! wide and high. Here it is a value of its own. What the original would
//! read or write past the map's end, which a rectangle or a grid inside
//! the screen never reaches, reads as clear here and is not written.

/// How many tiles a line of the map has.
const LINE: u16 = 0x50;
/// How many tiles the map has.
const TILES: usize = 0xFA0;
/// How many bytes the runs have room for: the original writes them behind
/// the map, up to where the segment's routines begin at `1FA4h`.
const RUNS: usize = 0x1004;

/// The map.
pub(crate) struct Map {
    /// A byte a tile, not zero for a marked one.
    pub(crate) marks: Vec<u8>,
    /// `1458h:23BFh`: the byte [`Map::cells`] answers with.
    pub(crate) found: u8,
    /// The marks put into runs, which [`Map::encode`] writes and the
    /// copying goes by: the bytes from `1458h:0FA0h` on.
    pub(crate) runs: Vec<u8>,
}

/// The tiles a rectangle of pixels touches.
struct Tiles {
    /// The offset of the first one in the map.
    at: u16,
    /// How many in a line.
    columns: u16,
    /// How many lines.
    lines: u16,
}

/// `0x16556`–`0x165B5`, with the rectangle in `SI`, `DI`, `AX` and `DX`.
/// Nothing where the right edge `x + width` or the bottom one
/// `y + height` is negative as a word, or where the rectangle, cut to the
/// 320 by 200 pixels of the map, is empty. A negative `x` or `y` counts as
/// zero. The right edge is cut to `140h` and the bottom one to `C8h`,
/// unsigned; the last tile is the one of the pixel before the edge.
fn tiles(x: u16, y: u16, width: u16, height: u16) -> Option<Tiles> {
    let right = width.wrapping_add(x);
    let bottom = height.wrapping_add(y);
    if right.cast_signed() < 0 || bottom.cast_signed() < 0 {
        return None; // 0x16558, 0x1655C
    }
    let first = if x.cast_signed() < 0 { 0 } else { x >> 2 };
    let (line, top) = if y.cast_signed() < 0 {
        (0, 0) // 0x1656E
    } else {
        (y, y >> 2)
    };
    let columns = span(right.min(0x140), first)?; // 0x16572
    let lines = span(bottom.min(0xC8), top)?; // 0x16586
    // 0x165A0: the line's pixel row less its low two bits, times 20.
    let fourfold = (line & 0xFFFC) << 2;
    let at = (fourfold << 2).wrapping_add(fourfold).wrapping_add(first);
    Some(Tiles { at, columns, lines })
}

/// How many tiles lie from tile `first` to the one of the pixel before
/// `edge`, or nothing where there is none (`0x1657A`–`0x16584`,
/// `0x1658F`–`0x16599`).
fn span(edge: u16, first: u16) -> Option<u16> {
    let last = edge.wrapping_sub(1);
    if last.cast_signed() < 0 {
        return None;
    }
    let end = (last >> 2).wrapping_add(1);
    (end.cast_signed() > first.cast_signed()).then(|| end.wrapping_sub(first))
}

/// Whether the count of pixel lines `left` stands for another line of
/// tiles after this one: `sub dl, 4 ; jg`.
fn more(left: &mut u8) -> bool {
    let before = left.cast_signed();
    *left = left.wrapping_sub(4);
    before > 4
}

/// `count` bytes of `FFh` from `at` on (`0x1699C`, `0x169E5`).
fn set(cells: &mut [u8], at: usize, count: u16) {
    for i in 0..usize::from(count) {
        if let Some(cell) = cells.get_mut(at.wrapping_add(i)) {
            *cell = 0xFF;
        }
    }
}

impl Map {
    /// A map with no tile marked.
    pub(crate) fn new() -> Self {
        Self {
            marks: vec![0; TILES],
            found: 0,
            runs: vec![0; RUNS],
        }
    }

    /// `1458h:1FA4h()` (`0x16524`–`0x16534`) clears every tile of the
    /// map, and `1458h:1FC4h()` (`0x16544`–`0x16555`) marks every one:
    /// stores `tile` in all of them.
    pub(crate) fn fill(&mut self, tile: u8) {
        self.marks.fill(tile);
    }

    /// The tile at `off`.
    fn tile(&self, off: u16) -> u8 {
        self.marks.get(usize::from(off)).copied().unwrap_or(0)
    }

    /// The byte of the runs at `at`.
    fn code(&self, at: u16) -> u8 {
        self.runs.get(usize::from(at)).copied().unwrap_or(0)
    }

    /// Stores a byte of the runs.
    fn put(&mut self, at: u16, v: u8) {
        if let Some(byte) = self.runs.get_mut(usize::from(at)) {
            *byte = v;
        }
    }

    /// `repe scasb` and `repne scasb` at `0x16787` and `0x167A8`: how
    /// many of the `left` tiles from `tile` on are clear, or with
    /// `marked` are not, before the first of the other kind.
    fn run(&self, tile: &mut u16, left: &mut u8, marked: bool) -> u8 {
        let mut n = 0u8;
        while *left != 0 && (self.tile(*tile) != 0) == marked {
            *tile = tile.wrapping_add(1);
            *left -= 1;
            n += 1;
        }
        n
    }

    /// `1458h:21EAh()` (`0x1676A`–`0x167ED`): puts the marks of the map
    /// into runs, for the copying to go by.
    ///
    /// A record a line of tiles: a byte that counts its pairs, a byte of
    /// pixels to pass over, and then each pair, a byte of words to copy
    /// and a byte of pixels to pass over. A stretch of clear tiles is
    /// four pixels a tile to pass over and one of marked tiles two words
    /// a tile to copy. A clear stretch of `40h` tiles or more is written
    /// as `FCh` pixels, a pair that copies nothing and the rest of it; a
    /// line that ends marked ends with a zero.
    pub(crate) fn encode(&mut self) {
        let mut out = 0u16;
        let mut tile = 0u16;
        for _ in 0..0x32 {
            let count = out;
            self.put(count, 0); // 0x16782
            self.put(count.wrapping_add(1), 0);
            out = out.wrapping_add(1);
            let mut left = 0x50u8;
            loop {
                let mut clear = self.run(&mut tile, &mut left, false);
                if clear >= 0x40 {
                    self.put(count, self.code(count).wrapping_add(1)); // 0x16794, 0x167BE
                    self.put(out, 0xFC);
                    self.put(out.wrapping_add(1), 0);
                    out = out.wrapping_add(2);
                    clear -= 0x3F;
                }
                self.put(out, clear << 2);
                out = out.wrapping_add(1);
                if left == 0 {
                    break; // 0x167D0
                }
                let marked = self.run(&mut tile, &mut left, true);
                self.put(count, self.code(count).wrapping_add(1)); // 0x167AC, 0x167D8
                self.put(out, marked << 1);
                out = out.wrapping_add(1);
                if left == 0 {
                    self.put(out, 0); // 0x167DF
                    out = out.wrapping_add(1);
                    break;
                }
            }
        }
    }

    /// The walk of `1458h:226Eh` (`0x167EE`–`0x16835`) through the runs:
    /// hands `word` the place of every word to copy, counted from the
    /// first pixel of a surface of 320 by 200, in the order they are
    /// copied.
    ///
    /// Each line's record is gone through four times, once a row of
    /// pixels: the record's first byte of pixels is passed over, and for
    /// each pair the pair's words are copied and its pixels passed over.
    /// A record with no pairs ends the walk.
    fn words(&self, mut word: impl FnMut(u16)) {
        let mut at = 0u16;
        let mut line = 0u16;
        for _ in 0..0x32 {
            let mut code = line;
            for _ in 0..4 {
                let pairs = self.code(line);
                if pairs == 0 {
                    return; // 0x1680C
                }
                at = at.wrapping_add(u16::from(self.code(line.wrapping_add(1))));
                code = line.wrapping_add(2);
                for _ in 0..pairs {
                    for _ in 0..self.code(code) {
                        word(at); // 0x1681A
                        at = at.wrapping_add(2);
                    }
                    at = at.wrapping_add(u16::from(self.code(code.wrapping_add(1))));
                    code = code.wrapping_add(2);
                }
            }
            line = code;
        }
    }

    /// `1458h:226Eh(src, dst)`: copies the pixels of the marked tiles
    /// from one surface of 320 by 200 to another, each handed in from its
    /// first pixel on, by the runs [`Map::encode`] wrote.
    pub(crate) fn copy(&self, src: &[u8], dst: &mut [u8]) {
        self.words(|at| {
            let at = usize::from(at);
            if let (Some(from), Some(to)) = (src.get(at..at + 2), dst.get_mut(at..at + 2)) {
                to.copy_from_slice(from);
            }
        });
    }

    /// The same where both surfaces lie in one stretch of bytes, the one
    /// from `from` and the other from `to`: each word is read and then
    /// stored, in the walk's order, as the original moves them.
    pub(crate) fn copy_within(&self, bytes: &mut [u8], from: usize, to: usize) {
        self.words(|at| {
            let at = usize::from(at);
            if from + at + 2 <= bytes.len() && to + at + 2 <= bytes.len() {
                bytes.copy_within(from + at..from + at + 2, to + at);
            }
        });
    }

    /// `1458h:2036h(x, y, width, height)` (`0x165B6`–`0x165E2`): stores 1
    /// in every tile the rectangle touches.
    pub(crate) fn mark(&mut self, x: u16, y: u16, width: u16, height: u16) {
        let Some(tiles) = tiles(x, y, width, height) else {
            return; // 0x165CD
        };
        let gap = LINE.wrapping_sub(tiles.columns);
        let mut off = tiles.at;
        for _ in 0..tiles.lines {
            for _ in 0..tiles.columns {
                if let Some(tile) = self.marks.get_mut(usize::from(off)) {
                    *tile = 1; // 0x165D9
                }
                off = off.wrapping_add(1);
            }
            off = off.wrapping_add(gap);
        }
    }

    /// `1458h:2094h(x, y, width, height)` (`0x16614`–`0x16640`): stores 3
    /// in every tile the rectangle touches, which [`Map::restore`] still
    /// finds marked once.
    pub(crate) fn mark_twice(&mut self, x: u16, y: u16, width: u16, height: u16) {
        let Some(tiles) = tiles(x, y, width, height) else {
            return;
        };
        for line in 0..tiles.lines {
            for column in 0..tiles.columns {
                let off = tiles.at + line * LINE + column;
                if let Some(tile) = self.marks.get_mut(usize::from(off)) {
                    *tile = 3; // 0x16637
                }
            }
        }
    }

    /// `1458h:22B6h(src, dst)` (`0x16836`–`0x168A5`): shifts every tile
    /// right by one and copies the four by four pixels of those that are
    /// not zero then.
    pub(crate) fn restore(&mut self, src: &[u8], dst: &mut [u8]) {
        let line = usize::from(LINE);
        for (tile, mark) in self.marks.iter_mut().enumerate() {
            *mark >>= 1; // 0x16850
            if *mark == 0 {
                continue;
            }
            let first = tile / line * 4 * 320 + tile % line * 4;
            for row in 0..4 {
                let at = first + row * 320;
                if let (Some(from), Some(to)) = (src.get(at..at + 4), dst.get_mut(at..at + 4)) {
                    to.copy_from_slice(from);
                }
            }
        }
    }

    /// `1458h:20C1h(x, y, width, height)` (`0x16641`–`0x16671`): zero
    /// where no tile the rectangle touches is marked, and else how many
    /// of its lines were left when the first marked one was met, that
    /// line counted.
    pub(crate) fn test(&self, x: u16, y: u16, width: u16, height: u16) -> u16 {
        let Some(tiles) = tiles(x, y, width, height) else {
            return 0; // 0x16658
        };
        let gap = LINE.wrapping_sub(tiles.columns);
        let mut off = tiles.at;
        let mut lines = tiles.lines;
        while lines != 0 {
            for _ in 0..tiles.columns {
                let tile = self.tile(off); // 0x16664
                off = off.wrapping_add(1);
                if tile != 0 {
                    return lines; // 0x1666D
                }
            }
            off = off.wrapping_add(gap);
            lines -= 1;
        }
        0
    }

    /// `1458h:23C0h(cells, width, height, columns, rows)`
    /// (`0x16940`–`0x16977`): says for each cell of a grid of twenty
    /// columns, a byte a cell, whether marked tiles lie on it: `FFh` for
    /// one they do and zero else. The map is read on from its first
    /// tile, row of cells by row, each row `height` pixel lines; `rows`
    /// of zero is `10000h` rows. Answers the byte at `1458h:23BFh`,
    /// sign-extended: zero where no tile of those rows is marked.
    pub(crate) fn cells(&mut self, cells: &mut [u8], height: u16, columns: u16, rows: u16) -> u16 {
        self.found = 0; // 0x16954
        let all = usize::from(columns.wrapping_mul(rows)).min(cells.len());
        cells[..all].fill(0); // 0x16958
        let mut scan = 0u16;
        let mut row = 0usize;
        let mut left = rows;
        loop {
            let [height, _] = height.to_le_bytes();
            scan = self.cell_row(scan, cells, row, height); // 0x16963
            row += usize::from(columns);
            left = left.wrapping_sub(1);
            if left == 0 || row >= cells.len() {
                break;
            }
        }
        i16::from(self.found.cast_signed()).cast_unsigned() // 0x1696E
    }

    /// The next word of the map at `scan`, which then stands behind it.
    fn pull(&self, scan: &mut u16) -> u16 {
        let word = u16::from_le_bytes([self.tile(*scan), self.tile(scan.wrapping_add(1))]);
        *scan = scan.wrapping_add(2);
        word
    }

    /// `0x16978`–`0x169F1`: one row of twenty cells from `row` of `cells`
    /// on, from the lines of tiles at `scan` on, as many as `height`
    /// holds fours, rounded up, and at least one. A line is read as `28h`
    /// words. A run starts at a word that is not zero and ends before two
    /// zero words in a row, or at the line's end; a run that ends on an
    /// odd count of words left gives its last zero word back. The cells
    /// from the one of the run's first word to the one of its last are
    /// set to `FFh`, a cell being two words. `1458h:23BFh` takes the low
    /// byte of the count of words that were left when the search that met
    /// the run began. Once a run has filled all twenty cells up to the
    /// line's end, the lines left are passed over unread. Answers where
    /// the reading stands.
    fn cell_row(&mut self, mut scan: u16, cells: &mut [u8], row: usize, height: u8) -> u16 {
        let mut lines = height;
        loop {
            // 0x1697D: a line of tiles.
            let mut words: u16 = 0x28;
            loop {
                // 0x16980: on to the next word that is not zero.
                let began = words;
                let mut marked = false;
                while words != 0 {
                    words -= 1;
                    if self.pull(&mut scan) != 0 {
                        marked = true;
                        break;
                    }
                }
                if !marked {
                    break; // 0x16986
                }
                // 0x169B7
                let [after, _] = words.to_le_bytes();
                [self.found, _] = began.to_le_bytes();
                // 0x169BE: on to two zero words in a row.
                let ended = loop {
                    while words != 0 {
                        words -= 1;
                        if self.pull(&mut scan) == 0 {
                            break;
                        }
                    }
                    if words == 0 {
                        break false; // 0x169C2
                    }
                    let mut ahead = scan;
                    if self.pull(&mut ahead) == 0 {
                        break true; // 0x169C4
                    }
                };
                if !ended {
                    // 0x1698C: the run reaches the line's end.
                    let count = (u16::from(after) >> 1).wrapping_add(1);
                    let first = 0x14u16.wrapping_sub(count);
                    set(cells, row.wrapping_add(usize::from(first)), count);
                    if first == 0 {
                        // 0x169B1: every cell is set.
                        while more(&mut lines) {
                            scan = scan.wrapping_add(LINE);
                        }
                        return scan;
                    }
                    if more(&mut lines) {
                        words = 0x28; // 0x169AB
                        continue;
                    }
                    return scan;
                }
                // 0x169C9
                if words & 1 != 0 {
                    scan = scan.wrapping_sub(2);
                    words += 1;
                }
                let first = u16::from(0x27u8.wrapping_sub(after)) >> 1;
                let [low, _] = words.to_le_bytes();
                let span = after.wrapping_sub(low);
                set(
                    cells,
                    row + usize::from(first),
                    (u16::from(span) >> 1).wrapping_add(1),
                );
            }
            if !more(&mut lines) {
                return scan; // 0x16989
            }
        }
    }
}

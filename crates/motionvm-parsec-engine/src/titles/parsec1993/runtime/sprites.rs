//! Sprites drawn onto rows of pixels: routines of segment `16BCh`.
//!
//! A sprite is a word of width, a word of height, a byte of kind, three
//! bytes that are not read, and from `+8` its pixels: for kind 0 one byte a
//! pixel, row after row, all stored; for kind 1 rows of tokens (see
//! [`coded`]); for any other kind one byte a pixel, zero left as it was.
//!
//! The original reads the sprite and writes the surface through far
//! pointers, whose offsets turn over at their segments' ends, and keeps
//! what the cutting found in words of its own segment. Here the sprite
//! and the surface are each the bytes from their first on, a place in
//! them is counted from there as a word that turns over the same way, and
//! what lies past the bytes handed in reads as zero and is not written.

/// The window sprites are cut to and the surface's row length: the words
/// `+0` to `+8` of the record at `16BCh:00D4h`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Window {
    /// The left and the top edge.
    pub(crate) left: u16,
    pub(crate) top: u16,
    /// The right and the bottom edge, the first column and row outside.
    pub(crate) right: u16,
    pub(crate) bottom: u16,
    /// How many bytes a row of the surface has.
    pub(crate) pitch: u16,
}

/// What cutting a sprite to the window found: the words the original
/// keeps at `16BCh:00C2h` to `00D2h`.
#[derive(Clone, Copy, Default)]
struct Clip {
    /// `00C2h` and `00C4h`: where the drawing begins, in the window.
    shown_x: u16,
    shown_y: u16,
    /// `00C6h` and `00C8h`: how many columns and rows of the sprite lie
    /// before the window's left and top edge.
    skip_x: u16,
    skip_y: u16,
    /// `00CAh` and `00CCh`: how many columns and rows are drawn.
    shown_w: u16,
    shown_h: u16,
    /// `00CEh`: how the window cuts the sprite: 8 on the left or `10h`
    /// on the right, plus 2 at the top or 4 at the bottom.
    cut: u16,
    /// `00D0h` and `00D2h`: the sprite's width and height.
    width: u16,
    height: u16,
}

/// A sprite, the surface it is drawn on and the state of the drawing.
struct Pen<'a> {
    /// The sprite from its first byte on.
    sprite: &'a [u8],
    /// The surface from its first pixel on.
    pixels: &'a mut [u8],
    window: Window,
    clip: Clip,
}

impl Pen<'_> {
    /// The sprite's byte at `at`.
    fn read(&self, at: u16) -> u8 {
        self.sprite.get(usize::from(at)).copied().unwrap_or(0)
    }

    /// The sprite's word at `at`.
    fn read_word(&self, at: u16) -> u16 {
        u16::from_le_bytes([self.read(at), self.read(at.wrapping_add(1))])
    }

    /// Stores a byte of the surface.
    fn write(&mut self, at: u16, v: u8) {
        if let Some(pixel) = self.pixels.get_mut(usize::from(at)) {
            *pixel = v;
        }
    }

    /// Stores a word of the surface.
    fn write_word(&mut self, at: u16, v: u16) {
        let [low, high] = v.to_le_bytes();
        self.write(at, low);
        self.write(at.wrapping_add(1), high);
    }
}

/// `16BCh:0E5Fh(x, y, sprite)` (`0x17A1F`–`0x17A82`): draws `sprite` with
/// its top left pixel at column `x` of row `y` of the surface, cut to the
/// window. Returns 1 for a sprite of kind 0 or 1 and for one the window
/// leaves nothing of, and zero for any other kind drawn.
pub(crate) fn draw(window: Window, pixels: &mut [u8], x: u16, y: u16, sprite: &[u8]) -> u16 {
    let mut pen = Pen {
        sprite,
        pixels,
        window,
        clip: Clip::default(),
    };
    let pen = &mut pen;
    let width = pen.read_word(0);
    let height = pen.read_word(2);
    let to = window.pitch.wrapping_mul(y).wrapping_add(x); // 0x17A35
    if !clip(pen, x, y, width, height) {
        return 1; // 0x17A47
    }
    let cut = pen.clip.cut;
    let from = 8;
    match pen.read(4) {
        0 => {
            // 0x17A67: the table at `16BCh:0082h`.
            if let Some(rows) = rows(pen, cut, from, to) {
                copy(pen, rows);
            }
            1
        }
        1 => {
            coded(pen, cut, from, to); // 0x17A5A: the table at `16BCh:0062h`
            1
        }
        _ => {
            // 0x17A74: the table at `16BCh:00A2h`.
            if let Some(rows) = rows(pen, cut, from, to) {
                overlay(pen, rows);
            }
            0
        }
    }
}

/// The sum of two words as signed numbers is zero or negative: `add ; jle`.
fn sum_is_not_positive(a: u16, b: u16) -> bool {
    i32::from(a.cast_signed()).wrapping_add(i32::from(b.cast_signed())) <= 0
}

/// `0x16CB0`–`0x16D56`, with the place in `AX` and `CX` and the size in
/// `BX` and `DX`: cuts a sprite to the window and says whether anything of
/// it is left. Stores the size at `00D0h` and `00D2h` and zero at `00CEh`
/// first. A sprite that begins left of the window is cut on the left and
/// not looked at on the right; one that begins above it is cut at the top
/// and not looked at at the bottom. All comparisons are signed.
fn clip(pen: &mut Pen<'_>, x: u16, y: u16, width: u16, height: u16) -> bool {
    pen.clip.cut = 0;
    pen.clip.width = width;
    pen.clip.height = height;
    let left = pen.window.left;
    if x.cast_signed() < left.cast_signed() {
        // 0x16CF7
        pen.clip.shown_x = left;
        let skip = left.wrapping_sub(x);
        if width.cast_signed() <= skip.cast_signed() {
            return false;
        }
        pen.clip.skip_x = skip;
        pen.clip.shown_w = width.wrapping_sub(skip);
        pen.clip.cut = 8;
    } else {
        pen.clip.shown_x = x;
        let room = pen.window.right.wrapping_sub(x);
        if room.cast_signed() < width.cast_signed() {
            // 0x16D15
            let over = room.wrapping_sub(width);
            if sum_is_not_positive(width, over) {
                return false;
            }
            pen.clip.shown_w = width.wrapping_add(over);
            pen.clip.cut = 0x10;
        } else {
            pen.clip.shown_w = width;
        }
    }
    // 0x16CDB
    let top = pen.window.top;
    if y.cast_signed() < top.cast_signed() {
        // 0x16D25
        pen.clip.shown_y = top;
        let skip = top.wrapping_sub(y);
        if height.cast_signed() <= skip.cast_signed() {
            return false;
        }
        pen.clip.skip_y = skip;
        pen.clip.shown_h = height.wrapping_sub(skip);
        let cut = pen.clip.cut;
        pen.clip.cut = cut.wrapping_add(2);
        return true;
    }
    pen.clip.shown_y = y;
    let room = pen.window.bottom.wrapping_sub(y);
    if room.cast_signed() < height.cast_signed() {
        // 0x16D43
        let over = room.wrapping_sub(height);
        if sum_is_not_positive(height, over) {
            return false;
        }
        pen.clip.shown_h = height.wrapping_add(over);
        let cut = pen.clip.cut;
        pen.clip.cut = cut.wrapping_add(4);
        return true;
    }
    pen.clip.shown_h = height;
    true
}

/// The rows of an uncoded sprite that are drawn.
struct Rows {
    /// The first pixel read and the first one stored.
    from: u16,
    to: u16,
    /// What is added to the two places after each row.
    from_gap: u16,
    to_gap: u16,
    /// How many pixels a row and how many rows: the low bytes of the
    /// counts.
    columns: u8,
    rows: u8,
}

/// What the entries of the tables at `16BCh:0082h` (`0x16E6B`–`0x16F3C`,
/// with `0x16F3F`) and at `16BCh:00A2h` (`0x16FB1`–`0x17082`, with
/// `0x17085`) set up before their loops, the same in both tables, by the
/// cut the clipping left at `00CEh`. Nothing for a value the clipping does
/// not leave, where the entries only return.
fn rows(pen: &Pen<'_>, cut: u16, mut from: u16, mut to: u16) -> Option<Rows> {
    let width = pen.clip.width;
    let pitch = pen.window.pitch;
    if cut & 2 != 0 {
        // 0x16F3F, 0x17085: past the rows above the window.
        let above = pen.clip.skip_y;
        to = to.wrapping_add(above.wrapping_mul(pitch));
        from = from.wrapping_add(above.wrapping_mul(width));
    }
    let (shown, from_gap) = match cut {
        // No cut on either side.
        0 | 2 | 4 => (width, 0),
        // The left: 0x16EA0, 0x16EBD, 0x16ED5.
        8 | 0xC => {
            let before = pen.clip.skip_x;
            from = from.wrapping_add(before);
            to = to.wrapping_add(before);
            (pen.clip.shown_w, before)
        }
        0xA => {
            let before = pen.clip.skip_x;
            from = from.wrapping_add(before);
            to = to.wrapping_add(before);
            (width.wrapping_sub(before), before)
        }
        // The right: 0x16EF2, 0x16F0C, 0x16F24.
        0x10 | 0x14 => {
            let shown = pen.clip.shown_w;
            (shown, width.wrapping_sub(shown))
        }
        0x12 => {
            let beyond = width.wrapping_sub(pen.clip.shown_w);
            (width.wrapping_sub(beyond), beyond)
        }
        _ => return None,
    };
    // 0x16E77: the uncut sprite's rows come from `00D2h`, any other's from
    // `00CCh`.
    let rows = if cut == 0 {
        pen.clip.height
    } else {
        pen.clip.shown_h
    };
    Some(Rows {
        from,
        to,
        from_gap,
        to_gap: pitch.wrapping_sub(shown),
        columns: shown.to_le_bytes()[0],
        rows: rows.to_le_bytes()[0],
    })
}

/// One byte from `from` to `to`; both then stand behind it (`movsb`).
fn byte(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16) {
    let b = pen.read(*from);
    pen.write(*to, b);
    *from = from.wrapping_add(1);
    *to = to.wrapping_add(1);
}

/// One word from `from` to `to`, read whole and then stored (`movsw`).
fn word(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16) {
    let w = pen.read_word(*from);
    pen.write_word(*to, w);
    *from = from.wrapping_add(2);
    *to = to.wrapping_add(2);
}

/// `0x16F5B`–`0x16F82` and `0x16F83`–`0x16FB0`: every pixel stored, a row as
/// words and then a byte for an odd count. The counts are bytes: zero rows
/// are `100h`. Rows one pixel wide are counted in a word, the row count
/// zero-extended, so that zero of them are `10000h`.
fn copy(pen: &mut Pen<'_>, rows: Rows) {
    let Rows {
        mut from, mut to, ..
    } = rows;
    let words = rows.columns >> 1;
    let odd = rows.columns & 1 != 0;
    if odd && words == 0 {
        // 0x16F6F, 0x16F99
        let mut left = u16::from(rows.rows);
        loop {
            byte(pen, &mut from, &mut to);
            to = to.wrapping_add(rows.to_gap);
            from = from.wrapping_add(rows.from_gap);
            left = left.wrapping_sub(1);
            if left == 0 {
                return;
            }
        }
    }
    let mut left = rows.rows;
    loop {
        for _ in 0..words {
            word(pen, &mut from, &mut to);
        }
        if odd {
            byte(pen, &mut from, &mut to);
        }
        to = to.wrapping_add(rows.to_gap);
        from = from.wrapping_add(rows.from_gap);
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x170A1`–`0x170C4` and `0x170C5`–`0x170EC`: every pixel that is not zero
/// stored. The counts are bytes; the pixels of a row are counted in a word,
/// so that zero of them are `10000h`, and zero rows are `100h`.
fn overlay(pen: &mut Pen<'_>, rows: Rows) {
    let Rows {
        mut from, mut to, ..
    } = rows;
    let mut left = rows.rows;
    loop {
        let mut pixels = u16::from(rows.columns);
        loop {
            let b = pen.read(from);
            from = from.wrapping_add(1);
            if b != 0 {
                pen.write(to, b);
            }
            to = to.wrapping_add(1);
            pixels = pixels.wrapping_sub(1);
            if pixels == 0 {
                break;
            }
        }
        to = to.wrapping_add(rows.to_gap);
        from = from.wrapping_add(rows.from_gap);
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `count` bytes from `from` to `to` (`rep movsb`): the count is a word.
fn bytes(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, count: u16) {
    for _ in 0..count {
        byte(pen, from, to);
    }
}

/// `count` bytes from `from` to `to`, as words and then a byte for an odd
/// count (`shr cx, 1 ; rep movsw ; adc cx, cx ; rep movsb`).
fn pixels(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, count: u16) {
    for _ in 0..count >> 1 {
        word(pen, from, to);
    }
    if count & 1 != 0 {
        byte(pen, from, to);
    }
}

/// Both places `count` on: pixels neither read nor stored.
fn pass(from: &mut u16, to: &mut u16, count: u16) {
    *from = from.wrapping_add(count);
    *to = to.wrapping_add(count);
}

/// The next token word at `from`: its low and its high byte.
fn token(pen: &Pen<'_>, from: &mut u16) -> [u8; 2] {
    let w = pen.read_word(*from);
    *from = from.wrapping_add(2);
    w.to_le_bytes()
}

/// The next token word at `from`, its low and its high byte each as a word
/// (`lodsw ; xchg cl, ah` with `CX` zero).
fn words(pen: &Pen<'_>, from: &mut u16) -> [u16; 2] {
    token(pen, from).map(u16::from)
}

/// The next byte at `from` as a word (`lodsb` with the high byte zero).
fn single(pen: &Pen<'_>, from: &mut u16) -> u16 {
    let b = pen.read(*from);
    *from = from.wrapping_add(1);
    u16::from(b)
}

/// A word, its high byte a count of pixels that follow and are stored, and
/// its low byte a count of pixels left as they are after them
/// (`lodsw ; xchg cl, ah ; rep movsb ; add di, ax`).
fn part(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16) {
    let [after, count] = words(pen, from);
    bytes(pen, from, to, count);
    *to = to.wrapping_add(after);
}

/// `0x1712B`–`0x17131` and `0x171E0`–`0x171E6`, form 8 where no side is
/// cut.
fn trail(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16) {
    let [before, count] = words(pen, from);
    *to = to.wrapping_add(before);
    bytes(pen, from, to, count);
}

/// `0x17140`–`0x1714B` and `0x171F9`–`0x17204`, form `0Ah` where no side is
/// cut.
fn ends(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16) {
    part(pen, from, to);
    let more = single(pen, from);
    bytes(pen, from, to, more);
}

/// `0x1715A`–`0x17165` and `0x17217`–`0x17222`, form `0Ch` where no side is
/// cut.
fn middle(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16) {
    let before = single(pen, from);
    *to = to.wrapping_add(before);
    part(pen, from, to);
}

/// `0x16CA4`–`0x16CAF`: passes `rows` rows of tokens, by the low byte of
/// each row's first word, which counts the bytes of the row after that
/// word, and moves `to` a row of the surface down for each. Zero rows are
/// `10000h`.
fn skip_rows(pen: &Pen<'_>, from: &mut u16, to: &mut u16, pitch: u16, rows: u16) {
    let mut left = rows;
    loop {
        let length = single(pen, from);
        *from = from.wrapping_add(1).wrapping_add(length);
        *to = to.wrapping_add(pitch);
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// The entries of the table at `16BCh:0062h` (`0x16D57`–`0x16E69`, and
/// `0x16E6A` for a value the clipping does not leave, which only returns):
/// a sprite of kind 1, by the cut the clipping left at `00CEh`.
///
/// Its pixels are rows of tokens. A row begins with a word whose high byte
/// names the row's form and whose low byte counts the bytes of the row
/// after that word. The forms, by the high byte:
///
/// - 0: the sprite's end.
/// - 2: an empty row.
/// - 4: a full row, a byte a pixel.
/// - 6: a word, its high byte a count of pixels that follow and its low
///   byte a count of pixels left as they are after them.
/// - 8: a word, its low byte a count of pixels left as they are and its
///   high byte a count of pixels that follow.
/// - `0Ah`: a word as for 6 and its pixels, then a byte that counts more
///   pixels that follow.
/// - `0Ch`: a byte that counts pixels left as they are, then a word as for 6
///   and its pixels.
/// - `0Eh`: a word, its low byte a count of pixels left as they are and its
///   high byte a count of parts; each part is a word as for 6 and its
///   pixels.
///
/// A high byte that is none of these is not followed here: the original
/// jumps through whatever word lies at that place of its tables.
///
/// Each entry sets up the registers of the token routines of one table
/// group, which draw row after row. A cut at the top (2, `0Ah`, `12h`)
/// first passes the rows above the window ([`skip_rows`]) and then draws
/// down to the sprite's end like no cut at the top. Only a cut at the
/// bottom (4, `0Ch`, `14h`) counts the rows it draws.
fn coded(pen: &mut Pen<'_>, cut: u16, mut from: u16, mut to: u16) {
    let pitch = pen.window.pitch;
    match cut {
        0 | 2 => {
            // 0x16D57, 0x16D71
            let width = pen.clip.shown_w;
            if cut == 2 {
                let above = pen.clip.skip_y;
                skip_rows(pen, &mut from, &mut to, pitch, above);
            }
            rows_whole(pen, from, to, width, pitch.wrapping_sub(width));
        }
        4 => {
            // 0x16D91: the width and the count of rows are the low bytes
            // of theirs.
            let width = pen.clip.shown_w;
            let [rows, _] = pen.clip.shown_h.to_le_bytes();
            let [narrow, _] = width.to_le_bytes();
            rows_counted(pen, from, to, narrow, rows, pitch.wrapping_sub(width));
        }
        8 | 0xA | 0xC => {
            // 0x16DB0, 0x16DCD, 0x16DF0
            let before = pen.clip.skip_x;
            if cut == 0xA {
                let above = pen.clip.skip_y;
                skip_rows(pen, &mut from, &mut to, pitch, above);
            }
            let gap = pitch.wrapping_sub(pen.clip.width);
            rows_left(pen, from, to, before, gap, cut == 0xC);
        }
        0x10 | 0x12 | 0x14 => {
            // 0x16E0D, 0x16E2A, 0x16E4D
            let shown = pen.clip.shown_w;
            if cut == 0x12 {
                let above = pen.clip.skip_y;
                skip_rows(pen, &mut from, &mut to, pitch, above);
            }
            let gap = pitch.wrapping_sub(pen.clip.width);
            rows_right(pen, from, to, shown, gap, cut == 0x14);
        }
        _ => {} // 0x16E6A
    }
}

/// The token routines of the table at `16BCh:0002h` (`0x170ED`–`0x17191`,
/// form 0 at `0x1712A`): the rows of a sprite no side of the window cuts,
/// down to the sprite's end. `width` is `BX`, the sprite's width, and `gap`
/// is `DX`, what is left of a row of the surface beside it.
///
/// Form `0Eh` (`0x17174`) counts its parts in the high byte of `BX`: zero
/// parts are `100h`, what that byte held of the width goes into the high
/// byte of the first count of pixels left as they are, and the width keeps
/// only its low byte from there on.
fn rows_whole(pen: &mut Pen<'_>, mut from: u16, mut to: u16, mut width: u16, gap: u16) {
    loop {
        let [_, form] = token(pen, &mut from);
        match form {
            2 => to = to.wrapping_add(width),            // 0x170ED
            4 => pixels(pen, &mut from, &mut to, width), // 0x170FD
            6 => part(pen, &mut from, &mut to),          // 0x17115
            8 => trail(pen, &mut from, &mut to),         // 0x1712B
            0xA => ends(pen, &mut from, &mut to),        // 0x17140
            0xC => middle(pen, &mut from, &mut to),      // 0x1715A
            0xE => {
                // 0x17174
                let [before, mut parts] = token(pen, &mut from);
                let [low, high] = width.to_le_bytes();
                to = to.wrapping_add(u16::from_le_bytes([before, high]));
                loop {
                    part(pen, &mut from, &mut to);
                    parts = parts.wrapping_sub(1);
                    if parts == 0 {
                        break;
                    }
                }
                width = u16::from(low);
            }
            _ => return, // 0x1712A
        }
        to = to.wrapping_add(gap);
    }
}

/// The token routines of the table at `16BCh:0012h` (`0x17192`–`0x1725B`,
/// form 0 at `0x171DF`): the rows of a sprite cut at the bottom only.
/// `width` is `BL`, the low byte of the sprite's width, `rows` is `BH`, the
/// low byte of the count of rows in the window, and `gap` is `DX`. After
/// each row `rows` is counted down, and the drawing ends where it reaches
/// zero: zero rows are `100h`.
///
/// Form `0Eh` (`0x17235`) counts its parts in a word: zero parts are
/// `10000h`.
fn rows_counted(pen: &mut Pen<'_>, mut from: u16, mut to: u16, width: u8, mut rows: u8, gap: u16) {
    loop {
        let [_, form] = token(pen, &mut from);
        match form {
            2 => to = to.wrapping_add(u16::from(width)), // 0x17192
            4 => pixels(pen, &mut from, &mut to, u16::from(width)), // 0x171AA
            6 => part(pen, &mut from, &mut to),          // 0x171C6
            8 => trail(pen, &mut from, &mut to),         // 0x171E0
            0xA => ends(pen, &mut from, &mut to),        // 0x171F9
            0xC => middle(pen, &mut from, &mut to),      // 0x17217
            0xE => {
                // 0x17235
                let [before, mut parts] = words(pen, &mut from);
                to = to.wrapping_add(before);
                loop {
                    part(pen, &mut from, &mut to);
                    parts = parts.wrapping_sub(1);
                    if parts == 0 {
                        break;
                    }
                }
            }
            _ => return, // 0x171DF
        }
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            return;
        }
        to = to.wrapping_add(gap);
    }
}

/// One row less to draw (`dec word ptr cs:[00CCh] ; je`, at the end of
/// every row in the tables at `16BCh:0032h` and `0052h`): counts the cell at
/// `00CCh` down and says whether it has reached zero.
fn last_row(pen: &mut Pen<'_>) -> bool {
    let left = pen.clip.shown_h.wrapping_sub(1);
    pen.clip.shown_h = left;
    left == 0
}

/// The token routines of the tables at `16BCh:0022h` (`0x1725C`–`0x17415`,
/// form 0 at `0x172F6`) and at `16BCh:0032h` (`0x17416`–`0x1761F`, form 0 at
/// `0x175B1`): the rows of a sprite cut on the left. `skip` is `BX`, the
/// count of columns before the window, and `gap` is `DX`, what is left of a
/// row of the surface beside the whole sprite: `to` walks over the columns
/// before the window too, and nothing is stored there.
///
/// The two groups are the same code but for the end of a row: the second
/// one, for a sprite cut at the bottom too (`counted`), counts the rows in
/// the cell at `00CCh` itself ([`last_row`]).
fn rows_left(pen: &mut Pen<'_>, mut from: u16, mut to: u16, skip: u16, gap: u16, counted: bool) {
    loop {
        let [_, form] = token(pen, &mut from);
        match form {
            2 => to = to.wrapping_add(pen.clip.width), // 0x1725C, 0x17416
            4 => left_full(pen, &mut from, &mut to, skip), // 0x1726F, 0x17430
            6 => left_lead(pen, &mut from, &mut to, skip), // 0x17290, 0x17458
            8 => left_trail(pen, &mut from, &mut to, skip), // 0x172C5, 0x1749C
            0xA => left_ends(pen, &mut from, &mut to, skip), // 0x172F7, 0x174DB
            0xC => left_middle(pen, &mut from, &mut to, skip), // 0x1735F, 0x17545
            0xE => {
                // 0x173B6, 0x175B2
                if !left_parts(pen, &mut from, &mut to, skip) {
                    return;
                }
            }
            _ => return, // 0x172F6, 0x175B1
        }
        if counted && last_row(pen) {
            return;
        }
        to = to.wrapping_add(gap);
    }
}

/// `0x1726F`–`0x17281` and `0x17430`–`0x17442`, form 4 cut on the left: the
/// row's pixels behind the first `skip`, as many as the sprite's width at
/// `00D0h` has more than `skip`.
fn left_full(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, skip: u16) {
    pass(from, to, skip);
    let count = pen.clip.width.wrapping_sub(skip);
    pixels(pen, from, to, count);
}

/// `0x17290`–`0x172B6` and `0x17458`–`0x17485`, form 6 cut on the left: the
/// run less its first `skip` pixels, or nothing of a run no longer than
/// `skip`.
fn left_lead(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, skip: u16) {
    let [after, count] = words(pen, from);
    if skip >= count {
        pass(from, to, count); // 0x172AF, 0x1747E
    } else {
        pass(from, to, skip);
        bytes(pen, from, to, count.wrapping_sub(skip));
    }
    *to = to.wrapping_add(after);
}

/// `0x172C5`–`0x172E7` and `0x1749C`–`0x174C5`, form 8 cut on the left. A
/// run that begins behind the first `skip` columns is stored whole. Any
/// other loses the pixels before column `skip`, and nothing looks whether
/// it has that many: the count that is left is a word, and a run that ends
/// before column `skip` wraps it.
fn left_trail(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, skip: u16) {
    let [before, count] = words(pen, from);
    if skip <= before {
        *to = to.wrapping_add(before); // 0x172E4, 0x174C2
        bytes(pen, from, to, count);
    } else {
        *to = to.wrapping_add(skip);
        let lost = skip.wrapping_sub(before);
        *from = from.wrapping_add(lost);
        bytes(pen, from, to, count.wrapping_sub(lost));
    }
}

/// `0x172F7`–`0x17350` and `0x174DB`–`0x1752F`, form `0Ah` cut on the left.
/// Where the first run is shorter than `skip`, the second one loses what
/// `skip` has more than the first run and the pixels between the two; what
/// is left of its count is taken as a byte (`sub cx, bp ; xor ch, ch`,
/// `0x17313`, `0x174F7`).
fn left_ends(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, skip: u16) {
    let [between, count] = words(pen, from);
    if skip > count {
        pass(from, to, count);
        *to = to.wrapping_add(between);
        let left = skip.wrapping_sub(count);
        let mut more = single(pen, from);
        if left > between {
            // 0x1730F, 0x174F3
            let lost = left.wrapping_sub(between);
            pass(from, to, lost);
            more = more.wrapping_sub(lost) & 0xFF;
        }
        bytes(pen, from, to, more);
        return;
    }
    if skip == count {
        pass(from, to, count); // 0x17346, 0x17525
    } else {
        pass(from, to, skip); // 0x17329, 0x17514
        bytes(pen, from, to, count.wrapping_sub(skip));
    }
    *to = to.wrapping_add(between);
    let more = single(pen, from);
    bytes(pen, from, to, more);
}

/// `0x1735F`–`0x173A7` and `0x17545`–`0x1759B`, form `0Ch` cut on the left:
/// the run less what `skip` has more than the pixels before it, or nothing
/// of a run that ends at or before column `skip`.
fn left_middle(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, skip: u16) {
    let before = single(pen, from);
    *to = to.wrapping_add(before);
    let [after, count] = words(pen, from);
    if skip <= before {
        bytes(pen, from, to, count); // 0x173A1, 0x17595
    } else {
        let left = skip.wrapping_sub(before);
        if left >= count {
            pass(from, to, count); // 0x1738B, 0x17578
        } else {
            pass(from, to, left);
            bytes(pen, from, to, count.wrapping_sub(left));
        }
    }
    *to = to.wrapping_add(after);
}

/// `0x173B6`–`0x17407` and `0x175B2`–`0x1760A`, form `0Eh` cut on the left.
/// The parts are counted in a word: zero parts are `10000h`. Parts are
/// passed until one reaches column `skip`; that one is stored from that
/// column on, and the parts after it whole.
///
/// While it passes parts the original keeps `gap` on its stack and what is
/// left of `skip` in its place (`push dx`, `0x173C5`, `0x175C1`), and takes
/// it back where a part reaches column `skip` (`pop dx`, `0x173FA`,
/// `0x175FD`). A row whose parts all end before that column leaves it
/// there (`0x173E2`, `0x175DE`): the original goes on with the wrong gap
/// and returns from the sprite's end to the word it pushed. That is not
/// followed here; the answer is false and the drawing ends. No row that
/// fills the sprite's width is one of those: the clipping leaves `skip`
/// below the width.
fn left_parts(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, skip: u16) -> bool {
    let [before, mut parts] = words(pen, from);
    *to = to.wrapping_add(before);
    if skip > before {
        let mut left = skip.wrapping_sub(before);
        loop {
            // 0x173CA, 0x175C6
            let [after, count] = words(pen, from);
            if left < count {
                pass(from, to, left); // 0x173F0, 0x175F3
                bytes(pen, from, to, count.wrapping_sub(left));
                *to = to.wrapping_add(after);
                break;
            }
            pass(from, to, count);
            left = left.wrapping_sub(count);
            *to = to.wrapping_add(after);
            if left <= after {
                break;
            }
            left = left.wrapping_sub(after);
            parts = parts.wrapping_sub(1);
            if parts == 0 {
                return false;
            }
        }
        parts = parts.wrapping_sub(1); // 0x173FB, 0x175FE
        if parts == 0 {
            return true;
        }
    }
    loop {
        part(pen, from, to); // 0x173FE, 0x17601
        parts = parts.wrapping_sub(1);
        if parts == 0 {
            return true;
        }
    }
}

/// The token routines of the tables at `16BCh:0042h` (`0x17620`–`0x177D0`,
/// form 0 at `0x1768A`) and at `16BCh:0052h` (`0x177D1`–`0x179DD`, form 0 at
/// `0x1796D`): the rows of a sprite cut on the right. `shown` is `BX`, the
/// count of columns in the window, and `gap` is `DX`, what is left of a row
/// of the surface beside the whole sprite: `to` walks over the columns
/// behind the window too, and nothing is stored there.
///
/// The two groups are the same code but for the end of a row: the second
/// one, for a sprite cut at the bottom too (`counted`), counts the rows in
/// the cell at `00CCh` itself ([`last_row`]).
fn rows_right(pen: &mut Pen<'_>, mut from: u16, mut to: u16, shown: u16, gap: u16, counted: bool) {
    loop {
        let [_, form] = token(pen, &mut from);
        match form {
            2 => to = to.wrapping_add(pen.clip.width), // 0x17620, 0x177D1
            4 => right_full(pen, &mut from, &mut to, shown), // 0x17633, 0x177EB
            6 => right_lead(pen, &mut from, &mut to, shown), // 0x17655, 0x17814
            8 => right_trail(pen, &mut from, &mut to, shown), // 0x1768B, 0x17858
            0xA => right_ends(pen, &mut from, &mut to, shown), // 0x176C5, 0x178A0
            0xC => right_middle(pen, &mut from, &mut to, shown), // 0x17716, 0x178FF
            0xE => {
                // 0x1776F, 0x1796E
                if !right_parts(pen, &mut from, &mut to, shown) {
                    return;
                }
            }
            _ => return, // 0x1768A, 0x1796D
        }
        if counted && last_row(pen) {
            return;
        }
        to = to.wrapping_add(gap);
    }
}

/// `0x17633`–`0x17646` and `0x177EB`–`0x177FE`, form 4 cut on the right: the
/// row's first `shown` pixels; the rest of the sprite's width at `00D0h`
/// is passed.
fn right_full(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, shown: u16) {
    pixels(pen, from, to, shown);
    let beyond = pen.clip.width.wrapping_sub(shown);
    pass(from, to, beyond);
}

/// `0x17655`–`0x1767B` and `0x17814`–`0x17841`, form 6 cut on the right:
/// the run, or its first `shown` pixels where it is longer.
fn right_lead(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, shown: u16) {
    let [after, count] = words(pen, from);
    if shown >= count {
        bytes(pen, from, to, count); // 0x17678, 0x1783E
    } else {
        bytes(pen, from, to, shown);
        pass(from, to, count.wrapping_sub(shown));
    }
    *to = to.wrapping_add(after);
}

/// `0x1768B`–`0x176B6` and `0x17858`–`0x1788A`, form 8 cut on the right.
/// Nothing of a run that begins at or behind column `shown`. Of any other
/// the pixels up to that column are stored, and nothing looks whether the
/// run has that many: what is passed after them is the run's count less
/// theirs, as a word.
fn right_trail(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, shown: u16) {
    let [before, count] = words(pen, from);
    *to = to.wrapping_add(before);
    if before >= shown {
        pass(from, to, count); // 0x176AF, 0x17883
    } else {
        let seen = shown.wrapping_sub(before);
        bytes(pen, from, to, seen);
        pass(from, to, count.wrapping_sub(seen));
    }
}

/// `0x176C5`–`0x17707` and `0x178A0`–`0x178E9`, form `0Ah` cut on the
/// right: the first run up to column `shown`, and of the second one the
/// pixels before that column, without a look at whether it has that many.
fn right_ends(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, shown: u16) {
    let [between, count] = words(pen, from);
    if shown > count {
        let left = shown.wrapping_sub(count);
        bytes(pen, from, to, count);
        *to = to.wrapping_add(between);
        if left > between {
            // 0x176D8, 0x178B3
            let seen = left.wrapping_sub(between);
            let more = single(pen, from);
            bytes(pen, from, to, seen);
            pass(from, to, more.wrapping_sub(seen));
            return;
        }
    } else {
        bytes(pen, from, to, shown); // 0x176F3, 0x178D5
        pass(from, to, count.wrapping_sub(shown));
        *to = to.wrapping_add(between);
    }
    let more = single(pen, from); // 0x17701, 0x178E3
    pass(from, to, more);
}

/// `0x17716`–`0x17760` and `0x178FF`–`0x17957`, form `0Ch` cut on the
/// right: the run up to column `shown`, or nothing of a run that begins at
/// or behind it.
fn right_middle(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, shown: u16) {
    let before = single(pen, from);
    *to = to.wrapping_add(before);
    let [after, count] = words(pen, from);
    if before >= shown {
        pass(from, to, count); // 0x17756, 0x1794D
    } else {
        let left = shown.wrapping_sub(before);
        if left >= count {
            bytes(pen, from, to, count); // 0x17744, 0x17934
        } else {
            bytes(pen, from, to, left);
            pass(from, to, count.wrapping_sub(left));
        }
    }
    *to = to.wrapping_add(after);
}

/// `0x1776F`–`0x177C2` and `0x1796E`–`0x179C8`, form `0Eh` cut on the
/// right. The parts are counted in a word: zero parts are `10000h`. Parts
/// are stored until one reaches column `shown`; that one is stored up to
/// that column, and the parts after it are passed.
///
/// While it stores parts the original keeps `gap` on its stack and what is
/// left of `shown` in its place (`push dx`, `0x1777E`, `0x1797D`), and
/// takes it back where a part reaches column `shown` (`pop dx`, `0x177B1`,
/// `0x179B7`). A row whose parts all end before that column leaves it
/// there (`0x17797`, `0x17996`): the original goes on with the wrong gap
/// and returns from the sprite's end to the word it pushed. That is not
/// followed here; the answer is false and the drawing ends. No row that
/// fills the sprite's width is one of those: the clipping leaves `shown`
/// below the width.
fn right_parts(pen: &mut Pen<'_>, from: &mut u16, to: &mut u16, shown: u16) -> bool {
    let [before, mut parts] = words(pen, from);
    *to = to.wrapping_add(before);
    if before < shown {
        let mut left = shown.wrapping_sub(before);
        loop {
            // 0x17783, 0x17982
            let [after, count] = words(pen, from);
            if left < count {
                bytes(pen, from, to, left); // 0x177A5, 0x179AB
                pass(from, to, count.wrapping_sub(left));
                *to = to.wrapping_add(after);
                break;
            }
            left = left.wrapping_sub(count);
            bytes(pen, from, to, count);
            *to = to.wrapping_add(after);
            if left <= after {
                break;
            }
            left = left.wrapping_sub(after);
            parts = parts.wrapping_sub(1);
            if parts == 0 {
                return false;
            }
        }
        parts = parts.wrapping_sub(1); // 0x177B2, 0x179B8
        if parts == 0 {
            return true;
        }
    }
    loop {
        // 0x177B5, 0x179BB
        let [after, count] = words(pen, from);
        pass(from, to, count);
        *to = to.wrapping_add(after);
        parts = parts.wrapping_sub(1);
        if parts == 0 {
            return true;
        }
    }
}

/// A sprite whose stored pixels take another color, and the place the
/// routine has come to in it (`DS:SI`).
struct Tint<'a> {
    /// The sprite from its first byte on.
    sprite: &'a mut [u8],
    at: u16,
    /// What is added to a pixel (`DL`).
    delta: u8,
}

impl Tint<'_> {
    /// The byte at the place, which moves on (`lodsb`).
    fn byte(&mut self) -> u8 {
        let byte = self.sprite.get(usize::from(self.at)).copied().unwrap_or(0);
        self.at = self.at.wrapping_add(1);
        byte
    }

    /// The word at the place, which moves on (`lodsw`).
    fn word(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }

    /// Passes `count` bytes.
    fn pass(&mut self, count: u16) {
        self.at = self.at.wrapping_add(count);
    }

    /// Adds to `count` pixels from the place on, which moves behind them.
    /// The original counts down to zero after each pixel, so that a count
    /// of zero stands for `10000h` pixels: every byte of the segment.
    fn add(&mut self, count: u16) {
        let mut left = count;
        loop {
            if let Some(pixel) = self.sprite.get_mut(usize::from(self.at)) {
                *pixel = pixel.wrapping_add(self.delta);
            }
            self.at = self.at.wrapping_add(1);
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
    }

    /// A count of pixels in a byte at the place, and those pixels.
    fn run(&mut self) {
        let count = self.byte();
        self.add(u16::from(count));
    }
}

/// `16BCh:1175h(sprite, delta)` (`0x17D35`–`0x17D49`, its work at
/// `0x17D03`–`0x17D34`): adds `delta` to every pixel a sprite stores.
///
/// A sprite of kind 0 has the low word of its width times its height
/// pixels from `+8` on. Any other kind is read as the rows of tokens of
/// kind 1 (see [`coded`]), by the routines of the table at `16BCh:1092h`:
/// the low byte of a row's first word is not read, the counts of pixels
/// left as they are are passed, and the pixels that follow a count take
/// the color. A full row (form 4, `0x17C6E`) has as many pixels as the
/// sprite is wide; form `0Eh` (`0x17CE5`) counts its parts in the high
/// byte of that width, so that zero parts are `100h` and the width keeps
/// only its low byte from there on.
///
/// A high byte that is none of the forms is not followed here: the
/// original jumps through whatever word lies at that place of its table.
pub(crate) fn recolor(sprite: &mut [u8], delta: u8) {
    let mut tint = Tint {
        sprite,
        at: 0,
        delta,
    };
    let tint = &mut tint;
    let mut width = tint.word();
    let height = tint.word();
    let kind = tint.byte();
    tint.pass(3);
    if kind == 0 {
        tint.add(width.wrapping_mul(height)); // 0x17D26
        return;
    }
    loop {
        // 0x17D13 and the end of every routine of the table.
        let [_, form] = tint.word().to_le_bytes();
        match form {
            2 => {}               // 0x17C62
            4 => tint.add(width), // 0x17C6E
            6 | 8 => {
                // 0x17C82, 0x17C99
                tint.pass(1);
                tint.run();
            }
            0xA => {
                // 0x17CAF
                tint.pass(1);
                tint.run();
                tint.run();
            }
            0xC => {
                // 0x17CCE
                tint.pass(2);
                tint.run();
            }
            0xE => {
                // 0x17CE5
                tint.pass(1);
                let mut parts = tint.byte();
                loop {
                    tint.pass(1);
                    tint.run();
                    parts = parts.wrapping_sub(1);
                    if parts == 0 {
                        break;
                    }
                }
                width &= 0xFF;
            }
            _ => return, // 0x17C98 for form 0
        }
    }
}

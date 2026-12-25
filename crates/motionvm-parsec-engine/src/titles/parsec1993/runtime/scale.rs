//! Sprites scaled: routines of segment `0FD5h`.
//!
//! The pixels read and the pixels stored are one byte each, row after row.
//! A side is scaled in one of four ways, by how the count of pixels stored
//! stands to the count read: the same, more, fewer but more than half as
//! many, and half as many or fewer. Each way has a routine that stores a
//! row and one that stores the rows, and each of those a second one that
//! stores from the far end backwards, which mirrors the side.
//!
//! The original reads and stores through far pointers and keeps its state
//! in the words `0000h` to `0017h` of its own segment. Here the sprite read
//! and the sprite stored are each the bytes from their first on, a place
//! is one of the two and a word counted from its first byte, which turns
//! over as the far pointer's offset does, and what lies past the bytes
//! handed in reads as zero and is not stored.

/// A place in the sprite read, part 0, or in the sprite stored, part 1.
#[derive(Clone, Copy, PartialEq, Eq)]
struct At {
    part: u16,
    off: u16,
}

impl At {
    /// The place `n` bytes on.
    fn at(self, n: u16) -> Self {
        Self {
            off: self.off.wrapping_add(n),
            ..self
        }
    }
}

/// The words the original keeps at `0FD5h:0000h` to `0017h`.
#[derive(Default)]
struct State {
    /// `0000h` and `0002h`: how many bytes lie from one row to the next,
    /// in the pixels read and in the pixels stored.
    from_pitch: u16,
    to_pitch: u16,
    /// `0004h` and `0006h`: how many pixels a row read has, and how many
    /// rows are read.
    from_width: u16,
    from_height: u16,
    /// `0008h`: how many pixels a row stored has.
    to_width: u16,
    /// `000Ah`: how many rows are still to store.
    rows_left: u16,
    /// `000Ch`: the step along a row read for each pixel stored. See
    /// [`columns`] for its forms.
    across: u16,
    /// `000Eh` and `0010h`: the step down the rows read for each row
    /// stored, and the sum of the steps' fractions. See the routines of
    /// [`ROWS_TABLE`] for their forms.
    down: u16,
    down_sum: u16,
    /// `0012h` and `0014h`: which part the pixels read and the pixels
    /// stored lie in, kept where rows are stored more than once; the
    /// original keeps their segments.
    from_segment: u16,
    to_segment: u16,
    /// `0016h`: first the place of a word in the table at `0FD5h:0018h`,
    /// then that word, the routine that stores a row.
    row: u16,
}

/// The sprite read, the sprite stored and the state.
struct Pen<'a> {
    sprite: &'a [u8],
    out: &'a mut [u8],
    state: State,
}

impl Pen<'_> {
    /// The byte at a place.
    fn read(&self, at: At) -> u8 {
        let bytes: &[u8] = if at.part == 0 { self.sprite } else { self.out };
        bytes.get(usize::from(at.off)).copied().unwrap_or(0)
    }

    /// The word at a place.
    fn read_word(&self, at: At) -> u16 {
        u16::from_le_bytes([self.read(at), self.read(at.at(1))])
    }

    /// Stores a byte of the sprite stored; nothing is stored in the
    /// sprite read.
    fn write(&mut self, at: At, v: u8) {
        if at.part != 0
            && let Some(byte) = self.out.get_mut(usize::from(at.off))
        {
            *byte = v;
        }
    }

    /// Stores a word.
    fn write_word(&mut self, at: At, v: u16) {
        let [low, high] = v.to_le_bytes();
        self.write(at, low);
        self.write(at.at(1), high);
    }
}

/// A routine that stores one row, with the pixels read at `DS:SI` and the
/// place to store at `ES:DI`. Each leaves both registers as they were.
type Row = fn(&mut Pen<'_>, At, At);

/// A routine that stores the rows, with the pixels read at `DS:SI`, the
/// place of the first row stored at `ES:DI`, and the step in `AX`.
type Rows = fn(&mut Pen<'_>, At, At, u16);

/// The eight words of the table at `0FD5h:0018h`, each with the routine at
/// that offset of the segment. The word's place is 2 where the row is
/// mirrored, plus 0 for as many pixels stored as read, 4 for more, 8 for
/// fewer but more than half as many, and `0Ch` for half as many or fewer.
const ROW_TABLE: [(u16, Row); 8] = [
    (0x032C, same_row),
    (0x033B, same_row_mirrored),
    (0x034F, wider_row),
    (0x036E, wider_row_mirrored),
    (0x038E, narrower_row),
    (0x03AE, narrower_row_mirrored),
    (0x03CF, thinned_row),
    (0x03F9, thinned_row_mirrored),
];

/// The routines the eight words of the table at `0FD5h:0028h` name: `00EEh`,
/// `011Ch`, `0240h`, `02A4h`, `0105h`, `01AEh`, `0272h` and `02E8h`. The
/// word's place is 8 where the rows are stored from the last one upwards,
/// plus 0 for as many rows stored as read, 2 for more, 4 for fewer but more
/// than half as many, and 6 for half as many or fewer.
const ROWS_TABLE: [Rows; 8] = [
    same_rows,
    more_rows,
    fewer_rows,
    thinned_rows,
    same_rows_up,
    more_rows_up,
    fewer_rows_up,
    thinned_rows_up,
];

/// `cdq ; xor ax, dx ; sub ax, dx`: a word's magnitude as a signed number,
/// and a word with all bits set where it is negative and none else.
/// `8000h` stays `8000h`.
fn magnitude(v: u16) -> (u16, u16) {
    let sign = if v.cast_signed() < 0 { 0xFFFF } else { 0 };
    (with_sign(v, sign), sign)
}

/// `xor ax, cx ; sub ax, cx`: `v` negated where `sign` has all bits set.
fn with_sign(v: u16, sign: u16) -> u16 {
    (v ^ sign).wrapping_sub(sign)
}

/// `div cx` on `DX:AX` where `DX` is below `CX`: the quotient, which fits
/// a word.
fn divide(high: u16, low: u16, by: u16) -> u16 {
    let all = (u32::from(high) << 16) | u32::from(low);
    let [first, second, ..] = (all / u32::from(by)).to_le_bytes();
    u16::from_le_bytes([first, second])
}

/// `0x0FDB2`–`0x0FDC2` with `0x0FDD9`, and `0x0FE24`–`0x0FE34` with
/// `0x0FE37`: `read` over `stored` in 256ths, or `FFFFh` where the high
/// byte of `read` is not below `stored`.
fn coarse(read: u16, stored: u16) -> u16 {
    let [low, high] = read.to_le_bytes();
    if u16::from(high) < stored {
        divide(u16::from(high), u16::from_le_bytes([0, low]), stored)
    } else {
        0xFFFF // 0x0FDBE, 0x0FE30
    }
}

/// One byte from `from` to `to`; both then stand behind it (`movsb`).
fn byte(pen: &mut Pen<'_>, from: &mut At, to: &mut At) {
    let b = pen.read(*from);
    pen.write(*to, b);
    *from = from.at(1);
    *to = to.at(1);
}

/// One byte from `from` to `to`; both then stand before it (`movsb` with
/// the direction flag set).
fn byte_back(pen: &mut Pen<'_>, from: &mut At, to: &mut At) {
    let b = pen.read(*from);
    pen.write(*to, b);
    *from = from.at(0xFFFF);
    *to = to.at(0xFFFF);
}

/// `count` bytes from `from` to `to` (`rep movsb`).
fn bytes(pen: &mut Pen<'_>, from: &mut At, to: &mut At, count: u16) {
    for _ in 0..count {
        byte(pen, from, to);
    }
}

/// One word from `from` to `to`, read whole and then stored (`movsw`).
fn word(pen: &mut Pen<'_>, from: At, to: At) {
    let w = pen.read_word(from);
    pen.write_word(to, w);
}

/// `0FD5h:04C0h(sprite, out, room, x_scale, y_scale)` (`0x10210`–`0x102AD`):
/// stores at `out` the sprite at `sprite` with its sides scaled, and returns
/// how many bytes that sprite takes, its eight bytes of header counted; or
/// zero, with no pixel stored, where it does not scale.
///
/// A sprite is a word of width, a word of height, four bytes that are
/// passed on, and from `+8` its pixels. A scale is a signed count of
/// 256ths; `8000h` counts as 128 times. A scaled side is the side times the
/// scale's magnitude, plus `7Fh`, shifted right by 8: a half is rounded
/// down. A negative `x_scale` mirrors the sprite left to right and a
/// negative `y_scale` top to bottom.
///
/// The words at `out` and `out + 2` are first set to `FFFFh`. They stay so
/// where the scaled width does not fit a word (`0x1024F`). The scaled width
/// is then stored at `out` and stays there on every later way out. Where
/// the scaled height does not fit a word (`0x10272`) the word at `out + 2`
/// stays `FFFFh`; else it takes the scaled height. Zero is then returned
/// where the product of the two does not fit a word (`0x1027A`), where it
/// is zero (`0x1027E`), where it is above `FFF7h` (`0x10283`), and where
/// it plus 8 is above `room`, unsigned (`0x10288`). Only past all of these
/// are the four bytes at `sprite + 4` copied and the pixels stored.
///
/// The cells at `0FD5h:0000h` and `0004h` take the sprite's width and
/// `0006h` its height on every way; `0002h` takes the scaled width once it
/// fits. A row stored is as far from the next as it is wide.
///
/// A scaled side above `8000h` is taken for its two's complement by
/// [`stretch`], which reads the sign of the side in bit 15: `10000h` less
/// the side is stored, mirrored where the scale is positive and not
/// mirrored where it is negative, while the header and the answer keep the
/// side as it was scaled. A side of `8000h` is stored mirrored for either
/// sign.
///
/// In the original `DX` is `FFFFh` beside an answer that is not zero and
/// zero beside zero, and the direction flag is left set where the last row
/// stored was made by a mirroring row routine.
pub(crate) fn scale(sprite: &[u8], out: &mut [u8], room: u16, x_scale: u16, y_scale: u16) -> u16 {
    let mut pen = Pen {
        sprite,
        out,
        state: State::default(),
    };
    let pen = &mut pen;
    let (sprite, out) = (At { part: 0, off: 0 }, At { part: 1, off: 0 });
    let width = pen.read_word(sprite); // 0x1021A
    pen.state.from_width = width;
    pen.state.from_pitch = width;
    let height = pen.read_word(sprite.at(2));
    pen.state.from_height = height;
    pen.write_word(out, 0xFFFF); // 0x1022B
    pen.write_word(out.at(2), 0xFFFF);
    let (across, mirror) = magnitude(x_scale);
    let Some(columns) = scaled(across, pen.state.from_width) else {
        return 0; // 0x1024F
    };
    pen.state.to_pitch = columns;
    pen.write_word(out, columns); // 0x10255
    let (down, flip) = magnitude(y_scale);
    let Some(rows) = scaled(down, pen.state.from_height) else {
        return 0; // 0x10272
    };
    pen.write_word(out.at(2), rows); // 0x10274
    let pixels = u32::from(rows).wrapping_mul(u32::from(pen.state.to_pitch));
    let Ok(pixels) = u16::try_from(pixels) else {
        return 0; // 0x1027A
    };
    if pixels == 0 {
        return 0; // 0x1027E
    }
    let (size, carry) = pixels.overflowing_add(8);
    if carry || room < size {
        return 0; // 0x10283, 0x10288
    }
    // 0x1028B: the two sides with the signs of their scales.
    let width = with_sign(pen.state.to_pitch, mirror);
    let height = with_sign(pen.read_word(out.at(2)), flip);
    word(pen, sprite.at(4), out.at(4)); // 0x1029D
    word(pen, sprite.at(6), out.at(6));
    stretch(pen, sprite.at(8), out.at(8), width, height);
    size
}

/// `0FD5h:0430h(from, to, width, height, pitch, …)` (`0x10180`–`0x101B5`)
/// and `0FD5h:0470h(image, out, 0)` (`0x101C0`–`0x1020F`): the pixels at
/// `from`, a width and a height of them, stored at `out` in another size.
/// The first is handed what the second reads ahead of the pixels.
pub(crate) fn resize(from: &[u8], out: &mut [u8], of: (u16, u16), size: (u16, u16)) {
    let mut pen = Pen {
        sprite: from,
        out,
        state: State::default(),
    };
    pen.state.from_width = of.0;
    pen.state.from_pitch = of.0;
    pen.state.from_height = of.1;
    pen.state.to_pitch = size.0;
    let (from, to) = (At { part: 0, off: 0 }, At { part: 1, off: 0 });
    stretch(&mut pen, from, to, size.0, size.1);
}

/// `0x1023D`–`0x10250` and `0x10260`–`0x10273`: the side in the cell at
/// `side` times `scale`, plus `7Fh`, shifted right by 8; nothing where that
/// does not fit a word.
fn scaled(scale: u16, side: u16) -> Option<u16> {
    let product = u32::from(scale)
        .wrapping_mul(u32::from(side))
        .wrapping_add(0x7F);
    let [_, low, high, over] = product.to_le_bytes();
    (over == 0).then(|| u16::from_le_bytes([low, high]))
}

/// `0x0FD88`–`0x0FE3D`, with the pixels read at `DS:SI`, the place to store
/// at `ES:DI`, and in `AX` and `BX` the width and the height to store as
/// signed numbers, a negative one for a mirrored side: stores the pixels
/// scaled. The pixels read are described by the cells `0000h`, `0004h` and
/// `0006h`, and `0002h` holds how far a row stored is from the next.
fn stretch(pen: &mut Pen<'_>, from: At, to: At, width: u16, height: u16) {
    columns(pen, width);
    rows(pen, from, to, height);
}

/// `0x0FD88`–`0x0FDEE`: what a row routine needs. `0008h` takes the
/// magnitude of `width`, the count of pixels stored a row; `000Ch` the
/// step; and `0016h` the word of the table at `0FD5h:0018h` for the way the
/// row is made. The step, by how the count read at `0004h` stands to the
/// count stored:
///
/// - below it: the count read over the count stored as a fraction of
///   `10000h`;
/// - the same: no step, the cell takes the count stored;
/// - above it and below twice it: the count read over the count stored,
///   less 1, as a fraction of `10000h` with its lowest bit clear;
/// - else: the count read over the count stored in 256ths (see [`coarse`]).
///
/// Twice the count stored is taken as a word, so that for `8000h` pixels
/// stored the third way is never taken.
fn columns(pen: &mut Pen<'_>, width: u16) {
    let (stored, mirror) = magnitude(width);
    pen.state.to_width = stored;
    pen.state.row = mirror & 2;
    let read = pen.state.from_width;
    let across = if read < stored {
        pen.state.row = pen.state.row.wrapping_add(4); // 0x0FDD1
        divide(read, 0, stored)
    } else if read == stored {
        stored // 0x0FDA4: `AX` passes as it is.
    } else if read < stored << 1 {
        pen.state.row = pen.state.row.wrapping_add(8); // 0x0FDC3
        divide(read, 0, stored << 1) << 1
    } else {
        pen.state.row = pen.state.row.wrapping_add(0xC); // 0x0FDAC
        coarse(read, stored)
    };
    pen.state.across = across;
    // 0x0FDE0: the place is one of the eight the table has.
    let place = pen.state.row;
    let (routine, _) = ROW_TABLE[usize::from(place >> 1)];
    pen.state.row = routine;
}

/// `0x0FDEF`–`0x0FE3D`: stores the rows through the routine of the table
/// at `0FD5h:0028h` for the way they are made. `000Ah` takes the magnitude
/// of `height`, the count of rows stored. For a negative `height` the rows
/// are stored from the last one's place upwards. The step the routine
/// gets, by how the count of rows read at `0006h` stands to the count
/// stored:
///
/// - below it: the count read over the count stored as a fraction of
///   `10000h`;
/// - the same: the count stored, which the routine does not read;
/// - above it and below twice it: half the count read over the count
///   stored as a fraction of `10000h`;
/// - else: the count read over the count stored in 256ths (see [`coarse`]).
///
/// Twice the count stored is taken as a word, as in [`columns`].
fn rows(pen: &mut Pen<'_>, from: At, mut to: At, height: u16) {
    let (stored, flip) = magnitude(height);
    pen.state.rows_left = stored;
    let mut place = flip & 8;
    if place != 0 {
        // 0x0FE01
        let pitch = pen.state.to_pitch;
        to = to.at(stored.wrapping_sub(1).wrapping_mul(pitch));
    }
    let read = pen.state.from_height;
    let step = if read == stored {
        stored // 0x0FE14: `AX` passes as it is.
    } else if read < stored {
        place = place.wrapping_add(2); // 0x0FE18
        divide(read, 0, stored)
    } else if read < stored << 1 {
        place = place.wrapping_add(4); // 0x0FE20
        divide(read, 0, stored << 1)
    } else {
        place = place.wrapping_add(6);
        coarse(read, stored)
    };
    ROWS_TABLE[usize::from(place >> 1)](pen, from, to, step); // 0x0FE39
}

/// `call word ptr cs:[0016h]`: the row routine the cell names stores a
/// row. A word that is none of the table's is not followed.
fn row(pen: &mut Pen<'_>, from: At, to: At) {
    let named = pen.state.row;
    if let Some((_, routine)) = ROW_TABLE.iter().find(|(at, _)| *at == named) {
        routine(pen, from, to);
    }
}

/// `dec word ptr cs:[000Ah]`: one row fewer is to store. Says whether
/// none is left.
fn last_row(pen: &mut Pen<'_>) -> bool {
    let left = pen.state.rows_left.wrapping_sub(1);
    pen.state.rows_left = left;
    left == 0
}

/// `add word ptr cs:[0010h], ax`: the step added to the sum. Says whether
/// the sum carries.
fn step_carries(pen: &mut Pen<'_>, step: u16) -> bool {
    let (sum, carry) = pen.state.down_sum.overflowing_add(step);
    pen.state.down_sum = sum;
    carry
}

/// `0x0FE3E`–`0x0FE54`: as many rows stored as read, downwards. Zero rows
/// are `10000h`.
fn same_rows(pen: &mut Pen<'_>, mut from: At, mut to: At, _step: u16) {
    loop {
        row(pen, from, to);
        from = from.at(pen.state.from_pitch);
        to = to.at(pen.state.to_pitch);
        if last_row(pen) {
            return;
        }
    }
}

/// `0x0FE55`–`0x0FE6B`: as many rows stored as read, upwards.
fn same_rows_up(pen: &mut Pen<'_>, mut from: At, mut to: At, _step: u16) {
    loop {
        row(pen, from, to);
        from = from.at(pen.state.from_pitch);
        to = to.at(pen.state.to_pitch.wrapping_neg());
        if last_row(pen) {
            return;
        }
    }
}

/// `0x0FE6C`–`0x0FEFD`: more rows stored than read, downwards. `0012h` and
/// `0014h` take the two segments, `000Eh` the step and `0010h` half of it.
/// After each row made of a row read, the step is added to the sum at
/// `0010h` until it carries, and for each time it does not, the row stored
/// last is copied to the place of the next, `0008h` bytes of it. The step
/// is added once more after the last row made of a row read.
fn more_rows(pen: &mut Pen<'_>, mut from: At, mut to: At, step: u16) {
    pen.state.from_segment = from.part;
    pen.state.to_segment = to.part;
    pen.state.down = step;
    pen.state.down_sum = step >> 1;
    loop {
        row(pen, from, to); // 0x0FE80, 0x0FEDC
        from = from.at(pen.state.from_pitch);
        let down = pen.state.down;
        if step_carries(pen, down) {
            to = to.at(pen.state.to_pitch); // 0x0FE95, 0x0FEF1
            if last_row(pen) {
                return;
            }
            continue;
        }
        // 0x0FEA2
        if last_row(pen) {
            return;
        }
        let stored = pen.state.to_segment;
        let pitch = pen.state.to_pitch;
        let width = pen.state.to_width;
        loop {
            // 0x0FEBA
            let mut last = At {
                off: to.off,
                part: stored,
            };
            to = to.at(pitch);
            bytes(pen, &mut last, &mut to, width);
            if last_row(pen) {
                return;
            }
            to = to.at(width.wrapping_neg());
            if step_carries(pen, down) {
                break;
            }
        }
        // 0x0FED3
        from.part = pen.state.from_segment;
        to = to.at(pitch);
    }
}

/// `0x0FEFE`–`0x0FF8F`: more rows stored than read, upwards; else as
/// [`more_rows`].
fn more_rows_up(pen: &mut Pen<'_>, mut from: At, mut to: At, step: u16) {
    pen.state.from_segment = from.part;
    pen.state.to_segment = to.part;
    pen.state.down = step;
    pen.state.down_sum = step >> 1;
    loop {
        row(pen, from, to); // 0x0FF12, 0x0FF6E
        from = from.at(pen.state.from_pitch);
        let down = pen.state.down;
        if step_carries(pen, down) {
            to = to.at(pen.state.to_pitch.wrapping_neg()); // 0x0FF27, 0x0FF83
            if last_row(pen) {
                return;
            }
            continue;
        }
        // 0x0FF34
        if last_row(pen) {
            return;
        }
        let stored = pen.state.to_segment;
        let pitch = pen.state.to_pitch;
        let width = pen.state.to_width;
        loop {
            // 0x0FF4C
            let mut last = At {
                off: to.off,
                part: stored,
            };
            to = to.at(pitch.wrapping_neg());
            bytes(pen, &mut last, &mut to, width);
            if last_row(pen) {
                return;
            }
            to = to.at(width.wrapping_neg());
            if step_carries(pen, down) {
                break;
            }
        }
        // 0x0FF65
        to = to.at(pitch.wrapping_neg());
        from.part = pen.state.from_segment;
    }
}

/// `0x0FF90`–`0x0FFC1`: fewer rows stored than read and more than half as
/// many, downwards. `0010h` takes the step as it comes and `000Eh` twice
/// it, as a word. After each row but the last the step at `000Eh` is added
/// to the sum, and a second row read is passed over where it carries.
fn fewer_rows(pen: &mut Pen<'_>, mut from: At, mut to: At, step: u16) {
    pen.state.down_sum = step;
    pen.state.down = step << 1;
    loop {
        row(pen, from, to); // 0x0FF9A
        if last_row(pen) {
            return;
        }
        to = to.at(pen.state.to_pitch);
        let pitch = pen.state.from_pitch;
        from = from.at(pitch);
        let down = pen.state.down;
        if step_carries(pen, down) {
            from = from.at(pitch); // 0x0FFBD
        }
    }
}

/// `0x0FFC2`–`0x0FFF3`: fewer rows stored than read and more than half as
/// many, upwards; else as [`fewer_rows`].
fn fewer_rows_up(pen: &mut Pen<'_>, mut from: At, mut to: At, step: u16) {
    pen.state.down_sum = step;
    pen.state.down = step << 1;
    loop {
        row(pen, from, to); // 0x0FFCC
        if last_row(pen) {
            return;
        }
        to = to.at(pen.state.to_pitch.wrapping_neg());
        let pitch = pen.state.from_pitch;
        from = from.at(pitch);
        let down = pen.state.down;
        if step_carries(pen, down) {
            from = from.at(pitch); // 0x0FFEF
        }
    }
}

/// `0x0FFF4`–`0x10037`: half as many rows stored as read or fewer,
/// downwards. `000Eh` takes the step, rows in 256ths, and the byte at
/// `0010h` zero; the byte at `0011h` is left as it is. After each row but
/// the last the step is added to the byte at `0010h` as a word, which
/// wraps; the sum's low byte goes back to `0010h`, and as many rows read
/// are passed over as its high byte says.
fn thinned_rows(pen: &mut Pen<'_>, mut from: At, mut to: At, step: u16) {
    pen.state.down = step;
    pen.state.down_sum &= 0xFF00; // 0x0FFF8
    loop {
        row(pen, from, to); // 0x0FFFE, 0x1002B
        if last_row(pen) {
            return;
        }
        // 0x1000B
        let sum = (pen.state.down_sum & 0xFF).wrapping_add(pen.state.down);
        let [low, whole] = sum.to_le_bytes();
        pen.state.down_sum = (pen.state.down_sum & 0xFF00) | u16::from(low);
        from = from.at(u16::from(whole).wrapping_mul(pen.state.from_pitch));
        to = to.at(pen.state.to_pitch);
    }
}

/// `0x10038`–`0x1007B`: half as many rows stored as read or fewer,
/// upwards; else as [`thinned_rows`].
fn thinned_rows_up(pen: &mut Pen<'_>, mut from: At, mut to: At, step: u16) {
    pen.state.down = step;
    pen.state.down_sum &= 0xFF00; // 0x1003C
    loop {
        row(pen, from, to); // 0x10042, 0x1006F
        if last_row(pen) {
            return;
        }
        // 0x1004F
        let sum = (pen.state.down_sum & 0xFF).wrapping_add(pen.state.down);
        let [low, whole] = sum.to_le_bytes();
        pen.state.down_sum = (pen.state.down_sum & 0xFF00) | u16::from(low);
        from = from.at(u16::from(whole).wrapping_mul(pen.state.from_pitch));
        to = to.at(pen.state.to_pitch.wrapping_neg());
    }
}

/// `0x1007C`–`0x1008A`: the row as it is, `0008h` bytes.
fn same_row(pen: &mut Pen<'_>, mut from: At, mut to: At) {
    let width = pen.state.to_width;
    bytes(pen, &mut from, &mut to, width);
}

/// `0x1008B`–`0x1009E`: the row as it is, read forwards and stored from
/// its last place backwards. Zero pixels are `10000h`. Returns with the
/// direction flag set.
fn same_row_mirrored(pen: &mut Pen<'_>, mut from: At, to: At) {
    let width = pen.state.to_width;
    let mut to = to.at(width).at(0xFFFF);
    let mut left = width;
    loop {
        let b = pen.read(from); // 0x10096
        from = from.at(1);
        pen.write(to, b);
        to = to.at(0xFFFF);
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x1009F`–`0x100BD`: more pixels stored than read. The sum begins at
/// half the step; after each pixel stored the step is added, and the next
/// pixel read is gone on to where the sum carries. Zero pixels are
/// `10000h`.
fn wider_row(pen: &mut Pen<'_>, mut from: At, mut to: At) {
    let step = pen.state.across;
    let mut left = pen.state.to_width;
    let mut sum = step >> 1;
    loop {
        byte(pen, &mut from, &mut to); // 0x100B1
        let (next, carry) = sum.overflowing_add(step);
        sum = next;
        from = from.at(0xFFFF).at(u16::from(carry));
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x100BE`–`0x100DD`: more pixels stored than read, stored from the
/// row's last place backwards; else as [`wider_row`]. Returns with the
/// direction flag set.
fn wider_row_mirrored(pen: &mut Pen<'_>, mut from: At, to: At) {
    let step = pen.state.across;
    let mut left = pen.state.to_width;
    let mut to = to.at(left).at(0xFFFF);
    let mut sum = step >> 1;
    loop {
        byte_back(pen, &mut from, &mut to); // 0x100D2
        let (next, carry) = sum.overflowing_add(step);
        sum = next;
        from = from.at(1).at(u16::from(carry));
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x100DE`–`0x100FD`: fewer pixels stored than read and more than half
/// as many. The sum begins at half the step with its top bit set; after
/// each pixel stored the step is added, and a second pixel read is passed
/// over where the sum carries. Zero pixels are `10000h`.
fn narrower_row(pen: &mut Pen<'_>, mut from: At, mut to: At) {
    let step = pen.state.across;
    let mut left = pen.state.to_width;
    let mut sum = (step >> 1) | 0x8000;
    loop {
        byte(pen, &mut from, &mut to); // 0x100F1
        let (next, carry) = sum.overflowing_add(step);
        sum = next;
        from = from.at(u16::from(carry));
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x100FE`–`0x1011E`: fewer pixels stored than read and more than half
/// as many, stored from the row's last place backwards; else as
/// [`narrower_row`]. Returns with the direction flag set.
fn narrower_row_mirrored(pen: &mut Pen<'_>, mut from: At, to: At) {
    let step = pen.state.across;
    let mut left = pen.state.to_width;
    let mut to = to.at(left).at(0xFFFF);
    let mut sum = (step >> 1) | 0x8000;
    loop {
        byte_back(pen, &mut from, &mut to); // 0x10113
        let (next, carry) = sum.overflowing_add(step);
        sum = next;
        from = from.at(2).at(u16::from(carry));
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x1011F`–`0x10148`: half as many pixels stored as read or fewer. The
/// step's high byte counts whole pixels and its low byte 256ths. The first
/// pixel stored is the row's first; the second is read half the whole
/// pixels on from there, rounded down, and that half is also what the sum
/// of 256ths begins at. After each further pixel stored the 256ths are
/// added to the sum, a byte, and the whole pixels and the sum's carry to
/// the place read. One pixel is stored alone; zero pixels are `10000h`.
fn thinned_row(pen: &mut Pen<'_>, mut from: At, mut to: At) {
    let [part, whole] = pen.state.across.to_le_bytes();
    let mut left = pen.state.to_width;
    byte(pen, &mut from, &mut to); // 0x1012D
    let mut sum = whole >> 1;
    from = from.at(u16::from(sum)).at(0xFFFF);
    let stride = u16::from(whole).wrapping_sub(1);
    left = left.wrapping_sub(1);
    if left == 0 {
        return; // 0x1013B
    }
    loop {
        byte(pen, &mut from, &mut to); // 0x1013D
        let (next, carry) = sum.overflowing_add(part);
        sum = next;
        from = from.at(stride).at(u16::from(carry));
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

/// `0x10149`–`0x10173`: half as many pixels stored as read or fewer,
/// stored from the row's last place backwards; else as [`thinned_row`].
/// Returns with the direction flag set.
fn thinned_row_mirrored(pen: &mut Pen<'_>, mut from: At, to: At) {
    let [part, whole] = pen.state.across.to_le_bytes();
    let mut left = pen.state.to_width;
    let mut to = to.at(left).at(0xFFFF);
    byte_back(pen, &mut from, &mut to); // 0x10159
    let mut sum = whole >> 1;
    from = from.at(u16::from(sum)).at(1);
    let stride = u16::from(whole).wrapping_add(1);
    left = left.wrapping_sub(1);
    if left == 0 {
        return; // 0x10167
    }
    loop {
        byte_back(pen, &mut from, &mut to); // 0x10169
        let (next, carry) = sum.overflowing_add(part);
        sum = next;
        from = from.at(stride).at(u16::from(carry));
        left = left.wrapping_sub(1);
        if left == 0 {
            return;
        }
    }
}

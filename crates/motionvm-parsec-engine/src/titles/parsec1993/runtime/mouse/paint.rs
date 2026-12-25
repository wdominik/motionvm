//! The pointer's image on the screen: what it covers kept and put back,
//! and the screen mended in one pass where the pointer moves.

use super::super::Engine;
use super::super::room::global;
use super::{AT_X, AT_Y, BUFFERS, IMAGE, KEPT, LIMIT_X, LIMIT_Y, ORIGIN, PITCH, SCREEN, low};
use crate::titles::parsec1993::Far;

/// What [`clip`] leaves for the routines that copy: the registers of
/// `0x105E0`–`0x105F7`.
pub(super) struct Cut {
    /// `DS:SI`: the first byte of the image that is copied.
    from: Far,
    /// `DI`: the offset it goes to.
    pub(super) to: u16,
    /// `CX`: the bytes of a row of the image that are not copied.
    skip: u16,
    /// `DL`: the bytes of a row that are copied.
    width: u8,
    /// `DH`: the rows that are copied.
    rows: u8,
    /// `BX`: what is left of a row of the screen beside them.
    gap: u16,
}

/// `0x10576`–`0x105F7`: cuts an image at (`x`, `y`), both signed, to the
/// rectangle from the origin to `[018Ch]` by `[018Eh]`. `None` is the
/// return with carry: nothing of the image is inside.
///
/// The image begins with its width and its height as words and has its
/// bytes from `+8` on, row by row. Only the low byte of each side is
/// worked with; the whole height is read once, where the rows above the
/// top are held against it (`0x10584`).
///
/// - Above the top (`0x10582`): the rows above are taken off the height
///   and passed in the image, the width's low byte for each.
/// - Below the bottom (`0x10597`): what the rows that are left reach beyond
///   `[018Eh]` is taken off them. `256` rows or more beyond, or no row
///   left, is nothing inside.
/// - Left of the origin (`0x105B3`): `256` columns or more is nothing
///   inside, and so is a width no larger than the columns before the
///   origin. Else those columns are taken off the width and passed in
///   every row.
/// - At or beyond `[018Ch]` is nothing inside (`0x105C2`). What the width
///   that is left reaches beyond `[018Ch]` is taken off it and passed in
///   every row too.
///
/// The place it goes to is `[0198h]` plus the column plus `[0190h]` for each
/// row, where a column or a row before the origin counts as zero.
pub(super) fn clip(api: &mut dyn Engine, image: Far, x: u16, y: u16) -> Option<Cut> {
    let [mut width, _] = api.far_word(image).to_le_bytes();
    let [mut rows, _] = api.far_word(image.at(2)).to_le_bytes();
    let mut from = image;
    let mut row = y;
    if y.cast_signed() < 0 {
        let above = y.wrapping_neg(); // 0x10582
        if above >= api.far_word(image.at(2)) {
            return None;
        }
        let [low, _] = above.to_le_bytes();
        rows = rows.wrapping_sub(low);
        from = from.at(u16::from(width).wrapping_mul(u16::from(low)));
        row = 0;
    }
    from = from.at(8);
    let (beyond, inside) = u16::from(rows)
        .wrapping_add(row)
        .overflowing_sub(api.word(LIMIT_Y));
    if !inside {
        // 0x105A3
        let [low, high] = beyond.to_le_bytes();
        if high != 0 || rows <= low {
            return None;
        }
        rows -= low;
    }
    let mut skip = 0;
    let mut column = x;
    if x.cast_signed() < 0 {
        let before = x.wrapping_neg(); // 0x105B3
        let [low, high] = before.to_le_bytes();
        if high != 0 || width <= low {
            return None;
        }
        width -= low;
        from = from.at(before);
        skip = before;
        column = 0;
    }
    let (past, left_of) = column.overflowing_sub(api.word(LIMIT_X));
    if !left_of {
        return None; // 0x105C6
    }
    let beyond = past.wrapping_add(u16::from(width));
    if beyond.cast_signed() >= 0 {
        let [low, _] = beyond.to_le_bytes(); // 0x105CF
        width = width.wrapping_sub(low);
        skip = skip.wrapping_add(beyond);
    }
    let pitch = api.word(PITCH);
    let to = column
        .wrapping_add(pitch.wrapping_mul(row))
        .wrapping_add(api.word(ORIGIN));
    Some(Cut {
        from,
        to,
        skip,
        width,
        rows,
        gap: pitch.wrapping_sub(u16::from(width)),
    })
}

/// `0x1060D`–`0x1063E`: copies the rows of a cut image whose zero bytes
/// leave what is there. Columns and rows are counted in bytes: none is
/// `100h`. After each row the low byte of the bytes not copied is passed in
/// the image (`mov ch, dl` at `0x1060D` takes the high byte away).
pub(super) fn masked(api: &mut dyn Engine, cut: &Cut, to: Far) {
    let (mut from, mut to) = (cut.from, to);
    let mut rows = cut.rows;
    loop {
        let mut left = cut.width;
        loop {
            let b = api.far_byte(from);
            from = from.at(1);
            if b != 0 {
                api.set_far_byte(to, b); // 0x1062C
            }
            to = to.at(1);
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
        from = from.at(cut.skip & 0xFF);
        to = to.at(cut.gap);
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            return;
        }
    }
}

/// `0x1064F`–`0x10677`: copies the rows of a cut image, every byte.
///
/// Where no byte of a row is left out (`0x10651`), the rows are counted in a
/// word: none is `10000h`. Else (`0x10664`) they are counted in a byte, none
/// is `100h`. The first of those rows is copied with the high byte of the
/// bytes left out above its width: `mov cl, dl` at `0x10666`, the head of
/// the loop, leaves `CH` as it is, and only the copying itself brings it
/// to zero for the rows after.
pub(super) fn plain(api: &mut dyn Engine, cut: &Cut, to: Far) {
    let (mut from, mut to) = (cut.from, to);
    if cut.skip == 0 {
        let mut rows = u16::from(cut.rows);
        loop {
            for _ in 0..cut.width {
                copy(api, &mut from, &mut to);
            }
            to = to.at(cut.gap);
            rows = rows.wrapping_sub(1);
            if rows == 0 {
                return;
            }
        }
    }
    let [_, high] = cut.skip.to_le_bytes();
    let mut count = u16::from_le_bytes([cut.width, high]);
    let mut rows = cut.rows;
    loop {
        for _ in 0..count {
            copy(api, &mut from, &mut to);
        }
        count = u16::from(cut.width);
        to = to.at(cut.gap);
        from = from.at(cut.skip);
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            return;
        }
    }
}

/// One byte from `from` to `to`, both then one on (`movsb`).
pub(super) fn copy(api: &mut dyn Engine, from: &mut Far, to: &mut Far) {
    let b = api.far_byte(*from);
    api.set_far_byte(*to, b);
    *from = from.at(1);
    *to = to.at(1);
}

/// The far pointer to one of the two buffers: the one at `[024Ch]` plus
/// `index`, a word whose low byte is 0 or 4.
pub(super) fn buffer(api: &dyn Engine, index: u16) -> Far {
    global(api, BUFFERS.wrapping_add(index))
}

/// `0x1064A`–`0x1064E`: a buffer is cut like an image and copied to the
/// screen, every byte.
pub(super) fn restore(api: &mut dyn Engine, kept: Far, x: u16, y: u16) {
    if let Some(cut) = clip(api, kept, x, y) {
        let to = Far {
            off: cut.to,
            seg: SCREEN,
        };
        plain(api, &cut, to);
    }
}

/// How the old place lies to the new one along one side, with the
/// difference `0x11583` has in `CX` or `DX` then.
pub(super) enum Lies {
    /// At the same column or row.
    Level,
    /// Before the new one, and by less than the old buffer's side: the
    /// old place plus that side less the new place, above zero.
    Before(u16),
    /// Behind the new one, and by less than the new buffer's side: the
    /// old place less the new place less that side, below zero.
    Behind(u16),
}

/// The comparisons of `0x11588`–`0x115AE` for the columns and of
/// `0x115B7`–`0x1163B` for the rows, all signed: how `old` lies to `new`,
/// or nothing where the two are a side or more apart. `old_side` is the
/// side of the buffer that is not the present one, `new_side` the present
/// one's.
pub(super) fn lies(old: u16, new: u16, old_side: u16, new_side: u16) -> Option<Lies> {
    if old == new {
        return Some(Lies::Level);
    }
    if old.cast_signed() < new.cast_signed() {
        let edge = new.wrapping_sub(old_side);
        (old.cast_signed() > edge.cast_signed()).then(|| Lies::Before(old.wrapping_sub(edge)))
    } else {
        let edge = new.wrapping_add(new_side);
        (old.cast_signed() < edge.cast_signed()).then(|| Lies::Behind(old.wrapping_sub(edge)))
    }
}

/// What the routines `0x11583` calls through `AX` leave: the rectangle
/// the two buffers share.
pub(super) struct Shared {
    /// `DS:SI`: its first byte in the old buffer, less the 8 of the head.
    old: Far,
    /// `ES:DI`: its first byte in the new buffer, less the 8 of the head.
    new: Far,
    /// `DL`: its width.
    width: u8,
    /// `DH`: its rows.
    rows: u8,
    /// `AX`: what is left of a row of the old buffer beside it.
    old_rest: u16,
    /// `BX`: what is left of a row of the new buffer beside it.
    new_rest: u16,
}

/// What `0x11731` and `0x1179C` leave for the routines that go on from
/// them.
pub(super) struct Columns {
    /// `DS:SI`.
    old: Far,
    /// `ES:DI`.
    new: Far,
    /// `CL`: the width shared.
    width: u8,
    /// `CH`: the rows of one of the buffers.
    rows: u8,
    /// `AL`: the low byte of the new buffer's width.
    new_wide: u8,
    /// `AH`: the low byte of the old buffer's width.
    old_wide: u8,
    /// `BL`: what is left of a row of the new buffer.
    new_rest: u8,
    /// `BH`: what is left of a row of the old buffer.
    old_rest: u8,
}

impl Columns {
    /// `xchg cx, dx ; xor ax, ax ; xchg bh, al`, the end of the six
    /// routines that begin with `0x11731` or `0x1179C`.
    fn shared(&self, rows: u8) -> Shared {
        Shared {
            old: self.old,
            new: self.new,
            width: self.width,
            rows,
            old_rest: u16::from(self.old_rest),
            new_rest: u16::from(self.new_rest),
        }
    }
}

/// The smaller of two bytes, as `cmp ; jb` and `cmp ; jae` choose it.
pub(super) fn less(a: u8, b: u8) -> u8 {
    if a < b { a } else { b }
}

/// `0x116B5`–`0x116D2` (`102Ch:13F5h`): the old place is the new one. The
/// rows are the smaller of the low bytes of the two heights; the width is
/// the low byte of the smaller of the two widths, compared as words, and
/// it is taken off the low byte of each width, whose high byte stays.
pub(super) fn shared_level(api: &mut dyn Engine, old: Far, new: Far) -> Shared {
    let rows = less(api.far_byte(new.at(2)), api.far_byte(old.at(2)));
    let (old_wide, new_wide) = (api.far_word(old), api.far_word(new));
    let [old_low, old_high] = old_wide.to_le_bytes();
    let [new_low, new_high] = new_wide.to_le_bytes();
    let width = if old_wide < new_wide {
        old_low
    } else {
        new_low
    };
    Shared {
        old,
        new,
        width,
        rows,
        old_rest: u16::from_le_bytes([old_low.wrapping_sub(width), old_high]),
        new_rest: u16::from_le_bytes([new_low.wrapping_sub(width), new_high]),
    }
}

/// `0x116D3`–`0x11703` (`102Ch:1413h`): the same column, the old place
/// below. `down` is `DX`, negative: less the rows shared. The rows of the
/// new buffer above them are passed, the low bytes of its width and of
/// their count multiplied. Width and rows are the smaller low bytes, of
/// the two widths and of the old height and the rows shared.
pub(super) fn shared_below(api: &mut dyn Engine, old: Far, new: Far, down: u16) -> Shared {
    let rows = down.wrapping_neg();
    let new_wide = low(api.far_word(new));
    let above = low(api.far_word(new.at(2)).wrapping_sub(rows));
    let new = new.at(u16::from(new_wide) * u16::from(above));
    let old_wide = api.far_byte(old);
    let width = less(old_wide, new_wide);
    Shared {
        old,
        new,
        width,
        rows: less(api.far_byte(old.at(2)), low(rows)),
        old_rest: u16::from(old_wide - width),
        new_rest: u16::from(new_wide - width),
    }
}

/// `0x11704`–`0x11730` (`102Ch:1444h`): the same column, the old place
/// above. `down` is `DX`, the rows shared. The rows of the old buffer
/// above them are passed. Width and rows are the smaller low bytes, of
/// the two widths and of the new height and the rows shared; the high
/// byte of the new width stays in what is left of its rows.
pub(super) fn shared_above(api: &mut dyn Engine, old: Far, new: Far, down: u16) -> Shared {
    let old_wide = low(api.far_word(old));
    let above = low(api.far_word(old.at(2)).wrapping_sub(down));
    let old = old.at(u16::from(old_wide) * u16::from(above));
    let [new_wide, new_high] = api.far_word(new).to_le_bytes();
    let width = less(new_wide, old_wide);
    Shared {
        old,
        new,
        width,
        rows: less(api.far_byte(new.at(2)), low(down)),
        old_rest: u16::from(old_wide - width),
        new_rest: u16::from_le_bytes([new_wide - width, new_high]),
    }
}

/// `0x11731`–`0x11750`: the old place is right of the new one. `across`
/// is `CX`, negative: less the columns shared. The columns of the new
/// buffer before them are passed; the width is the columns shared or the
/// old buffer's width where that is less. The rows are the new buffer's.
/// All in low bytes.
pub(super) fn columns_behind(api: &mut dyn Engine, old: Far, new: Far, across: u16) -> Columns {
    let columns = low(across.wrapping_neg());
    let (new_wide, old_wide) = (api.far_byte(new), api.far_byte(old));
    let width = less(old_wide, columns);
    Columns {
        old,
        new: new.at(u16::from(new_wide.wrapping_sub(columns))),
        width,
        rows: api.far_byte(new.at(2)),
        new_wide,
        old_wide,
        new_rest: new_wide.wrapping_sub(width),
        old_rest: old_wide.wrapping_sub(width),
    }
}

/// `0x11751`–`0x11763` (`102Ch:1491h`): right of the new place, the same
/// row. The rows are the smaller of the two heights.
pub(super) fn shared_behind(api: &mut dyn Engine, old: Far, new: Far, across: u16) -> Shared {
    let columns = columns_behind(api, old, new, across);
    let rows = less(columns.rows, api.far_byte(old.at(2)));
    columns.shared(rows)
}

/// `0x11764`–`0x11780` (`102Ch:14A4h`): right of the new place and below.
/// `down` is `DX`, negative: less the rows shared. The rows of the new
/// buffer above them are passed. The rows are the rows shared or the old
/// height where that is less.
pub(super) fn shared_behind_below(
    api: &mut dyn Engine,
    old: Far,
    new: Far,
    across: u16,
    down: u16,
) -> Shared {
    let mut columns = columns_behind(api, old, new, across);
    let rows = low(down.wrapping_neg());
    let above = columns.rows.wrapping_sub(rows);
    columns.new = columns
        .new
        .at(u16::from(columns.new_wide) * u16::from(above));
    let rows = less(rows, api.far_byte(old.at(2)));
    columns.shared(rows)
}

/// `0x11781`–`0x1179B` (`102Ch:14C1h`): right of the new place and above.
/// `down` is `DX`, the rows shared. The rows of the old buffer above them
/// are passed. The rows are the new height or the rows shared where that
/// is less.
pub(super) fn shared_behind_above(
    api: &mut dyn Engine,
    old: Far,
    new: Far,
    across: u16,
    down: u16,
) -> Shared {
    let mut columns = columns_behind(api, old, new, across);
    let above = api.far_byte(old.at(2)).wrapping_sub(low(down));
    columns.old = columns
        .old
        .at(u16::from(columns.old_wide) * u16::from(above));
    let rows = less(columns.rows, low(down));
    columns.shared(rows)
}

/// `0x1179C`–`0x117B8`: the old place is left of the new one. `across` is
/// `CX`, the columns shared. The columns of the old buffer before them
/// are passed; the width is the columns shared or the new buffer's width
/// where that is less. The rows are the old buffer's. All in low bytes.
pub(super) fn columns_before(api: &mut dyn Engine, old: Far, new: Far, across: u16) -> Columns {
    let columns = low(across);
    let (new_wide, old_wide) = (api.far_byte(new), api.far_byte(old));
    let width = less(new_wide, columns);
    Columns {
        old: old.at(u16::from(old_wide.wrapping_sub(columns))),
        new,
        width,
        rows: api.far_byte(old.at(2)),
        new_wide,
        old_wide,
        new_rest: new_wide.wrapping_sub(width),
        old_rest: old_wide.wrapping_sub(width),
    }
}

/// `0x117B9`–`0x117CC` (`102Ch:14F9h`): left of the new place, the same
/// row. The rows are the smaller of the two heights.
pub(super) fn shared_before(api: &mut dyn Engine, old: Far, new: Far, across: u16) -> Shared {
    let columns = columns_before(api, old, new, across);
    let rows = less(columns.rows, api.far_byte(new.at(2)));
    columns.shared(rows)
}

/// `0x117CD`–`0x117EA` (`102Ch:150Dh`): left of the new place and below.
/// `down` is `DX`, negative: less the rows shared. The rows of the new
/// buffer above them are passed. The rows are the old height or the rows
/// shared where that is less.
pub(super) fn shared_before_below(
    api: &mut dyn Engine,
    old: Far,
    new: Far,
    across: u16,
    down: u16,
) -> Shared {
    let mut columns = columns_before(api, old, new, across);
    let rows = low(down.wrapping_neg());
    let above = api.far_byte(new.at(2)).wrapping_sub(rows);
    columns.new = columns
        .new
        .at(u16::from(columns.new_wide) * u16::from(above));
    let rows = less(columns.rows, rows);
    columns.shared(rows)
}

/// `0x117EB`–`0x11806` (`102Ch:152Bh`): left of the new place and above.
/// `down` is `DX`, the rows shared. The rows of the old buffer above them
/// are passed. The rows are the new height or the rows shared where that
/// is less.
pub(super) fn shared_before_above(
    api: &mut dyn Engine,
    old: Far,
    new: Far,
    across: u16,
    down: u16,
) -> Shared {
    let mut columns = columns_before(api, old, new, across);
    let above = columns.rows.wrapping_sub(low(down));
    columns.old = columns
        .old
        .at(u16::from(above) * u16::from(columns.old_wide));
    let rows = less(api.far_byte(new.at(2)), low(down));
    columns.shared(rows)
}

/// `0x11583`–`0x116B4`: mends the two buffers where the pointer's old
/// rectangle, at (`x`, `y`), and its new one, at (`[0280h]`, `[0282h]`),
/// share pixels. The new buffer, the present one, was filled from a
/// screen that still shows the pointer at the old place, and the old
/// buffer is about to be put back on a screen that shows it at the new
/// one.
///
/// Nothing happens where the two are apart ([`lies`]). Else one of nine
/// routines, by how the old place lies to the new one, finds the
/// rectangle shared in both buffers (`call ax` at `0x11650`; their
/// offsets are loaded into `SI` at `0x115B4`–`0x1162B`). With a width and
/// a count of rows that are not zero, its bytes are copied from the old
/// buffer to the new one (`0x1166C`), and the bytes of the pointer's
/// image, `[01BEh]`, at the same place as in the new buffer are stored in
/// the old one where they are not zero (`0x1168B`). There what is left of
/// a row of the old buffer is passed by its low byte alone (`mov cx, ax ;
/// mov ch, dl`).
pub(super) fn mend(api: &mut dyn Engine, x: u16, y: u16) {
    let index = api.word(KEPT);
    let (new, old) = (buffer(api, index), buffer(api, index ^ 4));
    let (old_wide, new_wide) = (api.far_word(old), api.far_word(new));
    let Some(across) = lies(x, api.word(AT_X), old_wide, new_wide) else {
        return;
    };
    let (old_high, new_high) = (api.far_word(old.at(2)), api.far_word(new.at(2)));
    let Some(down) = lies(y, api.word(AT_Y), old_high, new_high) else {
        return;
    };
    let shared = match (across, down) {
        (Lies::Level, Lies::Level) => shared_level(api, old, new),
        (Lies::Level, Lies::Behind(down)) => shared_below(api, old, new, down),
        (Lies::Level, Lies::Before(down)) => shared_above(api, old, new, down),
        (Lies::Behind(across), Lies::Level) => shared_behind(api, old, new, across),
        (Lies::Behind(across), Lies::Behind(down)) => {
            shared_behind_below(api, old, new, across, down)
        }
        (Lies::Behind(across), Lies::Before(down)) => {
            shared_behind_above(api, old, new, across, down)
        }
        (Lies::Before(across), Lies::Level) => shared_before(api, old, new, across),
        (Lies::Before(across), Lies::Behind(down)) => {
            shared_before_below(api, old, new, across, down)
        }
        (Lies::Before(across), Lies::Before(down)) => {
            shared_before_above(api, old, new, across, down)
        }
    };
    if shared.width == 0 || shared.rows == 0 {
        return;
    }
    let (first, into) = (shared.old.at(8), shared.new.at(8));
    let (mut from, mut to) = (first, into);
    for _ in 0..shared.rows {
        for _ in 0..shared.width {
            copy(api, &mut from, &mut to);
        }
        from = from.at(shared.old_rest);
        to = to.at(shared.new_rest);
    }
    let image = global(api, IMAGE);
    let (mut from, mut to) = (image.at(into.off.wrapping_sub(new.off)), first);
    for _ in 0..shared.rows {
        for _ in 0..shared.width {
            let b = api.far_byte(from);
            if b != 0 {
                api.set_far_byte(to, b); // 0x116A6
            }
            from = from.at(1);
            to = to.at(1);
        }
        from = from.at(shared.new_rest);
        to = to.at(shared.old_rest & 0xFF);
    }
}

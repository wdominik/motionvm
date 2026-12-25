//! The room's picture: routines of segment `03F1h`.

use super::Engine;
use super::room::{global, pointer};
use crate::titles::parsec1993::Far;

/// `[33FDh]`: the far pointer to the room's record.
const RECORD: u16 = 0x33FD;
/// `[33EFh]`: a far pointer to a record whose word `+6` takes the room
/// record's word `+2`.
const POINTER_33EF: u16 = 0x33EF;
/// `[21DCh]`: the far pointer to the bytes of the layer's cells.
const CELLS: u16 = 0x21DC;
/// `DS:3419h`: a far pointer a bank of graphics, each to a table of far
/// pointers to sprites.
const BANKS: u16 = 0x3419;
/// `[33F5h]`: the far pointer to the room a scaled sprite is written to,
/// and `[33F3h]`: how many bytes it has.
const SCALED: u16 = 0x33F5;
const SCALED_ROOM: u16 = 0x33F3;

/// `03F1h:01E6h` (`0x040F6`–`0x04342`): draws what of the room's picture
/// lies on marked tiles.
///
/// The room's record at `[33FDh]` counts its layers at `+0Ch` and points at
/// `+18h` to their records of `14h` bytes; its words `+4` to `+0Ah` are a
/// cell's width and height and the counts of columns and rows of cells.
/// For each layer the cells that lie on marked tiles are asked for
/// (`1458h:23C0h`) into the bytes at `[21DCh]`. Where there is one and the
/// layer's word `+0` is 1 or 2, every cell is gone through, row by row: its
/// byte of those, sign-extended, and'd with the layer's own value for the
/// cell (a byte for 1, a word for 2, at the far pointer `+4`) and, where
/// that is not zero, taken as the index of a sprite in the table at the far
/// pointer `+8`, counted from 1; the sprite is drawn at the cell and the
/// cell's tiles are marked. After the cells come the layer's objects, the
/// word `+2` counting records of `20h` bytes at the far pointer `+0Ch`, and
/// then the chain of records at the far pointer `+10h`, each linked by the
/// far pointer at its `+20h`: a record whose byte `+2` has bit 1 is drawn
/// ([`object`]) and any other has that byte zeroed.
pub(crate) fn redraw(api: &mut dyn Engine) {
    let record = global(api, RECORD);
    let mut layer = pointer(api, record.at(0x18));
    let word = api.far_word(record.at(2));
    let other = global(api, POINTER_33EF);
    api.set_far_word(other.at(6), word); // 0x04122
    let mut layers = api.far_word(record.at(0xC));
    while layers != 0 {
        layers = layers.wrapping_sub(1);
        // 0x04133
        let rows = api.far_word(record.at(0xA));
        let columns = api.far_word(record.at(8));
        let height = api.far_word(record.at(6));
        let width = api.far_word(record.at(4));
        let cells = global(api, CELLS);
        if api.tiles_cells(cells, width, height, columns, rows) != 0 {
            let table = pointer(api, layer.at(8)).at(0xFFFC); // 0x04182
            let cells = global(api, CELLS);
            match api.far_word(layer) {
                1 => grid(
                    api,
                    layer,
                    table,
                    cells,
                    [width, height, columns, rows],
                    false,
                ),
                2 => grid(
                    api,
                    layer,
                    table,
                    cells,
                    [width, height, columns, rows],
                    true,
                ),
                _ => {}
            }
        }
        // 0x042AA
        let mut record = pointer(api, layer.at(0xC));
        let mut count = api.far_word(layer.at(2));
        while count != 0 {
            count = count.wrapping_sub(1);
            draw_or_clear(api, record);
            record = record.at(0x20);
        }
        // 0x042EA
        let mut record = pointer(api, layer.at(0x10));
        while record != Far::NULL {
            draw_or_clear(api, record);
            record = pointer(api, record.at(0x20));
        }
        layer = layer.at(0x14);
    }
}

/// `0x041A6`–`0x04228` and `0x0422B`–`0x042A8`: the cells of a layer, whose
/// own values are words for `wide` and bytes else. A count of zero rows or
/// columns draws nothing.
fn grid(api: &mut dyn Engine, layer: Far, table: Far, mut cells: Far, sizes: [u16; 4], wide: bool) {
    let [width, height, columns, rows] = sizes;
    let mut own = pointer(api, layer.at(4));
    let mut y: u16 = 0;
    for _ in 0..rows {
        let mut x: u16 = 0;
        for _ in 0..columns {
            let marked = i16::from(api.far_byte(cells).cast_signed()).cast_unsigned();
            cells = cells.at(1);
            let value = if wide {
                let w = api.far_word(own);
                own = own.at(2);
                w
            } else {
                let b = api.far_byte(own);
                own = own.at(1);
                u16::from(b)
            };
            let index = marked & value;
            if index != 0 {
                let sprite = pointer(api, table.at(index << 2)); // 0x041E5
                api.sprite_draw(x, y, sprite);
                api.tiles_mark(x, y, width, height);
            }
            x = x.wrapping_add(width);
        }
        y = y.wrapping_add(height);
    }
}

/// `0x042C1`–`0x042DF` and `0x042F7`–`0x04310`: draws the record whose byte
/// `+2` has bit 1 and zeroes that byte of any other.
fn draw_or_clear(api: &mut dyn Engine, record: Far) {
    if api.far_byte(record.at(2)) & 1 != 0 {
        object(api, record);
    } else {
        api.set_far_byte(record.at(2), 0);
    }
}

/// `0x03F91`–`0x03FB5` and `0x03FCF`–`0x03FF3`: a side of `size` pixels
/// under the scale `scale`, in 256ths: their product as a signed and an
/// unsigned number, shifted right by 8, and `FFh` where that is not below
/// `100h`, signed.
fn scaled(api: &mut dyn Engine, size: u16, scale: u16) -> u16 {
    let sign = if size.cast_signed() < 0 { 0xFFFF } else { 0 };
    let (low, high) = api.long_multiply((scale, 0), (size, sign));
    let side = api.shift_right_signed(low, high, 8);
    if side.cast_signed() < 0x100 {
        side
    } else {
        0xFF
    }
}

/// `03F1h:000Ah(record)` (`0x03F1A`–`0x040F5`), a near routine: draws one
/// object or walker.
///
/// The record's bytes: `+2` flags, `+3` the anchor, `+8` the bank of
/// graphics; its words: `+4` and `+6` the place, `+0Ah` the sprite's number
/// in the bank, `+0Eh` and `+10h` the scales of width and height in 256ths.
/// A scale of zero or `100h` leaves the side as it is. Anchor 1 puts the
/// place at the sprite's middle and anchor 2 at the middle of its bottom
/// edge, the halves shifted with their sign. With flag `80h` the flag is
/// cleared and the object drawn; without it the object is drawn only where
/// one of its tiles is marked (`1458h:20C1h`). Its tiles are then marked.
/// It is drawn as it is where neither side is scaled and flag `40h` is not
/// set, and where the sprite's word `+4` is 1 and its word `+6` zero; else
/// it is scaled first (`0FD5h:04C0h`) into the room at `[33F5h]`, with the
/// width's scale negated under flag `40h`, and drawn from there unless the
/// scaling answers zero.
fn object(api: &mut dyn Engine, record: Far) {
    let mut changes = u16::from(api.far_byte(record.at(2))) & 0x40;
    let mut x = api.far_word(record.at(4));
    let mut y = api.far_word(record.at(6));
    let bank = u16::from(api.far_byte(record.at(8)));
    let table = global(api, BANKS.wrapping_add(bank << 2));
    let number = api.far_word(record.at(0xA));
    let sprite = pointer(api, table.at(number << 2));
    let mut width = api.far_word(sprite);
    let mut height = api.far_word(sprite.at(2));
    let x_scale = api.far_word(record.at(0xE));
    if x_scale != 0 && x_scale != 0x100 {
        changes = changes.wrapping_add(1);
        width = scaled(api, width, x_scale);
    }
    let y_scale = api.far_word(record.at(0x10));
    if y_scale != 0 && y_scale != 0x100 {
        changes = changes.wrapping_add(1);
        height = scaled(api, height, y_scale);
    }
    // 0x03FF8
    let half = (width.cast_signed() >> 1).cast_unsigned();
    match api.far_byte(record.at(3)) {
        1 => {
            x = x.wrapping_sub(half);
            y = y.wrapping_sub((height.cast_signed() >> 1).cast_unsigned());
        }
        2 => {
            x = x.wrapping_sub(half);
            y = y.wrapping_sub(height);
        }
        _ => {}
    }
    // 0x04027
    let flags = api.far_byte(record.at(2));
    let shown = if flags & 0x80 != 0 {
        api.set_far_byte(record.at(2), flags & 0x7F);
        1
    } else {
        api.tiles_test(x, y, width, height)
    };
    if shown == 0 {
        return;
    }
    api.tiles_mark(x, y, width, height); // 0x0405C
    // 0x04064
    if changes == 0 || (api.far_word(sprite.at(6)) == 0 && api.far_word(sprite.at(4)) == 1) {
        api.sprite_draw(x, y, sprite); // 0x040E2
        return;
    }
    // 0x0407B
    let y_scale = api.far_word(record.at(0x10));
    let x_scale = api.far_word(record.at(0xE));
    let x_scale = if changes.cast_signed() > 2 {
        x_scale.wrapping_neg()
    } else {
        x_scale
    };
    let room = api.word(SCALED_ROOM);
    let out = global(api, SCALED);
    if api.sprite_scale(sprite, out, room, x_scale, y_scale) != 0 {
        let out = global(api, SCALED);
        api.sprite_draw(x, y, out); // 0x040AD
    }
}

/// `03F1h:0433h(id)` (`0x04343`–`0x043B3`): the first object of the room
/// whose byte `+13h` is `id`, the layers gone through in their order and
/// each layer's records of `20h` bytes in theirs; null where there is
/// none.
pub(crate) fn find(api: &mut dyn Engine, id: u16) -> Far {
    let record = global(api, RECORD);
    let mut layer = pointer(api, record.at(0x18));
    for _ in 0..api.far_word(record.at(0xC)) {
        let mut object = pointer(api, layer.at(0xC));
        for _ in 0..api.far_word(layer.at(2)) {
            if u16::from(api.far_byte(object.at(0x13))) == id {
                return object; // 0x04390
            }
            object = object.at(0x20);
        }
        layer = layer.at(0x14);
    }
    Far::NULL
}

/// `03F1h:04A4h(id)` (`0x043B4`–`0x0445B`): the first of the room's
/// records whose byte `+13h` is `id`: its hotspots first, the records of
/// `30h` bytes at the room's far pointer `+14h` that its word `+0Eh`
/// counts; then, for each layer in order, what is chained to the layer's
/// far pointer `+10h` through the far pointers at `+20h`, the walkers.
/// Null where there is none.
pub(crate) fn find_record(api: &mut dyn Engine, id: u16) -> Far {
    let room = global(api, RECORD);
    let mut record = pointer(api, room.at(0x14));
    for _ in 0..api.far_word(room.at(0xE)) {
        if u16::from(api.far_byte(record.at(0x13))) == id {
            return record; // 0x043ED
        }
        record = record.at(0x30);
    }
    let mut layer = pointer(api, room.at(0x18)); // 0x04403
    for _ in 0..api.far_word(room.at(0xC)) {
        let mut record = pointer(api, layer.at(0x10));
        while record != Far::NULL {
            if u16::from(api.far_byte(record.at(0x13))) == id {
                return record;
            }
            record = pointer(api, record.at(0x20)); // 0x04434
        }
        layer = layer.at(0x14);
    }
    Far::NULL
}

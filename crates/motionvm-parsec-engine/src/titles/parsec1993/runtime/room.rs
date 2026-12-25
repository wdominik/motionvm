//! A room's file brought in and made ready: routines of segments `0251h`,
//! `00B2h` and `085Dh`.

use super::{Engine, helpers, paths};
use crate::titles::parsec1993::Far;

/// `DS:1261h`: the pattern of a room file's name, `RESOURCE\ROOM%%.DAT`
/// (`0x2541`).
const PATTERN: u16 = 0x1261;
/// How long the path may be (`0x2538`).
const PATH_LIMIT: u16 = 0x50;
/// How far under the frame's base the descriptor lies (`0x253B`): the
/// path from there, the length at `+51h`, the block's size at `+55h` and
/// the far pointer to the block at `+59h`.
const DESCRIPTOR: u16 = 0x86;
/// `DS:02B2h`: the seven bytes `NULLPTR` that stand for a part a file
/// does not have (`0x2441`).
const ABSENT: u16 = 0x2B2;
/// `DS:1FE0h`: a word for each of the rooms 0 to `1Eh`, the index of the
/// room's song, negative for a room without one (`0x8641`–`0x864C`).
const SONGS: u16 = 0x1FE0;

/// `[33F9h]`: the far pointer to the room file's table of parts.
const FILE: u16 = 0x33F9;
/// `[33FDh]`: the far pointer to the record the first part ends in.
const RECORD: u16 = 0x33FD;
/// `[21DCh]`: the far pointer to a block of the record's word `+8` times
/// its word `+0Ah` bytes.
const BLOCK_21DC: u16 = 0x21DC;
/// `[3419h]`: the record's far pointer at `+20h`.
const POINTER_3419: u16 = 0x3419;
/// `[3405h]`: the far pointer to the file's second part, or null.
const PART_3405: u16 = 0x3405;
/// `[3411h]`: the far pointer to the file's third part, or null.
const PART_3411: u16 = 0x3411;
/// `[226Ch]` and `[229Ch]`: far pointers to `+4` and `+2Ch` of the third
/// part, the word `+24h` of the two records at `DS:2248h` and `DS:2278h`.
const POINTER_226C: u16 = 0x226C;
const POINTER_229C: u16 = 0x229C;
/// `DS:2248h` and `DS:2278h`: the two records of `30h` bytes the third
/// part is given far pointers to, at its `+10h` and `+38h`.
const RECORD_2248: u16 = 0x2248;
const RECORD_2278: u16 = 0x2278;
/// `[2F78h]` and `[340Dh]`: the far pointer to the file's fourth part, or
/// null.
const PART_2F78: u16 = 0x2F78;
const PART_340D: u16 = 0x340D;
/// `[2F7Ch]` and `[3415h]`: the far pointer to the file's fifth part, or
/// null.
const PART_2F7C: u16 = 0x2F7C;
const PART_3415: u16 = 0x3415;
/// `[3409h]`: the far pointer the song routine answers for the room.
const SONG: u16 = 0x3409;

/// Reads the far pointer stored at `at`.
pub(super) fn pointer(api: &mut dyn Engine, at: Far) -> Far {
    Far {
        off: api.far_word(at),
        seg: api.far_word(at.at(2)),
    }
}

/// Reads the far pointer stored at `DS:addr`.
pub(super) fn global(api: &dyn Engine, addr: u16) -> Far {
    Far {
        off: api.word(addr),
        seg: api.word(addr.wrapping_add(2)),
    }
}

/// Stores a far pointer at `DS:addr`, the segment word first, as every
/// store of this routine has it (`mov [addr+2], ax ; mov [addr], dx`).
fn store(api: &mut dyn Engine, addr: u16, p: Far) {
    api.set_word(addr.wrapping_add(2), p.seg);
    api.set_word(addr, p.off);
}

/// The table's entry `index`, or null where the table has no more than
/// `index` entries, signed; the entry is read only where it counts
/// (`0x2746`–`0x2756`, and the same at `0x27D5`, `0x2866` and `0x2894`).
fn present(api: &mut dyn Engine, table: Far, count: u16, index: u16) -> Far {
    if count.cast_signed() > index.cast_signed() {
        pointer(api, table.at(index.wrapping_mul(4)))
    } else {
        Far::NULL
    }
}

/// `00B2h:18FCh(table)` (`0x241C`–`0x2477`): turns a loaded file's table
/// of parts into far pointers ([`paths::relocate_table`]) and clears
/// every entry whose part begins with the seven bytes `NULLPTR`
/// (`0x243E`–`0x2464`). Answers how many entries the table has.
pub(crate) fn parts(api: &mut dyn Engine, table: Far) -> u16 {
    let count = api.relocate_table(table); // 0x2430
    let mut entry = table;
    let mut left = count;
    while left.cast_signed() > 0 {
        let part = pointer(api, entry);
        let absent = api.ds(ABSENT);
        if helpers::common(api, part, absent, 7) == 7 {
            api.set_far_word(entry.at(2), 0); // 0x245E
            api.set_far_word(entry, 0);
        }
        left = left.wrapping_sub(1);
        entry = entry.at(4);
    }
    count
}

/// `085Dh:0062h(room)` (`0x8632`–`0x865C`): the far pointer the song
/// routine answers for the room's word in the table at `DS:1FE0h`, and
/// null for a room from `1Fh` on, signed, and for a negative word.
pub(crate) fn song(api: &mut dyn Engine, room: u16) -> Far {
    if room.cast_signed() >= 0x1F {
        return Far::NULL;
    }
    let index = api.word(SONGS.wrapping_add(room.wrapping_mul(2)));
    if index.cast_signed() < 0 {
        return Far::NULL;
    }
    api.song_lookup(index) // 0x8651
}

/// Sets byte `+1` of each of `count` records of `size` bytes from
/// `records` on, the last first: 1 where the record's byte `+15h` is
/// above 1, unsigned, and 0 otherwise (`0x2685`–`0x26B0`, `0x26D4`–
/// `0x26FF`). The record's place is its index times `size` as a word.
fn flag_records(api: &mut dyn Engine, records: Far, count: u16, size: u16) {
    let mut i = count;
    while i != 0 {
        i = i.wrapping_sub(1);
        let rec = records.at(i.wrapping_mul(size));
        let flag = u8::from(api.far_byte(rec.at(0x15)) > 1);
        api.set_far_byte(rec.at(1), flag);
    }
}

/// `0251h:000Eh(room)` (`0x251E`–`0x28D5`): loads the room's file and
/// points the program's words at its parts.
///
/// The name is the pattern with the room's two decimal digits where its
/// first `%` stands (`0x2562`–`0x259A`). The loaded file is a table of
/// parts, H ([`parts`]). The double word after the table's end is the
/// first part's length, and the record R is its last `24h` bytes
/// (`0x25CE`–`0x25FE`). What R and its entries hold as offsets from the
/// first part becomes far pointers: four double words at R `+14h`, the
/// word `+12h` double words at R's far pointer `+20h`, and four at `+4` of
/// each of the word `+0Ch` entries of `14h` bytes at R's `+18h`
/// (`0x2601`–`0x2666`). Every entry's records of `20h` bytes and R's
/// records of `30h` bytes then get their byte `+1` (`flag_records`).
///
/// The second part, where the table has more than one entry, signed, and
/// the entry is not null: its first double word is turned from an offset
/// of its own into a far pointer, and so are seven at `+12h` of each of
/// its word `+6` records of `2Eh` bytes (`0x2758`–`0x27C5`). The third
/// part, likewise for more than two: its records are turned
/// ([`paths::turn_records`]) and tied to the two records in the data
/// segment (`0x27E7`–`0x2840`). The fourth and fifth are only pointed at.
///
/// Answers what the song routine answers for the room, which is stored as
/// well (`0x28C2`–`0x28CF`).
pub(crate) fn load(api: &mut dyn Engine, room: u16) -> Far {
    let descriptor = api.frame_ptr(DESCRIPTOR);
    api.set_far_word(descriptor.at(0x57), 0); // 0x2524: [bp-2Fh]
    api.set_far_word(descriptor.at(0x55), 0);
    api.set_far_word(descriptor.at(0x5B), 0); // 0x252E: [bp-2Bh]
    api.set_far_word(descriptor.at(0x59), 0);
    let pattern = api.ds(PATTERN);
    api.make_path(pattern, descriptor, PATH_LIMIT); // 0x2544
    let digits = helpers::find(api, descriptor, b'%'); // 0x2554
    let [low, _] = room.to_le_bytes();
    if room.cast_signed() < 10 {
        api.set_far_byte(digits, b'0'); // 0x256B
        api.set_far_byte(digits.at(1), low.wrapping_add(b'0'));
    } else {
        let tens = room.cast_signed().wrapping_div(10).cast_unsigned();
        let ones = room.cast_signed().wrapping_rem(10).cast_unsigned();
        let [tens, _] = tens.to_le_bytes();
        let [ones, _] = ones.to_le_bytes();
        api.set_far_byte(digits, tens.wrapping_add(b'0')); // 0x2588
        api.set_far_byte(digits.at(1), ones.wrapping_add(b'0'));
    }
    api.load_file(descriptor); // 0x25A4
    let file = pointer(api, descriptor.at(0x59));
    let count = parts(api, file); // 0x25B2
    let first = pointer(api, file);

    // 0x25CE: the double word after the table's zero entry.
    let after = file.at(count.wrapping_add(1).wrapping_mul(4));
    let length_low = api.far_word(after);
    let length_high = api.far_word(after.at(2));
    let (low, borrow) = length_low.overflowing_sub(0x24);
    let record = paths::add(first, low, length_high.wrapping_sub(u16::from(borrow))); // 0x25F3
    paths::relocate(api, first, record.at(0x14), 4); // 0x2612
    let list = pointer(api, record.at(0x20));
    let listed = api.far_word(record.at(0x12));
    paths::relocate(api, first, list, listed); // 0x2633

    let mut entry = pointer(api, record.at(0x18));
    let mut i = 0u16;
    while api.far_word(record.at(0xC)) > i {
        paths::relocate(api, first, entry.at(4), 4); // 0x2666
        let records = pointer(api, entry.at(0xC));
        let n = api.far_word(entry.at(2));
        flag_records(api, records, n, 0x20);
        i = i.wrapping_add(1);
        entry = entry.at(0x14);
    }
    let records = pointer(api, record.at(0x14)); // 0x26C0
    let n = api.far_word(record.at(0xE));
    flag_records(api, records, n, 0x30);

    store(api, FILE, file); // 0x2701
    store(api, RECORD, record);
    let width = api.far_word(record.at(8));
    let height = api.far_word(record.at(0xA));
    let block = api.heap_allocate(width.wrapping_mul(height)); // 0x2727
    api.set_word(BLOCK_21DC + 2, block.seg);
    api.set_word(BLOCK_21DC, block.off);
    let list = pointer(api, record.at(0x20));
    store(api, POINTER_3419, list);

    // 0x2746: the second part.
    let second = present(api, file, count, 1);
    if second != Far::NULL {
        store(api, PART_3405, second);
        paths::relocate(api, second, second, 1); // 0x277F
        let mut rec = pointer(api, second);
        let mut left = api.far_word(second.at(6));
        while left != 0 {
            left = left.wrapping_sub(1);
            let second = pointer(api, file.at(4)); // 0x27A9: read again
            paths::relocate(api, second, rec.at(0x12), 7);
            rec = rec.at(0x2E);
        }
    } else {
        api.set_word(PART_3405 + 2, 0); // 0x27C9
        api.set_word(PART_3405, 0);
    }

    // 0x27D5: the third part.
    let third = present(api, file, count, 2);
    if third != Far::NULL {
        store(api, PART_3411, third);
        paths::turn_records(api, third); // 0x27FE
        store(api, POINTER_226C, third.at(4));
        let here = api.ds(RECORD_2248);
        api.set_far_word(third.at(0x12), here.seg); // 0x2819
        api.set_far_word(third.at(0x10), here.off);
        store(api, POINTER_229C, third.at(0x2C));
        if api.far_word(third).cast_signed() > 1 {
            let here = api.ds(RECORD_2278);
            api.set_far_word(third.at(0x3A), here.seg); // 0x2836
            api.set_far_word(third.at(0x38), here.off);
        }
    } else {
        store(api, POINTER_226C, Far::NULL); // 0x2842
        store(api, POINTER_229C, Far::NULL);
        store(api, PART_3411, Far::NULL);
    }

    // 0x2866: the fourth and fifth parts.
    let fourth = present(api, file, count, 3);
    store(api, PART_2F78, fourth);
    store(api, PART_340D, fourth);
    let fifth = present(api, file, count, 4);
    store(api, PART_2F7C, fifth);
    store(api, PART_3415, fifth);

    let song = song(api, room); // 0x28C5
    api.set_word(SONG + 2, song.seg);
    api.set_word(SONG, song.off);
    song
}

/// `[2E7Ch]`: the far pointer to the descriptor of the surface the room is
/// drawn on: a width, a height and the far pointer to its bytes.
const SURFACE: u16 = 0x2E7C;

/// `0251h:04FEh(row)` (`0x2A0E`–`0x2C10`): brings the loaded room's
/// objects to the states a row of bytes holds, and sets the room up for
/// drawing.
///
/// The walk is over every record of `20h` bytes of every entry of the
/// room's record R, in order, and takes a byte of the row for a record of
/// kind 0, 1, 4 or 5, the record's byte `+0` (the table at `0x2C11`). For
/// kind 0 a byte of 1 or 2 stores the byte less 1 at `+2` (`0x2A67`). For
/// the others a byte of 1 clears `+2`, and one above sets `+2` to 1, `+9`
/// to the byte less 2 and the word `+0Ah` to the word `+0Ch` plus that
/// (`0x2A8F`–`0x2ACB`); a zero byte stores nothing. Every record then
/// has its hotspot follow it (`0x2AD7`).
///
/// Then each of R's word `+10h` blocks of colors at its far pointer `+1Ch`
/// is loaded, a retrace waited for ahead of each (`0x2B00`–`0x2B30`); the
/// surface's descriptor is set to 320 by 200 with its bytes right after
/// it, at `+8`, and selected (`0x2B32`–`0x2B55`); the sprite routines get
/// R's first two words, twice, as their window and that surface
/// (`0x2B5D`–`0x2B7E`); and the regions of the file's second part, where
/// it has one, are added: its word `+6` records of `2Eh` bytes at its far
/// pointer `+0`, then its word `+4` records of `12h` bytes from its `+8`
/// (`0x2B86`–`0x2C06`). Last, every tile is marked (`0x2C08`).
pub(crate) fn restore(api: &mut dyn Engine, mut row: Far) {
    let record = global(api, RECORD);
    let mut entry = pointer(api, record.at(0x18));
    let mut entries = api.far_word(record.at(0xC));
    while entries != 0 {
        entries = entries.wrapping_sub(1);
        let mut rec = pointer(api, entry.at(0xC)); // 0x2A39
        let mut left = api.far_word(entry.at(2));
        while left != 0 {
            left = left.wrapping_sub(1);
            match api.far_byte(rec) {
                0 => {
                    let b = api.far_byte(row); // 0x2A67
                    row = row.at(1);
                    if b == 1 || b == 2 {
                        api.set_far_byte(rec.at(2), b.wrapping_sub(1));
                    }
                }
                1 | 4 | 5 => {
                    let b = api.far_byte(row); // 0x2A8F
                    row = row.at(1);
                    if b == 1 {
                        api.set_far_byte(rec.at(2), 0);
                    } else if b != 0 {
                        api.set_far_byte(rec.at(2), 1); // 0x2AB5
                        let frame = b.wrapping_sub(2);
                        api.set_far_byte(rec.at(9), frame);
                        let first = api.far_word(rec.at(0xC));
                        api.set_far_word(rec.at(0xA), first.wrapping_add(u16::from(frame)));
                    }
                }
                _ => {}
            }
            api.hotspot_follow(rec); // 0x2AD7
            rec = rec.at(0x20);
        }
        entry = entry.at(0x14);
    }

    let mut i = 0u16;
    while api.far_word(record.at(0x10)) > i {
        api.wait_retrace(); // 0x2B00
        let blocks = pointer(api, record.at(0x1C));
        let block = pointer(api, blocks.at(i.wrapping_mul(4)));
        api.palette_block(block); // 0x2B1B
        i = i.wrapping_add(1);
    }

    let surface = global(api, SURFACE); // 0x2B32
    api.set_far_word(surface, 0x140);
    api.set_far_word(surface.at(2), 0xC8);
    api.set_far_word(surface.at(6), surface.seg);
    api.set_far_word(surface.at(4), surface.off.wrapping_add(8));
    api.surface_select(surface); // 0x2B55
    let surface = global(api, SURFACE);
    let data = pointer(api, surface.at(4));
    let width = api.far_word(record);
    let height = api.far_word(record.at(2));
    api.sprite_window(0, 0, width, height, width, height, data); // 0x2B7E

    let second = global(api, PART_3405); // 0x2B86
    if second != Far::NULL {
        let mut region = pointer(api, second);
        let mut left = api.far_word(second.at(6));
        while left != 0 {
            left = left.wrapping_sub(1);
            api.region_add(region); // 0x2BBB
            region = region.at(0x2E);
        }
        let mut region = second.at(8);
        let mut left = api.far_word(second.at(4));
        while left != 0 {
            left = left.wrapping_sub(1);
            api.region_add(region); // 0x2BF2
            region = region.at(0x12);
        }
    }
    api.tiles_set(); // 0x2C08
}

/// `DS:22A8h`: a table of far pointers to names, one a frame.
const NAMES: u16 = 0x22A8;

/// `0251h:07BFh(rec)` (`0x02CCF`–`0x02DB2`): carries an object's state to
/// the first hotspot of the room whose id is the object's.
///
/// The object's id is its byte `+13h`; nothing happens for id 0, for an
/// object of kind 1, 2 or 3 (its byte `+0`; the table at `0251h:08A3h`), for
/// one of kind 4 unless its id is 7, and without the part at `[3405h]`,
/// whose first far pointer leads to the hotspots, records of `2Eh` bytes,
/// and whose word `+6` counts them. A hotspot's id is the low twelve bits
/// of its word `+10h`. Bit 0 of the hotspot's word `+4` follows bit 0 of
/// the object's byte `+2`. With the bit set, an object of kind 5 with an id
/// from `C8h` on gives the hotspot's far pointers `+12h` and `+16h` the one
/// its frame, byte `+9`, selects in the table at `DS:22A8h`; any other with
/// id 7 clears bit 0 of the hotspot's word `+32h`. With the bit clear, id 7
/// sets that bit.
pub(crate) fn follow(api: &mut dyn Engine, rec: Far) {
    let id = u16::from(api.far_byte(rec.at(0x13)));
    if id == 0 {
        return;
    }
    match api.far_byte(rec) {
        1..=3 => return,
        4 if id != 7 => return, // 0x02CFD
        _ => {}
    }
    let part = global(api, PART_3405);
    if part == Far::NULL {
        return;
    }
    let count = api.far_word(part.at(6));
    let mut hotspot = pointer(api, part);
    for _ in 0..count {
        if api.far_word(hotspot.at(0x10)) & 0xFFF == id {
            follow_one(api, rec, hotspot, id);
            return;
        }
        hotspot = hotspot.at(0x2E);
    }
}

/// `0x02D36`–`0x02DA0`: the hotspot found for the object.
fn follow_one(api: &mut dyn Engine, rec: Far, hotspot: Far, id: u16) {
    let flags = api.far_word(hotspot.at(4));
    if api.far_byte(rec.at(2)) & 1 == 0 {
        api.set_far_word(hotspot.at(4), flags & 0xFFFE); // 0x02D8E
        if id == 7 {
            let word = api.far_word(hotspot.at(0x32));
            api.set_far_word(hotspot.at(0x32), word | 1);
        }
        return;
    }
    api.set_far_word(hotspot.at(4), flags | 1); // 0x02D43
    if api.far_byte(rec) == 5 && id.cast_signed() >= 0xC8 {
        let frame = u16::from(api.far_byte(rec.at(9)));
        let name = global(api, NAMES.wrapping_add(frame << 2));
        api.set_far_word(hotspot.at(0x14), name.seg); // 0x02D6D
        api.set_far_word(hotspot.at(0x12), name.off);
        api.set_far_word(hotspot.at(0x18), name.seg);
        api.set_far_word(hotspot.at(0x16), name.off);
    } else if id == 7 {
        let word = api.far_word(hotspot.at(0x32));
        api.set_far_word(hotspot.at(0x32), word & 0xFFFE); // 0x02D87
    }
}

/// `0251h:03C6h()` (`0x28D6`–`0x2A0D`): lets the loaded room go.
///
/// The regions of the file's second part, where it has one, are taken out
/// of the list: its word `+4` records of `12h` bytes from its `+8` on,
/// then its word `+6` records of `2Eh` bytes at its far pointer `+0`. The
/// file's block goes back to the heap, and so does the song's, once the
/// song is stopped (`0x2985`). With a fourth or a fifth part the samples
/// are stopped, once for each (`0x29AF`, `0x29CF`). Last the block at
/// `[21DCh]` goes back. The far pointers to what is gone are cleared; those
/// to the record and the third part stay as they are.
pub(crate) fn unload(api: &mut dyn Engine) {
    let second = global(api, PART_3405);
    if second != Far::NULL {
        let mut region = second.at(8);
        for _ in 0..api.far_word(second.at(4)) {
            api.region_remove(region); // 0x2909
            region = region.at(0x12);
        }
        let mut region = pointer(api, second);
        for _ in 0..api.far_word(second.at(6)) {
            api.region_remove(region); // 0x2938
            region = region.at(0x2E);
        }
        store(api, PART_3405, Far::NULL);
    }
    let file = global(api, FILE);
    if file != Far::NULL {
        api.heap_release(file); // 0x2968
        store(api, FILE, Far::NULL);
    }
    let song = global(api, SONG);
    if song != Far::NULL {
        api.song_stop(); // 0x2985
        api.heap_release(song); // 0x2992
        store(api, SONG, Far::NULL);
    }
    for (part, copy) in [(PART_340D, PART_2F78), (PART_3415, PART_2F7C)] {
        if global(api, part) != Far::NULL {
            api.effects_stop(); // 0x29AF, 0x29CF
            store(api, part, Far::NULL);
            store(api, copy, Far::NULL);
        }
    }
    let block = global(api, BLOCK_21DC);
    if block != Far::NULL {
        api.heap_release(block); // 0x29F7
        store(api, BLOCK_21DC, Far::NULL);
    }
}

/// `0251h:070Dh(row)` (`0x02C1D`–`0x02CC2`): the states of the room's
/// objects written to a row of bytes, as [`restore`] reads them. An
/// object of kind 0 gives bit 0 of its `+2` and 1; one of kind 1, 4 or 5
/// gives 1 where its `+2` is zero, and else its frame, `+9`, and 2. Any
/// other kind gives none. Answers how many bytes there are.
pub(crate) fn save_state(api: &mut dyn Engine, row: Far) -> u16 {
    let record = global(api, RECORD);
    let mut layer = pointer(api, record.at(0x18));
    let mut written = 0u16;
    for _ in 0..api.far_word(record.at(0xC)) {
        let mut object = pointer(api, layer.at(0xC)); // 0x02C4B
        for _ in 0..api.far_word(layer.at(2)) {
            let flags = api.far_byte(object.at(2));
            let state = match api.far_byte(object) {
                0 => Some((flags & 1) + 1),                                    // 0x02C75
                1 | 4 | 5 if flags == 0 => Some(1),                            // 0x02C9D
                1 | 4 | 5 => Some(api.far_byte(object.at(9)).wrapping_add(2)), // 0x02C95
                _ => None,
            };
            if let Some(state) = state {
                api.set_far_byte(row.at(written), state);
                written = written.wrapping_add(1);
            }
            object = object.at(0x20);
        }
        layer = layer.at(0x14);
    }
    written
}

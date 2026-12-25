//! Paths built and tables of offsets turned into far pointers: what the
//! library does to a file's name before it loads it and to its table
//! after.
//!
//! A file is stored with double words that count from the start of one of
//! its parts. Once it is in memory the program turns each, in place, into
//! the far pointer to that address.

use super::helpers;
use crate::titles::parsec1993::{Api, Far};

/// `DS:0061h`: the far pointer to the table of the program's arguments,
/// whose first entry is the far pointer to the path the files lie under
/// (`0x18AD`–`0x18B5`).
pub(crate) const ARGUMENTS: u16 = 0x61;

/// `184Ah:00B4h(source, destination, limit)` (`0x18554`–`0x18581`): copies
/// the string with its zero byte, and no more than `limit` bytes of it
/// (`0x18575`–`0x1857B`), upward.
pub(crate) fn copy(api: &mut dyn Api, source: Far, destination: Far, limit: u16) {
    let whole = helpers::string_length(api, source).wrapping_add(1); // 0x18565: `not cx`
    for i in 0..whole.min(limit) {
        let b = api.far_byte(source.at(i));
        api.set_far_byte(destination.at(i), b);
    }
}

/// `00B2h:0D70h(name, buffer, limit)` (`0x1890`–`0x1900`): builds a path
/// of at most `limit` bytes and a zero byte in `buffer`. A name that
/// begins with `*` is taken from its second byte on as it is (`0x189B`–
/// `0x18A1`). Any other follows the string the program's first argument
/// points to (`0x18A6`–`0x18DD`).
pub(crate) fn make_path(api: &mut dyn Api, mut name: Far, mut buffer: Far, limit: u16) {
    let mut room = limit;
    if api.far_byte(name) == b'*' {
        name = name.at(1); // 0x18A1
    } else {
        let arguments = api.ds(ARGUMENTS);
        let table = Far {
            off: api.far_word(arguments),
            seg: api.far_word(arguments.at(2)),
        };
        let prefix = Far {
            off: api.far_word(table),
            seg: api.far_word(table.at(2)),
        };
        copy(api, prefix, buffer, room); // 0x18B8
        api.set_far_byte(buffer.at(room), 0);
        let taken = helpers::string_length(api, buffer); // 0x18CF
        buffer = buffer.at(taken);
        room = room.wrapping_sub(taken);
    }
    copy(api, name, buffer, room); // 0x18ED
    api.set_far_byte(buffer.at(room), 0);
}

/// `0085h:0220h(base, offset)` (`0x0A70`–`0x0A92`): the far pointer to
/// `offset` bytes past `base`, its offset below `10h`. The offset is added
/// to the base's offset word, the low four bits of the sum stay as the
/// offset, and the rest, with the offset's high word or'd into its low
/// four bits, is rotated right by four and added to the base's segment
/// (`0x0A7E`–`0x0A90`).
pub(crate) fn add(base: Far, low: u16, high: u16) -> Far {
    let (sum, carry) = base.off.overflowing_add(low);
    let high = high.wrapping_add(u16::from(carry));
    Far {
        off: sum & 0xF,
        seg: base
            .seg
            .wrapping_add(((sum & 0xFFF0) | high).rotate_right(4)),
    }
}

/// `0085h:0147h(table)` (`0x0997`–`0x09DB`): turns the double words at
/// `table`, each an offset from `table` itself, into far pointers in
/// place, up to the first that is zero, and answers how many it turned.
pub(crate) fn relocate_table(api: &mut dyn Api, table: Far) -> u16 {
    let mut at = table;
    let mut turned = 0u16;
    loop {
        let low = api.far_word(at); // 0x09C8
        let high = api.far_word(at.at(2));
        if low | high == 0 {
            return turned; // 0x09D5
        }
        let to = add(table, low, high);
        api.set_far_word(at, to.off);
        api.set_far_word(at.at(2), to.seg);
        at = at.at(4);
        turned = turned.wrapping_add(1);
    }
}

/// `0085h:01C9h(base, entries, count)` (`0x0A19`–`0x0A5C`): turns `count`
/// double words at `entries`, each an offset from `base`, into far
/// pointers in place. A double word of zero stays zero (`0x0A32`–`0x0A37`).
pub(crate) fn relocate(api: &mut dyn Api, base: Far, entries: Far, count: u16) {
    let mut at = entries;
    for _ in 0..count {
        let low = api.far_word(at);
        let high = api.far_word(at.at(2));
        let to = if low | high == 0 {
            Far::NULL
        } else {
            add(base, low, high)
        };
        api.set_far_word(at, to.off);
        api.set_far_word(at.at(2), to.seg);
        at = at.at(4);
    }
}

/// `0248h:0000h(block)` (`0x2480`–`0x24B4`): marks a block of records of
/// `28h` bytes as turned and turns it. The block's word `+2` holds its own
/// segment or'd with its offset once that is done, and a block that
/// holds it already is left alone (`0x2491`–`0x2496`), as is a null
/// pointer. Else, for each of the word `+0` records from `+4` on, the
/// block's offset is added to the words `+4` and `+8` and its segment
/// stored at `+6` and `+0Ah`. The count runs through `loop`, so a count of
/// zero is `10000h` records (`0x24AD`).
///
/// Answers the mark exclusive-or'd with the offset the walk ends at, zero
/// where nothing was done (`0x24AF`).
pub(crate) fn turn_records(api: &mut dyn Api, block: Far) -> u16 {
    let mark = block.seg | block.off; // 0x2489
    if mark == 0 || api.far_word(block.at(2)) == mark {
        return 0;
    }
    api.set_far_word(block.at(2), mark); // 0x2496
    let mut count = api.far_word(block);
    let mut rec = block.at(4);
    loop {
        api.set_far_word(rec.at(6), block.seg); // 0x249E
        api.set_far_word(rec.at(0xA), block.seg);
        let first = api.far_word(rec.at(4)).wrapping_add(block.off);
        api.set_far_word(rec.at(4), first);
        let second = api.far_word(rec.at(8)).wrapping_add(block.off);
        api.set_far_word(rec.at(8), second);
        rec = rec.at(0x28);
        count = count.wrapping_sub(1);
        if count == 0 {
            return mark ^ rec.off;
        }
    }
}

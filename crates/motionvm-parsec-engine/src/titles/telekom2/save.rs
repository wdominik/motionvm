//! The saved game, `TK2.SAV`: the four routines of segment `0A89h` that
//! read, write and fill its block.
//!
//! Re-expressed from `0A89h:000Ah` (image `0xA89A`–`0xAA4D`), `0A89h:01CAh`
//! (`0xAA5A`–`0xABCB`), `0A89h:033Ch` (`0xABCC`–`0xACD4`) and `0A89h:0445h`
//! (`0xACD5`–`0xACDB`) against [`Api`] alone. The main routine calls the
//! first at `0x0623` and the second at `0x06AF`; the options call the third
//! at `0x8F11` and `0x8F5B` and the fourth at `0x8F2F`. The segment's fifth
//! routine is slot 31 of the room table (`room31`), which copies the block
//! back into the program's state.
//!
//! The file is the block of `4AEh` bytes at `DS:342Ah`:
//!
//! | Offset | Bytes | What |
//! |---|---|---|
//! | `+0` | `16h` | `DS:21E2h`; its first word is `4B54h` in the file |
//! | `+16h` | 4 | the seed of the scrambling: the BIOS tick count at `0000h:046Ch` |
//! | `+1Ah` | 4 | a sum over the words of the two runs below, each taken signed and as it is before it is scrambled |
//! | `+1Eh` | 2 | the exclusive or of the same words |
//! | `+20h` | `20h` | `DS:33ACh` |
//! | `+40h` | `3E0h` | `DS:2FA6h`, the rooms' rows |
//! | `+420h` | 8 | `DS:2F9Eh`, the count and the words of the rooms noted to go back to |
//! | `+428h` | `30h` | `DS:2248h`, the figure's walker record |
//! | `+458h` | `30h` | `DS:2278h`, the walker record behind it |
//! | `+488h` | `0Ah` | `DS:21F8h` |
//! | `+492h` | `1Bh` | `DS:33D0h` |
//! | `+4ADh` | 1 | 0 |
//!
//! Ten words from `+2` and `246h` words from `+20h` are scrambled: each
//! is exclusive-ored with the next answer of the random generator for 1
//! and `FFFEh`, seeded with the word pair at `+16h`. The generator's
//! first answer after the seed starts the sum, widened by its sign, and
//! its second the exclusive or.

use super::logic::{BACK, HERE, OTHER, ROOM, ROOM_ROWS, STATE_33AC, WALKER};
use super::room31::{BLOCK_21E2, BLOCK_21F8, BLOCK_33D0, BUFFER, ERROR, FORMAT};
use crate::titles::parsec1993::{Api, Far};

/// `DS:1244h`: the name `*TK2.SAV`, which `0xA8D5` and `0xAA71` hand to
/// `00B2h:0D70h`.
const NAME: u16 = 0x1244;
/// The `50h` both routines hand to `00B2h:0D70h` with the name (`0xA8CD`,
/// `0xAA69`).
const LIMIT: u16 = 0x50;
/// The block's `4AEh` bytes: what `0xA8A8` clears, the capacity `0xA8C0`
/// stores, the length `0xA8F9`–`0xA90B` tests for and what `0xAB9A` writes.
const SIZE: u16 = 0x4AE;
/// `[26FCh]`: 1 once the block is filled (`0xACCD`); the writer returns at
/// once while it is 0 (`0xAA5F`).
const FILLED: u16 = 0x26FC;
/// `DS:108Bh`: the text "DOS-Fehler : Kann "%s" nicht anlegen!"
/// (`0xAB8F`).
const CREATE_ERROR: u16 = 0x108B;
/// `DS:10B3h`: the text "DOS-Fehler : Kann "%s" nicht abspeichern!"
/// (`0xABB7`).
const WRITE_ERROR: u16 = 0x10B3;
/// `0000h:046Ch`: the BIOS tick count, whose two words `0xAA88` and
/// `0xAA8C` read.
const CLOCK: Far = Far { seg: 0, off: 0x46C };
/// The word `4B54h` at the block's `+0` (`0xAAD7`, `0xAA13`).
const SIGNATURE: u16 = 0x4B54;
/// The block's `+16h`: the seed (`0xA961`–`0xA965`, `0xAA94`–`0xAA98`).
const SEED: u16 = BUFFER + 0x16;
/// The block's `+1Ah`: the sum (`0xAA1A`–`0xAA27`, `0xAABC`–`0xAAC0`).
const SUM: u16 = BUFFER + 0x1A;
/// The block's `+1Eh`: the exclusive or (`0xAA2C`, `0xAAD3`).
const XOR: u16 = BUFFER + 0x1E;
/// The two runs of scrambled words, each with its first word and its
/// count: `0xA998`–`0xA9A1` and `0xA9D7`–`0xA9E0` in the reader,
/// `0xAAE8`–`0xAAF1` and `0xAB31`–`0xAB3A` in the writer.
const RUNS: [(u16, u16); 2] = [(BUFFER + 2, 10), (BUFFER + 0x20, 0x246)];

/// Runs the routine at `0A89h:off`; `false` for an offset there is none
/// at.
pub(super) fn run(api: &mut dyn Api, off: u16) -> bool {
    match off {
        0x000A => load(api),
        0x01CA => {
            write(api);
        }
        0x033C => capture(api),
        0x0445 => restore(api),
        _ => return false,
    }
    true
}

/// `0A89h:0445h` (`0xACD5`–`0xACDB`): 31 in the room word, so that the
/// main loop calls slot 31 next.
fn restore(api: &mut dyn Api) {
    api.set_word(ROOM, 31);
}

/// `0A89h:000Ah` (`0xA89A`–`0xAA4D`). Clears the block, has the file
/// loaded into it through a descriptor in its frame (`0xA8BB`–`0xA8E5`)
/// and goes by the length the load left in the descriptor, both of its
/// words (`0xA8ED`–`0xA918`). `16h` bytes are format 1: the block's first
/// word has to be 0, the string at `+2` at most 16 long, signed, and the
/// word at `+14h` at most 1 (`0xA91C`–`0xA950`). `4AEh` bytes are format
/// 2, unscrambled and checked as [`decode`] says. Any other length, and a
/// failed check, hands the text at `DS:269Ch` to `00B2h:0908h`. Last it
/// calls slot 31 (`0xAA46`–`0xAA47`).
fn load(api: &mut dyn Api) {
    let block = api.ds(BUFFER);
    api.setmem(block, 0, SIZE);
    let path = api.frame_ptr(0x6E); // 0xA8D0
    api.set_far_word(path.at(0x57), 0);
    api.set_far_word(path.at(0x55), SIZE);
    api.set_far_word(path.at(0x5B), block.seg);
    api.set_far_word(path.at(0x59), block.off);
    api.make_path(api.ds(NAME), path, LIMIT);
    api.load_file(path);
    let high = api.far_word(path.at(0x53));
    let low = api.far_word(path.at(0x51));
    let valid = match (low, high) {
        (0x16, 0) => {
            // 0xA91C
            api.set_word(FORMAT, 1);
            api.word(BUFFER) == 0
                && api.string_length(block.at(2)).cast_signed() <= 16
                && api.word(BUFFER + 0x14) <= 1
        }
        (SIZE, 0) => {
            // 0xA958
            api.set_word(FORMAT, 2);
            decode(api)
        }
        _ => false,
    };
    if !valid {
        api.terminate(api.ds(ERROR), None);
    } // 0xAA3D
    api.restore_slot(); // 0xAA47
}

/// The random generator's answer for 1 and `FFFEh`: the calls of
/// `1842h:002Eh` at `0xA975`, `0xA988`, `0xA9AA` and `0xA9E9` in the
/// reader and at `0xAAB0`, `0xAAC8`, `0xAB12` and `0xAB5B` in the writer.
fn draw(api: &mut dyn Api) -> u16 {
    api.random(1, 0xFFFE)
}

/// A word as the `cwd` ahead of each `add` and `adc` widens it
/// (`0xA9BD`–`0xA9C1`).
fn signed(word: u16) -> i32 {
    i32::from(word.cast_signed())
}

/// The low and the high word of a sum.
fn halves(sum: i32) -> (u16, u16) {
    let [a, b, c, d] = sum.to_le_bytes();
    (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]))
}

/// `0xA95E`–`0xAA37`. Seeds the generator with the block's `+16h`, draws
/// the start of the sum and of the exclusive or, and takes each word of
/// the two runs through the next draw, adding and combining what comes
/// out. The block is good when its first word is [`SIGNATURE`], sum and
/// exclusive or are those at `+1Ah` and `+1Eh`, and the word at `+14h` is
/// at most 1 (`0xAA10`–`0xAA37`). The reader keeps both in its frame and
/// in SI.
fn decode(api: &mut dyn Api) -> bool {
    api.random_seed(api.word(SEED), api.word(SEED + 2));
    let mut sum = signed(draw(api));
    let mut xor = draw(api);
    for (start, count) in RUNS {
        for i in 0..count {
            let at = start + 2 * i;
            let mask = draw(api);
            let word = api.word(at) ^ mask;
            api.set_word(at, word);
            sum = sum.wrapping_add(signed(word));
            xor ^= word;
        }
    }
    let (low, high) = halves(sum);
    api.word(BUFFER) == SIGNATURE
        && api.word(SUM + 2) == high
        && api.word(SUM) == low
        && api.word(XOR) == xor
        && api.word(BUFFER + 0x14) <= 1
}

/// `0xAAF6`–`0xAB29` and `0xAB3F`–`0xAB72`. Each word of the two runs
/// is added to the sum at `+1Ah` and combined into the word at `+1Eh` as
/// it stands, and then scrambled with the next draw. The writer keeps both
/// in the block, so each is stored before the draw's call.
fn encode(api: &mut dyn Api) {
    for (start, count) in RUNS {
        for i in 0..count {
            let at = start + 2 * i;
            let word = api.word(at);
            let (lo, hi) = halves(signed(word));
            let (next, carry) = api.word(SUM).overflowing_add(lo);
            api.set_word(SUM, next);
            api.set_word(
                SUM + 2,
                api.word(SUM + 2)
                    .wrapping_add(hi)
                    .wrapping_add(u16::from(carry)),
            );
            api.set_word(XOR, api.word(XOR) ^ word);
            let mask = draw(api);
            api.set_word(at, api.word(at) ^ mask);
        }
    }
}

/// `0A89h:01CAh` (`0xAA5A`–`0xABCB`). Returns at once while [`FILLED`] is
/// 0. Stores the BIOS tick count as the seed, starts sum and exclusive or
/// with the generator's first two draws, stores [`SIGNATURE`] and a 0 in
/// the block's last byte, and scrambles the block as [`encode`] says
/// (`0xAA84`–`0xAB72`). Then the file is created with attribute `20h`,
/// the block written and the file closed; a negative handle, signed, and
/// a count written other than `4AEh` each hand a text and the path to
/// `00B2h:0908h` (`0xAB74`–`0xABC3`). The block stays scrambled and
/// [`FILLED`] stays set. The answer, whether the file was written, is not
/// the original's.
fn write(api: &mut dyn Api) -> bool {
    if api.word(FILLED) == 0 {
        return false;
    }
    let path = api.frame_ptr(0x66); // 0xAA6C
    api.make_path(api.ds(NAME), path, LIMIT);
    let high = api.far_word(CLOCK.at(2));
    let low = api.far_word(CLOCK);
    api.set_word(SEED + 2, high);
    api.set_word(SEED, low);
    api.random_seed(low, high); // 0xAAA4
    let (lo, hi) = halves(signed(draw(api)));
    api.set_word(SUM + 2, hi);
    api.set_word(SUM, lo);
    let xor = draw(api);
    api.set_word(XOR, xor);
    api.set_word(BUFFER, SIGNATURE);
    api.set_byte(BUFFER + 0x4AD, 0); // 0xAADC
    encode(api);
    let handle = api.file_create(path, 0x20); // 0xAB7B
    if handle.cast_signed() < 0 {
        api.terminate(api.ds(CREATE_ERROR), Some(path));
    }
    let written = api.file_write(handle, api.ds(BUFFER), SIZE) == SIZE;
    if !written {
        // 0xABAC
        api.terminate(api.ds(WRITE_ERROR), Some(path));
    }
    api.file_close(handle); // 0xABC3
    written
}

/// The block written by [`write()`] as soon as it is filled, and made
/// readable again: the original writes at its end, where nothing reads the
/// scrambled block any more, but here the player may still load it. A
/// block that could be written is not written a second time at the end.
pub(super) fn keep(api: &mut dyn Api) {
    if api.word(FILLED) == 0 {
        return;
    }
    let block: Vec<u8> = (0..SIZE).map(|i| api.byte(BUFFER + i)).collect();
    let written = write(api);
    for (at, byte) in (BUFFER..).zip(block) {
        api.set_byte(at, byte);
    }
    api.set_word(FILLED, u16::from(!written));
}

/// `0A89h:033Ch` (`0xABCC`–`0xACD4`). Returns at once for a negative
/// `[2F9Ch]`. Else it has the room's object states written to the room's
/// row, notes the room on the list at `[2F9Eh]`, copies the eight blocks
/// into [`BUFFER`] and takes the room off the list again by its count
/// alone (`0xACC3`): the block holds the list with the room on it. Last
/// it stores format 2 and sets [`FILLED`].
fn capture(api: &mut dyn Api) {
    if api.word(HERE).cast_signed() < 0 {
        return;
    } // 0xABD0
    api.objs_save_state(api.ds(ROOM_ROWS.wrapping_add(api.word(HERE) << 5)));
    let depth = api.word(BACK).wrapping_add(1); // 0xABED
    api.set_word(BACK, depth);
    api.set_word(BACK.wrapping_add(depth << 1), api.word(HERE));
    let block = api.ds(BUFFER);
    api.movmem(api.ds(BLOCK_21E2), block, 0x16); // 0xAC12
    api.movmem(api.ds(STATE_33AC), block.at(0x20), 0x20); // 0xAC2A
    api.movmem(api.ds(ROOM_ROWS), block.at(0x40), 0x3E0); // 0xAC43
    api.movmem(api.ds(BACK), block.at(0x420), 8); // 0xAC5B
    api.movmem(api.ds(WALKER), block.at(0x428), 0x30); // 0xAC73
    api.movmem(api.ds(OTHER), block.at(0x458), 0x30); // 0xAC8B
    api.movmem(api.ds(BLOCK_21F8), block.at(0x488), 10); // 0xACA3
    api.movmem(api.ds(BLOCK_33D0), block.at(0x492), 0x1B); // 0xACBB
    api.set_word(BACK, api.word(BACK).wrapping_sub(1)); // 0xACC3
    api.set_word(FORMAT, 2);
    api.set_word(FILLED, 1);
}

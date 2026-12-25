//! Slot 31 of the table at `DS:250Ch`, `0A89h:044Ch`: the saved game's
//! block at `DS:342Ah` copied back into the program's state.
//!
//! Re-expressed from `0xACDC`–`0xAE1C` against [`Api`] alone. The routine
//! is no room and has no frame loop: it runs from its entry to its `retf`,
//! which is all of [`Logic::enter`] here, and leaves the room word naming
//! the room to go on in. The routine that reads the file calls it as well,
//! with `push cs` and a near `call` (`0xAA46`–`0xAA47`).

use super::logic::{
    BACK, ENTRY, OTHER, ROOM, ROOM_ROWS, STATE_33AC, VARIANT, WALKER, load_far, store_far,
};
use crate::titles::parsec1993::logic::{no_callback, no_head};
use crate::titles::parsec1993::{Api, Logic};

/// `DS:342Ah`: the block of `4AEh` bytes the saved game is read into and
/// written from (`0xACEB`, `0xAC01`, `0xA8A3`, `0xAA7F`).
pub(super) const BUFFER: u16 = 0x342A;
/// `[26FEh]`: which kind of block [`BUFFER`] holds. `0xA91C` stores 1 for
/// a file of `16h` bytes, `0xA958` and `0xACC7` store 2 for a whole one,
/// and `0xACF0` goes by it.
pub(super) const FORMAT: u16 = 0x26FE;
/// `DS:269Ch`: the text "Der Spielstand enthält ungültige Daten!", which
/// `0xAD93` and `0xAA3A` hand to `00B2h:0908h`.
pub(super) const ERROR: u16 = 0x269C;
/// `DS:21E2h`: `16h` bytes, the block's `+0` (`0xAC0F`, `0xADA1`).
pub(super) const BLOCK_21E2: u16 = 0x21E2;
/// `DS:33D0h`: `1Bh` bytes, the block's `+492h` (`0xACB8`, `0xADE6`).
pub(super) const BLOCK_33D0: u16 = 0x33D0;
/// `DS:21F8h`: ten bytes, the block's `+488h` (`0xACA0`, `0xAD64`). Slots
/// 32 and 33 keep them aside and store four words of their own
/// (`0xF9F7`–`0xFA14`, `0xFBC2`–`0xFBDF`).
pub(super) const BLOCK_21F8: u16 = 0x21F8;
/// `[33BDh]`: a byte that, when it is not 0, selects the entry of
/// [`TABLE_2204`] copied to entry 1 (`0xADFB`–`0xAE17`).
const STATE_33BD: u16 = 0x33BD;
/// `DS:2204h`: a table of far pointers, which `0xAE0C`–`0xAE10` index by
/// four times [`STATE_33BD`].
const TABLE_2204: u16 = 0x2204;
/// `[2208h]`:`[220Ah]`: entry 1 of [`TABLE_2204`], the store of
/// `0xAE14`–`0xAE17`.
const ENTRY_1: u16 = 0x2208;

/// The routine's parts as the runner takes a table entry.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: no_head,
    frame: |_| false,
    leave: |_| {},
    callback: no_callback,
};

/// `0A89h:044Ch` (`0xACDC`–`0xAE1C`). Frees cel bank 1 (`0xACE2`) and
/// goes by [`FORMAT`]. For 1, the block's word `+14h` becomes the
/// figure's variant, and room and entry word 0 (`0xAD00`–`0xAD10`). For 2,
/// the list of rooms, the two walker records and [`BLOCK_21F8`] are
/// copied out of the block, and the last room of the list becomes the
/// room, with entry −1 (`0xAD19`–`0xAD8A`). For any other value
/// `00B2h:0908h` gets [`ERROR`]. Then the four blocks every format has
/// are copied out (`0xAD9E`–`0xADF3`), and entry 1 of [`TABLE_2204`] is
/// set from the restored [`STATE_33BD`].
fn enter(api: &mut dyn Api) {
    api.graphics_free(1); // 0xACE2
    let block = api.ds(BUFFER);
    match api.word(FORMAT) {
        1 => {
            api.set_word(VARIANT, api.word(BUFFER + 0x14)); // 0xAD00
            api.set_word(ROOM, 0);
            api.set_word(ENTRY, 0);
        }
        2 => {
            api.movmem(block.at(0x420), api.ds(BACK), 8); // 0xAD29
            api.movmem(block.at(0x428), api.ds(WALKER), 0x30); // 0xAD41
            api.movmem(block.at(0x458), api.ds(OTHER), 0x30); // 0xAD59
            api.movmem(block.at(0x488), api.ds(BLOCK_21F8), 10); // 0xAD71
            let count = api.word(BACK); // 0xAD79
            api.set_word(ROOM, api.word(BACK.wrapping_add(count << 1)));
            api.set_word(BACK, count.wrapping_sub(1));
            api.set_word(ENTRY, 0xFFFF);
        }
        _ => {
            api.terminate(api.ds(ERROR), None); // 0xAD96
        }
    }
    api.movmem(block, api.ds(BLOCK_21E2), 0x16); // 0xADAA
    api.movmem(block.at(0x20), api.ds(STATE_33AC), 0x20); // 0xADC2
    api.movmem(block.at(0x40), api.ds(ROOM_ROWS), 0x3E0); // 0xADDB
    api.movmem(block.at(0x492), api.ds(BLOCK_33D0), 0x1B); // 0xADF3
    let index = u16::from(api.byte(STATE_33BD));
    if index != 0 {
        let pointer = load_far(api, TABLE_2204 + 4 * index); // 0xAE0C
        store_far(api, ENTRY_1, pointer);
    }
}

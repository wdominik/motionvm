//! Evidence-board storage and item overlay, `0x39E80` onward.
//!
//! Saved tables remain in the original flag block; this module owns only the
//! separate globals and decoded card records. See `board-data.json`.

use crate::flags;
use crate::game::Game;
use crate::{Error, Result};
use motionvm_adgames_formats::le::LeImage;

const FLAGS_BASE: u32 = 0x68ED0;

pub(crate) struct State {
    pub(crate) suspect_limit: i32,
    pub(crate) statement_limit: i32,
    pub(crate) item_limit: i32,
    pub(crate) clue_limit: i32,
    pub(crate) item_scan: i32,
    pub(crate) removed_tail: i32,
    pub(crate) score: i32,
    pub(crate) cards: [Card; 12],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Card {
    pub(crate) bounds: [i32; 4],
    pub(crate) cursor: i32,
    pub(crate) object: i32,
    pub(crate) target: [i32; 2],
    pub(crate) weight: i32,
    pub(crate) available: i32,
    pub(crate) slot: i32,
}

impl State {
    pub(crate) fn load(exe: &LeImage) -> Result<Self> {
        let [
            _,
            suspect_limit,
            statement_limit,
            item_limit,
            clue_limit,
            item_scan,
            removed_tail,
        ] = exe.va_dwords::<7>(0x86984)?;
        // Twelve cards of eleven dwords each.
        let fields = exe.va_dwords::<{ 12 * 11 }>(0x86774)?;
        let (rows, _) = fields.as_chunks::<11>();
        let cards = std::array::from_fn(|index| {
            let [
                x0,
                y0,
                x1,
                y1,
                cursor,
                object,
                tx,
                ty,
                weight,
                available,
                slot,
            ] = rows[index];
            Card {
                bounds: [x0, y0, x1, y1],
                cursor,
                object,
                target: [tx, ty],
                weight,
                available,
                slot,
            }
        });
        Ok(Self {
            suspect_limit,
            statement_limit,
            item_limit,
            clue_limit,
            item_scan,
            removed_tail,
            score: 0,
            cards,
        })
    }
}

/// Boot writes at `0x1902D..0x191E4`; these are instructions, not a
/// fabricated data format. Tables stay mutable and retain their saved bytes.
pub(crate) fn initialize(flags: &mut [u8; flags::LEN]) {
    flags[flags::BOARD_INITIAL_SELECTION] = 1; // `0x18E53`: initialize the first displayed selections.
    for index in 0u16..10 {
        put(flags, 0x69174 + u32::from(index) * 4, i32::from(index));
        put(flags, 0x6914C + u32::from(index) * 4, i32::from(index + 10));
    }
    for index in 0u16..12 {
        put(flags, 0x6919C + u32::from(index) * 4, i32::from(index + 20));
    }
    for index in 0u16..8 {
        put(flags, 0x691CC + u32::from(index) * 4, i32::from(index + 32));
    }
    for (index, value) in (0u32..).zip([
        20, 32, 21, 22, 23, 24, 25, 33, 26, 34, 27, 35, 28, 36, 29, 37, 30, 38, 31, 39,
    ]) {
        put(flags, 0x691EC + index * 4, value);
    }
    for (index, value) in (0u32..).zip([0x53, 0x50, 0x41, 0x46, 0x13, 0x1B, 0x1F, 0x3F]) {
        put(flags, 0x6923C + index * 4, value);
    }
    for index in 0..9 {
        put(flags, 0x69264 + index * 4, 0x63);
    }
}

pub(crate) fn get(game: &Game, address: u32) -> i32 {
    flags::signed(&game.flags, crate::num::wide(address - FLAGS_BASE))
}

pub(crate) fn set(game: &mut Game, address: u32, value: i32) {
    put(&mut game.flags, address, value);
}

fn put(flags: &mut [u8; flags::LEN], address: u32, value: i32) {
    let at = crate::num::wide(address - FLAGS_BASE);
    flags::set_dword(flags, at, crate::num::unsigned_dword(value));
}

pub(crate) fn table(game: &Game, address: u32, index: i32) -> Result<i32> {
    let offset = crate::num::wide(
        u32::try_from(index)
            .ok()
            .and_then(|index| index.checked_mul(4))
            .and_then(|index| address.checked_add(index))
            .and_then(|address| address.checked_sub(FLAGS_BASE))
            .ok_or_else(|| Error::format("board table index is outside the saved state"))?,
    );
    let raw = game
        .flags
        .get(offset..)
        .and_then(<[u8]>::first_chunk)
        .ok_or_else(|| Error::format("board table read is outside the saved state"))?;
    Ok(i32::from_le_bytes(*raw))
}

/// `0x39E80`: the three destination pointers are offsets into the
/// column-major offscreen buffer, not mouse positions or cursor hotspots.
pub(crate) fn draw_item(game: &mut Game, item: i32) -> Result<()> {
    let origin = match game.flags[flags::BOARD_ITEM_POSITION] {
        0 => (220, 60), // D[0x63DEC] - D[0x591D0] = 220 * 200 + 60.
        1 => (70, 120),
        2 => (150, 120),
        _ => return Ok(()),
    };
    let index = usize::try_from(item).map_err(|_| Error::format("negative board item index"))?;
    let cursor = game
        .scene
        .overlay
        .cursors
        .get(index)
        .ok_or_else(|| Error::format("board item index exceeds original cursor table"))?;
    if cursor.bms <= 0 {
        return Err(Error::format("board item has no original bitmap"));
    }
    let bitmap = game.data.circus_image(
        usize::try_from(cursor.bms)
            .map_err(|_| Error::format("cursor bitmap index is negative"))?
            - 1,
    )?;
    game.presentation
        .framebuffer
        .blit_sprite(bitmap, origin.0, origin.1);
    Ok(())
}

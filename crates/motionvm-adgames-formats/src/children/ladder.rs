//! Shipping `VLADDER.EXE` board, animation, and motion tables.
//! Preferred LE bases are `0x10000` and `0x20000`.
//! Shipping executable SHA-256:
//! `f6578feb2a1ee167500ebf50db1274a3776569da0c1738e35db924c52a88194c`.

use crate::le::LeImage;
use crate::{Error, Result};

/// Columns per board in the `VLADDER.EXE` board table at `0x2007C`.
pub const COLUMNS: usize = 9;
/// Rows per board in the `VLADDER.EXE` board table at `0x2007C`.
pub const ROWS: usize = 5;
/// Connection tiles per board, stored consecutively at `0x2007C`.
pub const CELLS: usize = COLUMNS * ROWS;
/// Level count checked against the DWORD at `0x20160`.
pub const LEVELS: usize = 5;

/// Board and endpoint tables checked before loading bitmap resources.
#[derive(Debug)]
pub struct BoardTables {
    /// Initial connection tiles for all five levels, read from `0x2007C`.
    pub boards: [[u8; CELLS]; LEVELS],
    /// Initial held tile per level, read from `0x20060`.
    pub cursors: [u8; LEVELS],
    /// Starting column per level, read from `0x20010`.
    pub start_x: [i32; LEVELS],
    /// Starting row per level, read from `0x20024`.
    pub start_y: [i32; LEVELS],
    /// Destination column per level, read from `0x20038`.
    pub end_x: [i32; LEVELS],
    /// Destination row per level, read from `0x2004C`.
    pub end_y: [i32; LEVELS],
    /// Rotated connection mask for each tile value, read from `0x2022F`.
    pub rotations: [u8; 16],
}

impl BoardTables {
    /// Checks the shipping executable and its board indices and endpoints.
    pub fn read(image: &LeImage) -> Result<Self> {
        // The entry and the timer-programming operands, byte for byte: a
        // build that differs here is not the one the tables were read from.
        super::verify_build(
            image,
            "VLADDER.EXE",
            43_254,
            &[
                (0x1194c, b"\x53\x51\x52\x56\x57\x55\x89\xe5\x83\xec\x08"),
                (0x12801, b"\x30\xc0\xee\xb0\x40\xee"),
                (0x125b4, b"\xe8\xd3\xe9\xff\xff\xe8\x4a\xe8\xff\xff\x31\xc0"),
            ],
        )?;
        let [levels] = super::integers::<1>(image, 0x160)?;
        if usize::try_from(levels) != Ok(LEVELS) {
            return Err(Error::format("unsupported ladder level count"));
        }
        let boards = *image.va_table::<CELLS, LEVELS>(0x2007c)?;
        let cursors = *image.va_array::<LEVELS>(0x20060)?;
        let rotations = *image.va_array::<16>(0x2022f)?;
        if boards
            .as_flattened()
            .iter()
            .chain(&cursors)
            .chain(&rotations)
            .any(|&tile| tile > 15)
        {
            return Err(Error::format("invalid ladder connection bitmap index"));
        }
        let start_x = super::integers(image, 0x10)?;
        let start_y = super::integers(image, 0x24)?;
        let end_x = super::integers(image, 0x38)?;
        let end_y = super::integers(image, 0x4c)?;
        for (xs, ys) in [(&start_x, &start_y), (&end_x, &end_y)] {
            if xs
                .iter()
                .zip(ys)
                .any(|(&x, &y)| !(0..9).contains(&x) || !(0..5).contains(&y))
            {
                return Err(Error::format("ladder endpoint outside the board"));
            }
        }
        Ok(Self {
            boards,
            cursors,
            start_x,
            start_y,
            end_x,
            end_y,
            rotations,
        })
    }
}

/// Checks the bitmap indices at `0x20240` between sprite and palette loading.
pub fn read_animation_indices(image: &LeImage) -> Result<[i32; 20]> {
    let animation_indices = super::integers::<20>(image, 0x240)?;
    if animation_indices
        .iter()
        .any(|&index| !(0..49).contains(&index))
    {
        return Err(Error::format("invalid ladder animation bitmap index"));
    }
    Ok(animation_indices)
}

/// Motion tables read after the palette, preserving the loader's read order.
#[derive(Debug)]
pub struct MotionTables {
    /// Per-level movement step values read from `0x20068`.
    pub steps: [i32; LEVELS],
    /// Path-search direction order read from `0x201A4`.
    pub direction_order: [i32; 4],
    /// Connection-mask direction selections read from `0x201B4`.
    pub direction_select: [i32; 16],
    /// Direction-mask lookup indices read from `0x201F4`.
    pub direction_index: [i32; 9],
    /// Horizontal movement delta for each direction, read from `0x20184`.
    pub delta_x: [i32; 4],
    /// Vertical movement delta for each direction, read from `0x20194`.
    pub delta_y: [i32; 4],
    /// Four validated animation bitmap indices per level, read from `0x20240`.
    pub animations: [[usize; 4]; LEVELS],
    /// Raw initial random state read from the DWORD at `0x202B8`.
    pub random_seed: u32,
}

impl MotionTables {
    /// Reads the remaining tables without advancing them or interpreting paths.
    pub fn read(image: &LeImage, animation_indices: [i32; 20]) -> Result<Self> {
        Ok(Self {
            steps: super::integers(image, 0x68)?,
            direction_order: super::integers(image, 0x1a4)?,
            direction_select: super::integers(image, 0x1b4)?,
            direction_index: super::integers(image, 0x1f4)?,
            delta_x: super::integers(image, 0x184)?,
            delta_y: super::integers(image, 0x194)?,
            animations: animation_rows(animation_indices),
            random_seed: u32::from_le_bytes(*image.va_array(0x202b8)?),
        })
    }
}

/// The animation indices four to a level, as `usize`; `read_animation_indices`
/// has held each to `0..49`.
fn animation_rows(indices: [i32; 20]) -> [[usize; 4]; LEVELS] {
    let mut rows = [[0; 4]; LEVELS];
    for (row, frames) in rows.iter_mut().zip(indices.as_chunks::<4>().0) {
        *row = frames.map(|index| usize::try_from(index).unwrap_or_default());
    }
    rows
}

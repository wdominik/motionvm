//! Original `CRAZY.EXE` overlay records and table readers.
//!
//! Shipping executable SHA-256:
//! `9341f4748ed467a95500ffb95f5beea1d6890fd11699e72d97a75e0c6b66b31d`.
//! The engine keeps the mutable copies and runs the polygon hit test.

use crate::Result;
use crate::le::LeImage;
use crate::read::Record;

/// Polygon `0x50322`, 40 bytes, ids 0..498. Vertex count at +0, then x,y pairs.
#[derive(Debug, Clone)]
pub struct Polygon {
    /// Signed vertex count at `+0` of the polygon table at `0x50322`.
    pub n: i16,
    /// Up to nine `(x, y)` vertices read from `+2` of each `0x50322` record.
    pub verts: Vec<(i16, i16)>,
}

/// One of 18 hotspot slots per location (`0x550F0`, stride 72).
#[derive(Debug, Clone, Copy)]
pub struct Hotspot {
    /// Signed polygon index at `+0` of a hotspot slot in `0x550F0`.
    pub polygon: i16,
    /// Raw enable word at `+2` of a hotspot slot in `0x550F0`.
    pub enabled: i16,
}

/// Six-byte cursor record (`0x826D4`).
#[derive(Debug, Clone, Copy)]
pub struct CursorRec {
    /// Bitmap index at `+0` of a six-byte cursor record in `0x826D4`.
    pub bms: i16,
    /// Horizontal pointer offset at `+2` of a cursor record in `0x826D4`.
    pub hot_x: i16,
    /// Vertical pointer offset at `+4` of a cursor record in `0x826D4`.
    pub hot_y: i16,
}

/// Type record: 30 slots of `{bms, x, y}` (`0x55EB8`, 180 bytes).
#[derive(Debug, Clone)]
pub struct SpriteType {
    /// Ordered `(bitmap, x, y)` triples in one 180-byte record at `0x55EB8`.
    pub slots: [(i16, i16, i16); 30],
}

/// Per-object `{type, drawn}` (`0x7D29C`, 4 bytes).
#[derive(Debug, Clone, Copy)]
pub struct LocObject {
    /// Sprite-type index at `+0` of an object record in `0x7D29C`.
    pub typ: i16,
    /// Raw draw-state word at `+2` of an object record in `0x7D29C`.
    pub drawn: i16,
}

/// Walk record `location * 0x1A + 0x82960`: `+0` u8 idle-table selector
/// (`0x19760` picks code table `0x10D8` when 2, else `0x10EC`), `+2` default
/// actor, `+6/+0xA` walk-in dest, `+0xE` current actor (`0x8296E`),
/// `+0x12/+0x16` current x/y.
#[derive(Debug, Clone, Copy, Default)]
pub struct WalkRec {
    /// Idle-table selector at `+0` of `0x82960`, tested against two by `0x19760`.
    pub selector: u8,
    /// Saved byte at +1; the walk routine ignores it.
    pub reserved: u8,
    /// Default actor index at `+2` of a walk record in `0x82960`.
    pub actor: i32,
    /// Horizontal walk-in destination at `+6` of a walk record in `0x82960`.
    pub x: i32,
    /// Vertical walk-in destination at `+0xA` of a walk record in `0x82960`.
    pub y: i32,
    /// Current actor index at `+0xE` of a walk record in `0x82960`.
    pub cur_actor: i32,
    /// Current actor x-coordinate at `+0x12` of a walk record in `0x82960`.
    pub cur_x: i32,
    /// Current actor y-coordinate at `+0x16` of a walk record in `0x82960`.
    pub cur_y: i32,
}

/// Load address of the polygon records in `CRAZY.EXE`: `0x50322`.
pub const POLY_BASE: u32 = 0x50322;
/// Byte stride of the polygon records at `0x50322`.
pub const POLY_STRIDE: usize = 40;
/// Number of polygon records read from `0x50322`.
pub const POLY_COUNT: usize = 499;
/// Load address of the per-location hotspot table: `0x550F0`.
pub const HOTSPOT_BASE: u32 = 0x550F0;
/// Byte stride between location rows in the hotspot table at `0x550F0`.
pub const HOTSPOT_STRIDE: usize = 72;
/// Number of four-byte hotspot slots per location at `0x550F0`.
pub const SLOTS: usize = 18;
/// Load address of the sprite-type table: `0x55EB8`.
pub const TYPE_BASE: u32 = 0x55EB8;
/// Byte stride between sprite types at `0x55EB8`, each containing 30 triples.
pub const TYPE_STRIDE: usize = 180;
/// The type table ends at `OBJ_BASE`; bank objects 0x59..0x5B use its last rows.
pub const TYPE_COUNT: usize = (0x7D29C - 0x55EB8) / TYPE_STRIDE;
/// Load address of the per-location object table: `0x7D29C`.
pub const OBJ_BASE: u32 = 0x7D29C;
/// Byte stride between location rows in the object table at `0x7D29C`.
pub const OBJ_LOC_STRIDE: usize = 0x1B8;
/// Number of four-byte objects per location at `0x7D29C`.
pub const OBJ_PER_LOC: usize = 110;
/// Load address of the cursor bitmap and pointer-offset table: `0x826D4`.
pub const CURSOR_BASE: u32 = 0x826D4;
/// Byte stride between cursor records at `0x826D4`.
pub const CURSOR_STRIDE: usize = 6;
/// Number of cursor records read from `0x826D4`.
pub const CURSOR_COUNT: usize = 107;
/// Load address of the actor walking table: `0x82960`.
pub const WALK_BASE: u32 = 0x82960;
/// Byte stride between walking records at `0x82960`, including padding.
pub const WALK_STRIDE: usize = 0x1A;
/// Load address of the location palette identifiers and filenames: `0x50010`.
pub const PAL_BASE: u32 = 0x50010;
/// Byte stride between palette records at `0x50010`.
pub const PAL_STRIDE: usize = 16;
/// 48 playable + intro plate index 48 (`0x11FA0(0x30)`). Hotspot/object/walk
/// blocks in the EXE are 49 rows (`0xDC8/72`, `0x5438/0x1B8`).
pub const LOCATIONS: usize = 49;

/// The polygon, cursor and palette tables as `CRAZY.EXE` ships them.
#[derive(Debug, Clone)]
pub struct Overlay {
    /// Polygon records from `0x50322`, indexed by hotspot polygon number.
    pub polygons: Vec<Polygon>,
    /// Cursor records from `0x826D4`, indexed by verb or inventory cursor.
    pub cursors: Vec<CursorRec>,
    /// `palette_id` (1-based) and 8.3 name per location index 0..47.
    pub palettes: Vec<(u16, String)>,
}

impl Overlay {
    /// Read polygons at `0x50322`, cursors at `0x826D4`, and palettes at `0x50010`.
    pub fn load(exe: &LeImage) -> Result<Self> {
        let polygons = exe
            .va_records::<POLY_STRIDE>(POLY_BASE, POLY_COUNT)?
            .iter()
            .map(|raw| {
                let n = Record(raw).i16::<0>();
                let count = usize::try_from(n.clamp(0, 9)).unwrap_or_default();
                let verts = raw[2..]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .take(count)
                    .map(|vertex| {
                        let vertex = Record(vertex);
                        (vertex.i16::<0>(), vertex.i16::<2>())
                    })
                    .collect();
                Polygon { n, verts }
            })
            .collect();
        let cursors = exe
            .va_records::<CURSOR_STRIDE>(CURSOR_BASE, CURSOR_COUNT)?
            .iter()
            .map(|raw| {
                let raw = Record(raw);
                CursorRec {
                    bms: raw.i16::<0>(),
                    hot_x: raw.i16::<2>(),
                    hot_y: raw.i16::<4>(),
                }
            })
            .collect();
        let palettes = exe
            .va_records::<PAL_STRIDE>(PAL_BASE, LOCATIONS)?
            .iter()
            .map(|raw| {
                let name = raw[2..14]
                    .iter()
                    .take_while(|&&b| b != 0)
                    .map(|&b| char::from(b))
                    .collect();
                (Record(raw).u16::<0>(), name)
            })
            .collect();
        Ok(Self {
            polygons,
            cursors,
            palettes,
        })
    }
}

/// Read the 49 location rows of 18 hotspot slots from `0x550F0`.
pub fn load_hotspots(exe: &LeImage) -> Result<Vec<[Hotspot; SLOTS]>> {
    Ok(exe
        .va_records::<HOTSPOT_STRIDE>(HOTSPOT_BASE, LOCATIONS)?
        .iter()
        .map(|raw| {
            let mut row = [Hotspot {
                polygon: -1,
                enabled: 0,
            }; SLOTS];
            for (hotspot, slot) in row.iter_mut().zip(raw.as_chunks::<4>().0) {
                let slot = Record(slot);
                *hotspot = Hotspot {
                    polygon: slot.i16::<0>(),
                    enabled: slot.i16::<2>(),
                };
            }
            row
        })
        .collect())
}

/// Read 30 bitmap-position triples per sprite type from `0x55EB8`.
pub fn load_types(exe: &LeImage) -> Result<Vec<SpriteType>> {
    Ok(exe
        .va_records::<TYPE_STRIDE>(TYPE_BASE, TYPE_COUNT)?
        .iter()
        .map(|raw| {
            let mut slots = [(0i16, 0i16, 0i16); 30];
            for (slot, triple) in slots.iter_mut().zip(raw.as_chunks::<6>().0) {
                let triple = Record(triple);
                *slot = (triple.i16::<0>(), triple.i16::<2>(), triple.i16::<4>());
            }
            SpriteType { slots }
        })
        .collect())
}

/// Read 110 object type/draw-state pairs per location from `0x7D29C`.
pub fn load_objects(exe: &LeImage) -> Result<Vec<[LocObject; OBJ_PER_LOC]>> {
    Ok(exe
        .va_records::<OBJ_LOC_STRIDE>(OBJ_BASE, LOCATIONS)?
        .iter()
        .map(|raw| {
            let mut row = [LocObject { typ: -1, drawn: 0 }; OBJ_PER_LOC];
            for (object, pair) in row.iter_mut().zip(raw.as_chunks::<4>().0) {
                let pair = Record(pair);
                *object = LocObject {
                    typ: pair.i16::<0>(),
                    drawn: pair.i16::<2>(),
                };
            }
            row
        })
        .collect())
}

/// Read all 50 walk records from `0x82960`, including the non-playable final row.
pub fn load_walk(exe: &LeImage) -> Result<Vec<WalkRec>> {
    // Save/load copies 0x514 bytes: fifty rows, including non-playable row 49.
    Ok(exe
        .va_records::<WALK_STRIDE>(WALK_BASE, 50)?
        .iter()
        .map(|raw| {
            let raw = Record(raw);
            WalkRec {
                selector: raw.u8::<0>(),
                reserved: raw.u8::<1>(),
                actor: raw.i32::<2>(),
                x: raw.i32::<6>(),
                y: raw.i32::<10>(),
                cur_actor: raw.i32::<14>(),
                cur_x: raw.i32::<18>(),
                cur_y: raw.i32::<22>(),
            }
        })
        .collect())
}

#[cfg(test)]
#[path = "overlay_tests.rs"]
mod tests;

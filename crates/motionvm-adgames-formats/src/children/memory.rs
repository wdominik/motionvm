//! Original `MEMORY.EXE` object and table records.
//! Shipping executable SHA-256:
//! `da807d0201c7072aee40f9c880c180d4317e81b216ff49747bf83aaa86291cf3`.

use crate::le::LeImage;
use crate::{Error, Result};

/// Four DWORD fields per object at `0x20300`; validated indices retain their decoded type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryObject {
    /// Object x-coordinate at `+0` of its `0x20300` record.
    pub x: i32,
    /// Object y-coordinate at `+4` of its `0x20300` record.
    pub y: i32,
    /// Validated object identity at `+8` of its `0x20300` record.
    pub identity: usize,
    /// Validated door index at `+12` of its `0x20300` record.
    pub door: usize,
}

/// Door pair and animation range from a four-DWORD transfer record at `0x20034`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transfer {
    /// Validated door indices from the first two DWORDs of the `0x20034` record.
    pub doors: [usize; 2],
    /// First swap-frame index at transfer offset `+8` in `0x20034`.
    pub first: usize,
    /// Number of consecutive swap frames at transfer offset `+12` in `0x20034`.
    pub count: usize,
}

/// Position and four bitmap choices from a six-DWORD swap frame at `0x20114`.
#[derive(Clone, Copy, Debug)]
pub struct SwapFrame {
    /// Horizontal animation position at swap-frame offset `+0` in `0x20114`.
    pub x: i32,
    /// Vertical animation position at swap-frame offset `+4` in `0x20114`.
    pub y: i32,
    /// Four validated bitmap indices at swap-frame offset `+8` in `0x20114`.
    pub bitmaps: [usize; 4],
}

/// Validated raw tables read before sprite and palette resources.
/// Fields remain private until the later state-table reads complete.
#[derive(Debug)]
pub struct InitialTables {
    raw_objects: [i32; 36],
    raw_doors: [i32; 18],
    questions: [i32; 9],
    raw_transfers: [i32; 56],
    raw_frames: [i32; 114],
    initial: [i32; 13],
    response: [i32; 5],
}

impl InitialTables {
    /// Checks shipping code and the indices consumed by the original runtime.
    pub fn read(image: &LeImage) -> Result<Self> {
        super::verify_build(
            image,
            "MEMORY.EXE",
            44_972,
            &[
                (0x136f8, b"\xeb\x78"),
                (0x124c2, b"\xb8\x6c\x04\x00\x00\x0f\xb6\x00"),
                (0x12e81, b"\x30\xc0\xee\xb0\x40\xee"),
                (0x12cd4, b"\xb8\x01\x00\x00\x00"),
                (0x12d31, b"\x31\xc0"),
            ],
        )?;
        let raw_objects = super::integers::<36>(image, 0x300)?;
        let raw_doors = super::integers::<18>(image, 0x390)?;
        let questions = super::integers::<9>(image, 0x2dc)?;
        let raw_transfers = super::integers::<56>(image, 0x34)?;
        let raw_frames = super::integers::<114>(image, 0x114)?;
        if questions.iter().any(|v| !(0..9).contains(v))
            || raw_objects
                .as_chunks::<4>()
                .0
                .iter()
                .any(|r| !(0..9).contains(&r[2]) || !(0..9).contains(&r[3]))
            || raw_transfers.as_chunks::<4>().0.iter().any(|r| {
                !(0..9).contains(&r[0])
                    || !(0..9).contains(&r[1])
                    || r[2] < 0
                    || r[3] <= 0
                    || r[2].checked_add(r[3]).is_none_or(|end| end > 19)
            })
            || raw_frames
                .as_chunks::<6>()
                .0
                .iter()
                .any(|r| r[2..].iter().any(|v| !(0..108).contains(v)))
        {
            return Err(Error::format("invalid MEMORY.EXE table index"));
        }
        let initial = super::integers(image, 0x3d8)?;
        let response = super::integers(image, 0x414)?;
        if initial[1] != 9 || response[4] != 14 {
            return Err(Error::format(
                "unsupported memory question or transfer count",
            ));
        }
        Ok(Self {
            raw_objects,
            raw_doors,
            questions,
            raw_transfers,
            raw_frames,
            initial,
            response,
        })
    }
}

/// Decoded object, door, transfer, and initial-state records.
#[derive(Debug)]
pub struct Tables {
    /// Initial positioned objects with identity/door indices, read from `0x20300`.
    pub objects: [MemoryObject; 9],
    /// Door `(x, y)` positions read from `0x20390`.
    pub doors: [[i32; 2]; 9],
    /// Validated initial question order read from `0x202DC`.
    pub questions: [usize; 9],
    /// Raw initial door states read from `0x20010`.
    pub door_states: [i32; 9],
    /// Door-pair transfer records read from `0x20034`.
    pub transfers: [Transfer; 14],
    /// Positioned swap animation frames read from `0x20114`.
    pub swap_frames: [SwapFrame; 19],
    /// Thirteen initial-state DWORDs at `0x203D8`, retained in source order.
    pub initial: [i32; 13],
    /// Six initial control bytes at `0x2040C`, without Boolean normalization.
    pub flags: [u8; 6],
    /// Five response-state DWORDs at `0x20414`, including the transfer count.
    pub response: [i32; 5],
}

impl Tables {
    /// Reads door states at `0x20010` and flags at `0x2040C` after resource I/O.
    pub fn read(image: &LeImage, tables: InitialTables) -> Result<Self> {
        let InitialTables {
            raw_objects,
            raw_doors,
            questions,
            raw_transfers,
            raw_frames,
            initial,
            response,
        } = tables;
        let objects = read_objects(raw_objects)?;
        let mut doors = [[0; 2]; 9];
        for (door, raw) in doors.iter_mut().zip(raw_doors.as_chunks::<2>().0) {
            *door = *raw;
        }
        let questions = table_indices(questions)?;
        let door_states = super::integers(image, 0x10)?;
        let transfers = read_transfers(raw_transfers)?;
        let swap_frames = read_swap_frames(raw_frames)?;
        Ok(Self {
            objects,
            doors,
            questions,
            door_states,
            transfers,
            swap_frames,
            initial,
            response,
            flags: *image.va_array(0x2040c)?,
        })
    }
}

/// Table indices are validated as signed DWORDs before conversion to host indices.
fn table_indices<const N: usize>(values: [i32; N]) -> Result<[usize; N]> {
    let mut indices = [0; N];
    for (index, value) in indices.iter_mut().zip(values) {
        *index = usize::try_from(value)
            .map_err(|_| Error::format("MEMORY table index exceeds the host address space"))?;
    }
    Ok(indices)
}

fn read_objects(raw_objects: [i32; 36]) -> Result<[MemoryObject; 9]> {
    let mut objects = [MemoryObject {
        x: 0,
        y: 0,
        identity: 0,
        door: 0,
    }; 9];
    for (object, &[x, y, identity, door]) in objects.iter_mut().zip(raw_objects.as_chunks::<4>().0)
    {
        let [identity, door] = table_indices([identity, door])?;
        *object = MemoryObject {
            x,
            y,
            identity,
            door,
        };
    }
    Ok(objects)
}

fn read_transfers(raw_transfers: [i32; 56]) -> Result<[Transfer; 14]> {
    let mut transfers = [Transfer {
        doors: [0; 2],
        first: 0,
        count: 0,
    }; 14];
    for (transfer, &raw) in transfers.iter_mut().zip(raw_transfers.as_chunks::<4>().0) {
        let [first_door, second_door, first, count] = table_indices(raw)?;
        *transfer = Transfer {
            doors: [first_door, second_door],
            first,
            count,
        };
    }
    Ok(transfers)
}

fn read_swap_frames(raw_frames: [i32; 114]) -> Result<[SwapFrame; 19]> {
    let mut swap_frames = [SwapFrame {
        x: 0,
        y: 0,
        bitmaps: [0; 4],
    }; 19];
    for (frame, &[x, y, a, b, c, d]) in swap_frames.iter_mut().zip(raw_frames.as_chunks::<6>().0) {
        *frame = SwapFrame {
            x,
            y,
            bitmaps: table_indices([a, b, c, d])?,
        };
    }
    Ok(swap_frames)
}

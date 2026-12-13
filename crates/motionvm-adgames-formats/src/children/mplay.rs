//! Shipping MPLAY TOK/LAY records; the engine runs the interpreter.
//! Record widths and ordering follow `0x10E60` and `0x14599`.
//! Shipping executable SHA-256:
//! `c12c5a90e1f42c9561cc8a804c3f43f8483da1aa5a415bc5f25ee1794646eb71`.

use crate::le::LeImage;
use crate::read::{Cursor, Record};
use crate::{Error, Result};

/// Capacity of the component and connection tables addressed by the MPLAY loaders.
pub const CAPACITY: usize = 1024;
/// Reserved component slot for the wire tool, after all TOK program records.
pub const WIRE_ITEM: u16 = 1021;
/// Reserved component slot for the peg tool.
pub const PEG_ITEM: u16 = 1022;
/// Reserved component slot for the belt tool, at the end of the component table.
pub const BELT_ITEM: u16 = 1023;

/// 48-byte component geometry and connector record consumed by TOK loader `0x10E60`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Descriptor {
    /// Component height in grid cells at descriptor offset `+0` (`0x10E60`).
    pub height_cells: i32,
    /// Component width in grid cells at descriptor offset `+4` (`0x10E60`).
    pub width_cells: i32,
    /// Relative to the dummy image inserted after GENERAL.BMS (0x14CC7).
    pub bitmap: i32,
    /// Uninterpreted DWORD at descriptor offset `+12`, preserved from the TOK record.
    pub reserved: i32,
    /// Four wire-connector coordinate pairs at descriptor offset `+16` (`0x10E60`).
    pub wire_connectors: [[i16; 2]; 4],
    /// Four belt-connector coordinate pairs at descriptor offset `+32` (`0x10E60`).
    pub belt_connectors: [[i16; 2]; 4],
}

impl Descriptor {
    fn read(reader: &mut Cursor<'_>) -> Result<Self> {
        let raw = Record(reader.array::<48>()?);
        Ok(Self {
            height_cells: raw.i32::<0>(),
            width_cells: raw.i32::<4>(),
            bitmap: raw.i32::<8>(),
            reserved: raw.i32::<12>(),
            wire_connectors: connectors(raw.bytes::<16, 16>()),
            belt_connectors: connectors(raw.bytes::<32, 16>()),
        })
    }
}

/// Four `(x, y)` connector positions, signed words in pairs.
fn connectors(raw: [u8; 16]) -> [[i16; 2]; 4] {
    let mut points = [[0; 2]; 4];
    for (value, bytes) in points
        .as_flattened_mut()
        .iter_mut()
        .zip(raw.as_chunks::<2>().0)
    {
        *value = i16::from_le_bytes(*bytes);
    }
    points
}

/// One TOK component's entry point, geometry, and bytecode read by `0x10E60`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentProgram {
    /// The loader writes a WORD to an initially zero DWORD (0x10EB3).
    pub initial_pc: u16,
    /// Component geometry and connector positions following the entry word.
    pub descriptor: Descriptor,
    /// Uninterpreted bytecode payload of the component's declared length.
    pub code: Vec<u8>,
}

/// 116-byte TOK trailer read after the negative record length by `0x10E60`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Configuration {
    /// Wire limit from trailer DWORD `+0` (`0x10E60`).
    pub maximum_wires: i32,
    /// Belt limit from trailer DWORD `+4` (`0x10E60`).
    pub maximum_belts: i32,
    /// Background bitmap index from trailer DWORD `+8` (`0x10E60`).
    pub background_bitmap: i32,
    /// Raw palette filename at trailer offset `+12`, including all 80 bytes.
    pub palette_name: [u8; 80],
    /// Left work-area boundary from trailer DWORD `+92` (`0x10E60`).
    pub left: i32,
    /// Top work-area boundary from trailer DWORD `+96` (`0x10E60`).
    pub top: i32,
    /// Right work-area boundary from trailer DWORD `+100` (`0x10E60`).
    pub right: i32,
    /// Bottom work-area boundary from trailer DWORD `+104` (`0x10E60`).
    pub bottom: i32,
    /// Horizontal component-tray origin from trailer DWORD `+108` (`0x10E60`).
    pub tray_x: i32,
    /// Vertical component-tray origin from trailer DWORD `+112` (`0x10E60`).
    pub tray_y: i32,
}

/// TOK records and trailer decoded by the format reader corresponding to `0x10E60`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Program {
    /// Component programs in file order, including the final driver component.
    pub components: Vec<ComponentProgram>,
    /// Layout limits, palette filename, and work-area geometry from the TOK trailer.
    pub configuration: Configuration,
    /// Original negative length word that terminates the component list (`0x10E60`).
    pub terminator: i16,
    /// The original reader does not inspect bytes after its 116-byte trailer.
    pub trailing: Vec<u8>,
}

impl Program {
    /// Reader 0x10E60: signed length, WORD entry, 48-byte descriptor,
    /// bytecode; any negative length ends the records before the trailer.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut reader = Cursor::new(bytes, 0);
        let mut components = Vec::new();
        let terminator = loop {
            let length = reader.i16()?;
            if length < 0 {
                break length;
            }
            if components.len() >= usize::from(WIRE_ITEM) {
                return Err(Error::format(
                    "MPLAY TOK overlaps special component records",
                ));
            }
            let initial_pc = reader.u16()?;
            let descriptor = Descriptor::read(&mut reader)?;
            let code = reader.take(usize::from(length.unsigned_abs()))?.to_vec();
            components.push(ComponentProgram {
                initial_pc,
                descriptor,
                code,
            });
        };
        if components.is_empty() {
            return Err(Error::format("MPLAY TOK has no final driver component"));
        }
        let configuration = Configuration {
            maximum_wires: reader.i32()?,
            maximum_belts: reader.i32()?,
            background_bitmap: reader.i32()?,
            palette_name: *reader.array()?,
            left: reader.i32()?,
            top: reader.i32()?,
            right: reader.i32()?,
            bottom: reader.i32()?,
            tray_x: reader.i32()?,
            tray_y: reader.i32()?,
        };
        Ok(Self {
            components,
            configuration,
            terminator,
            trailing: reader.rest().to_vec(),
        })
    }
}

/// 16-byte LAY wire record consumed by `0x14599`, retaining fixed and reserved bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Wire {
    /// Signed endpoint component indices at wire offsets `+0` and `+2`.
    pub components: [i16; 2],
    /// Signed endpoint connector indices at wire offsets `+4` and `+5`.
    pub connectors: [i8; 2],
    /// Raw fixed-connection byte at wire offset `+6`.
    pub fixed: u8,
    /// Four signed `(x, y)` routing points beginning at wire offset `+7`.
    pub waypoints: [[i8; 2]; 4],
    /// Opaque final byte at wire offset `+15`.
    pub reserved: u8,
}

impl Wire {
    /// Decode the complete 16-byte wire layout read by `0x14599` without normalizing fields.
    pub fn from_bytes(raw: [u8; 16]) -> Self {
        Self {
            components: [
                i16::from_le_bytes([raw[0], raw[1]]),
                i16::from_le_bytes([raw[2], raw[3]]),
            ],
            connectors: [raw[4].cast_signed(), raw[5].cast_signed()],
            fixed: raw[6],
            waypoints: {
                let mut points = [[0; 2]; 4];
                for (value, &byte) in points.as_flattened_mut().iter_mut().zip(&raw[7..15]) {
                    *value = byte.cast_signed();
                }
                points
            },
            reserved: raw[15],
        }
    }

    /// Encode every wire field in its original byte position, retaining the reserved byte.
    pub fn to_bytes(self) -> [u8; 16] {
        let mut raw = [0; 16];
        raw[..2].copy_from_slice(&self.components[0].to_le_bytes());
        raw[2..4].copy_from_slice(&self.components[1].to_le_bytes());
        raw[4] = self.connectors[0].cast_unsigned();
        raw[5] = self.connectors[1].cast_unsigned();
        raw[6] = self.fixed;
        for (byte, value) in raw[7..15].iter_mut().zip(self.waypoints.as_flattened()) {
            *byte = value.cast_unsigned();
        }
        raw[15] = self.reserved;
        raw
    }
}

/// Eight-byte LAY belt record consumed by `0x14599`, retaining raw state bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Belt {
    /// Raw crossing-state byte at belt offset `+0`.
    pub crossed: u8,
    /// Raw fixed-connection byte at belt offset `+1`.
    pub fixed: u8,
    /// Signed endpoint component indices at belt offsets `+2` and `+4`.
    pub components: [i16; 2],
    /// Signed endpoint connector indices at belt offsets `+6` and `+7`.
    pub connectors: [i8; 2],
}

impl Belt {
    /// Decode the complete eight-byte belt layout read by `0x14599`.
    pub fn from_bytes(raw: [u8; 8]) -> Self {
        Self {
            crossed: raw[0],
            fixed: raw[1],
            components: [
                i16::from_le_bytes([raw[2], raw[3]]),
                i16::from_le_bytes([raw[4], raw[5]]),
            ],
            connectors: [raw[6].cast_signed(), raw[7].cast_signed()],
        }
    }

    /// Encode the belt's signed indices and raw crossing/fixed bytes without normalization.
    pub fn to_bytes(self) -> [u8; 8] {
        let mut raw = [
            self.crossed,
            self.fixed,
            0,
            0,
            0,
            0,
            self.connectors[0].cast_unsigned(),
            self.connectors[1].cast_unsigned(),
        ];
        raw[2..4].copy_from_slice(&self.components[0].to_le_bytes());
        raw[4..6].copy_from_slice(&self.components[1].to_le_bytes());
        raw
    }
}

/// LAY connections, occupancy, and component positions read by `0x14599`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Layout {
    /// Wire records in their stored order, before the loader marks them fixed.
    pub wires: Vec<Wire>,
    /// Belt records in their stored order, before the loader marks them fixed.
    pub belts: Vec<Belt>,
    /// Column-major 32 by 20 cells. The bytes are not Boolean-normalized.
    pub occupancy: [u8; 640],
    /// Signed `(x, y)` positions in component order, including the final driver.
    pub positions: Vec<[i32; 2]>,
    /// Uninterpreted bytes following the positions, retained for re-encoding.
    pub trailing: Vec<u8>,
}

impl Layout {
    /// Raw LAY decoding before 0x14599 marks loaded connections/components fixed.
    pub fn parse(bytes: &[u8], component_count: usize) -> Result<Self> {
        let mut reader = Cursor::new(bytes, 0);
        let wire_count = usize::from(reader.u16()?);
        if wire_count > CAPACITY {
            return Err(Error::format("MPLAY LAY wire table overflow"));
        }
        let wires = (0..wire_count)
            .map(|_| reader.array().map(|raw| Wire::from_bytes(*raw)))
            .collect::<Result<_>>()?;
        let belt_count = usize::from(reader.u16()?);
        if belt_count > CAPACITY {
            return Err(Error::format("MPLAY LAY belt table overflow"));
        }
        let belts = (0..belt_count)
            .map(|_| reader.array().map(|raw| Belt::from_bytes(*raw)))
            .collect::<Result<_>>()?;
        let count = usize::from(reader.u16()?);
        if count == 0 || count != component_count {
            return Err(Error::format("MPLAY LAY/TOK component count mismatch"));
        }
        let occupancy = *reader.array()?;
        let positions = (0..count)
            .map(|_| Ok([reader.i32()?, reader.i32()?]))
            .collect::<Result<_>>()?;
        Ok(Self {
            wires,
            belts,
            occupancy,
            positions,
            trailing: reader.rest().to_vec(),
        })
    }

    /// Encode the LAY field order, retaining trailing bytes and checking table capacities.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut counts = [0u16; 3];
        for (output, (count, size)) in counts.iter_mut().zip([
            (self.wires.len(), 16),
            (self.belts.len(), 8),
            (self.positions.len(), 8),
        ]) {
            if count > CAPACITY {
                return Err(Error::format(format!(
                    "MPLAY LAY {size}-byte table overflow"
                )));
            }
            *output = u16::try_from(count)
                .map_err(|_| Error::format("MPLAY LAY count exceeds a word"))?;
        }
        let [wire_count, belt_count, position_count] = counts;
        bytes.extend_from_slice(&wire_count.to_le_bytes());
        for wire in &self.wires {
            bytes.extend_from_slice(&wire.to_bytes());
        }
        bytes.extend_from_slice(&belt_count.to_le_bytes());
        for belt in &self.belts {
            bytes.extend_from_slice(&belt.to_bytes());
        }
        bytes.extend_from_slice(&position_count.to_le_bytes());
        bytes.extend_from_slice(&self.occupancy);
        for position in &self.positions {
            for value in position {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&self.trailing);
        Ok(bytes)
    }
}

/// Checks the executable layout and verified interpreter/timer operands.
pub fn verify_executable(image: &LeImage) -> Result<()> {
    super::verify_build(
        image,
        "MPLAY.EXE",
        56_634,
        &[
            (0x15bbc, b"\xeb\x78"),
            (0x13292, b"\x83\xf8\x0f"),
            (0x124ec, b"\x83\xfb\x1e"),
            (0x151e1, b"\x30\xc0\xee\xb0\x40\xee"),
        ],
    )?;
    if image.objects.first().map(|code| code.virtual_size) != Some(0x7e4b) {
        return Err(Error::format("unsupported MPLAY.EXE object layout"));
    }
    Ok(())
}

/// Belt geometry and toolbar bitmap records from `MPLAY.EXE`.
#[derive(Debug)]
pub struct Tables {
    /// Seventeen belt-geometry offset pairs read from `0x20010`.
    pub belt_offsets: [[i32; 2]; 17],
    /// Three initial toolbar bitmap indices read from `0x200AC`.
    pub toolbar: [i32; 3],
}

impl Tables {
    /// Reads geometry at `0x20010` and toolbar indices at `0x200AC` after the palette.
    pub fn read(image: &LeImage) -> Result<Self> {
        let belt_offsets = image.va_table::<8, 17>(0x20010)?.map(|pair| {
            let pair = Record(&pair);
            [pair.i32::<0>(), pair.i32::<4>()]
        });
        let toolbar = image.va_dwords(0x200ac)?;
        Ok(Self {
            belt_offsets,
            toolbar,
        })
    }
}

#[cfg(test)]
#[path = "mplay_tests.rs"]
mod tests;

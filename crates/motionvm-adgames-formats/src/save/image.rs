//! The save slot's layout, as the writer at `0x13748` lays it down and the
//! reader at `0x134C8` takes it back.
//!
//! This codec preserves bytes, including opaque tails and padding. It
//! does not hydrate a Game, reload fonts, execute room entry, or implement F5.
//! The source writes no header, version, checksum, or compressed payload.

use crate::read::{self, Record};
use crate::{Error, Result};
use std::ops::Range;

/// Total bytes written by `0x13748`, excluding any preserved trailing input.
pub const BODY_LEN: usize = 189_699;
/// Number of sprite-type records serialized by `0x13748`.
pub const TYPE_COUNT: usize = 893;
/// Number of six-byte bitmap-position slots in each serialized sprite type.
pub const TYPE_SLOTS: usize = 30;
/// Location rows in the object and hotspot blocks written by `0x13748`.
pub const LOCATION_COUNT: usize = 49;
/// Four-byte object records per serialized location row.
pub const OBJECTS_PER_LOCATION: usize = 110;
/// Four-byte hotspot records per serialized location row.
pub const HOTSPOTS_PER_LOCATION: usize = 18;
/// Raw inventory bytes copied by the writer `0x13748`.
pub const ITEM_COUNT: usize = 107;
/// Subtitle channels copied by `0x13748`.
pub const CHANNEL_COUNT: usize = 4;
/// Serialized byte width of a subtitle channel, including its text buffer.
pub const CHANNEL_LEN: usize = 0x128;
/// Number of font filename headers saved by `0x13748`.
pub const FONT_COUNT: usize = 4;
/// Bytes in each font filename header copied by `0x13748`.
pub const FONT_NAME_LEN: usize = 80;
/// Byte length of the flags block saved by `0x13748`.
pub const FLAGS_LEN: usize = 0x3B8;
/// Walking records copied by `0x13748`, including the extra non-playable row.
pub const WALK_COUNT: usize = 50;
/// Serialized walking-record width, including the byte after the selector.
pub const WALK_LEN: usize = 26;

/// Fixed file blocks. The font range contains four separately saved headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// Signed cursor DWORD at file offset `0` (`0x134C8` / `0x13748`).
    Cursor,
    /// Location DWORD at file offset `4` (`0x134C8` / `0x13748`).
    Location,
    /// Sprite bitmap-position triples starting at file offset `8`.
    Types,
    /// Per-location object type/draw-state pairs starting at `0x273EC`.
    Objects,
    /// Per-location polygon/enable pairs starting at `0x2C824`.
    Hotspots,
    /// Raw inventory bytes starting at file offset `0x2D5EC`.
    Items,
    /// Four complete subtitle-channel records starting at `0x2D657`.
    Channels,
    /// Four 80-byte font filename headers starting at `0x2DAF7`.
    Fonts,
    /// Opaque flags block starting at file offset `0x2DC37`.
    Flags,
    /// Fifty actor walking records starting at file offset `0x2DFEF`.
    Walk,
}

/// Block order used by the save/load routines `0x134C8` / `0x13748`.
pub const BLOCKS: [Block; 10] = [
    Block::Cursor,
    Block::Location,
    Block::Types,
    Block::Objects,
    Block::Hotspots,
    Block::Items,
    Block::Channels,
    Block::Fonts,
    Block::Flags,
    Block::Walk,
];

impl Block {
    /// Original file offsets, independent of Rust structure sizes/alignment.
    pub const fn range(self) -> Range<usize> {
        match self {
            Self::Cursor => 0..4,
            Self::Location => 4..8,
            Self::Types => 8..0x273EC,
            Self::Objects => 0x273EC..0x2C824,
            Self::Hotspots => 0x2C824..0x2D5EC,
            Self::Items => 0x2D5EC..0x2D657,
            Self::Channels => 0x2D657..0x2DAF7,
            Self::Fonts => 0x2DAF7..0x2DC37,
            Self::Flags => 0x2DC37..0x2DFEF,
            Self::Walk => 0x2DFEF..BODY_LEN,
        }
    }
}

/// Six-byte bitmap-position triple in the sprite-type block saved by `0x13748`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteSlot {
    /// Signed bitmap index at record offset `+0`.
    pub bitmap: i16,
    /// Signed horizontal position at record offset `+2`.
    pub x: i16,
    /// Signed vertical position at record offset `+4`.
    pub y: i16,
}

/// Four-byte object type and draw state preserved by `0x134C8` / `0x13748`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectRecord {
    /// Signed sprite-type index at object offset `+0`.
    pub sprite_type: i16,
    /// Raw draw-state word at object offset `+2`, without Boolean normalization.
    pub drawn: i16,
}

/// Four-byte hotspot polygon and enable state preserved by `0x134C8` / `0x13748`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotspotRecord {
    /// Signed polygon index at hotspot offset `+0`.
    pub polygon: i16,
    /// Raw enable word at hotspot offset `+2`, without Boolean normalization.
    pub enabled: i16,
}

/// All 296 channel bytes saved by `0x13748`, including bytes beyond the first text NUL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelRecord {
    /// Raw 256-byte subtitle buffer at `+0`, including bytes after the first NUL.
    pub text: [u8; 256],
    /// Glyph color DWORD at channel offset `+0x100`.
    pub color: u32,
    /// Glyph-renderer parameter at `+0x104`, retained as a signed DWORD.
    pub parameter: i32,
    /// Outline color at `+0x108`; negative values suppress this outline.
    pub outline: i32,
    /// Font slot stored as a DWORD at channel offset `+0x10C`.
    pub font: i32,
    /// Countdown reload value at channel offset `+0x110`.
    pub seed: u32,
    /// Remaining subtitle ticks at channel offset `+0x114`.
    pub countdown: u32,
    /// Horizontal text origin at channel offset `+0x118`.
    pub x: i32,
    /// Vertical text origin at channel offset `+0x11C`.
    pub y: i32,
    /// Absolute wrapping boundary at channel offset `+0x120`.
    pub wrap: i32,
    /// Raw centering/style DWORD at channel offset `+0x124`.
    pub centered: i32,
}

/// All 26 walking bytes saved by `0x13748`, including the reserved byte after the selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkRecord {
    /// Idle-table selector byte at walk-record offset `+0`.
    pub selector: u8,
    /// Opaque byte at `+1`, preserved across save/load without interpretation.
    pub reserved: u8,
    /// Default actor index at walk-record offset `+2`.
    pub actor: i32,
    /// Horizontal walk-in destination at walk-record offset `+6`.
    pub x: i32,
    /// Vertical walk-in destination at walk-record offset `+0xA`.
    pub y: i32,
    /// Current actor index at walk-record offset `+0xE`.
    pub current_actor: i32,
    /// Current horizontal actor position at walk-record offset `+0x12`.
    pub current_x: i32,
    /// Current vertical actor position at walk-record offset `+0x16`.
    pub current_y: i32,
}

/// A validated fixed-size save body with any original trailing bytes retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveImage {
    bytes: Vec<u8>,
}

impl SaveImage {
    /// The loader checks each fixed read, but never requires EOF afterward.
    /// Short input is rejected before exposing any decoded state.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < BODY_LEN {
            return Err(Error::format(format!(
                "save is truncated: {} bytes, expected at least {BODY_LEN}",
                bytes.len()
            )));
        }
        Ok(Self {
            bytes: bytes.to_vec(),
        })
    }

    /// Entire imported file, including trailing bytes not read by the game.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Consume the image and return all bytes, including the preserved trailing region.
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// Exactly the bytes written by the save routine.
    pub fn body(&self) -> &[u8] {
        self.bytes.get(..BODY_LEN).unwrap_or_default()
    }

    /// Preserved extension bytes; the loader ignores these.
    pub fn trailing_bytes(&self) -> &[u8] {
        self.bytes.get(BODY_LEN..).unwrap_or_default()
    }

    /// Borrow one complete fixed block of the `0x13748` save layout.
    pub fn block(&self, block: Block) -> &[u8] {
        self.bytes.get(block.range()).unwrap_or_default()
    }

    /// Mutably borrow one fixed block without exposing adjacent blocks or trailing bytes.
    pub fn block_mut(&mut self, block: Block) -> &mut [u8] {
        self.bytes.get_mut(block.range()).unwrap_or_default()
    }

    /// Checked block-relative access; an offset cannot spill into a neighbor.
    pub fn read_bytes(&self, block: Block, offset: usize, len: usize) -> Result<&[u8]> {
        read::slice(self.block(block), offset, len).map_err(|_| out_of_bounds(block))
    }

    /// Validate the whole write before changing a byte.
    pub fn write_bytes(&mut self, block: Block, offset: usize, bytes: &[u8]) -> Result<()> {
        offset
            .checked_add(bytes.len())
            .and_then(|end| self.block_mut(block).get_mut(offset..end))
            .ok_or_else(|| out_of_bounds(block))?
            .copy_from_slice(bytes);
        Ok(())
    }

    fn array<const N: usize>(&self, block: Block, offset: usize) -> Result<[u8; N]> {
        read::bytes(self.block(block), offset)
            .copied()
            .map_err(|_| out_of_bounds(block))
    }

    /// Read one byte at a checked offset relative to the selected block.
    pub fn read_u8(&self, block: Block, offset: usize) -> Result<u8> {
        let [byte] = self.array(block, offset)?;
        Ok(byte)
    }

    /// Read a little-endian signed word without crossing the selected block's boundary.
    pub fn read_i16(&self, block: Block, offset: usize) -> Result<i16> {
        Ok(i16::from_le_bytes(self.array(block, offset)?))
    }

    /// Read a little-endian unsigned DWORD within the selected block.
    pub fn read_u32(&self, block: Block, offset: usize) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array(block, offset)?))
    }

    /// Read a little-endian signed DWORD within the selected block.
    pub fn read_i32(&self, block: Block, offset: usize) -> Result<i32> {
        Ok(i32::from_le_bytes(self.array(block, offset)?))
    }

    /// Write one byte after checking its offset within the selected block.
    pub fn write_u8(&mut self, block: Block, offset: usize, value: u8) -> Result<()> {
        self.write_bytes(block, offset, &[value])
    }

    /// Write a little-endian signed word after validating the complete block-relative range.
    pub fn write_i16(&mut self, block: Block, offset: usize, value: i16) -> Result<()> {
        self.write_bytes(block, offset, &value.to_le_bytes())
    }

    /// Write a little-endian unsigned DWORD within the selected block.
    pub fn write_u32(&mut self, block: Block, offset: usize, value: u32) -> Result<()> {
        self.write_bytes(block, offset, &value.to_le_bytes())
    }

    /// Write a little-endian signed DWORD within the selected block.
    pub fn write_i32(&mut self, block: Block, offset: usize, value: i32) -> Result<()> {
        self.write_bytes(block, offset, &value.to_le_bytes())
    }

    /// Read the signed cursor DWORD saved first by `0x13748`.
    pub fn cursor(&self) -> i32 {
        self.read_i32(Block::Cursor, 0).unwrap_or_default()
    }

    /// Replace the cursor DWORD without changing any other save bytes.
    pub fn set_cursor(&mut self, cursor: i32) {
        if let Some(field) = self.block_mut(Block::Cursor).first_chunk_mut() {
            *field = cursor.to_le_bytes();
        }
    }

    /// Read the location DWORD saved second by `0x13748`.
    pub fn location(&self) -> u32 {
        self.read_u32(Block::Location, 0).unwrap_or_default()
    }

    /// Replace the location DWORD without running room-entry logic.
    pub fn set_location(&mut self, location: u32) {
        if let Some(field) = self.block_mut(Block::Location).first_chunk_mut() {
            *field = location.to_le_bytes();
        }
    }

    /// Decode a checked sprite-type slot from the triples saved by `0x13748`.
    pub fn sprite_slot(&self, sprite_type: usize, slot: usize) -> Result<SpriteSlot> {
        let offset = nested_offset(sprite_type, TYPE_COUNT, slot, TYPE_SLOTS, 6)?;
        let raw = self.array::<6>(Block::Types, offset)?;
        let raw = Record(&raw);
        Ok(SpriteSlot {
            bitmap: raw.i16::<0>(),
            x: raw.i16::<2>(),
            y: raw.i16::<4>(),
        })
    }

    /// Replace one checked bitmap-position triple, preserving neighboring slots.
    pub fn set_sprite_slot(
        &mut self,
        sprite_type: usize,
        slot: usize,
        value: SpriteSlot,
    ) -> Result<()> {
        let offset = nested_offset(sprite_type, TYPE_COUNT, slot, TYPE_SLOTS, 6)?;
        let [b0, b1] = value.bitmap.to_le_bytes();
        let [x0, x1] = value.x.to_le_bytes();
        let [y0, y1] = value.y.to_le_bytes();
        self.write_bytes(Block::Types, offset, &[b0, b1, x0, x1, y0, y1])
    }

    /// Decode a checked location/object pair from the object block.
    pub fn object(&self, location: usize, object: usize) -> Result<ObjectRecord> {
        let offset = nested_offset(location, LOCATION_COUNT, object, OBJECTS_PER_LOCATION, 4)?;
        let [sprite_type, drawn] = self.words(Block::Objects, offset)?;
        Ok(ObjectRecord { sprite_type, drawn })
    }

    /// Replace one object's type and raw draw-state words without normalizing either.
    pub fn set_object(
        &mut self,
        location: usize,
        object: usize,
        value: ObjectRecord,
    ) -> Result<()> {
        let offset = nested_offset(location, LOCATION_COUNT, object, OBJECTS_PER_LOCATION, 4)?;
        self.set_words(Block::Objects, offset, [value.sprite_type, value.drawn])
    }

    /// Decode one checked hotspot slot's polygon and raw enable word.
    pub fn hotspot(&self, location: usize, slot: usize) -> Result<HotspotRecord> {
        let offset = nested_offset(location, LOCATION_COUNT, slot, HOTSPOTS_PER_LOCATION, 4)?;
        let [polygon, enabled] = self.words(Block::Hotspots, offset)?;
        Ok(HotspotRecord { polygon, enabled })
    }

    /// Replace a checked hotspot slot without changing other location slots.
    pub fn set_hotspot(
        &mut self,
        location: usize,
        slot: usize,
        value: HotspotRecord,
    ) -> Result<()> {
        let offset = nested_offset(location, LOCATION_COUNT, slot, HOTSPOTS_PER_LOCATION, 4)?;
        self.set_words(Block::Hotspots, offset, [value.polygon, value.enabled])
    }

    /// Two signed words side by side, as an object and a hotspot are saved.
    fn words(&self, block: Block, offset: usize) -> Result<[i16; 2]> {
        let raw = self.array::<4>(block, offset)?;
        let raw = Record(&raw);
        Ok([raw.i16::<0>(), raw.i16::<2>()])
    }

    fn set_words(&mut self, block: Block, offset: usize, [a, b]: [i16; 2]) -> Result<()> {
        let [a0, a1] = a.to_le_bytes();
        let [b0, b1] = b.to_le_bytes();
        self.write_bytes(block, offset, &[a0, a1, b0, b1])
    }

    /// Read one inventory byte without interpreting it as a Boolean.
    pub fn item(&self, index: usize) -> Result<u8> {
        self.read_u8(Block::Items, record_offset(index, ITEM_COUNT, 1)?)
    }

    /// Replace a checked inventory byte, preserving non-Boolean values.
    pub fn set_item(&mut self, index: usize, value: u8) -> Result<()> {
        self.write_u8(Block::Items, record_offset(index, ITEM_COUNT, 1)?, value)
    }

    /// Decode one complete channel record, retaining text bytes beyond NUL.
    pub fn channel(&self, index: usize) -> Result<ChannelRecord> {
        let offset = record_offset(index, CHANNEL_COUNT, CHANNEL_LEN)?;
        let raw = self.array::<CHANNEL_LEN>(Block::Channels, offset)?;
        let raw = Record(&raw);
        Ok(ChannelRecord {
            text: raw.bytes::<0, 256>(),
            color: raw.u32::<0x100>(),
            parameter: raw.i32::<0x104>(),
            outline: raw.i32::<0x108>(),
            font: raw.i32::<0x10C>(),
            seed: raw.u32::<0x110>(),
            countdown: raw.u32::<0x114>(),
            x: raw.i32::<0x118>(),
            y: raw.i32::<0x11C>(),
            wrap: raw.i32::<0x120>(),
            centered: raw.i32::<0x124>(),
        })
    }

    /// Replace all 296 bytes of a checked subtitle channel in the original field order.
    pub fn set_channel(&mut self, index: usize, channel: &ChannelRecord) -> Result<()> {
        let offset = record_offset(index, CHANNEL_COUNT, CHANNEL_LEN)?;
        let mut raw = [0u8; CHANNEL_LEN];
        raw[..0x100].copy_from_slice(&channel.text);
        let fields = [
            channel.color.to_le_bytes(),
            channel.parameter.to_le_bytes(),
            channel.outline.to_le_bytes(),
            channel.font.to_le_bytes(),
            channel.seed.to_le_bytes(),
            channel.countdown.to_le_bytes(),
            channel.x.to_le_bytes(),
            channel.y.to_le_bytes(),
            channel.wrap.to_le_bytes(),
            channel.centered.to_le_bytes(),
        ];
        for (slot, field) in raw[0x100..].as_chunks_mut::<4>().0.iter_mut().zip(fields) {
            *slot = field;
        }
        self.write_bytes(Block::Channels, offset, &raw)
    }

    /// The original 80-byte filename header, not decoded or trimmed text.
    pub fn font_name(&self, index: usize) -> Result<&[u8; FONT_NAME_LEN]> {
        let offset = record_offset(index, FONT_COUNT, FONT_NAME_LEN)?;
        read::bytes(self.block(Block::Fonts), offset).map_err(|_| out_of_bounds(Block::Fonts))
    }

    /// Replace a checked font-name header with all 80 supplied bytes, including padding.
    pub fn set_font_name(&mut self, index: usize, name: &[u8; FONT_NAME_LEN]) -> Result<()> {
        let offset = record_offset(index, FONT_COUNT, FONT_NAME_LEN)?;
        self.write_bytes(Block::Fonts, offset, name)
    }

    /// Borrow the entire opaque flags block saved by `0x13748`.
    pub fn flags(&self) -> &[u8] {
        self.block(Block::Flags)
    }

    /// Mutably borrow the flags block without interpreting flags or changing its length.
    pub fn flags_mut(&mut self) -> &mut [u8] {
        self.block_mut(Block::Flags)
    }

    /// Decode a checked walk record, including its reserved byte and current actor state.
    pub fn walk(&self, index: usize) -> Result<WalkRecord> {
        let offset = record_offset(index, WALK_COUNT, WALK_LEN)?;
        let raw = self.array::<WALK_LEN>(Block::Walk, offset)?;
        let raw = Record(&raw);
        Ok(WalkRecord {
            selector: raw.u8::<0>(),
            reserved: raw.u8::<1>(),
            actor: raw.i32::<2>(),
            x: raw.i32::<6>(),
            y: raw.i32::<10>(),
            current_actor: raw.i32::<14>(),
            current_x: raw.i32::<18>(),
            current_y: raw.i32::<22>(),
        })
    }

    /// Replace all 26 bytes of a checked walk record in the original field order.
    pub fn set_walk(&mut self, index: usize, walk: WalkRecord) -> Result<()> {
        let offset = record_offset(index, WALK_COUNT, WALK_LEN)?;
        let mut raw = [0u8; WALK_LEN];
        raw[0] = walk.selector;
        raw[1] = walk.reserved;
        let fields = [
            walk.actor,
            walk.x,
            walk.y,
            walk.current_actor,
            walk.current_x,
            walk.current_y,
        ];
        for (slot, field) in raw[2..].as_chunks_mut::<4>().0.iter_mut().zip(fields) {
            *slot = field.to_le_bytes();
        }
        self.write_bytes(Block::Walk, offset, &raw)
    }
}

fn out_of_bounds(block: Block) -> Error {
    Error::format(format!("save {block:?} field is out of bounds"))
}

fn record_offset(index: usize, count: usize, stride: usize) -> Result<usize> {
    if index >= count {
        return Err(Error::format(format!(
            "save record index {index} is outside 0..{count}"
        )));
    }
    index
        .checked_mul(stride)
        .ok_or_else(|| Error::format("save record offset overflow"))
}

/// The offset of record `inner` of `inner_count` inside row `outer` of
/// `outer_count`, each record `stride` bytes.
fn nested_offset(
    outer: usize,
    outer_count: usize,
    inner: usize,
    inner_count: usize,
    stride: usize,
) -> Result<usize> {
    let row = record_offset(outer, outer_count, inner_count.saturating_mul(stride))?;
    row.checked_add(record_offset(inner, inner_count, stride)?)
        .ok_or_else(|| Error::format("save record offset overflow"))
}

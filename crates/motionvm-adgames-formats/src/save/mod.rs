//! Save bodies and the separate `SAVED.FIL` slot-label table.
//!
//! The image codec preserves the layout from `0x134C8` / `0x13748`; the label
//! codec preserves the fixed rows read and written by `0x12364` / `0x12310`.
//! Source: shipping `CRAZY.EXE`, SHA-256
//! `9341f4748ed467a95500ffb95f5beea1d6890fd11699e72d97a75e0c6b66b31d`.
//! Callers own I/O, executable defaults, menu editing, and live-state restoration.

mod image;
mod labels;

pub use image::{
    BLOCKS, BODY_LEN, Block, CHANNEL_COUNT, CHANNEL_LEN, ChannelRecord, FLAGS_LEN, FONT_COUNT,
    FONT_NAME_LEN, HOTSPOTS_PER_LOCATION, HotspotRecord, ITEM_COUNT, LOCATION_COUNT,
    OBJECTS_PER_LOCATION, ObjectRecord, SaveImage, SpriteSlot, TYPE_COUNT, TYPE_SLOTS, WALK_COUNT,
    WALK_LEN, WalkRecord,
};
pub use labels::{LABEL_BYTES, LABEL_LEN, SLOT_COUNT, SlotLabels};

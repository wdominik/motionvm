//! Live-state bridge for save `0x13748` and load `0x134C8`.
//!
//! File storage and the final blocking room entry remain the game loop's.
//! Reads mutate each destination before checking the original fread result;
//! this is deliberately not an atomic or all-or-nothing importer.

// A save is a file a player can hand the game, so the code that takes it
// back holds the readers' rule: an index has been bounds-checked or is a
// constant, and a sum says what it does at the edge.
#![cfg_attr(
    not(test),
    deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)
)]

use crate::data::font::FontSlot;
use crate::save::{
    self, Block, ChannelRecord, HotspotRecord, ObjectRecord, SaveImage, SpriteSlot, WalkRecord,
};
use crate::{Error, Game, Result};
use motionvm_adgames_formats::text::{decode_byte, encode_char};

/// `D[68EDA]`: Raw voice-in-progress DWORD, saved by `0x13748`.
const VOICE_PLAYING: usize = 0xA;

/// `D[68EE2]`: Current dialogue scene DWORD, saved by `0x13748`.
const DIALOGUE_SCENE: usize = 0x12;

/// `D[68EE6]`: Current dialogue line index DWORD, saved by `0x13748`.
const DIALOGUE_LINE: usize = 0x16;

/// `D[68EEA]`: Current dialogue voice number DWORD, saved by `0x13748`.
const DIALOGUE_VOC: usize = 0x1A;

/// `D[68EEE]`: Actor-swap target DWORD, saved by `0x13748`.
const SWAP_ACTOR: usize = 0x1E;

/// `D[68F7E]`: Absolute scheduled-scene deadline DWORD, saved by `0x13748`.
const SCHEDULED_DEADLINE: usize = 0xAE;

/// `D[690B2]`: Start of the 80-byte account-name region, saved by `0x13748`.
const ACCOUNT_NAME: usize = 0x1E2;

/// `D[69102]`: Selected protagonist object-base DWORD; end of the account-name
/// region, saved by `0x13748`.
const PLAYER_OBJECT_BASE: usize = 0x232;

/// `D[69106]`: Other protagonist object-base DWORD, saved by `0x13748`.
const OTHER_PLAYER_OBJECT_BASE: usize = 0x236;

/// `D[6910A]`: Four ASCII PIN bytes, followed by the terminating NUL byte, saved by `0x13748`.
const CARD_PIN: usize = 0x23A;

/// `D[69110]`: Signed account-balance DWORD, saved by `0x13748`.
const ACCOUNT_BALANCE: usize = 0x240;

/// `D[69114]`: Signed pending-deposit DWORD, saved by `0x13748`.
const PENDING_DEPOSIT: usize = 0x244;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct ReadFailure {
    pub(crate) block: Block,
    pub(crate) font_slot: Option<usize>,
    pub(crate) bytes_read: usize,
    pub(crate) expected: usize,
}

#[derive(Debug)]
pub(crate) struct FontFailure {
    pub(crate) slot: usize,
    pub(crate) error: Error,
}

#[derive(Debug)]
pub(crate) struct LoadReport {
    /// True means every save-file item was read. Font helper errors do not
    /// change the original loader's success result.
    pub(crate) complete: bool,
    pub(crate) failed_read: Option<ReadFailure>,
    pub(crate) font_failures: Vec<FontFailure>,
}

/// Serialize exactly the save body, selecting the signed menu cursor alias
/// when nonnegative. Opaque bytes and all 107 item bytes are preserved.
pub(crate) fn snapshot(game: &Game, saved_cursor: i32) -> Result<SaveImage> {
    check_extents(game)?;
    let mut image = SaveImage::decode(&vec![0; save::BODY_LEN])?;
    image.set_cursor(if saved_cursor >= 0 {
        saved_cursor
    } else {
        game.input.cursor
    });
    image.set_location(game.scene.location);
    snapshot_scene_tables(game, &mut image)?;
    image
        .block_mut(Block::Items)
        .copy_from_slice(&game.items.cursors);
    for (index, channel) in game.subtitles.channels.iter().enumerate() {
        image.set_channel(
            index,
            &ChannelRecord {
                text: channel.raw_text,
                color: channel.color,
                parameter: channel.cardinal_outline,
                outline: channel.diagonal_outline,
                font: crate::num::signed_dword(channel.font_slot),
                seed: channel.seed,
                countdown: channel.countdown,
                x: channel.x,
                y: channel.y,
                wrap: channel.wrap,
                centered: channel.centered,
            },
        )?;
    }
    for (index, font) in game.subtitles.fonts.iter().enumerate() {
        image.set_font_name(index, &font.filename)?;
    }
    image.flags_mut().copy_from_slice(&game.flags);
    for (offset, value) in [
        (VOICE_PLAYING, game.dialogue.voc_started),
        (DIALOGUE_SCENE, game.dialogue.item),
        (
            DIALOGUE_LINE,
            u32::try_from(game.dialogue.line_cursor)
                .map_err(|_| Error::format("dialogue line cursor exceeds dword range"))?,
        ),
        (DIALOGUE_VOC, game.dialogue.current_voc),
        (
            SWAP_ACTOR,
            crate::num::unsigned_dword(game.actors.swap_actor),
        ),
        (SCHEDULED_DEADLINE, game.room.scheduled_scene_deadline),
        (
            PLAYER_OBJECT_BASE,
            crate::num::unsigned_dword(game.actors.player_object_base),
        ),
        (
            OTHER_PLAYER_OBJECT_BASE,
            crate::num::unsigned_dword(game.actors.other_player_object_base),
        ),
        (
            ACCOUNT_BALANCE,
            crate::num::unsigned_dword(game.account.money),
        ),
        (
            PENDING_DEPOSIT,
            crate::num::unsigned_dword(game.account.money_pending),
        ),
    ] {
        image.write_u32(Block::Flags, offset, value)?;
    }
    let name = encode_name(&game.account.name)?;
    // The name and its NUL as far as the field holds them; the bytes after
    // keep what they were.
    let destination = image
        .flags_mut()
        .get_mut(ACCOUNT_NAME..PLAYER_OBJECT_BASE)
        .unwrap_or_default();
    for (byte, value) in destination.iter_mut().zip(name.iter().copied().chain([0])) {
        *byte = value;
    }
    image.write_bytes(Block::Flags, CARD_PIN, &game.account.pin)?;
    for (index, walk) in game.actors.walk.iter().enumerate() {
        image.set_walk(
            index,
            WalkRecord {
                selector: walk.selector,
                reserved: walk.reserved,
                actor: walk.actor,
                x: walk.x,
                y: walk.y,
                current_actor: walk.cur_actor,
                current_x: walk.cur_x,
                current_y: walk.cur_y,
            },
        )?;
    }
    Ok(image)
}

fn snapshot_scene_tables(game: &Game, image: &mut SaveImage) -> Result<()> {
    for (kind, sprite) in game.scene.types.iter().enumerate() {
        for (slot, &(bitmap, x, y)) in sprite.slots.iter().enumerate() {
            image.set_sprite_slot(kind, slot, SpriteSlot { bitmap, x, y })?;
        }
    }
    for (location, row) in game.scene.objects.iter().enumerate() {
        for (object, record) in row.iter().enumerate() {
            image.set_object(
                location,
                object,
                ObjectRecord {
                    sprite_type: record.typ,
                    drawn: record.drawn,
                },
            )?;
        }
    }
    for (location, row) in game.scene.hotspots.iter().enumerate() {
        for (slot, record) in row.iter().enumerate() {
            image.set_hotspot(
                location,
                slot,
                HotspotRecord {
                    polygon: record.polygon,
                    enabled: record.enabled,
                },
            )?;
        }
    }
    Ok(())
}

/// Apply source reads in order. The font callback runs after each complete,
/// nonempty 80-byte filename read, before the next font/flags/walk read. Its
/// mutations survive an error, and its error is reported without aborting load.
///
/// On complete success the game must sample the mouse and enter game.location
/// through `0x11FA0`, then set menu exit only after that blocking call returns.
pub(crate) fn restore(
    game: &mut Game,
    bytes: &[u8],
    saved_cursor: &mut i32,
    mut reload_font: impl FnMut(usize, &mut FontSlot) -> Result<()>,
) -> Result<LoadReport> {
    let mut image = snapshot(game, *saved_cursor)?;
    let cursor_targets_menu = *saved_cursor >= 0;
    let mut report = LoadReport {
        complete: true,
        failed_read: None,
        font_failures: Vec::new(),
    };
    for block in save::BLOCKS {
        if block == Block::Fonts {
            let slots = game.subtitles.fonts.iter_mut().enumerate();
            for ((slot, font), relative) in slots.zip((0..).step_by(save::FONT_NAME_LEN)) {
                let copied = copy_read(&mut image, bytes, block, relative, save::FONT_NAME_LEN)?;
                font.filename = *image.font_name(slot)?;
                if copied != save::FONT_NAME_LEN {
                    report.fail(block, Some(slot), copied, save::FONT_NAME_LEN);
                    return Ok(report);
                }
                if font.filename[0] != 0
                    && let Err(error) = reload_font(slot, font)
                {
                    report.font_failures.push(FontFailure { slot, error });
                }
            }
            continue;
        }
        let size = block.range().len();
        let copied = copy_read(&mut image, bytes, block, 0, size)?;
        if block == Block::Cursor {
            if cursor_targets_menu {
                *saved_cursor = image.cursor();
                if copied == size {
                    game.input.cursor = *saved_cursor;
                }
            } else {
                game.input.cursor = image.cursor();
            }
        } else {
            hydrate_block(game, &image, block)?;
        }
        if copied != size {
            report.fail(block, None, copied, size);
            return Ok(report);
        }
    }
    Ok(report)
}

impl LoadReport {
    fn fail(&mut self, block: Block, font_slot: Option<usize>, bytes_read: usize, expected: usize) {
        self.complete = false;
        self.failed_read = Some(ReadFailure {
            block,
            font_slot,
            bytes_read,
            expected,
        });
    }
}

fn copy_read(
    image: &mut SaveImage,
    bytes: &[u8],
    block: Block,
    relative: usize,
    size: usize,
) -> Result<usize> {
    let rest = bytes
        .get(block.range().start.saturating_add(relative)..)
        .unwrap_or_default();
    let available = rest.get(..size).unwrap_or(rest);
    if !available.is_empty() {
        image.write_bytes(block, relative, available)?;
    }
    Ok(available.len())
}

fn hydrate_block(game: &mut Game, image: &SaveImage, block: Block) -> Result<()> {
    match block {
        Block::Location => game.scene.location = image.location(),
        Block::Types => {
            for (kind, sprite) in game.scene.types.iter_mut().enumerate() {
                for (slot, destination) in sprite.slots.iter_mut().enumerate() {
                    let source = image.sprite_slot(kind, slot)?;
                    *destination = (source.bitmap, source.x, source.y);
                }
            }
        }
        Block::Objects => {
            for (location, row) in game.scene.objects.iter_mut().enumerate() {
                for (object, destination) in row.iter_mut().enumerate() {
                    let source = image.object(location, object)?;
                    destination.typ = source.sprite_type;
                    destination.drawn = source.drawn;
                }
            }
        }
        Block::Hotspots => {
            for (location, row) in game.scene.hotspots.iter_mut().enumerate() {
                for (slot, destination) in row.iter_mut().enumerate() {
                    let source = image.hotspot(location, slot)?;
                    destination.polygon = source.polygon;
                    destination.enabled = source.enabled;
                }
            }
        }
        Block::Items => game.items.cursors.copy_from_slice(image.block(block)),
        Block::Channels => {
            for (index, channel) in game.subtitles.channels.iter_mut().enumerate() {
                let source = image.channel(index)?;
                channel.raw_text = source.text;
                channel.text = decode_c_string(&source.text);
                channel.color = source.color;
                channel.cardinal_outline = source.parameter;
                channel.diagonal_outline = source.outline;
                channel.font_slot = crate::num::unsigned_dword(source.font);
                channel.seed = source.seed;
                channel.countdown = source.countdown;
                channel.x = source.x;
                channel.y = source.y;
                channel.wrap = source.wrap;
                channel.centered = source.centered;
            }
        }
        Block::Flags => {
            game.flags.copy_from_slice(image.flags());
            game.dialogue.voc_started = image.read_u32(block, VOICE_PLAYING)?;
            game.dialogue.item = image.read_u32(block, DIALOGUE_SCENE)?;
            game.dialogue.line_cursor = usize::try_from(image.read_u32(block, DIALOGUE_LINE)?)
                .map_err(|_| Error::format("saved dialogue line exceeds the host address space"))?;
            game.dialogue.current_voc = image.read_u32(block, DIALOGUE_VOC)?;
            game.actors.swap_actor = image.read_i32(block, SWAP_ACTOR)?;
            game.room.scheduled_scene_deadline = image.read_u32(block, SCHEDULED_DEADLINE)?;
            game.account.name = decode_c_string(
                image
                    .flags()
                    .get(ACCOUNT_NAME..PLAYER_OBJECT_BASE)
                    .unwrap_or_default(),
            );
            game.actors.player_object_base = image.read_i32(block, PLAYER_OBJECT_BASE)?;
            game.actors.other_player_object_base =
                image.read_i32(block, OTHER_PLAYER_OBJECT_BASE)?;
            game.account
                .pin
                .copy_from_slice(image.read_bytes(block, CARD_PIN, 4)?);
            game.account.money = image.read_i32(block, ACCOUNT_BALANCE)?;
            game.account.money_pending = image.read_i32(block, PENDING_DEPOSIT)?;
        }
        Block::Walk => {
            for (index, destination) in game.actors.walk.iter_mut().enumerate() {
                let source = image.walk(index)?;
                destination.selector = source.selector;
                destination.reserved = source.reserved;
                destination.actor = source.actor;
                destination.x = source.x;
                destination.y = source.y;
                destination.cur_actor = source.current_actor;
                destination.cur_x = source.current_x;
                destination.cur_y = source.current_y;
            }
        }
        Block::Cursor | Block::Fonts => {
            unreachable!("cursor and font reads have special cases")
        }
    }
    Ok(())
}

fn decode_c_string(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take_while(|&&byte| byte != 0)
        .map(|&byte| decode_byte(byte))
        .collect()
}

fn encode_name(name: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for character in name.chars().take_while(|&character| character != '\0') {
        let byte = encode_char(character);
        if decode_byte(byte) != character {
            return Err(Error::format(
                "account name contains a character outside CP437",
            ));
        }
        bytes.push(byte);
        if bytes.len() > 80 {
            return Err(Error::format("account name exceeds its 80-byte region"));
        }
    }
    Ok(bytes)
}

fn check_extents(game: &Game) -> Result<()> {
    if game.scene.types.len() != save::TYPE_COUNT
        || game.scene.objects.len() != save::LOCATION_COUNT
        || game.scene.hotspots.len() != save::LOCATION_COUNT
        || game.actors.walk.len() != save::WALK_COUNT
    {
        return Err(Error::format(
            "live game table extents differ from the save layout",
        ));
    }
    Ok(())
}

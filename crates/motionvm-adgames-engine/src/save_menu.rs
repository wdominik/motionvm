//! The F5 menu (`0x12A14`), hit testing (`0x12618`), command dispatch
//! (`0x18704`), and slot-name editor (`0x13998`). No save-file I/O lives here.
//!
//! The game loop owns keyboard waits, channel catch-up, cursor composition,
//! publication, external effects, and the suspended caller.

use crate::data::font::RuntimeFont;
use crate::video::{Framebuffer, HEIGHT, WIDTH};
use crate::{Error, Result};
use motionvm_adgames_formats::bitmap::{ImageHeader, ImageRef, image_at};
use motionvm_adgames_formats::font::Font;
use motionvm_adgames_formats::le::LeImage;

pub(crate) use motionvm_adgames_formats::save::{LABEL_BYTES, LABEL_LEN, SLOT_COUNT};

/// Engine label state with executable defaults and menu editing rules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SlotLabels {
    bytes: motionvm_adgames_formats::save::SlotLabels,
}

impl SlotLabels {
    pub(crate) fn original(exe: &LeImage) -> Result<Self> {
        Self::decode(exe.va_slice(0x82E78, LABEL_BYTES)?)
    }

    /// The reader requests 110 bytes and ignores any trailing input.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            bytes: motionvm_adgames_formats::save::SlotLabels::decode(bytes)?,
        })
    }

    pub(crate) fn as_bytes(&self) -> &[u8; LABEL_BYTES] {
        self.bytes.as_bytes()
    }

    #[cfg(test)]
    pub(crate) fn row(&self, slot: usize) -> Result<&[u8; LABEL_LEN]> {
        Ok(self.bytes.row(slot)?)
    }

    fn text(&self, slot: usize) -> &[u8] {
        // `0x40A10` follows the first NUL rather than a fixed row length.
        let remaining = &self.bytes.as_bytes()[slot * LABEL_LEN..];
        let end = remaining
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(remaining.len());
        &remaining[..end]
    }

    fn assign(&mut self, slot: usize, label: &[u8; LABEL_LEN]) {
        let count = label
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(LABEL_LEN - 1)
            + 1;
        let start = slot * LABEL_LEN;
        self.bytes.as_bytes_mut()[start..start + count].copy_from_slice(&label[..count]);
    }
}

struct Button {
    header: ImageHeader,
    pixels: Vec<u8>,
    x: i32,
    y: i32,
}

/// Immutable original resources. The caller supplies their bytes.
pub(crate) struct Assets {
    buttons: Vec<Button>,
    panel: Vec<u8>,
    panel_width: u16,
    panel_height: u16,
    side_commands: [i32; 3],
    grid_commands: [i32; 6],
}

impl Assets {
    pub(crate) fn parse(exe: &LeImage, bms: &[u8], panel: &[u8], bitmaps: &[u8]) -> Result<Self> {
        if bms.len() != 36 {
            return Err(Error::format("MENU.BMS must contain nine bitmap offsets"));
        }
        let header = ImageHeader::parse(panel)
            .ok_or_else(|| Error::format("MENU.BTN header is truncated"))?;
        let width = usize::from(header.width);
        let height = usize::from(header.height);
        if width == 0
            || height == 0
            || width + 160 > WIDTH
            || height + 20 > HEIGHT
            || panel.len() != 4 + width * height
        {
            return Err(Error::format(
                "MENU.BTN has invalid dimensions or payload length",
            ));
        }
        let positions = exe.va_slice(0x82FBE, 36)?;
        let mut buttons = Vec::with_capacity(9);
        for (offset, position) in bms
            .as_chunks::<4>()
            .0
            .iter()
            .zip(positions.as_chunks::<4>().0)
        {
            let image = image_at(bitmaps, u32::from_le_bytes(*offset))?;
            buttons.push(Button {
                header: image.header,
                pixels: image.pixels.to_vec(),
                x: i32::from(i16::from_le_bytes([position[0], position[1]])),
                y: i32::from(i16::from_le_bytes([position[2], position[3]])),
            });
        }
        let mut side_commands = [0; 3];
        let mut grid_commands = [0; 6];
        for (destination, raw) in side_commands
            .iter_mut()
            .zip(exe.va_slice(0x82FB8, 6)?.as_chunks::<2>().0)
        {
            *destination = i32::from(i16::from_le_bytes(*raw));
        }
        for (destination, raw) in grid_commands
            .iter_mut()
            .zip(exe.va_slice(0x82FAC, 12)?.as_chunks::<2>().0)
        {
            *destination = i32::from(i16::from_le_bytes(*raw));
        }
        Ok(Self {
            buttons,
            panel: panel[4..].to_vec(),
            panel_width: header.width,
            panel_height: header.height,
            side_commands,
            grid_commands,
        })
    }

    /// `0x12618`: ordered inclusive hitboxes; image positions are separate.
    pub(crate) fn hit_test(&self, x: i32, y: i32) -> Option<Hit> {
        for row in 0..5 {
            let top = 54 + row * 10;
            if (185..=246).contains(&x) && (top..=top + 8).contains(&y) {
                return Some(Hit {
                    command: 108 + row,
                    image: None,
                });
            }
        }
        for (row, &command) in (0u16..).zip(&self.side_commands) {
            let top = 54 + i32::from(row) * 17;
            if (252..=266).contains(&x) && (top..=top + 16).contains(&y) {
                return Some(Hit {
                    command,
                    image: Some(usize::from(row)),
                });
            }
        }
        for (index, &command) in (0u16..).zip(&self.grid_commands) {
            let left = 185 + i32::from(index % 3) * 29;
            let top = 108 + i32::from(index / 3) * 29;
            if (left..=left + 23).contains(&x) && (top..=top + 23).contains(&y) {
                return Some(Hit {
                    command,
                    image: Some(usize::from(index) + 3),
                });
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Hit {
    pub(crate) command: i32,
    pub(crate) image: Option<usize>,
}

/// Effects returned at the release-time command call, before the
/// enclosing menu iteration composes its cursor and publishes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Effect {
    None,
    BeginName,
    Load(usize),
    Save(usize),
    Sound,
    Speech,
    Help,
    Quit,
}

pub(crate) struct State {
    pub(crate) saved_cursor: i32,
    pub(crate) channel_ticks: u32,
    pub(crate) active: bool,
    pub(crate) labels: SlotLabels,
    pub(crate) editor: Option<NameEditor>,
    assets: Assets,
    frozen: Box<Framebuffer>,
    first_visible: usize,
    selected: Option<usize>,
    pressed: Option<Hit>,
    release_pending: bool,
}

impl State {
    pub(crate) fn new(
        assets: Assets,
        world: &Framebuffer,
        labels: SlotLabels,
        cursor: i32,
        ticks: u32,
    ) -> Self {
        let mut frozen = Box::new(world.clone());
        for y in 0..assets.panel_height {
            for x in 0..assets.panel_width {
                let color =
                    assets.panel[usize::from(y) * usize::from(assets.panel_width) + usize::from(x)];
                if color != 0 {
                    frozen.put(160 + i32::from(x), 20 + i32::from(y), color);
                }
            }
        }
        Self {
            saved_cursor: cursor,
            channel_ticks: ticks,
            active: true,
            labels,
            editor: None,
            assets,
            frozen,
            first_visible: 0,
            selected: None,
            pressed: None,
            release_pending: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn first_visible(&self) -> usize {
        self.first_visible
    }
    #[cfg(test)]
    pub(crate) fn selected(&self) -> Option<usize> {
        self.selected
    }
    #[cfg(test)]
    pub(crate) fn pressed(&self) -> Option<Hit> {
        self.pressed
    }

    /// Only a nonzero current mask after a zero previous mask can press.
    /// Bit0 must be set. A right-only press does not change an old selection.
    pub(crate) fn poll_mouse(&mut self, x: i32, y: i32, buttons: u8, previous: u8) {
        if buttons != 0 && previous == 0 && buttons & 1 != 0 {
            self.pressed = self.assets.hit_test(x, y);
        }
    }

    /// Call before the game renders its channels; this does not compose the cursor.
    pub(crate) fn restore_background(&self, frame: &mut Framebuffer) {
        frame.pixels.copy_from_slice(&self.frozen.pixels);
    }

    /// `0x12CDE..0x12D7F`: font3 labels, then the held button image.
    pub(crate) fn draw_controls(&self, font: &Font, frame: &mut Framebuffer, buttons: u8) {
        for row in 0u16..5 {
            let slot = self.first_visible + usize::from(row);
            let color = if self.selected == Some(slot) {
                0xFF
            } else {
                0xBF
            };
            draw_text(
                frame,
                font,
                self.labels.text(slot),
                185,
                54 + i32::from(row) * 10,
                color,
            );
        }
        if buttons != 0
            && let Some(index) = self.pressed.and_then(|hit| hit.image)
        {
            let button = &self.assets.buttons[index];
            frame.blit_sprite(
                ImageRef {
                    header: button.header,
                    pixels: &button.pixels,
                },
                button.x,
                button.y,
            );
        }
    }

    /// The original remembers the press command even if release is outside
    /// its rectangle. Finish external effects before calling `finish_release`.
    pub(crate) fn release(&mut self, buttons: u8) -> Effect {
        if buttons != 0 || self.release_pending {
            return Effect::None;
        }
        let Some(hit) = self.pressed else {
            return Effect::None;
        };
        self.release_pending = true;
        match hit.command {
            99 => {
                if let Some(slot) = self.selected {
                    self.editor = Some(NameEditor::new(slot, self.first_visible));
                    Effect::BeginName
                } else {
                    Effect::None
                }
            }
            100 => self.selected.map_or(Effect::None, Effect::Load),
            101 => {
                self.active = false;
                Effect::Quit
            }
            102 => Effect::Sound,
            103 => Effect::Help,
            104 => {
                if self.first_visible > 0 {
                    self.first_visible -= 1;
                    self.selected = None;
                }
                Effect::None
            }
            105 => {
                if self.first_visible < 5 {
                    self.first_visible += 1;
                    self.selected = None;
                }
                Effect::None
            }
            106 => {
                self.active = false;
                Effect::None
            }
            107 => Effect::Speech,
            108..=112 => {
                self.selected = Some(self.first_visible + crate::num::index(hit.command - 108));
                Effect::None
            }
            _ => Effect::None,
        }
    }

    /// `0x12D96..0x12DA0`, after the command returns.
    pub(crate) fn finish_release(&mut self) {
        if self.release_pending {
            self.pressed = None;
            self.release_pending = false;
        }
    }

    /// `0x187B8` closes the menu even when the load helper reports failure.
    /// A successful load first updates `saved_cursor` and completes room entry.
    pub(crate) fn finish_load(&mut self) {
        self.active = false;
    }

    /// Read after publication. Other and extended keys are drained unchanged.
    pub(crate) fn key(&mut self, key: i32) {
        if key == 27 {
            self.active = false;
        }
    }

    /// Name acceptance updates only bytes through NUL, like `0x13AFA`.
    /// The game writes the slot and SAVED.FIL before finishing the parent call.
    pub(crate) fn editor_key(&mut self, key: i32) -> EditorAction {
        let Some(editor) = &mut self.editor else {
            return EditorAction::Wait;
        };
        let action = editor.key(key);
        if let EditorAction::Accept(label) = action {
            self.labels.assign(editor.slot, &label);
        }
        action
    }

    pub(crate) fn editor_save_effect(&self) -> Effect {
        self.editor
            .as_ref()
            .map_or(Effect::None, |editor| Effect::Save(editor.slot))
    }

    /// `0x1878E` executes even when Escape canceled the nested name editor.
    pub(crate) fn finish_editor(&mut self) {
        self.editor = None;
        self.active = false;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EditorAction {
    /// No key available: wait for input without publishing another frame.
    Wait,
    /// Redraw the input rectangle and publish before reading the next key.
    Redraw,
    Cancel,
    Accept([u8; LABEL_LEN]),
}

pub(crate) struct NameEditor {
    pub(crate) slot: usize,
    bytes: [u8; LABEL_LEN],
    length: usize,
    y: i32,
}

impl NameEditor {
    fn new(slot: usize, first_visible: usize) -> Self {
        Self {
            slot,
            bytes: [0; LABEL_LEN],
            length: 0,
            y: 54 + crate::num::count(slot - first_visible) * 10,
        }
    }

    #[cfg(test)]
    pub(crate) fn bytes(&self) -> &[u8; LABEL_LEN] {
        &self.bytes
    }

    /// Slot3's `last_row_index`, sign-extended and incremented at `0x139A6`.
    /// Draw directly over the current menu frame; do not restore its backdrop.
    pub(crate) fn draw(&self, font: &Font, frame: &mut Framebuffer) {
        for x in 183..244 {
            for y in self.y..self.y + 9 {
                frame.put(x, y, 0);
            }
        }
        let end = draw_text(frame, font, &self.bytes, 185, self.y, 0xFF);
        let height = i32::from(crate::num::signed_word(font.last_row_index)) + 1;
        for x in end + 1..=end + 2 {
            for y in self.y..self.y + height {
                frame.put(x, y, 4);
            }
        }
    }

    pub(crate) fn key(&mut self, key: i32) -> EditorAction {
        match key {
            0 => return EditorAction::Wait,
            27 => return EditorAction::Cancel,
            13 if self.bytes[0] != 0 => return EditorAction::Accept(self.bytes),
            32.. if self.length < 10 => {
                self.bytes[self.length] = crate::num::low_byte(key);
                self.length += 1;
                self.bytes[self.length] = 0;
            }
            8 if self.length != 0 => {
                self.length -= 1;
                self.bytes[self.length] = 0;
            }
            _ => {}
        }
        EditorAction::Redraw
    }
}

fn draw_text(frame: &mut Framebuffer, font: &Font, bytes: &[u8], x: i32, y: i32, color: u8) -> i32 {
    let mut pen = x;
    for &byte in bytes.iter().take_while(|&&byte| byte != 0) {
        frame.put_glyph(font, pen, y, byte, color, -1, -1);
        pen += font.run_width(byte);
    }
    pen
}

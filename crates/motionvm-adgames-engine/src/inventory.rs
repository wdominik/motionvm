//! Modal inventory: `0x12E64`, list `0x123B8`, hit test `0x12508`,
//! and actions `0x19270`. The original blocks world updates while this UI
//! is open. Item icons, panel pixels, button positions, and look text are
//! loaded from the shipping files rather than recreated by hand.

use crate::data::GameData;
use crate::data::bitmap::read_bms;
use crate::overlay::Overlay;
use crate::video::{Framebuffer, HEIGHT, WIDTH};
use crate::{Error, Result};
use motionvm_adgames_formats::bitmap::{ImageHeader, ImageRef, image_at};

/// Main initialization `0x3FFE4` writes `[0x69710] = 10`.
pub(crate) const FIRST_ITEM: u8 = 10;
pub(crate) const ITEM_LIMIT: u8 = 0x63;
const DESCRIPTION_TABLE: u32 = 0x10F14;
const BUTTON_POSITIONS: u32 = 0x82FE2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Hit {
    PageUp,
    PageDown,
    Close,
    SaveMenu,
    Item(u8),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    None,
    Close,
    OpenMenu,
    Look(u8),
}

struct Button {
    header: ImageHeader,
    pixels: Vec<u8>,
    x: i32,
    y: i32,
}

pub(crate) struct Inventory {
    /// `[0x69720]`: world composition with the transparent panel applied.
    frozen: Box<Framebuffer>,
    buttons: Vec<Button>,
    /// `[0x69480]`, sorted by cursor ID, with count `[0x692CC]`.
    items: Vec<u8>,
    /// `[0x6970C]`, incremented/decremented by four, not sixteen.
    page_offset: usize,
    /// `[ebp-0x1C]`: saved only when the incoming cursor is below `FIRST_ITEM`.
    saved_cursor: Option<i32>,
    /// `[ebp-0x10]`: hit at press time, dispatched only on release.
    pressed: Option<Hit>,
}

impl Inventory {
    /// `world` is the result of `0x11DD0`: scene and channels, without cursor.
    /// F4's caller clears its current `PlayLine` before composing this snapshot.
    pub(crate) fn open(
        data: &GameData,
        world: &Framebuffer,
        enabled: &[u8; crate::save::ITEM_COUNT],
        cursor: &mut i32,
    ) -> Result<Self> {
        let panel_path = data.root.join("INVENT.BTN");
        let panel = std::fs::read(&panel_path).map_err(|error| Error::io(&panel_path, error))?;
        let header = ImageHeader::parse(&panel)
            .ok_or_else(|| Error::format("truncated INVENT.BTN header"))?;
        let width = usize::from(header.width);
        let height = usize::from(header.height);
        if width == 0
            || height == 0
            || width + 12 > WIDTH
            || height + 10 > HEIGHT
            || panel.len() != 4 + width * height
        {
            return Err(Error::format(
                "invalid INVENT.BTN dimensions or pixel count",
            ));
        }
        let offsets = read_bms(&data.root.join("INVENT.BMS"))?;
        if offsets.len() != 4 {
            return Err(Error::format("INVENT.BMS must contain four button images"));
        }
        let positions = data.exe.va_slice(BUTTON_POSITIONS, 16)?;
        let mut buttons = Vec::with_capacity(4);
        for (index, offset) in offsets.into_iter().enumerate() {
            let image = image_at(&data.bitmaps_rsc, offset)?;
            let position = &positions[index * 4..index * 4 + 4];
            buttons.push(Button {
                header: image.header,
                pixels: image.pixels.to_vec(),
                x: i32::from(i16::from_le_bytes([position[0], position[1]])),
                y: i32::from(i16::from_le_bytes([position[2], position[3]])),
            });
        }
        let mut frozen = Box::new(world.clone());
        // `0x13028..0x13084`: INVENT.BTN is row-major; zero is transparent.
        for y in 0..header.height {
            for x in 0..header.width {
                let color = panel[4 + usize::from(y) * width + usize::from(x)];
                if color != 0 {
                    frozen.put(i32::from(x) + 12, i32::from(y) + 10, color);
                }
            }
        }
        let saved_cursor = if *cursor < i32::from(FIRST_ITEM) {
            let saved = *cursor;
            *cursor = 2;
            Some(saved)
        } else {
            None
        };
        Ok(Self {
            frozen,
            buttons,
            items: enabled_items(enabled),
            page_offset: 0,
            saved_cursor,
            pressed: None,
        })
    }

    #[cfg(test)]
    pub(crate) fn items(&self) -> &[u8] {
        &self.items
    }

    #[cfg(test)]
    pub(crate) fn page_offset(&self) -> usize {
        self.page_offset
    }

    /// `0x12508`: inclusive button edges, ordered before the item grid.
    pub(crate) fn hit_test(&self, x: i32, y: i32) -> Option<Hit> {
        if (39..=57).contains(&x) {
            for (index, hit) in (0..).zip([Hit::PageUp, Hit::PageDown, Hit::Close]) {
                let top = 79 + (index) * 22;
                if (top..=top + 22).contains(&y) {
                    return Some(hit);
                }
            }
        }
        if (171..=189).contains(&x) && (123..=141).contains(&y) {
            return Some(Hit::SaveMenu);
        }
        for (&item, cell) in self.items.iter().skip(self.page_offset).zip(0i32..16) {
            let left = 65 + (cell % 4) * 25;
            let top = 42 + (cell / 4) * 25;
            // 0x125BD adds 0x58, 0x125CE adds 0x41: 24 pixels, not 25.
            if (left..=left + 23).contains(&x) && (top..=top + 23).contains(&y) {
                return Some(Hit::Item(item));
            }
        }
        None
    }

    pub(crate) fn press(&mut self, x: i32, y: i32) {
        self.pressed = self.hit_test(x, y);
    }

    /// `0x1310E..0x13134`: releasing outside the pressed cell still uses its hit.
    pub(crate) fn release(&mut self, cursor: &mut i32) -> Action {
        let Some(hit) = self.pressed.take() else {
            return Action::None;
        };
        match hit {
            Hit::Close => Action::Close,
            Hit::SaveMenu => Action::OpenMenu,
            Hit::PageDown => {
                if self.items.len().saturating_sub(4) > self.page_offset {
                    self.page_offset += 4;
                }
                Action::None
            }
            Hit::PageUp => {
                if self.page_offset >= 4 {
                    self.page_offset -= 4;
                }
                Action::None
            }
            Hit::Item(item) if *cursor == 2 => {
                *cursor = i32::from(item);
                Action::None
            }
            Hit::Item(item) if *cursor == i32::from(item) => {
                *cursor = 2;
                Action::None
            }
            Hit::Item(item) if *cursor == 7 => Action::Look(item),
            Hit::Item(_) => Action::None,
        }
    }

    /// `0x130DA`: every cursor other than 2 becomes 2, including held items.
    pub(crate) fn right_click(&mut self, cursor: &mut i32) {
        self.pressed = None;
        *cursor = if *cursor == 2 { 7 } else { 2 };
    }

    /// `0x13280`: selected items and look cursor survive closing the panel.
    pub(crate) fn close(&self, cursor: &mut i32) {
        if *cursor == 2 {
            *cursor = self.saved_cursor.unwrap_or(0);
        }
    }

    /// `0x13214..0x13252`: Escape closes; debug Enter deletes a held item.
    pub(crate) fn key(
        &mut self,
        key: char,
        debug: bool,
        cursor: &mut i32,
        enabled: &mut [u8; crate::save::ITEM_COUNT],
    ) -> Action {
        if key == '\u{1b}' {
            return Action::Close;
        }
        if key == '\r' && debug && *cursor > 8 {
            if let Some(item) = usize::try_from(*cursor)
                .ok()
                .and_then(|index| enabled.get_mut(index))
            {
                *item = 0;
            }
            *cursor = 0;
            self.items = enabled_items(enabled);
            self.page_offset = 0;
        }
        Action::None
    }

    /// `0x12410`: restore the frozen panel, then draw up to sixteen icons.
    pub(crate) fn draw_items(
        &self,
        data: &GameData,
        overlay: &Overlay,
        frame: &mut Framebuffer,
    ) -> Result<()> {
        frame.pixels.copy_from_slice(&self.frozen.pixels);
        for (&item, cell) in self.items.iter().skip(self.page_offset).zip(0i32..16) {
            let cursor = overlay
                .cursors
                .get(usize::from(item))
                .ok_or_else(|| Error::format("inventory item has no cursor record"))?;
            if cursor.bms <= 0 {
                continue;
            }
            let image = data.circus_image(
                usize::try_from(cursor.bms)
                    .map_err(|_| Error::format("cursor bitmap index is negative"))?
                    - 1,
            )?;
            let left = 65 + (cell % 4) * 25;
            let top = 42 + (cell / 4) * 25;
            for x in 0..image.header.width.min(24) {
                for y in 0..image.header.height.min(24) {
                    let color = image.pixel(x, y);
                    if color != 0 {
                        frame.put(left + i32::from(x), top + i32::from(y), color);
                    }
                }
            }
        }
        Ok(())
    }

    /// `0x1316C`: pressed button is drawn after channels and before cursor.
    pub(crate) fn draw_pressed(&self, frame: &mut Framebuffer) {
        let index = match self.pressed {
            Some(Hit::PageUp) => 0,
            Some(Hit::PageDown) => 1,
            Some(Hit::Close) => 2,
            Some(Hit::SaveMenu) => 3,
            _ => return,
        };
        let button = &self.buttons[index];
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

fn enabled_items(enabled: &[u8; crate::save::ITEM_COUNT]) -> Vec<u8> {
    (FIRST_ITEM..ITEM_LIMIT)
        .filter(|&item| enabled[usize::from(item)] == 1)
        .collect()
}

/// `0x1935B`: descriptions cover IDs 11..83; other IDs use SP21.VOC.
pub(crate) fn look_line(data: &GameData, item: u8) -> Result<(String, String)> {
    if !(11..=83).contains(&item) {
        return Ok((
            "SP21.VOC".into(),
            crate::dialogue::read_cstr(&data.exe, 0x9A1E0),
        ));
    }
    let bytes = data
        .exe
        .va_slice(DESCRIPTION_TABLE + u32::from(item - 11) * 4, 4)?;
    let pointer = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    data.exe.va_slice(pointer + 0x50000, 1)?;
    Ok((
        format!("sp{}.voc", u32::from(item) + 15),
        crate::dialogue::read_cstr(&data.exe, pointer + 0x50000),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(items: Vec<u8>) -> Inventory {
        Inventory {
            frozen: Box::default(),
            buttons: Vec::new(),
            items,
            page_offset: 0,
            saved_cursor: Some(6),
            pressed: None,
        }
    }

    #[test]
    fn list_starts_at_ten_and_preserves_original_id_order() {
        let mut enabled = [0; crate::save::ITEM_COUNT];
        for item in [2, 9, 10, 43, 98, 99, 106] {
            enabled[item] = 1;
        }
        enabled[11] = 2;
        enabled[12] = 255;
        assert_eq!(enabled_items(&enabled), [10, 43, 98]);
    }

    #[test]
    fn original_button_edge_priority_and_grid_gaps_are_preserved() {
        let inventory = state(vec![43, 53]);
        assert_eq!(inventory.hit_test(39, 101), Some(Hit::PageUp));
        assert_eq!(inventory.hit_test(57, 123), Some(Hit::PageDown));
        assert_eq!(inventory.hit_test(39, 124), Some(Hit::Close));
        assert_eq!(inventory.hit_test(171, 141), Some(Hit::SaveMenu));
        assert_eq!(inventory.hit_test(65, 42), Some(Hit::Item(43)));
        assert_eq!(inventory.hit_test(88, 65), Some(Hit::Item(43)));
        assert_eq!(inventory.hit_test(89, 42), None);
        assert_eq!(inventory.hit_test(65, 66), None);
        assert_eq!(inventory.hit_test(90, 42), Some(Hit::Item(53)));
        assert_eq!(inventory.hit_test(115, 42), None);
    }

    #[test]
    fn paging_scrolls_one_row_and_can_show_a_partial_last_row() {
        let mut inventory = state((10..27).collect());
        let mut cursor = 2;
        for expected in [4, 8, 12, 16, 16] {
            inventory.press(48, 110);
            assert_eq!(inventory.release(&mut cursor), Action::None);
            assert_eq!(inventory.page_offset(), expected);
        }
        assert_eq!(inventory.hit_test(65, 42), Some(Hit::Item(26)));
        assert_eq!(inventory.hit_test(90, 42), None);
        inventory.press(48, 90);
        inventory.release(&mut cursor);
        assert_eq!(inventory.page_offset(), 12);
    }

    #[test]
    fn item_selection_waits_for_release_and_same_item_deselects() {
        let mut inventory = state(vec![43]);
        let mut cursor = 2;
        inventory.press(70, 50);
        assert_eq!(cursor, 2);
        assert_eq!(inventory.release(&mut cursor), Action::None);
        assert_eq!(cursor, 43);
        assert_eq!(inventory.release(&mut cursor), Action::None);
        inventory.press(70, 50);
        inventory.release(&mut cursor);
        assert_eq!(cursor, 2);
        inventory.right_click(&mut cursor);
        inventory.press(70, 50);
        assert_eq!(inventory.release(&mut cursor), Action::Look(43));
        inventory.close(&mut cursor);
        assert_eq!(cursor, 7);
        cursor = 2;
        inventory.close(&mut cursor);
        assert_eq!(cursor, 6);
    }

    #[test]
    fn right_click_cancels_pending_press_and_debug_deletion_rebuilds_list() {
        let mut inventory = state(vec![43, 53]);
        let mut enabled = [0; crate::save::ITEM_COUNT];
        enabled[43] = 1;
        enabled[53] = 1;
        let mut cursor = 43;
        inventory.press(70, 50);
        inventory.right_click(&mut cursor);
        assert_eq!(cursor, 2);
        assert_eq!(inventory.release(&mut cursor), Action::None);
        cursor = 43;
        inventory.key('\r', false, &mut cursor, &mut enabled);
        assert_eq!(enabled[43], 1);
        inventory.key('\r', true, &mut cursor, &mut enabled);
        assert_eq!(enabled[43], 0);
        assert_eq!(inventory.items(), [53]);
        assert_eq!(cursor, 0);
        assert_eq!(
            inventory.key('\u{1b}', false, &mut cursor, &mut enabled),
            Action::Close
        );
    }

    #[test]
    fn original_assets_and_ec_card_description_load_without_replacements() {
        let Some(root) = motionvm_adgames_testutil::game_data() else {
            return;
        };
        let data = GameData::load(&root).unwrap();
        let overlay = Overlay::load(&data.exe).unwrap();
        let mut enabled = [0; crate::save::ITEM_COUNT];
        enabled[43] = 1;
        let mut world = Framebuffer::new();
        world.clear(37);
        let mut cursor = 0;
        let inventory = Inventory::open(&data, &world, &enabled, &mut cursor).unwrap();
        assert_eq!(cursor, 2);
        assert_eq!(inventory.buttons.len(), 4);
        assert_eq!(inventory.buttons[0].x, 39);
        assert_eq!(inventory.buttons[0].y, 79);
        let mut result = Framebuffer::new();
        inventory.draw_items(&data, &overlay, &mut result).unwrap();
        assert_eq!(result.pixels[319 * HEIGHT + 199], 37);
        assert_eq!(world.pixels, [37; WIDTH * HEIGHT]);
        let (voice, text) = look_line(&data, 43).unwrap();
        assert_eq!(voice, "sp58.voc");
        crate::content_tests::assert_text(&text, 0x98BB0, 28, 0x5B34946C7599182F);
        let (voice, text) = look_line(&data, 10).unwrap();
        assert_eq!(voice, "SP21.VOC");
        crate::content_tests::assert_text(&text, 0x9A1E0, 17, 0xBFC3B9C2AB671232);
    }
}

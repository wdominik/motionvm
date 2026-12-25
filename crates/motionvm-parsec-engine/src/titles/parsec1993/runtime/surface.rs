//! The surface the drawing routines of segment `1383h` work on.

use super::{Adventure, draw, screen, sprites, start};
use crate::titles::parsec1993::{Api, Far};

/// What the routines of segment `1383h` draw on: the far pointer to its
/// pixels at `1383h:03A2h`, and its width and height at `03A6h` and
/// `03A8h`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Target {
    /// The far pointer to the first pixel.
    pub pixels: Far,
    /// Pixels a row, which is also how far apart the rows lie.
    pub width: u16,
    /// Rows.
    pub height: u16,
}

impl Target {
    /// The screen, which the program's image has selected from the start
    /// and a null descriptor selects again (`0x13AF5`–`0x13B0A`).
    pub(super) const SCREEN: Self = Self {
        pixels: Far {
            off: 0,
            seg: 0xA000,
        },
        width: 320,
        height: 200,
    };
}

impl Adventure {
    /// `1383h:0204h(out)` (`0x13A34`–`0x13A53`): stores the descriptor of
    /// the selected surface.
    pub(super) fn target_describe(&mut self, out: Far) {
        let Target {
            width,
            height,
            pixels,
        } = self.target;
        for (word, place) in [width, height, pixels.off, pixels.seg]
            .into_iter()
            .zip([0, 2, 4, 6])
        {
            self.set_far_word(out.at(place), word);
        }
    }

    /// `1383h:029Ch(descriptor)` (`0x13ACC`–`0x13B11`): takes the surface
    /// from a descriptor, whose words `+0` and `+2` are its width and
    /// height and whose `+4` is the far pointer to its pixels. A null
    /// descriptor selects the screen.
    pub(super) fn target_select(&mut self, descriptor: Far) {
        self.target = if descriptor == Far::NULL {
            Target::SCREEN
        } else {
            Target {
                width: self.far_word(descriptor),
                height: self.far_word(descriptor.at(2)),
                pixels: Far {
                    off: self.far_word(descriptor.at(4)),
                    seg: self.far_word(descriptor.at(6)),
                },
            }
        };
    }

    /// `1383h:0174h(color)`: fills the selected surface.
    pub(super) fn target_clear(&mut self, color: u16) {
        let Target {
            pixels,
            width,
            height,
        } = self.target;
        if let Some(span) = self.span(pixels) {
            draw::clear(span, width, height, color);
        }
    }

    /// `1383h:004Ch(x, y, image)`: copies an image to the selected
    /// surface ([`draw::image`]). The image is taken out of its block
    /// first: its two words and a byte a pixel.
    pub(super) fn target_image(&mut self, x: u16, y: u16, image: Far) {
        let sides = usize::from(self.far_word(image)) * usize::from(self.far_word(image.at(2)));
        let Some(bytes) = self.span(image).map(|bytes| {
            let most = bytes.len().min(4 + sides);
            bytes[..most].to_vec()
        }) else {
            return;
        };
        let Target { pixels, width, .. } = self.target;
        if let Some(span) = self.span(pixels) {
            draw::image(span, width, x, y, &bytes);
        }
    }

    /// `1383h:0086h(x, y, image, from_x, from_y, width, height)`: copies
    /// a part of an image to the selected surface ([`draw::part`]). The
    /// image is taken out of its block first, as far as the part reaches.
    pub(super) fn target_part(
        &mut self,
        at: (u16, u16),
        image: Far,
        from: (u16, u16),
        size: (u16, u16),
    ) {
        let across = usize::from(self.far_word(image));
        let rows = match size.1 {
            0 => 0x1_0000,
            rows => usize::from(rows),
        };
        let reach = 4 + usize::from(from.0) + across * (usize::from(from.1) + rows);
        let Some(bytes) = self.span(image).map(|bytes| {
            let most = bytes.len().min(reach);
            bytes[..most].to_vec()
        }) else {
            return;
        };
        let Target { pixels, width, .. } = self.target;
        if let Some(span) = self.span(pixels) {
            draw::part(span, width, at, &bytes, from, size);
        }
    }

    /// `1383h:0224h(src_x, src_y, width, height, dst_x, dst_y)`: copies a
    /// rectangle of the selected surface to the screen ([`screen::copy`]).
    pub(super) fn target_to_screen(&mut self, from: (u16, u16), size: (u16, u16), to: (u16, u16)) {
        let Target { pixels, width, .. } = self.target;
        screen::copy(self, (pixels, width), from, size, to);
    }

    /// `1383h:00D6h(x, y, width, height, color)`: fills a rectangle of
    /// the selected surface ([`draw::fill`]).
    pub(super) fn target_fill(&mut self, at: (u16, u16), size: (u16, u16), color: u16) -> u16 {
        let Target { pixels, width, .. } = self.target;
        match self.span(pixels) {
            Some(span) => draw::fill(span, width, at, size, color),
            None => {
                let [color, _] = color.to_le_bytes();
                u16::from_le_bytes([color, color])
            }
        }
    }

    /// Hands the selected surface's pixels and its row length to `body`:
    /// how the routines of segment `1383h` that only draw are run.
    pub(super) fn on_target(&mut self, body: impl FnOnce(&mut [u8], u16)) {
        let Target { pixels, width, .. } = self.target;
        if let Some(span) = self.span(pixels) {
            body(span, width);
        }
    }

    /// `1383h:010Eh(x, y, width, height, pattern, count)`: frames one
    /// inside the other on the selected surface ([`draw::frame`]), in
    /// the eight colors at `pattern`.
    pub(super) fn target_frame(
        &mut self,
        at: (u16, u16),
        size: (u16, u16),
        pattern: Far,
        count: u16,
    ) {
        let mut colors = [0u8; 8];
        for (i, color) in (0u16..).zip(&mut colors) {
            *color = self.far_byte(pattern.at(i));
        }
        self.on_target(|pixels, pitch| draw::frame(pixels, pitch, at, size, colors, count));
    }

    /// `16BCh:0E5Fh(x, y, sprite)`: draws a sprite on the surface the
    /// record at `16BCh:00D4h` names, cut to the record's window
    /// ([`sprites::draw`]). The sprite is taken out of its block first,
    /// which may be the surface's own.
    pub(super) fn sprite(&mut self, x: u16, y: u16, sprite: Far) -> u16 {
        let record = start::SPRITE_AT;
        let window = sprites::Window {
            left: self.far_word(record),
            top: self.far_word(record.at(2)),
            right: self.far_word(record.at(4)),
            bottom: self.far_word(record.at(6)),
            pitch: self.far_word(record.at(8)),
        };
        let surface = Far {
            off: self.far_word(record.at(0xC)),
            seg: self.far_word(record.at(0xE)),
        };
        let size = usize::from(self.far_word(sprite)) * usize::from(self.far_word(sprite.at(2)));
        let coded = self.far_byte(sprite.at(4)) == 1;
        let Some(source) = self.span(sprite) else {
            return 1;
        };
        // A coded sprite says nowhere how long it is.
        let length = if coded {
            source.len()
        } else {
            (8 + size).min(source.len())
        };
        let source = source[..length].to_vec();
        match self.span(surface) {
            Some(pixels) => sprites::draw(window, pixels, x, y, &source),
            None => 1,
        }
    }

    /// `1458h:226Eh(src, dst)`: copies the pixels of the marked tiles
    /// from one surface to another ([`tiles::Map::copy`]). Two surfaces
    /// in one block are copied in place, word by word as the original
    /// moves them.
    ///
    /// [`tiles::Map::copy`]: super::tiles::Map::copy
    pub(super) fn tiles_copied(&mut self, src: Far, dst: Far) {
        let linear = |at: Far| (usize::from(at.seg) << 4) + usize::from(at.off);
        let (from, to) = (linear(src), linear(dst));
        let low = if from <= to { src } else { dst };
        let apart = from.abs_diff(to);
        let tiles = std::mem::replace(&mut self.tiles, super::tiles::Map::new());
        if let Some(both) = self.span(low)
            && apart < both.len()
        {
            tiles.copy_within(both, from - from.min(to), to - from.min(to));
        } else if let Some(source) = self.span(src).map(|s| s.to_vec())
            && let Some(target) = self.span(dst)
        {
            tiles.copy(&source, target);
        }
        self.tiles = tiles;
    }

    /// The bytes from a far pointer on: to the end of what they lie in,
    /// and no further than the pointer's segment reaches. The screen
    /// lies at `A000h:0000h`.
    pub(super) fn span(&mut self, at: Far) -> Option<&mut [u8]> {
        let address = (usize::from(at.seg) << 4) + usize::from(at.off);
        let reach = 0x1_0000 - usize::from(at.off);
        let base = usize::from(self.dgroup) << 4;
        let piece = self
            .machine
            .iter()
            .position(|(base, bytes)| (*base..*base + bytes.len()).contains(&address));
        let all = if let Some(i) = address.checked_sub(SCREEN_AT)
            && i < self.screen.pixels.len()
        {
            &mut self.screen.pixels[i..]
        } else if let Some(i) = address.checked_sub(base)
            && i < self.low.len()
        {
            &mut self.low[i..]
        } else if let Some(i) = piece {
            let (base, bytes) = &mut self.machine[i];
            &mut bytes[address - *base..]
        } else if (super::BIOS_END..self.loaded.len()).contains(&address) {
            &mut self.loaded[address..]
        } else if self.heap.span(at).is_some() {
            self.heap.span(at)?
        } else {
            *self.stray.entry((at.seg, at.off)).or_default() += 1;
            return None;
        };
        let reach = reach.min(all.len());
        Some(&mut all[..reach])
    }
}

/// The linear address of the screen's first pixel.
pub(super) const SCREEN_AT: usize = 0xA_0000;

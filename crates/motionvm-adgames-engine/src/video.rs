//! 320×200 column-major framebuffer. Original back buffer `0x591D0`, pitch 200.
//!
//! `offset(x, y) = x * 200 + y`. Sprite blit skips palette index 0 (`0x4015B`).

use crate::data::font::RuntimeFont;
use motionvm_adgames_formats::bitmap::ImageRef;
use motionvm_adgames_formats::font::Font;

/// Published column-major pixels paired with the six-bit RGB VGA DAC.
#[derive(Clone, Copy, Debug)]
pub struct DisplayedFrame<'a> {
    /// Palette indices at offset `x * HEIGHT + y`.
    pub pixels: &'a [u8; PIXELS],
    /// RGB triples in the inclusive range 0 through 63, without a second fade.
    pub palette: &'a [u8; 768],
}

impl DisplayedFrame<'_> {
    /// Copies the picture into `rows` a row at a time, at offset
    /// `y * WIDTH + x`, the order a window and an image file want it in.
    /// Pixels past the end of `rows` are left out.
    pub fn copy_rows(&self, rows: &mut [u8]) {
        let (columns, _) = self.pixels.as_chunks::<HEIGHT>();
        for (x, column) in columns.iter().enumerate() {
            for (y, &index) in column.iter().enumerate() {
                if let Some(pixel) = rows.get_mut(y * WIDTH + x) {
                    *pixel = index;
                }
            }
        }
    }
}

/// Logical display width in pixels.
pub const WIDTH: usize = 320;
/// Logical display height in pixels.
pub const HEIGHT: usize = 200;
/// Number of indexed pixels in one complete display.
pub(crate) const PIXELS: usize = WIDTH * HEIGHT;

/// Column-major indexed image with the 200-byte column pitch.
#[derive(Clone, Debug)]
pub(crate) struct Framebuffer {
    /// Palette indices stored at offset `x * HEIGHT + y`.
    pub pixels: [u8; PIXELS],
}

impl Framebuffer {
    pub(crate) fn new() -> Self {
        Self {
            pixels: [0; PIXELS],
        }
    }

    #[inline]
    pub(crate) fn ofs(x: i32, y: i32) -> Option<usize> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        if x >= WIDTH || y >= HEIGHT {
            return None;
        }
        Some(x * HEIGHT + y)
    }

    pub(crate) fn clear(&mut self, color: u8) {
        self.pixels.fill(color);
    }

    pub(crate) fn put(&mut self, x: i32, y: i32, color: u8) {
        if let Some(i) = Self::ofs(x, y) {
            self.pixels[i] = color;
        }
    }

    /// Copy a 320×200 column-major plate (`0x11DD0` background memcpy).
    pub(crate) fn blit_fullscreen(&mut self, img: ImageRef<'_>) {
        let n = (usize::from(img.header.width)).min(WIDTH)
            * (usize::from(img.header.height)).min(HEIGHT);
        let n = n.min(img.pixels.len()).min(PIXELS);
        self.pixels[..n].copy_from_slice(&img.pixels[..n]);
    }

    /// Sprite blit: dest `(dx, dy)`, color 0 skipped, column-major source.
    pub(crate) fn blit_sprite(&mut self, img: ImageRef<'_>, dx: i32, dy: i32) {
        for x in 0..img.header.width {
            for y in 0..img.header.height {
                let c = img.pixel(x, y);
                if c == 0 {
                    continue;
                }
                self.put(dx + i32::from(x), dy + i32::from(y), c);
            }
        }
    }

    /// `0x407EC`: one glyph with the two-tone 8-neighbor outline — four
    /// diagonal passes in `diagonal_outline`, four cardinal passes in
    /// `cardinal_outline`, then the main glyph at exactly (x, y). A negative p
    /// disables that ring. The original has no clipping; `put` clips at the
    /// screen edge.
    #[expect(
        clippy::too_many_arguments,
        reason = "Matches the separate position, color, and two outline controls of glyph renderer 0x407EC."
    )]
    pub(crate) fn put_glyph(
        &mut self,
        font: &Font,
        x: i32,
        y: i32,
        ch: u8,
        col: u8,
        cardinal_outline: i32,
        diagonal_outline: i32,
    ) {
        if diagonal_outline >= 0 {
            for (dx, dy) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                self.stamp(
                    font,
                    x + dx,
                    y + dy,
                    ch,
                    crate::num::low_byte(diagonal_outline),
                );
            }
        }
        if cardinal_outline >= 0 {
            for (dx, dy) in [(0, -1), (0, 1), (1, 0), (-1, 0)] {
                self.stamp(
                    font,
                    x + dx,
                    y + dy,
                    ch,
                    crate::num::low_byte(cardinal_outline),
                );
            }
        }
        self.stamp(font, x, y, ch, col);
    }

    /// `0x40580`: 1-bpp column blit, set bits only (transparent zeros),
    /// `run_width` columns (the trailing blank file column is dropped).
    fn stamp(&mut self, font: &Font, x: i32, y: i32, ch: u8, color: u8) {
        let width = font.run_columns(ch);
        for gx in 0..width {
            for gy in 0..font.height {
                if font.glyph_pixel(ch, gx, gy) {
                    self.put(x + i32::from(gx), y + i32::from(gy), color);
                }
            }
        }
    }

    /// `0x40A90`: word-wrapping paragraph renderer, instruction for instruction.
    /// `line_px` is an absolute pen-x seeded with `x0`; a break happens
    /// when `line_px + word_px > wrap` (wrap = absolute right margin),
    /// checked BEFORE the word is appended. The separator space is
    /// appended to the line and counts into the centering width. Line
    /// advance = font height + 1. Centered pen = `x0 + (wrap − line_px)/2`
    /// with truncation toward zero. An overlong word emits a blank line
    /// (y still advances). `\r`/`\n` are hard breaks (`\r\n` = two).
    #[expect(
        clippy::too_many_arguments,
        reason = "Preserves the independent layout and outline parameters of paragraph renderer 0x40A90."
    )]
    pub(crate) fn draw_wrapped(
        &mut self,
        font: &Font,
        x0: i32,
        y0: i32,
        text: &str,
        col: u8,
        cardinal_outline: i32,
        diagonal_outline: i32,
        wrap: i32,
        centered: bool,
    ) {
        let bytes: Vec<u8> = text.chars().map(to_cp437).collect();
        let mut y = y0;
        let mut line: Vec<u8> = Vec::new();
        let mut line_px = x0;
        let mut word: Vec<u8> = Vec::new();
        let mut word_px = 0i32;
        let advance = i32::from(font.height) + 1;
        let mut i = 0usize;
        loop {
            let c = bytes.get(i).copied().unwrap_or(0);
            if c != b' ' && c != b'\r' && c != b'\n' && c != 0 {
                word.push(c);
                word_px += font.run_width(c);
                i += 1;
                continue;
            }
            // A. wrap test, before the word is appended.
            if line_px + word_px > wrap {
                self.emit_line(
                    font,
                    &line,
                    x0,
                    y,
                    line_px,
                    col,
                    cardinal_outline,
                    diagonal_outline,
                    wrap,
                    centered,
                );
                y += advance;
                line.clear();
                line_px = x0;
            }
            // B. commit the word (plus the separating space).
            line.extend_from_slice(&word);
            line_px += word_px;
            if c == b' ' {
                line.push(b' ');
                line_px += font.run_width(b' ');
            }
            word.clear();
            word_px = 0;
            // C. hard break.
            if c == b'\r' || c == b'\n' {
                self.emit_line(
                    font,
                    &line,
                    x0,
                    y,
                    line_px,
                    col,
                    cardinal_outline,
                    diagonal_outline,
                    wrap,
                    centered,
                );
                y += advance;
                line.clear();
                line_px = x0;
            }
            // D. end.
            if c == 0 {
                self.emit_line(
                    font,
                    &line,
                    x0,
                    y,
                    line_px,
                    col,
                    cardinal_outline,
                    diagonal_outline,
                    wrap,
                    centered,
                );
                return;
            }
            i += 1;
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Carries the paragraph renderer 0x40A90 line state without merging pen width, margins, or outline controls."
    )]
    fn emit_line(
        &mut self,
        font: &Font,
        line: &[u8],
        x0: i32,
        y: i32,
        line_px: i32,
        col: u8,
        cardinal_outline: i32,
        diagonal_outline: i32,
        wrap: i32,
        centered: bool,
    ) {
        let mut pen = if centered {
            x0 + (wrap - line_px) / 2
        } else {
            x0
        };
        for &ch in line {
            self.put_glyph(font, pen, y, ch, col, cardinal_outline, diagonal_outline);
            pen += font.run_width(ch);
        }
    }
}

/// EXE strings are CP437; Rust `&str` is Unicode.
pub(crate) fn to_cp437(ch: char) -> u8 {
    motionvm_adgames_formats::text::encode_char(ch)
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

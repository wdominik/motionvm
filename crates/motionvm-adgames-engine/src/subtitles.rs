//! The four subtitle channels the program draws its lines through, and the
//! writes into their text buffers.

/// Four subtitle channels at `[0x69978]` (stride `0x128`), their font slots,
/// and the caller tick used by countdown routine `0x41070`. Font filename
/// headers retain the save representation from `0x13748`.
pub(crate) struct Subtitles {
    pub(crate) channels: [SubtitleChannel; 4],
    /// Four font slots, including their saved filename headers.
    pub(crate) fonts: [crate::data::font::FontSlot; 4],
    pub(super) channel_ticks: u32,
}

/// `[0x69978]`: `PlayLine`/intro narration and modal-page text channel.
pub(crate) const NARRATION: usize = 0;
/// `[0x69AA0]`: dialogue, opening-form, and intro credits text channel.
pub(crate) const DIALOGUE: usize = 1;
/// `[0x69BC8]`: status messages and positioned intro text channel.
pub(crate) const STATUS: usize = 2;

/// Subtitle channel, 4 × stride `0x128` at `0x69978`. Field offsets after the
/// 0x100-byte text buffer; setters `0x40F70`/`0x40F10`/`0x40F40`/`0x40EF0`/
/// `0x40FBC`/`0x40E7C`, renderer `0x41004`, per-tick countdown `0x41070`.
#[derive(Debug, Clone)]
pub(crate) struct SubtitleChannel {
    /// `+0x000` C-string buffer.
    pub(crate) text: String,
    /// Bytes after the first NUL survive subsequent shorter writes.
    pub(crate) raw_text: [u8; 256],
    /// `+0x100` glyph color (`0x40F70` edx).
    pub(crate) color: u32,
    /// `+0x104`: cardinal-direction outline color in glyph renderer `0x407EC`.
    pub(crate) cardinal_outline: i32,
    /// `+0x108`: diagonal outline color (`0x407EC`; negative values skip).
    pub(crate) diagonal_outline: i32,
    /// `+0x10C`, selected by `0x40F10`; default slot is zero.
    pub(crate) font_slot: u32,
    /// `+0x110` countdown seed; `0x40E7C` arms `+0x114 = +0x110`.
    pub(crate) seed: u32,
    /// `+0x114` remaining ticks; renderer skips the channel at 0.
    pub(crate) countdown: u32,
    /// `+0x118` x base (`0x40EF0` edx).
    pub(crate) x: i32,
    /// `+0x11C` y (`0x40EF0` ebx).
    pub(crate) y: i32,
    /// `+0x120` wrap width (`0x40EF0` ecx).
    pub(crate) wrap: i32,
    /// `+0x124` centered/style flag (`0x40FBC`).
    pub(crate) centered: i32,
}

impl Default for SubtitleChannel {
    fn default() -> Self {
        Self {
            text: String::new(),
            raw_text: [0; 256],
            color: 0,
            cardinal_outline: 0,
            diagonal_outline: 0,
            font_slot: 0,
            seed: 0,
            countdown: 0,
            x: 0,
            y: 0,
            wrap: 0,
            centered: 0,
        }
    }
}

impl SubtitleChannel {
    /// `0x40EB6..0x40EE4`: arm the seed and copy through the first NUL.
    pub(crate) fn set_text(&mut self, text: &str) {
        let text = text.split('\0').next().unwrap_or_default();
        self.text = text.to_owned();
        self.countdown = self.seed;
        for (destination, source) in self.raw_text.iter_mut().zip(
            text.chars()
                .map(crate::video::to_cp437)
                .chain(std::iter::once(0)),
        ) {
            *destination = source;
        }
    }
}

impl Subtitles {
    pub(super) fn new(
        channels: [SubtitleChannel; 4],
        fonts: [crate::data::font::FontSlot; 4],
    ) -> Self {
        Self {
            channels,
            fonts,
            channel_ticks: 0,
        }
    }

    /// `0x40E7C(ch, text)`: copy the text and arm the countdown from the seed.
    pub(super) fn channel_text(&mut self, ch: usize, text: &str) {
        if let Some(c) = self.channels.get_mut(ch) {
            c.set_text(text);
        }
    }

    /// Status line (s/d/t handlers): channel 2 — seed 0x48, y 0xAA, wrap 0x13F,
    /// centered, color 0xE0, params (0x99, 0x80).
    pub(super) fn status_line(&mut self, text: &str) {
        let c = &mut self.channels[STATUS];
        c.centered = 1;
        c.x = 0;
        c.y = 0xAA;
        c.wrap = 0x13F;
        c.seed = 0x48;
        c.color = 0xE0;
        c.cardinal_outline = 0x99;
        c.diagonal_outline = 0x80;
        self.channel_text(STATUS, text);
    }

    /// `0x1294C(text)`: wait line on channel 0 — colors (0xE0, 0x99, 0x80),
    /// seed 0x55, box (10, 0xB9, 0x12B) via register carry-over, centered.
    pub(super) fn wait_line(&mut self, text: &str) {
        let c = &mut self.channels[NARRATION];
        c.color = 0xE0;
        c.cardinal_outline = 0x99;
        c.diagonal_outline = 0x80;
        c.seed = 0x55;
        c.x = 10;
        c.y = 0xB9;
        c.wrap = 0x12B;
        c.centered = 1;
        self.channel_text(NARRATION, text);
    }

    /// Easter-egg text: channel 1, color 0xA3, params (0x4D, 0x4D), seed 0x64.
    pub(crate) fn intro_egg_text(&mut self, text: &str, x: i32, y: i32, wrap: i32) {
        let c = &mut self.channels[DIALOGUE];
        c.color = 0xA3;
        c.cardinal_outline = 0x4D;
        c.diagonal_outline = 0x4D;
        c.x = x;
        c.y = y;
        c.wrap = wrap;
        c.seed = 0x64;
        c.centered = 1;
        self.channel_text(DIALOGUE, text);
    }

    /// `0x3C388(color, text, seed)`: intro dialogue subtitle on channel 0
    /// with the `PlayLine` box (x 10, y 0x19, wrap 0x12B, centered).
    pub(crate) fn intro_subtitle(&mut self, text: &str, color: u8, seed: u32) {
        let c = &mut self.channels[NARRATION];
        c.color = u32::from(color);
        c.cardinal_outline = 0x99;
        c.diagonal_outline = 0x80;
        c.seed = seed;
        c.x = 10;
        c.y = 0x19;
        c.wrap = 0x12B;
        c.centered = 1;
        self.channel_text(NARRATION, text);
    }

    /// `0x3C2E0(voc, color, text, seed)`: credits line on channel 1 at
    /// (x 0xA0, y 0x64, wrap 0x13F), centered; the VOC is played by the
    /// caller through the sample path.
    pub(crate) fn credit_line(&mut self, text: &str, color: u8, seed: u32) {
        let c = &mut self.channels[DIALOGUE];
        c.color = u32::from(color);
        c.cardinal_outline = 0x99;
        c.diagonal_outline = 0x80;
        c.seed = seed;
        c.x = 0xA0;
        c.y = 0x64;
        c.wrap = 0x13F;
        c.centered = 1;
        self.channel_text(DIALOGUE, text);
    }

    /// `0x3C3E0(color, x, y, text, seed)`: channel-2 text, wrap 0x13F.
    pub(crate) fn intro_status_line(&mut self, text: &str, color: u8, x: i32, y: i32, seed: u32) {
        let c = &mut self.channels[STATUS];
        c.color = u32::from(color);
        c.cardinal_outline = 0x99;
        c.diagonal_outline = 0x80;
        c.x = x;
        c.y = y;
        c.wrap = 0x13F;
        c.seed = seed;
        c.centered = 1;
        self.channel_text(STATUS, text);
    }

    /// `0x40E7C(ch, "")` — clear one channel.
    pub(crate) fn channel_clear(&mut self, ch: usize) {
        if let Some(c) = self.channels.get_mut(ch) {
            c.set_text("");
        }
    }
}

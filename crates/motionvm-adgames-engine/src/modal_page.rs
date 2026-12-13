//! Informational pages, `0x17164..0x174B3`.
//!
//! Text is decoded from the original executable. The game loop owns the modal
//! presentation/input loop and its saved caller return point; no room frames
//! run while a page is open.

use crate::dialogue;
use crate::subtitles::SubtitleChannel;
use crate::{Error, Result};
use motionvm_adgames_formats::le::LeImage;

pub(crate) struct Page {
    pub(crate) index: u32,
    pub(crate) deadline: Option<u32>,
    pub(crate) active: bool,
    pub(crate) saved_object: i32,
    pub(crate) saved_drawn: i16,
    text: String,
    x: i32,
    y: i32,
    wrap: i32,
}

impl Page {
    pub(crate) fn load(exe: &LeImage, index: u32, ticks: u32) -> Result<Self> {
        // Seven switch leaves at `0x172AA..0x1737F`. These are the program's
        // constants; the strings themselves remain original resource data.
        let (text_va, x, y, wrap) = match index {
            0 => (0x999FC, 0x60, 0x38, 0x118),
            1 => (0x99AFC, 0x4C, 0x25, 0x104),
            2 => (0x99BF4, 0x4C, 0x2B, 0x104),
            3 => (0x99CE4, 0x4C, 0x28, 0x104),
            4 => (0x99DE0, 0x4C, 0x35, 0x104),
            5 => (0x99E84, 0x4C, 0x35, 0x104),
            6 => (0x99F1C, 0x4C, 0x35, 0x104),
            _ => return Err(Error::format("modal page must be in 0..=6")),
        };
        exe.va_slice(text_va, 1)?;
        Ok(Self {
            index,
            deadline: match index {
                3 => Some(ticks.wrapping_add(0xF0)),
                5 => Some(ticks.wrapping_add(0x8C)),
                _ => None,
            },
            active: true,
            saved_object: 0,
            saved_drawn: 0,
            text: dialogue::read_cstr(exe, text_va),
            x,
            y,
            wrap,
        })
    }

    /// `0x1726E..0x1737F` refreshes the channel on every modal iteration.
    pub(crate) fn refresh(&self, channel: &mut SubtitleChannel) {
        channel.seed = 0x48;
        channel.centered = 1;
        channel.color = 0xE0;
        channel.cardinal_outline = 0x80;
        channel.diagonal_outline = 0x80;
        channel.x = self.x;
        channel.y = self.y;
        channel.wrap = self.wrap;
        channel.set_text(&self.text);
    }
}

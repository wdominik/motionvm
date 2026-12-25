//! A message to the player over the running game.
//!
//! The original prints a message and ends where its saved game cannot be
//! written or does not hold; here the game goes on, or a new one begins,
//! and the message stands in the panel's line of text until a key or a
//! button is pressed.

use std::path::Path;

use motionvm_parsec_formats::{Font, Rib, detect, find_ci, to_cp437};
use motionvm_render::Framebuffer;

/// The rows of the panel's line of text (`0x046C0`): the first, and how
/// many there are.
const LINE: (i32, i32) = (0x80, 0xE);
/// The ink the panel draws it in (`0x046D8`).
const INK: u8 = 0xFE;

/// What a message is set in.
pub(crate) struct Notices {
    /// The program's font, the second resource of `CMBMOU.DAT`
    /// (`0x0E9C`–`0x0F67`). Without it no message is shown.
    font: Option<Font>,
}

impl Notices {
    /// Reads the font of the install at `dir`.
    pub(crate) fn read(dir: &Path) -> Self {
        let font = find_ci(&detect::resource_dir(dir), "CMBMOU.DAT")
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| Font::parse(Rib::parse(&bytes).ok()?.get(1)?).ok());
        Notices { font }
    }

    /// Sets `text` over the line of text of `screen`, centered.
    pub(crate) fn show(&self, screen: &mut Framebuffer, text: &str) {
        let Some(font) = &self.font else { return };
        for y in LINE.0..LINE.0 + LINE.1 {
            for x in 0..320 {
                screen.set(x, y, 0);
            }
        }
        let text = to_cp437(text.trim());
        let width = i32::from(font.measure(&text));
        crate::draw::text::line(screen, font, &text, (320 - width) / 2, LINE.0, INK);
    }
}

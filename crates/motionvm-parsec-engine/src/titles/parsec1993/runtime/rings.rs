//! The picture taken off the screen in rings: `0795h:0212h`.
//!
//! `0795h:0212h(mask)` (`0x07B62`–`0x07CEE`) turns the surface's first
//! `80h` rows into a picture of 16 shades in blocks of four by four
//! pixels, and brings it to the screen ring by ring from the middle
//! while the shades darken to half.
//!
//! The shades are a ramp of 16 colors, 0, 4, … 60 in each of the three
//! parts whose bit `mask` has, all three for a mask of 0; they go to the
//! colors from `C0h` on (`00B2h:098Bh`). The surface's rows are made an
//! image where they lie, the two words ahead of them its width and its
//! height (`0x07B7E`); `0A1Fh:013Fh` replaces every pixel by its color's
//! brightness on the ramp, and `0A1Fh:019Eh` makes the blocks. Then the
//! screen is selected and `20h` steps follow, each a ring five pixels
//! wide at its sides and two at its top and its bottom, around the one
//! before: the first ten by four pixels at 155, 62. A step scales the
//! ramp by 252, 248, … 128 256ths (`0085h:002Bh`), waits for the screen's
//! next retrace (`1383h:019Ah`), sets the colors, copies the ring's four
//! sides from the image (`0x07AD3`, four times `1383h:0086h`) and lasts
//! until the timer has counted three hundredths of a second into
//! `[2E4Eh]`, which the step zeroes first (`0x07CB0`–`0x07CBA`, calling
//! `11DBh:1949h`). Last the surface's descriptor is made what it was, 320
//! by 200 with its pixels behind it, and selected.
//!
//! Nothing else of the program runs while the routine waits. Here it is
//! taken apart at its waits: [`begin`] is what comes before the first of
//! them, and every [`Rings::turn`] goes on from where the one before left
//! off, as far as the next wait that is not over.

use super::room::global;
use super::wipe::Waits;
use super::{Engine, helpers, screen};
use crate::titles::parsec1993::Far;

/// `[2E7Ch]`: the far pointer to the surface's descriptor.
const SURFACE: u16 = 0x2E7C;
/// `DS:2B40h`: the colors as they were last set, three bytes each.
const COLORS: u16 = 0x2B40;
/// `[2E4Eh]`: a word the timer counts the hundredths of a second into.
const HUNDREDTHS: u16 = 0x2E4E;
/// The first of the 16 colors the ramp takes.
const FIRST: u16 = 0xC0;

/// The rings between two of their turns: what the routine keeps in its
/// frame and its registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rings {
    /// BP−0Ah: the surface's rows as an image.
    image: Far,
    /// BP−3Ah: the ramp.
    ramp: [u8; 0x30],
    /// DI: the next ring's left edge.
    x: u16,
    /// BP−2: its top.
    y: u16,
    /// BP−4: its width.
    width: u16,
    /// BP−6: its height.
    height: u16,
    /// SI: the 256ths the ramp is scaled by.
    factor: u16,
    /// Whether the step's ring is drawn and its time is waited for.
    drawn: bool,
}

/// `0x07B68`–`0x07C4F`: the routine as far as its first wait, the retrace
/// ahead of the first ring. The first step's time begins.
pub(crate) fn begin(api: &mut dyn Engine, mask: u16) -> Rings {
    let descriptor = global(api, SURFACE);
    let image = descriptor.at(4);
    api.set_far_word(image, 0x140);
    api.set_far_word(image.at(2), 0x80);
    let mask = if mask == 0 { 7 } else { mask };
    let mut ramp = [0u8; 0x30];
    for (shade, color) in (0u8..).step_by(4).zip(ramp.as_chunks_mut::<3>().0) {
        for (bit, part) in color.iter_mut().enumerate() {
            if mask & (1 << bit) != 0 {
                *part = shade;
            }
        }
    }
    let colors = api.frame_ptr(0x3A);
    store(api, colors, &ramp);
    api.pal_set(colors, FIRST, 0x10); // 0x07BF1
    let shown = api.ds(COLORS);
    screen::flatten(api, shown, FIRST, image, image); // 0x07C0C
    screen::mosaic(api, image, image, 4, 4); // 0x07C24
    api.surface_select(Far::NULL); // 0x07C45
    api.set_word(HUNDREDTHS, 0); // 0x07C4F
    Rings {
        image,
        ramp,
        x: 0x9B,
        y: 0x3E,
        width: 0xA,
        height: 4,
        factor: 0xFC,
        drawn: false,
    }
}

/// Bytes stored from a far pointer on.
fn store(api: &mut dyn Engine, mut at: Far, bytes: &[u8]) {
    for &byte in bytes {
        api.set_far_byte(at, byte);
        at = at.at(1);
    }
}

/// `0x07AD3(image, x, y, width, height, side, edge)`: the four sides of a
/// rectangle of an image copied to the selected surface where they lie in
/// the image: the top and the bottom `edge` rows high, the left and the
/// right `side` pixels wide.
fn ring(api: &mut dyn Engine, image: Far, at: (u16, u16), size: (u16, u16), thick: (u16, u16)) {
    let ((x, y), (width, height), (side, edge)) = (at, size, thick);
    api.image_part((x, y), image, (x, y), (width, edge)); // 0x07AEE
    api.image_part((x, y), image, (x, y), (side, height)); // 0x07B06
    let bottom = y.wrapping_add(height).wrapping_sub(edge);
    api.image_part((x, bottom), image, (x, bottom), (width, edge)); // 0x07B2E
    let right = x.wrapping_add(width).wrapping_sub(side);
    api.image_part((right, y), image, (right, y), (side, height)); // 0x07B56
}

impl Rings {
    /// Goes on as far as the next wait that is not over, and says which it
    /// is; `None` once the last step is over and the surface's descriptor
    /// is made what it was (`0x07CC0`–`0x07CE3`). The retrace it waited
    /// for comes off `retraces`, the ones that have come since the turn
    /// before.
    pub(crate) fn turn(&mut self, api: &mut dyn Engine, retraces: &mut u8) -> Option<Waits> {
        loop {
            if self.drawn {
                if api.word(HUNDREDTHS) < 3 {
                    return Some(Waits::Hundredths); // 0x07CB5
                }
                if self.x.cast_signed() < 0 {
                    let descriptor = global(api, SURFACE);
                    api.set_far_word(descriptor, 0x140);
                    api.set_far_word(descriptor.at(2), 0xC8);
                    api.set_far_word(descriptor.at(6), descriptor.seg);
                    api.set_far_word(descriptor.at(4), descriptor.off.wrapping_add(8));
                    api.surface_select(descriptor); // 0x07CE3
                    return None;
                }
                api.set_word(HUNDREDTHS, 0); // 0x07C4F
                self.drawn = false;
            } else {
                let Some(left) = retraces.checked_sub(1) else {
                    return Some(Waits::Retrace); // 0x07C6A
                };
                *retraces = left;
                let (colors, scaled) = (api.frame_ptr(0x3A), api.frame_ptr(0x6A));
                store(api, colors, &self.ramp);
                helpers::palette_scale(api, colors, scaled, 0x10, self.factor); // 0x07C62
                api.pal_set(scaled, FIRST, 0x10); // 0x07C79
                ring(
                    api,
                    self.image,
                    (self.x, self.y),
                    (self.width, self.height),
                    (5, 2),
                ); // 0x07C96
                self.x = self.x.wrapping_sub(5);
                self.y = self.y.wrapping_sub(2);
                self.width = self.width.wrapping_add(0xA);
                self.height = self.height.wrapping_add(4);
                self.factor = self.factor.wrapping_sub(4);
                self.drawn = true;
            }
        }
    }
}

//! The palette: routines of segment `00B2h` and the DAC behind them.

use super::{Adventure, helpers};
use crate::titles::parsec1993::{Api, Far};

/// `DS:2B40h`: the program's copy of the palette, three bytes a color.
const COPY: u16 = 0x2B40;

impl Adventure {
    /// `0085h:0008h(rgb, start, count)` (`0x0858`–`0x087A`): for a count
    /// that is not zero, the low byte of `start` to port `3C8h` and then
    /// three bytes a color to port `3C9h`, the count of bytes a word.
    ///
    /// The DAC keeps six bits of a byte and goes round after its last
    /// color.
    fn dac_write(&mut self, rgb: Far, start: u16, count: u16) {
        let bytes = count.wrapping_mul(3);
        let [first, _] = start.to_le_bytes();
        let mut at = usize::from(first) * 3;
        for i in 0..bytes {
            let value = self.far_byte(rgb.at(i));
            self.palette.raw[at] = value & 0x3F;
            at = (at + 1) % self.palette.raw.len();
        }
    }

    /// `00B2h:098Bh(rgb, start, count)` (`0x014AB`–`0x014E7`): hands the
    /// colors to the DAC and copies them, three bytes each, to the
    /// program's own table from color `start` on.
    pub(super) fn colors_set(&mut self, rgb: Far, start: u16, count: u16) {
        self.dac_write(rgb, start, count); // 0x014BE
        let to = self.ds(start.wrapping_mul(3).wrapping_add(COPY));
        helpers::movmem(self, rgb, to, count.wrapping_mul(3)); // 0x014DC
    }

    /// `00B2h:09C8h(block)` (`0x014E8`–`0x01522`): a block of colors: a
    /// byte that is the first color, a byte that counts them, zero for
    /// 256, and then their bytes, which go to `00B2h:098Bh`.
    pub(super) fn colors_block(&mut self, block: Far) {
        let start = u16::from(self.far_byte(block));
        let count = match self.far_byte(block.at(1)) {
            0 => 0x100,
            n => u16::from(n),
        };
        self.colors_set(block.at(2), start, count); // 0x0151B
    }
}

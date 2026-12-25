//! The library's start, `00B2h:000Ah` (`0x0B2A`–`0x11B6`): what the main
//! routine's first call leaves.
//!
//! The original checks the machine, sets the screen's mode, reads its
//! settings, starts the sound and the timer, loads the file of the
//! pointer's cels, the font and two blocks of colors, and starts the
//! pointer. The parts are taken here in its order.
//!
//! The original learns which sound card there is from a file the setup
//! program that ships with the game writes, and without it stops. That file
//! is not looked at here: the music plays on an Ad Lib and the digital sound
//! on a `SoundBlaster`, always.

use super::{Adventure, helpers, input, mouse, paths, timer};
use crate::titles::parsec1993::{Api, Far};

/// `[00B0h]`: the screen's mode before the program set its own
/// (`0x0BA3`–`0x0BA8`), which the program's end goes back to.
const MODE_BEFORE: u16 = 0xB0;
/// `[2E7Ch]`:`[2E7Eh]`: the far pointer to the surface the pictures are
/// built in, a header of eight bytes and 320 by 200 pixels behind it
/// (`0x0BBC`–`0x0BE0`).
pub(super) const SURFACE: u16 = 0x2E7C;
/// What the surface's block is asked for with (`0x0BB0`–`0x0BB6`).
const SURFACE_BYTES: u32 = 0xFFDC;
/// `DS:121Ch` and `DS:1230h`: the names of the sound drivers' file and the
/// pointer's file.
const DRIVERS_NAME: u16 = 0x121C;
const POINTER_NAME: u16 = 0x1230;
/// `[009Eh]`, `[00A0h]`, `[00A2h]`, `[00A4h]`: music running, the other
/// driver running, samples running and their rate's word.
const MUSIC: u16 = 0x9E;
const SOUND: u16 = 0xA0;
const SAMPLES: u16 = 0xA2;
const SAMPLE_WORD: u16 = 0xA4;
/// The cells the pointer's file is kept through: the table of cels from
/// its fourth entry on, the two blocks of colors and the colors behind
/// each block's two bytes (`0x0E9C`–`0x0EE7`).
const CELS: u16 = 0x2B22;
const COLORS_A: u16 = 0x2B34;
const COLORS_B: u16 = 0x2B30;
const COLORS_A_DATA: u16 = 0x2B2C;
const COLORS_B_DATA: u16 = 0x2B28;
/// `[2B3Ch]` and `[2B38h]`: the far pointers to the sprite routines'
/// record and to the font's (`0x0EEB`–`0x0F00`).
const SPRITE_RECORD: u16 = 0x2B3C;
const FONT_RECORD: u16 = 0x2B38;
/// `[2B20h]`: the bytes of the largest pointer cel (`0x1020`–`0x106E`).
const LARGEST: u16 = 0x2B20;
/// `[024Ch]` and `[0250h]`: the two blocks the screen under the pointer
/// is kept in (`0x1050`–`0x1064`).
const KEPT: u16 = 0x24C;
/// `DS:2E40h`: the record the timer counts into, twelve words.
const TIMED: u16 = 0x2E40;
/// `[01A6h]`: how many hundredths lie between two calls of the pointer's
/// routine by the timer.
const POINTER_EVERY: u16 = 0x1A6;
/// `[2B26h]`: 1 once the start is through (`0x11A2`).
const STARTED: u16 = 0x2B26;
/// `DS:00BAh`: the twelve keys that stand in for the mouse (`0x11A8`).
const KEYS: u16 = 0xBA;
/// The pointer's shapes, `20h` bytes each: the table of cels at `+0`, the
/// hot spot's two words at `+4`.
const SHAPES: u16 = 0xC6;
/// Where the sprite routines' record and the font's lie, in the
/// library's own segment (`16BCh:0E1Eh`, `16BCh:108Ch`).
pub(super) const SPRITE_AT: Far = Far {
    off: 0x00D4,
    seg: 0x16BC,
};
pub(super) const FONT_AT: Far = Far {
    off: 0x0F6A,
    seg: 0x16BC,
};

impl Adventure {
    /// A file loaded through a descriptor in the routine's frame: the
    /// path made from the name at `DS:name`, the block and its size as
    /// given, null to have one made. The far pointer the load left.
    pub(super) fn load_named(&mut self, name: u16, block: Far, size: u32) -> Far {
        let name = self.ds(name);
        self.load_from(name, block, size)
    }

    /// The same for a name anywhere.
    pub(crate) fn load_from(&mut self, name: Far, block: Far, size: u32) -> Far {
        let descriptor = self.frame_ptr(0x6E);
        let [a, b, c, d] = size.to_le_bytes();
        self.set_far_word(descriptor.at(0x55), u16::from_le_bytes([a, b]));
        self.set_far_word(descriptor.at(0x57), u16::from_le_bytes([c, d]));
        self.set_far_word(descriptor.at(0x59), block.off);
        self.set_far_word(descriptor.at(0x5B), block.seg);
        paths::make_path(self, name, descriptor, 0x50);
        self.load(descriptor);
        self.far_at(descriptor.at(0x59))
    }

    /// The far pointer stored at `at`.
    fn far_at(&mut self, at: Far) -> Far {
        Far {
            off: self.far_word(at),
            seg: self.far_word(at.at(2)),
        }
    }

    /// Stores a far pointer at `DS:addr`.
    fn keep_far(&mut self, addr: u16, p: Far) {
        self.set_word(addr, p.off);
        self.set_word(addr.wrapping_add(2), p.seg);
    }

    /// The library's start.
    pub(super) fn start(&mut self) {
        // 0x0BA3: the mode the machine was in, and mode 13h.
        self.set_word(MODE_BEFORE, self.build.mode_before);
        self.screen.pixels.fill(0);
        // 0x0BB0–0x0BE0: the surface.
        let surface = self.allocate_cleared(SURFACE_BYTES);
        self.keep_far(SURFACE, surface);
        self.set_far_word(surface, 320);
        self.set_far_word(surface.at(2), 200);
        self.set_far_word(surface.at(4), surface.off.wrapping_add(8));
        self.set_far_word(surface.at(6), surface.seg);
        self.framed(|me| {
            if me.stopped.is_some() {
                return;
            }
            // 0x0C41–0x0C7B: the drivers' file, read into the surface.
            me.load_named(DRIVERS_NAME, surface, SURFACE_BYTES);
            me.timer_start();
            me.sound_start();
            if me.stopped.is_some() {
                return;
            }
            me.pointer_file();
        });
        if self.stopped.is_some() {
            return;
        }
        self.pointer_shapes();
        // 0x1178: the timer's slot `[01A4h]` is handed the pointer's
        // routine for the time gone by, `102Ch:0D10h`, to be called every
        // `[01A6h]` hundredths (`11DBh:1402h`). The one slot kept here is
        // the pointer's, whatever its number.
        self.slot = Some(timer::Slot::every(self.word(POINTER_EVERY)));
        mouse::setup(self); // 0x118E
        mouse::hide(self);
        input::poll(self);
        // 0x119D: the screen is turned on (`int 10h`, `AX` = `1200h`).
        self.set_word(STARTED, 1); // 0x11A2
        let keys = self.ds(KEYS);
        input::keys_list(self, keys); // 0x11AC
    }

    /// `0x0CEC`–`0x0D23`: the timer. A cleared block of `7D0h` bytes is
    /// handed to the library as the stack its callbacks run on
    /// (`11DBh:11DAh`), the chip is set to a period of `952h` cycles
    /// (`11DBh:166Dh`), and the record at `DS:2E40h` is registered
    /// (`11DBh:170Fh`), which sets the count of hundredths to a tenth to
    /// 10 (`0x134EA`).
    ///
    /// The callbacks run in frames of the program's own stack here, so
    /// the block is only held; and an interrupt here is a tick's cycles,
    /// whatever period the chip is asked for.
    fn timer_start(&mut self) {
        self.allocate_cleared(0x7D0);
        self.timed = Some(self.ds(TIMED));
        self.timer.tenth = 10;
    }

    /// `0x0D26`–`0x0E43`: the sound's start.
    ///
    /// The original looks for the hardware first and clears `[00A0h]` where
    /// it finds it, as it does here. By its settings it then installs the
    /// music driver and sets `[009Eh]`, and installs the digital driver of
    /// the card and sets `[00A2h]`, and `[00A4h]` to `65h`. Both are done
    /// here whatever the machine was set up for. Without a card the original
    /// has a driver of notes instead, which sets `[00A0h]`; only a test asks
    /// for that.
    ///
    /// The drivers themselves are the host's ([`sound`]): the blocks the
    /// original loads them into are not asked for here, and no card is
    /// refused.
    ///
    /// [`sound`]: super::sound
    fn sound_start(&mut self) {
        #[cfg(test)]
        if self.silent {
            self.set_word(SOUND, 1); // 0x0E43
            return;
        }
        self.set_word(SOUND, 0);
        self.set_word(MUSIC, 1); // 0x0D69
        self.sound.install();
        self.set_word(SAMPLES, 1); // 0x0DFD
        self.set_word(SAMPLE_WORD, 0x65);
    }

    /// `0x0E49`–`0x0F88`: the pointer's file loaded and its table turned,
    /// the cells that name its parts, the two records of the sprite
    /// routines and the font, and the two blocks of colors set.
    fn pointer_file(&mut self) {
        let table = self.load_named(POINTER_NAME, Far::NULL, 0);
        if self.stopped.is_some() {
            return;
        }
        paths::relocate_table(self, table); // 0x0E83
        let first = self.far_at(table);
        let font = self.far_at(table.at(4));
        let second = self.far_at(table.at(8));
        self.keep_far(COLORS_A, first);
        self.keep_far(COLORS_B, second);
        self.keep_far(CELS, table.at(0xC));
        self.keep_far(COLORS_A_DATA, first.at(2));
        self.keep_far(COLORS_B_DATA, second.at(2));
        // 0x0EEB–0x0F30: the screen as the sprite routines' output.
        self.keep_far(SPRITE_RECORD, SPRITE_AT);
        self.keep_far(FONT_RECORD, FONT_AT);
        for (at, word) in [0u16, 0, 320, 200, 320, 200, 0, 0xA000]
            .into_iter()
            .enumerate()
        {
            let at = u16::try_from(at * 2).unwrap_or(0);
            self.set_far_word(SPRITE_AT.at(at), word);
        }
        // 0x0F36–0x0F67: the font.
        let height = self.far_word(font.at(6));
        let base = self.far_word(font.at(8));
        self.set_far_word(FONT_AT, height);
        self.set_far_word(FONT_AT.at(2), base);
        self.set_far_byte(FONT_AT.at(5), 0xFF);
        self.set_far_byte(FONT_AT.at(4), 0xFE);
        self.set_far_word(FONT_AT.at(6), font.off);
        self.set_far_word(FONT_AT.at(8), font.seg);
        self.colors_block(first); // 0x0F75
        self.colors_block(second); // 0x0F85
    }

    /// `0x0F8B`–`0x1174`: the pointer's cels and shapes.
    ///
    /// Every cel's bytes of `C0h` become 0, and the largest cel's size is
    /// kept: the low word of width times height, taken signed
    /// (`0x0FB8`–`0x0FD1`). Two blocks of that size and eight bytes are
    /// asked for as one and cleared. Then the seven shapes get the table
    /// and their hot spots, four of them the middle of a cel, the shape
    /// at `DS:00C6h` is copied to `DS:01C6h`, `[0246h]` names the shape
    /// at `DS:00E6h` and `[01BEh]` the first cel.
    fn pointer_shapes(&mut self) {
        let cels = Far {
            off: self.word(CELS),
            seg: self.word(CELS + 2),
        };
        let mut largest = 0i32;
        let mut k = 0u16;
        loop {
            let cel = self.far_at(cels.at(k << 2));
            if cel == Far::NULL {
                break;
            }
            let size = self.far_word(cel).wrapping_mul(self.far_word(cel.at(2)));
            if i32::from(size.cast_signed()) > largest {
                largest = i32::from(size.cast_signed());
            }
            for i in 0..size {
                let at = cel.at(8).at(i);
                if self.far_byte(at) == 0xC0 {
                    self.set_far_byte(at, 0); // 0x0FFA
                }
            }
            k += 1;
        }
        let [low, high, ..] = largest.to_le_bytes();
        let each = u16::from_le_bytes([low, high]).wrapping_add(8);
        self.set_word(LARGEST, each);
        let both = i32::from((each << 1).cast_signed()).cast_unsigned();
        let block = self.allocate_cleared(both);
        helpers::setmem(self, block, 0, each << 1); // 0x1048
        self.keep_far(KEPT, block);
        self.keep_far(KEPT + 4, block.at(each));
        self.set_word(LARGEST, each.wrapping_sub(8));
        // 0x1071–0x1147: the shapes.
        let middle = |me: &mut Self, entry: u16| {
            let cel = me.far_at(cels.at(entry << 2));
            let half = |w: u16| (w.cast_signed() >> 1).wrapping_neg().cast_unsigned();
            (half(me.far_word(cel)), half(me.far_word(cel.at(2))))
        };
        let spots = [
            (SHAPES, (0, 0)),
            (SHAPES + 0x20, middle(self, 1)),
            (SHAPES + 0x40, (0xFFFB, 0xFFFF)),
            (SHAPES + 0x60, (0xFFFA, 0xFFFA)),
            (SHAPES + 0x80, middle(self, 5)),
            (SHAPES + 0xA0, middle(self, 6)),
            (SHAPES + 0x140, middle(self, 2)),
        ];
        for (shape, (x, y)) in spots {
            self.keep_far(shape, cels);
            self.set_word(shape + 4, x);
            self.set_word(shape + 6, y);
        }
        let (from, to) = (self.ds(SHAPES), self.ds(SHAPES + 0x100));
        helpers::movmem(self, from, to, 0x20); // 0x1154
        let named = self.ds(SHAPES + 0x20);
        self.keep_far(0x246, named);
        let first = self.far_at(cels);
        self.keep_far(0x1BE, first);
    }
}

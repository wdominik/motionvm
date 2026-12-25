//! The panel's file brought in: the routine of segment `0445h`.

use super::{Adventure, paths};
use crate::titles::parsec1993::{Api, Far};

/// `DS:1301h`: the name of the panel's file (`0x447C`).
const NAME: u16 = 0x1301;
/// `[33EBh]`:`[33EDh]`: the far pointer to the file's table
/// (`0x44A2`–`0x44AB`).
const TABLE: u16 = 0x33EB;
/// `[3425h]`:`[3427h]`: the table from its fourth entry on, the panel's
/// cels (`0x44AF`–`0x44B5`).
const CELS: u16 = 0x3425;

impl Adventure {
    /// `0445h:000Ch()` (`0x445C`–`0x44E7`): loads the panel's file into a
    /// block of its own, turns its table, keeps the table and its cels,
    /// waits for the retrace and sets the two blocks of colors the
    /// table's second and third entries name.
    pub(super) fn panel_load(&mut self) {
        let table = self.framed(|me| {
            let table = me.load_named(NAME, Far::NULL, 0);
            if me.stopped.is_none() {
                paths::relocate_table(me, table); // 0x449A
            }
            table
        });
        if self.stopped.is_some() {
            return;
        }
        self.set_word(TABLE, table.off);
        self.set_word(TABLE + 2, table.seg);
        self.set_word(CELS, table.off.wrapping_add(0xC));
        self.set_word(CELS + 2, table.seg);
        self.wait_retrace(); // 0x44B9
        for entry in [4, 8] {
            let block = Far {
                off: self.far_word(table.at(entry)),
                seg: self.far_word(table.at(entry + 2)),
            };
            self.colors_block(block); // 0x44CA, 0x44DE
        }
    }
}

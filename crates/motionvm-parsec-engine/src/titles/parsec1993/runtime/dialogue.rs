//! The dialogue: routines of segment `04B4h`.
//!
//! A dialogue is a block at the far pointer `[2EB8h]`: records of eight
//! bytes from its offset 4 on, each a kind, a word for `[2202h]`, the
//! offset of its text in the block and the offset of a list in the block;
//! a list is a count and that many numbers of records. What is shown is
//! the state at `[2EF4h]`: 0 nothing, 1 the text of what the pointer is
//! on, 2 to 4 and 5 to 7 a text that goes by with the time, 8 a menu of
//! lines to pick one of. A state to come waits at `[2EE6h]`.

use super::room::{global, pointer};
use super::{Engine, helpers, panel, textbox, words};
use crate::titles::parsec1993::Far;

/// `[2EA0h]`: the far pointer to a routine that is told what the dialogue
/// does, with a number from 1 to 5.
const ROUTINE: u16 = 0x2EA0;
/// `[2EA4h]`: the far pointer to the rest of the text, behind what is
/// shown of it.
const TEXT: u16 = 0x2EA4;
/// `[2EA8h]`: the far pointer to the colors the text is drawn in.
const COLORS: u16 = 0x2EA8;
/// `[2EACh]`: the far pointer to the record that comes next, and
/// `[2EB0h]`: the one to the record at hand.
const NEXT: u16 = 0x2EAC;
const CURRENT: u16 = 0x2EB0;
/// `[2EB4h]`: the far pointer to the list the record at hand came from,
/// or to the one the menu shows.
const LIST: u16 = 0x2EB4;
/// `[2EB8h]`: the far pointer to the dialogue's block.
const BLOCK: u16 = 0x2EB8;
/// `DS:2EBCh`: the record the text is laid out in, `12h` bytes: a mode,
/// the rectangle's left, top, width and height from `+2` on, and two far
/// pointers.
const BOX: u16 = 0x2EBC;
/// `[2ECEh]`: the far pointer to the hotspot the pointer was on last, and
/// `[2ED2h]`: the word `+10h` of the hotspot whose text is shown.
const HOTSPOT: u16 = 0x2ECE;
const SHOWN: u16 = 0x2ED2;
/// `[2ED4h]`: the mode a dialogue's text is laid out in, and `[2ED6h]`
/// and `[2ED8h]`: the row and the column it is spoken from.
const FROM_MODE: u16 = 0x2ED4;
const FROM_Y: u16 = 0x2ED6;
const FROM_X: u16 = 0x2ED8;
/// `[2EDAh]`: the word `04B4h:0643h` is called with.
const FLAG: u16 = 0x2EDA;
/// `[2EDCh]` and `[2EDEh]`: the row and the column a text is laid out at.
const Y: u16 = 0x2EDC;
const X: u16 = 0x2EDE;
/// `[2EE0h]`: how many entries the menu has, and `[2EE2h]`: the number of
/// the one that was picked, from 1 on, or zero.
const ENTRIES: u16 = 0x2EE0;
const PICKED: u16 = 0x2EE2;
/// `[2EE4h]`: the time the text of a hotspot stays at least.
const STAY: u16 = 0x2EE4;
/// `[2EE6h]`: the state to come, or zero, with `[2EE8h]` and `[2EEAh]` the
/// row and the column for its text.
const PENDING: u16 = 0x2EE6;
const PENDING_Y: u16 = 0x2EE8;
const PENDING_X: u16 = 0x2EEA;
/// `[2EECh]`: what is to be drawn: bit 0 the text, bit 1 the whole menu,
/// bit 2 the menu's lines.
const DIRTY: u16 = 0x2EEC;
/// `[2EEEh]`: 1 while the text pauses between two of its parts.
const PAUSE: u16 = 0x2EEE;
/// `[2EF0h]`: the mode the text is laid out in.
const MODE: u16 = 0x2EF0;
/// `[2EF2h]`: the time what is shown has left.
const TIME: u16 = 0x2EF2;
/// `[2EF4h]`: the state.
const STATE: u16 = 0x2EF4;
/// `DS:02C2h`: the menu's record: how many lines it has room for, the
/// number of the entry the pointer is on at `+2`, its left, top, width
/// and the height of a line from `+4` on, and at `+0Ch` the far pointer to
/// a word for each line, the number of the entry the line belongs to.
const MENU: u16 = 0x2C2;
const MENU_ON: u16 = 0x2C4;
const MENU_LEFT: u16 = 0x2C6;
const MENU_TOP: u16 = 0x2C8;
const MENU_WIDTH: u16 = 0x2CA;
const MENU_LINE: u16 = 0x2CC;
const MENU_NUMBERS: u16 = 0x2CE;
/// `[2202h]`: the word of the record at hand.
const WORD_2202: u16 = 0x2202;
/// `DS:2204h`: the table of far pointers to the strings a text names by
/// number, and `[2244h]`: how many bytes the buffer at the far pointer
/// `[33CCh]` takes.
const NAMES: u16 = 0x2204;
const ROOM: u16 = 0x2244;
const BUFFER: u16 = 0x33CC;
/// `[2AF6h]`: the kind of the event the pointer brought, and `[2AFAh]`:
/// its code.
const EVENT: u16 = 0x2AF6;
const CODE: u16 = 0x2AFA;
/// `[2B08h]`: the far pointer to the region the pointer is in.
const REGION: u16 = 0x2B08;

/// `19A5h:000Ch`: the menu's region.
fn menu_region(api: &dyn Engine) -> Far {
    Far {
        off: 0xC,
        seg: api.segment(0x19A5),
    }
}

/// Stores a far pointer at `DS:addr`, the segment word first, as every
/// store of these routines has it (`mov [addr+2], ax ; mov [addr], dx`).
fn store(api: &mut dyn Engine, addr: u16, p: Far) {
    api.set_word(addr.wrapping_add(2), p.seg);
    api.set_word(addr, p.off);
}

/// The record of the block that `number` names: `[2EB8h]` plus eight times
/// the number plus 4, in the segment `[2EBAh]` (`0x050A3`–`0x050B0` and its
/// two copies).
fn record(api: &dyn Engine, number: u16) -> Far {
    Far {
        off: api.word(BLOCK).wrapping_add(number << 3).wrapping_add(4),
        seg: api.word(BLOCK.wrapping_add(2)),
    }
}

/// Calls the routine at `[2EA0h]` with `code`, unless the far pointer is
/// null (`0x04DA2`–`0x04DB1` and the other five calls).
fn tell(api: &mut dyn Engine, code: u16) {
    let routine = global(api, ROUTINE);
    if routine != Far::NULL {
        api.dialogue_call(routine, code);
    }
}

/// `0x04B45`–`0x04B64`: lets the block go: clears the far pointer
/// `[2EB8h]`, takes the menu's region out of the list (`102Ch:09B0h`) and
/// has the pointer's shape looked up anew (`102Ch:1297h`).
fn close(api: &mut dyn Engine) {
    api.set_word(BLOCK.wrapping_add(2), 0);
    api.set_word(BLOCK, 0);
    let region = menu_region(api);
    api.region_remove(region); // 0x04B57
    api.pointer_shape_resync();
}

/// `0x04B8F`–`0x04BA2`: the pointer's shape while nothing is said: 1 for a
/// nonzero `[2EDAh]` and 2 else (`00B2h:06C3h`). Answers what that routine
/// answers.
fn idle_shape(api: &mut dyn Engine) -> u16 {
    let shape = if api.word(FLAG) != 0 { 1 } else { 2 };
    api.pointer_kind(shape) // 0x04B9C
}

/// `0x04BA3`–`0x04BBB`: marks the tiles under the text's rectangle, the
/// four words at `[2EBEh]` (`1458h:2036h`).
fn mark_text(api: &mut dyn Engine) {
    let (x, y) = (api.word(BOX + 2), api.word(BOX + 4));
    let (width, height) = (api.word(BOX + 6), api.word(BOX + 8));
    api.tiles_mark(x, y, width, height);
}

/// `0x04BBC`–`0x04BCE`: marks the tiles of the rows from `80h` on, `48h`
/// of them.
fn mark_menu(api: &mut dyn Engine) {
    api.tiles_mark(0, 0x80, 0x140, 0x48);
}

/// `0x04BCF`–`0x04C0D`: marks the tiles under the menu's lines that are in
/// use: from its top down to the last of the five words at `19A5h:001Eh`
/// that is not zero, a line `[02CCh]` high (`imul`, the low word).
/// Nothing is marked where all five are zero.
fn mark_lines(api: &mut dyn Engine) {
    let seg = api.segment(0x19A5);
    let mut line = 5u16;
    loop {
        // 0x04BE5
        let was = line;
        line = line.wrapping_sub(1);
        if was == 0 {
            return; // 0x04BEE: the count is below zero.
        }
        let off = 0x1Eu16.wrapping_add(line << 1);
        if api.far_word(Far { off, seg }) != 0 {
            break;
        }
    }
    let height = api.word(MENU_LINE).wrapping_mul(line.wrapping_add(1));
    let (x, y, width) = (
        api.word(MENU_LEFT),
        api.word(MENU_TOP),
        api.word(MENU_WIDTH),
    );
    api.tiles_mark(x, y, width, height); // 0x04C05
}

/// `0x04C0E`–`0x04C58`: takes `text` as the text to show next, as state 1:
/// copies it to the buffer at `[33CCh]` (`184Ah:00E2h`), with the pointer's
/// place, `[2AFCh]` and `[2AFEh]`, as the column and the row to come, the
/// colors at `19A4h:0006h`, mode 0 and a stay of `7FFFh`, and clears the
/// time.
fn announce(api: &mut dyn Engine, text: Far) {
    let x = api.word(0x2AFC);
    api.set_word(PENDING_X, x);
    let y = api.word(0x2AFE);
    api.set_word(PENDING_Y, y);
    let buffer = global(api, BUFFER);
    helpers::string_whole(api, text, buffer); // 0x04C2B
    api.set_word(PENDING, 1);
    let colors = Far {
        off: 6,
        seg: api.segment(0x19A4),
    };
    store(api, COLORS, colors);
    api.set_word(MODE, 0);
    api.set_word(STAY, 0x7FFF);
    api.set_word(TIME, 0);
}

/// `0x04C59`–`0x04C8F`: how many bytes the lines at `text` have, the
/// `0Ah` between two of them counted: each line as `0A51h:0198h` counts
/// it, up to the first that does not end in `0Ah`.
fn length(api: &mut dyn Engine, text: Far) -> u16 {
    let mut text = text;
    let mut bytes = 0xFFFFu16;
    loop {
        let (line, _) = words::measure(api, text, 0xFFFF, 1); // 0x04C6B
        text = text.at(line);
        bytes = bytes.wrapping_add(line.wrapping_add(1));
        let end = api.far_byte(text);
        text = text.at(1);
        if end != 0xA {
            return bytes;
        }
    }
}

/// `0x04C90`–`0x04D76`: shows the next part of the text at `[2EA4h]`.
/// Answers zero where there is none, and else how many bytes it has.
///
/// `[2EEEh]` is cleared. A text that begins with `0Dh` is passed by that
/// byte and, unless it ends there, pauses: `[2EEEh]` becomes 1, the time
/// `[21F8h]`, and the answer is 1. Any other is laid out in the record at
/// `DS:2EBCh` at the column `[2EDEh]` and the row `[2EDCh]` with the colors
/// of `[2EA8h]` and the mode `[2EF0h]` (`09B6h:0080h`), and where that
/// answers zero there is nothing to show. The rectangle is held to the 320
/// columns and the first `80h` rows (`09B6h:0006h`). The time becomes
/// `[21F8h]` plus `[21FAh]` times that answer plus an eighth of `[21FCh]`
/// times the text's bytes (`0x04C59`), `[21FEh]` at most, signed; in state
/// 1 a stay `[2EE4h]` that is not below it takes its place. The text
/// pointer goes on by the bytes, and by a `0Dh` that follows them, and
/// bit 0 of `[2EECh]` is set.
fn page(api: &mut dyn Engine) -> u16 {
    api.set_word(PAUSE, 0);
    let text = global(api, TEXT);
    if api.far_byte(text) == 0 {
        return 0; // 0x04CA1
    }
    if api.far_byte(text) == 0xD {
        let on = api.word(TEXT).wrapping_add(1);
        api.set_word(TEXT, on);
        let text = global(api, TEXT);
        if api.far_byte(text) == 0 {
            return 0;
        }
        api.set_word(PAUSE, 1); // 0x04CBE
        let time = api.word(0x21F8);
        api.set_word(TIME, time);
        return 1;
    }
    let (x, y, mode) = (api.word(X), api.word(Y), api.word(MODE));
    let (colors, text, layout) = (global(api, COLORS), global(api, TEXT), api.ds(BOX));
    let laid = textbox::lay(api, text, (x, y), colors, mode, layout); // 0x04CF0
    if laid == 0 {
        return 0;
    }
    textbox::confine(api, [0, 0, 0x140, 0x80], layout); // 0x04D0C
    let text = global(api, TEXT);
    let bytes = length(api, text);
    let by_bytes = api.word(0x21FC).wrapping_mul(bytes).cast_signed() >> 3;
    let mut time = api
        .word(0x21F8)
        .wrapping_add(api.word(0x21FA).wrapping_mul(laid))
        .wrapping_add(by_bytes.cast_unsigned());
    if time.cast_signed() > api.word(0x21FE).cast_signed() {
        time = api.word(0x21FE); // 0x04D3F
    }
    if api.word(STATE) == 1 && api.word(STAY).cast_signed() >= time.cast_signed() {
        time = api.word(STAY); // 0x04D56
    }
    api.set_word(TIME, time);
    let on = api.word(TEXT).wrapping_add(bytes);
    api.set_word(TEXT, on);
    let text = global(api, TEXT);
    if api.far_byte(text) == 0xD {
        let on = api.word(TEXT).wrapping_add(1);
        api.set_word(TEXT, on); // 0x04D6A
    }
    let dirty = api.word(DIRTY);
    api.set_word(DIRTY, dirty | 1);
    bytes
}

/// `0x04D77`–`0x050DB`: goes on in the dialogue until something is shown.
/// Answers the state then, and zero where the dialogue ends.
///
/// The panel is put aside first (`044Eh:02DCh`). Then, record by record:
/// the record at hand, `[2EB0h]`, if there is one and its word `+2` is not
/// zero, gives that word to `[2202h]` and the routine at `[2EA0h]` is told
/// 4. The record that comes next, `[2EACh]`, becomes the one at hand; with
/// none the answer is zero. Its word `+6`, where it is not zero, is the
/// offset of the list that follows it. A record of a kind other than 0
/// without a text, its word `+4`, and one of a kind above 2 show nothing.
/// Kind 0 is a choice and goes by the list at `[2EB4h]`: with none the
/// block is let go (`0x04B45`) and the answer is zero; with more than one
/// entry, signed, the menu is made (`0x04E54`) and the state answered at
/// once; with one the record is said like one of kind 1; with any other
/// count the program is ended with the text at `DS:02DAh`
/// (`00B2h:0908h`), behind which the original would say the record too.
/// Kind 1 is said (`0x04F42`), kind 2 shown at its own place (`0x05007`).
/// Then the list that follows becomes `[2EB4h]` and the record its first
/// number names `[2EACh]`; without a list `[2EACh]` is cleared and the
/// block let go. Where something was shown the state is the answer; else
/// the next record is taken.
fn advance(api: &mut dyn Engine) -> u16 {
    api.panel_suspend(); // 0x04D7D
    loop {
        // 0x04D87
        if global(api, CURRENT) != Far::NULL {
            let current = global(api, CURRENT);
            if api.far_word(current.at(2)) != 0 {
                let word = api.far_word(current.at(2));
                api.set_word(WORD_2202, word);
                tell(api, 4); // 0x04DAD
            }
        }
        let next = global(api, NEXT);
        store(api, CURRENT, next);
        if global(api, CURRENT) == Far::NULL {
            return 0; // 0x04DC9
        }
        let current = global(api, CURRENT);
        let follows = if api.far_word(current.at(6)) != 0 {
            Far {
                off: api.word(BLOCK).wrapping_add(api.far_word(current.at(6))),
                seg: api.word(BLOCK.wrapping_add(2)),
            }
        } else {
            Far::NULL
        };
        let current = global(api, CURRENT);
        let kind = api.far_word(current);
        let mut shown = false;
        if api.far_word(current.at(4)) != 0 || kind == 0 {
            // 0x04E0A
            let text = Far {
                off: api.word(BLOCK).wrapping_add(api.far_word(current.at(4))),
                seg: api.word(BLOCK.wrapping_add(2)),
            };
            shown = match kind {
                0 => {
                    if global(api, LIST) == Far::NULL {
                        close(api); // 0x04E42
                        return 0;
                    }
                    let list = global(api, LIST);
                    if api.far_word(list).cast_signed() > 1 {
                        menu(api);
                        return api.word(STATE); // 0x04F29: past the list that follows.
                    }
                    let list = global(api, LIST);
                    if api.far_word(list) != 1 {
                        let message = api.ds(0x2DA);
                        api.terminate(message, None); // 0x04F3A
                    }
                    say(api, text)
                }
                1 => say(api, text),
                2 => place(api, text),
                _ => false,
            };
        }
        // 0x05087
        store(api, LIST, follows);
        if follows == Far::NULL {
            store(api, NEXT, Far::NULL); // 0x050BD
            close(api);
        } else {
            let number = api.far_word(follows.at(2));
            let next = record(api, number);
            store(api, NEXT, next);
        }
        if shown {
            return api.word(STATE); // 0x050D5
        }
    }
}

/// `0x04E54`–`0x04F29`: makes the menu of the list at `[2EB4h]`.
///
/// The panel's bits stop counting (`044Eh:02E9h`), `[2EE2h]` is cleared
/// and the menu emptied (`09B6h:036Ah`). `[2EE0h]` becomes the list's
/// count, and for each entry below it, signed, the text of the record the
/// entry names, its word `+4`, is written out into the buffer at
/// `[33CCh]` behind the ones before it (`0A51h:0025h`, with what is left of
/// the `[2244h]` bytes as the limit, a word that wraps), ended with a zero
/// byte and added to the menu (`09B6h:04F2h`). The state becomes 8, bit 1
/// of `[2EECh]` is set, the routine at `[2EA0h]` is told 3 and the menu's
/// region put into the list (`102Ch:0210h`).
fn menu(api: &mut dyn Engine) {
    panel::hide(api); // 0x04E54
    let mut text = global(api, BUFFER);
    let mut used = 0u16;
    api.set_word(PICKED, 0);
    let (record, names) = (api.ds(MENU), api.ds(NAMES));
    textbox::menu_clear(api, record); // 0x04E72
    let list = global(api, LIST);
    let count = api.far_word(list);
    api.set_word(ENTRIES, count);
    let mut entry = 0u16;
    while entry.cast_signed() < api.word(ENTRIES).cast_signed() {
        let limit = api.word(ROOM).wrapping_sub(used);
        let list = global(api, LIST);
        let number = api.far_word(list.at(entry << 1).at(2));
        let block = global(api, BLOCK);
        let source = Far {
            off: api
                .word(BLOCK)
                .wrapping_add(api.far_word(block.at(number << 3).at(8))),
            seg: api.word(BLOCK.wrapping_add(2)),
        };
        let (_, stored) = words::expand(api, names, source, text, limit); // 0x04EC6
        api.set_far_byte(text.at(stored), 0);
        let taken = stored.wrapping_add(1);
        textbox::menu_add(api, record, text); // 0x04EE4
        used = used.wrapping_add(taken);
        text = text.at(taken);
        entry = entry.wrapping_add(1);
    }
    api.set_word(STATE, 8);
    let dirty = api.word(DIRTY);
    api.set_word(DIRTY, dirty | 2);
    tell(api, 3); // 0x04F13
    let region = menu_region(api);
    api.region_add(region); // 0x04F1E
}

/// `0x04F42`–`0x04F82` and `0x05007`–`0x05047`: writes the text at `text`
/// out into the buffer at `[33CCh]`, `[2244h]` bytes at most
/// (`0A51h:0025h`), ends it there with a zero byte and makes it the text
/// to show, in the colors `colors` bytes into segment `19A4h`.
fn write_out(api: &mut dyn Engine, text: Far, colors: u16) {
    let (names, limit) = (api.ds(NAMES), api.word(ROOM));
    let buffer = global(api, BUFFER);
    let (_, stored) = words::expand(api, names, text, buffer, limit);
    let buffer = global(api, BUFFER);
    api.set_far_byte(buffer.at(stored), 0);
    let colors = Far {
        off: colors,
        seg: api.segment(0x19A4),
    };
    store(api, COLORS, colors);
    let buffer = global(api, BUFFER);
    store(api, TEXT, buffer);
}

/// `0x04F42`–`0x05002`: says a record's text. Answers whether there is
/// something to show.
///
/// The text is written out (`0x04F42`) in the colors at `19A4h:0009h`.
/// With a nonzero `[2EDAh]` the state becomes 5 and the text goes to the
/// column `[224Ch]` and the row `[224Eh]` less the high byte of `[2258h]`
/// times `3Ch` (the product's low word), in mode 0. Else the state
/// becomes 6, the column `A0h`, the row `0Ah` where the pointer's row,
/// `[2AFEh]`, is `3Ch` or more, signed, and `80h` where it is less, and
/// the mode 2. Where the text has a part to show (`0x04C90`), the pointer's shape
/// becomes 4 (`00B2h:06C3h`) and the routine at `[2EA0h]` is told 2.
fn say(api: &mut dyn Engine, text: Far) -> bool {
    write_out(api, text, 9);
    if api.word(FLAG) != 0 {
        api.set_word(STATE, 5);
        let x = api.word(0x224C);
        api.set_word(X, x);
        let up = api.word(0x2258).wrapping_mul(0x3C) >> 8;
        let y = api.word(0x224E).wrapping_sub(up);
        api.set_word(Y, y);
        api.set_word(MODE, 0);
    } else {
        api.set_word(STATE, 6); // 0x04FB4
        api.set_word(X, 0xA0);
        let above = api.word(0x2AFE).cast_signed() >= 0x3C;
        api.set_word(Y, if above { 0xA } else { 0x80 });
        api.set_word(MODE, 2);
    }
    if page(api) == 0 {
        return false;
    }
    api.pointer_kind(4); // 0x04FE9
    tell(api, 2);
    true
}

/// `0x05007`–`0x05083`: shows a record's text at a place of its own.
/// Answers whether there is something to show.
///
/// The text is written out in the colors at `19A4h:000Ch`, the state
/// becomes 7, and the column, the row and the mode are `[2ED8h]`,
/// `[2ED6h]` and `[2ED4h]`. Where the text has a part to show, the
/// pointer's shape becomes 3 and the routine at `[2EA0h]` is told 1.
fn place(api: &mut dyn Engine, text: Far) -> bool {
    write_out(api, text, 0xC);
    api.set_word(STATE, 7);
    let x = api.word(FROM_X);
    api.set_word(X, x);
    let y = api.word(FROM_Y);
    api.set_word(Y, y);
    let mode = api.word(FROM_MODE);
    api.set_word(MODE, mode);
    if page(api) == 0 {
        return false;
    }
    api.pointer_kind(3); // 0x0506E
    tell(api, 1);
    true
}

/// `0x050DC`–`0x05182`: goes on with the entry of the menu that was
/// picked. Answers what going on answers (`0x04D77`), and zero where
/// nothing follows the entry.
///
/// The menu's region is taken out of the list (`102Ch:09B0h`) and the
/// pointer's shape looked up anew (`102Ch:1297h`). The record that the
/// entry `[2EE2h]` of the list at `[2EB4h]` names becomes the one at hand;
/// a word `+2` of it that is not zero goes to `[2202h]`, and the routine
/// at `[2EA0h]` is told 4. Without a list behind the record at hand, its
/// word `+6`, the block is let go. Else that list becomes `[2EB4h]` and
/// the record its first number names `[2EACh]`.
fn follow(api: &mut dyn Engine) -> u16 {
    let region = menu_region(api);
    api.region_remove(region); // 0x050E2
    api.pointer_shape_resync();
    let entry = api.word(PICKED).wrapping_sub(1) << 1;
    let list = global(api, LIST);
    let number = api.far_word(list.at(entry).at(2));
    let current = record(api, number);
    store(api, CURRENT, current);
    let current = Far {
        off: current.off,
        seg: api.word(CURRENT.wrapping_add(2)),
    };
    if api.far_word(current.at(2)) != 0 {
        let word = api.far_word(current.at(2));
        api.set_word(WORD_2202, word);
        tell(api, 4); // 0x05134
    }
    let current = global(api, CURRENT);
    if api.far_word(current.at(6)) == 0 {
        close(api); // 0x05158
        return 0;
    }
    let follows = Far {
        off: api.word(BLOCK).wrapping_add(api.far_word(current.at(6))),
        seg: api.word(BLOCK.wrapping_add(2)),
    };
    store(api, LIST, follows);
    let list = global(api, LIST);
    let number = api.far_word(list.at(2));
    let next = record(api, number);
    store(api, NEXT, next);
    advance(api) // 0x0517F
}

/// `04B4h:0643h(flag)` (`0x05183`–`0x0519F`): sets the dialogue up for a
/// room.
///
/// The block is let go (`0x04B45`), `flag` stored to `[2EDAh]`, the state
/// and the state to come cleared and the pointer given its shape
/// (`0x04B8F`). Returns what `00B2h:06C3h` answers there, the shape the
/// pointer had.
pub(crate) fn setup(api: &mut dyn Engine, flag: u16) -> u16 {
    close(api);
    api.set_word(FLAG, flag);
    api.set_word(STATE, 0);
    api.set_word(PENDING, 0);
    idle_shape(api) // 0x0519B
}

/// `04B4h:0660h()` (`0x051A0`–`0x053F1`): what the pointer and the keys do
/// to the dialogue, by the state (the table at `04B4h:08F8h`).
///
/// States 0 and 1 follow the pointer over the hotspots (`0x05206`) and
/// answer zero and `FFFFh`. States 2 to 7 take the event and answer 1
/// (`0x051BE`, `0x051E1`). State 8 is the menu's and answers 2
/// (`0x05289`). For a state above 8 the original tests `SI`, which it has
/// not set, and goes the way of states 0 and 1 for a value that is not
/// above zero, signed, and that of state 8 else, with `SI` for the answer
/// of the first; zero stands for it here.
pub(crate) fn input(api: &mut dyn Engine) -> u16 {
    match api.word(STATE) {
        0 => {
            hover(api);
            0
        }
        1 => {
            hover(api);
            0xFFFF
        }
        2..=7 => skip(api),
        8 => pick(api),
        _ => {
            hover(api);
            0
        }
    }
}

/// `0x051BE`–`0x051DE` and `0x051E1`–`0x051FA`: an event while a text goes
/// by. The events `FFFFh`, 5, 6 and 7 clear the time (the tables at
/// `04B4h:08E6h` and `04B4h:08D4h`, by the event plus 1); every event is
/// cleared. Answers 1.
fn skip(api: &mut dyn Engine) -> u16 {
    if matches!(api.word(EVENT), 0xFFFF | 5..=7) {
        api.set_word(TIME, 0); // 0x051CF, 0x051F2
    }
    api.set_word(EVENT, 0);
    1
}

/// `0x05206`–`0x05284`: follows the pointer over the hotspots, without an
/// event.
///
/// The far pointer `[2B08h]` is copied to `[2ECEh]`. A hotspot there with
/// bit 15 of its word `+10h` set has a text, the far pointer at its
/// `+16h`. With a text that is not null: a word `+10h` other than
/// `[2ED2h]` is stored there and the text taken as the one to show
/// (`0x04C0E`). Without one, a `[2ED2h]` that is not zero is cleared, and
/// the time with it.
fn hover(api: &mut dyn Engine) {
    if api.word(EVENT) != 0 {
        return;
    }
    let spot = global(api, REGION);
    store(api, HOTSPOT, spot);
    let mut text = Far::NULL;
    if global(api, HOTSPOT) != Far::NULL {
        let spot = global(api, HOTSPOT);
        if api.far_word(spot.at(0x10)) & 0x8000 != 0 {
            text = pointer(api, spot.at(0x16)); // 0x05230
        }
    }
    if text != Far::NULL {
        let spot = global(api, HOTSPOT);
        let id = api.far_word(spot.at(0x10));
        if id != api.word(SHOWN) {
            api.set_word(SHOWN, id);
            announce(api, text); // 0x05269
        }
    } else if api.word(SHOWN) != 0 {
        api.set_word(TIME, 0); // 0x05278
        api.set_word(SHOWN, 0);
    }
}

/// `0x05289`–`0x053EC`: the pointer and the keys on the menu. Answers 2.
///
/// The entry the pointer is on: in a region whose word `+10h` is `200h`,
/// the word that `[2B06h]` divided by `[02CCh]`, signed, picks in the
/// list at `[02CEh]`; zero anywhere else. Where that is not `[02C4h]` it
/// is stored there and bit 2 of `[2EECh]` set. A divisor of zero, and
/// `8000h` divided by `FFFFh`, is a divide fault in the original, which
/// does not come back from it; here the routine ends there.
///
/// Then the event (the table at `04B4h:08C2h`, by the event plus 1). 5, 6
/// and 7 pick the entry the pointer is on, `[2EE2h]`; on none the answer
/// is given at once and the event stays. `FFFFh` goes by its code (the
/// keys at `04B4h:08B2h`): `20h` and `101h` pick alike but go on; `105h`
/// goes one entry on, to the first behind the last, `[2EE0h]`, signed;
/// `106h` goes one back, to the last from the first or from below it.
/// The event is cleared. After `105h` and `106h` the pointer is moved to
/// the entry (`0x05355`). An entry that is picked gives `[2202h]` the
/// word `+2` of the record it names in the list at `[2EB4h]`, where that
/// is not zero.
fn pick(api: &mut dyn Engine) -> u16 {
    let region = global(api, REGION);
    let mut on = 0;
    if region != Far::NULL && api.far_word(region.at(0x10)) == 0x200 {
        let (y, line) = (api.word(0x2B06), api.word(MENU_LINE));
        let Some(row) = y.cast_signed().checked_div(line.cast_signed()) else {
            return 2; // 0x052AD: the fault.
        };
        let numbers = global(api, MENU_NUMBERS);
        on = api.far_word(numbers.at(row.cast_unsigned() << 1));
    }
    if on != api.word(MENU_ON) {
        api.set_word(MENU_ON, on); // 0x052C2, 0x052CF
        let dirty = api.word(DIRTY);
        api.set_word(DIRTY, dirty | 4);
    }
    let mut moved = false;
    match api.word(EVENT) {
        0xFFFF => moved = key(api), // 0x052FD
        5..=7 => {
            let on = api.word(MENU_ON);
            api.set_word(PICKED, on);
            if api.word(PICKED) == 0 {
                return 2; // 0x052FA
            }
        }
        _ => {}
    }
    api.set_word(EVENT, 0); // 0x0534B
    if moved {
        point(api);
    }
    if api.word(PICKED) != 0 {
        let entry = api.word(PICKED).wrapping_sub(1) << 1; // 0x053C7
        let list = global(api, LIST);
        let number = api.far_word(list.at(entry).at(2));
        let block = global(api, BLOCK);
        let word = api.far_word(block.at(number << 3).at(6));
        if word != 0 {
            api.set_word(WORD_2202, word);
        }
    }
    2
}

/// `0x052FD`–`0x05348`: a key on the menu, by the code at `[2AFAh]` (the
/// four keys at `04B4h:08B2h` and the four addresses behind them). Says
/// whether the entry the pointer is on was moved.
fn key(api: &mut dyn Engine) -> bool {
    match api.word(CODE) {
        0x20 | 0x101 => {
            let on = api.word(MENU_ON);
            api.set_word(PICKED, on); // 0x05345
            false
        }
        0x105 => {
            let on = api.word(MENU_ON).wrapping_add(1); // 0x0531F
            api.set_word(MENU_ON, on);
            if on.cast_signed() > api.word(ENTRIES).cast_signed() {
                api.set_word(MENU_ON, 1);
            }
            true
        }
        0x106 => {
            // 0x05337: `dec ; jg`, so the test is of the word as it was.
            let on = api.word(MENU_ON);
            api.set_word(MENU_ON, on.wrapping_sub(1));
            if on.cast_signed() <= 1 {
                let last = api.word(ENTRIES);
                api.set_word(MENU_ON, last);
            }
            true
        }
        _ => false,
    }
}

/// `0x05355`–`0x053BB`: moves the pointer to the entry `[02C4h]` of the
/// menu (`102Ch:0000h`) and sets bit 2 of `[2EECh]`.
///
/// The menu's lines are gone through from the last, `[02C2h]` less 1, to
/// the first; the search ends at a line whose word of the list at
/// `[02CEh]` is neither zero nor at least the entry, signed. The line
/// behind the one it ends at, or the first, and the last line passed
/// whose word is zero or above the entry, or `[02C2h]` where there is
/// none, give the row: the menu's top plus half of their sum times the
/// height of a line (`imul`, the low word, `sar`). The column is three to
/// the left of the menu's right edge.
fn point(api: &mut dyn Engine) {
    let mut line = api.word(MENU);
    let mut below = line;
    loop {
        // 0x0538F
        let was = line;
        line = line.wrapping_sub(1);
        if was == 0 {
            break;
        }
        let numbers = global(api, MENU_NUMBERS);
        let number = api.far_word(numbers.at(line << 1));
        if number == 0 {
            below = line; // 0x0538D
            continue;
        }
        if number.cast_signed() > api.word(MENU_ON).cast_signed() {
            below = line; // 0x05376
        }
        let numbers = global(api, MENU_NUMBERS);
        let number = api.far_word(numbers.at(line << 1));
        if number.cast_signed() < api.word(MENU_ON).cast_signed() {
            break; // 0x0538B
        }
    }
    line = line.wrapping_add(1); // 0x05396
    let sum = below.wrapping_add(line);
    let down = sum.wrapping_mul(api.word(MENU_LINE)).cast_signed() >> 1;
    let y = api.word(MENU_TOP).wrapping_add(down.cast_unsigned());
    let x = api
        .word(MENU_LEFT)
        .wrapping_add(api.word(MENU_WIDTH))
        .wrapping_add(0xFFFD);
    api.pointer_move(x, y); // 0x053B3
    let dirty = api.word(DIRTY);
    api.set_word(DIRTY, dirty | 4);
}

/// `04B4h:090Ah(elapsed)` (`0x0544A`–`0x05660`): lets the time go by for
/// the dialogue.
///
/// `elapsed` is taken off the time `[2EF2h]`. While more than that was
/// left, signed, only the menu acts: an entry that was picked is gone on
/// with (`0x050DC`), and the dialogue ended where that answers zero. Else
/// by the state (the table at `04B4h:0B2Fh`): 0 clears the time; 1 marks
/// the text's tiles (`0x04BA3`) and comes to rest (`0x0548E`); 2 to 4 mark
/// them and come to rest unless, with no state to come, the text has
/// another part (`0x04C90`); 5 to 7 mark them and, with no state to come
/// and no other part, go on in the dialogue (`0x04D77`), which ends where
/// that answers zero; 8 sets the time to `7FFFh` and acts as above; a
/// state above 8 does nothing. Then a state to come begins (`0x055A1`).
/// Returns zero for state 0, `FFFFh` for 1, 2 for 8 and 1 for any other.
pub(crate) fn tick(api: &mut dyn Engine, elapsed: u16) -> u16 {
    let left = api.word(TIME);
    api.set_word(TIME, left.wrapping_sub(elapsed));
    if left.cast_signed() > elapsed.cast_signed() {
        // 0x0554F
        if api.word(STATE) == 8 && api.word(PICKED) != 0 && follow(api) == 0 {
            end(api);
        }
    } else {
        match api.word(STATE) {
            0 => api.set_word(TIME, 0), // 0x0546C
            1 => {
                mark_text(api);
                rest(api);
            }
            2..=4 => {
                mark_text(api); // 0x0547A
                if api.word(PENDING) != 0 || page(api) == 0 {
                    rest(api);
                }
            }
            5..=7 => {
                mark_text(api); // 0x054A0
                if api.word(PENDING) == 0 && page(api) == 0 && advance(api) == 0 {
                    end(api);
                }
            }
            8 => {
                api.set_word(TIME, 0x7FFF); // 0x054FD
                if api.word(PICKED) != 0 && follow(api) == 0 {
                    end(api);
                }
            }
            _ => {}
        }
    }
    begin(api);
    match api.word(STATE) {
        0 => 0,
        1 => 0xFFFF,
        8 => 2,
        _ => 1,
    }
}

/// `0x0548E`–`0x0549A`, and `0x055FC`–`0x05608` with `0x05638`: comes to
/// rest: clears the state and the time and gives the pointer its shape
/// (`0x04B8F`).
fn rest(api: &mut dyn Engine) {
    api.set_word(STATE, 0);
    api.set_word(TIME, 0);
    idle_shape(api);
}

/// `0x054C1`–`0x054FA`, `0x05517`–`0x0554D` and `0x05564`–`0x05598`, each
/// with `0x0559A`: ends the dialogue: gives the pointer its shape
/// (`0x04B8F`), clears the state, the state to come, the far pointers
/// `[2EACh]` and `[2EB0h]` and the time, and tells the routine at
/// `[2EA0h]` 5.
fn end(api: &mut dyn Engine) {
    idle_shape(api);
    api.set_word(STATE, 0);
    api.set_word(PENDING, 0);
    store(api, NEXT, Far::NULL);
    store(api, CURRENT, Far::NULL);
    api.set_word(TIME, 0);
    tell(api, 5); // 0x0559C
}

/// `0x055A1`–`0x05638`: begins the state to come, `[2EE6h]`, if there is
/// one.
///
/// It becomes the state and is cleared, its column and row, `[2EEAh]` and
/// `[2EE8h]`, become those of the text, and the text begins at the buffer,
/// `[33CCh]`. Then by the state less 1 (the table at `04B4h:0B21h`): 1
/// shows the text's first part (`0x04C90`) and comes to rest without one;
/// 2 to 4 do the same after the panel is put aside (`044Eh:02DCh`),
/// `[2ED2h]` cleared and the pointer given shape 4 (`00B2h:06C3h`); 5 to
/// 7 put the panel aside, clear `[2ED2h]` and the record at hand and go on
/// in the dialogue (`0x04D77`); any other clears the time, the state and
/// `[2ED2h]` and gives the pointer its shape (`0x04B8F`).
fn begin(api: &mut dyn Engine) {
    if api.word(PENDING) == 0 {
        return;
    }
    let state = api.word(PENDING);
    api.set_word(STATE, state);
    api.set_word(PENDING, 0);
    let x = api.word(PENDING_X);
    api.set_word(X, x);
    let y = api.word(PENDING_Y);
    api.set_word(Y, y);
    let buffer = global(api, BUFFER);
    store(api, TEXT, buffer);
    match api.word(STATE) {
        1 => first(api),
        2..=4 => {
            api.panel_suspend(); // 0x055E2
            api.set_word(SHOWN, 0);
            api.pointer_kind(4);
            first(api);
        }
        5..=7 => {
            api.panel_suspend(); // 0x0560A
            api.set_word(SHOWN, 0);
            store(api, CURRENT, Far::NULL);
            advance(api);
        }
        _ => {
            api.set_word(TIME, 0); // 0x05626
            api.set_word(STATE, 0);
            api.set_word(SHOWN, 0);
            idle_shape(api);
        }
    }
}

/// `0x055F5`–`0x05608`: the first part of a text that begins; without one
/// the dialogue comes to rest.
fn first(api: &mut dyn Engine) {
    if page(api) == 0 {
        rest(api);
    }
}

/// `0x056AC`–`0x056D4`, `0x0570A`–`0x05732` and `0x057BB`–`0x057E3`: sets
/// the surface of `[2E7Ch]` to 320 by 200 with its pixels behind its
/// descriptor and selects it (`1383h:029Ch`).
fn surface(api: &mut dyn Engine) {
    let descriptor = global(api, 0x2E7C);
    api.set_far_word(descriptor, 0x140);
    api.set_far_word(descriptor.at(2), 0xC8);
    let seg = api.word(0x2E7E);
    let pixels = api.word(0x2E7C).wrapping_add(8);
    api.set_far_word(descriptor.at(6), seg);
    api.set_far_word(descriptor.at(4), pixels);
    api.surface_select(Far {
        off: descriptor.off,
        seg,
    });
}

/// `0x05681`–`0x056FE`: draws the text.
///
/// Nothing is drawn while the text pauses, `[2EEEh]`. Else it is drawn
/// with bit 0 of `[2EECh]` set, and without it where a tile under its
/// rectangle is marked (`1458h:20C1h`): on the surface (`0x056AC`), with
/// the word `+6` at the far pointer `[33EFh]` at `80h`, by `09B6h:019Bh`.
/// With the bit set the tiles under the rectangle are marked
/// (`0x04BA3`). `[2EECh]` is cleared.
fn draw_text(api: &mut dyn Engine) {
    if api.word(PAUSE) == 0 {
        let fresh = api.word(DIRTY) & 1 != 0;
        let (x, y) = (api.word(BOX + 2), api.word(BOX + 4));
        let (width, height) = (api.word(BOX + 6), api.word(BOX + 8));
        if fresh || api.tiles_test(x, y, width, height) != 0 {
            surface(api); // 0x056AC
            let window = global(api, 0x33EF);
            api.set_far_word(window.at(6), 0x80);
            let layout = api.ds(BOX);
            textbox::draw(api, layout); // 0x056E5
        }
        if api.word(DIRTY) & 1 != 0 {
            mark_text(api);
        }
    }
    api.set_word(DIRTY, 0);
}

/// `0x056FF`–`0x05805`: draws the menu.
///
/// With bit 1 of `[2EECh]` set, the whole of it: on the surface
/// (`0x0570A`), the rows from `80h` on filled with the colors `DEh` and
/// `DFh` in turn (`1383h:02E2h`) and framed in `EFh` (`1383h:01AAh`,
/// `1383h:01DAh`), then, with the word `+6` at the far pointer `[33EFh]`
/// at `C8h`, the lines (`09B6h:03ACh`), and the tiles of those rows are
/// marked (`0x04BBC`). Without it and with bit 2 set, the lines alone,
/// and the tiles under those in use are marked (`0x04BCF`). `[2EECh]` is
/// cleared.
fn draw_menu(api: &mut dyn Engine) {
    let dirty = api.word(DIRTY);
    if dirty & 2 != 0 {
        surface(api); // 0x0570A
        api.rect_checker(0, 0x80, 0x140, 0x48, 0xDE, 0xDF);
        api.line_across(0, 0x80, 0x140, 0xEF);
        api.line_down(0, 0x80, 0x48, 0xEF);
        api.line_down(0x13F, 0x80, 0x48, 0xEF);
        api.line_across(0, 0xC7, 0x140, 0xEF);
        lines(api);
        mark_menu(api); // 0x057AE
    } else if dirty & 4 != 0 {
        surface(api); // 0x057BB
        lines(api);
        mark_lines(api); // 0x057FC
    }
    api.set_word(DIRTY, 0);
}

/// `0x05798`–`0x057AB` and `0x057E6`–`0x057F9`: the menu's lines drawn
/// (`09B6h:03ACh`), with the word `+6` at the far pointer `[33EFh]` at
/// `C8h`.
fn lines(api: &mut dyn Engine) {
    let window = global(api, 0x33EF);
    api.set_far_word(window.at(6), 0xC8);
    let menu = api.ds(MENU);
    textbox::menu_draw(api, menu);
}

/// `04B4h:0CC6h()` (`0x05806`–`0x0583C`): draws what the dialogue shows.
///
/// Nothing is drawn, and the answer is zero, while a state is to come,
/// `[2EE6h]`, and in state 0. State 8 draws the menu (`0x056FF`) and
/// answers 2. Every other state draws the text (`0x05681`); state 1
/// answers `FFFFh` and the others 1.
pub(crate) fn paint(api: &mut dyn Engine) -> u16 {
    if api.word(PENDING) != 0 {
        return 0;
    }
    match api.word(STATE) {
        0 => 0,
        1 => {
            draw_text(api);
            0xFFFF
        }
        8 => {
            draw_menu(api);
            2
        }
        _ => {
            draw_text(api);
            1
        }
    }
}

/// `[2F54h]`: the far pointer to the far pointers to the dialogues'
/// blocks, one a dialogue.
const BLOCKS: u16 = 0x2F54;

/// `0x04B65`–`0x04B8E`: makes dialogue `index` the one at hand: lets the
/// block before go ([`close`]), takes the far pointer to its block from
/// the list at `[2F54h]` and has the panel drawn anew (`044Eh:02DCh`).
fn open(api: &mut dyn Engine, index: u16) {
    close(api);
    let blocks = global(api, BLOCKS);
    let block = pointer(api, blocks.at(index << 2));
    store(api, BLOCK, block);
    api.panel_suspend(); // 0x04B85
}

/// `0x05A17`–`0x05A33`: the dialogue's first record comes next, as the
/// state to come 5 takes it up.
fn queue_first(api: &mut dyn Engine) {
    let block = global(api, BLOCK);
    store(api, NEXT, block.at(4));
    api.set_word(PENDING, 5);
    api.set_word(TIME, 0);
}

/// Word `+2` of the block at hand, which the entries answer.
fn answer(api: &mut dyn Engine) -> u16 {
    let block = global(api, BLOCK);
    api.far_word(block.at(2))
}

/// `04B4h:0CFDh(index, speaker)` (`0x0583D`–`0x05A3E`): begins dialogue
/// `index`, spoken by the object at `speaker` or, for a null one, by
/// nobody on the screen.
///
/// A block whose word `+2` is 1 and whose word `+6` is `3E7h` is a text
/// alone. With `[2200h]` set, the sound at the far pointer `[2F64h]` is
/// played (`00B2h:08A0h`), the text at the block's word `+8` is written
/// out to the buffer at `[33CCh]` and comes as state 4 at `A0h`, `40h` in
/// mode 1, in the colors at `19A5h:0000h`; the answer is 1. Without, the
/// panel is registered (`044Eh:0008h`) and the answer is zero. Either
/// way the block is let go.
///
/// Else the text is spoken from the object's place, its words `+4` and
/// `+6`, in mode 0, and the routine at its `+18h` is told of the
/// dialogue. The place is moved by the object's sprite, which the far
/// pointer numbered by the object's byte `+8` at `DS:3419h` and the
/// object's word `+0Ah` lead to: for an object of kind 0 half the
/// sprite's width to the right; for kind 1 half its height up and for
/// kind 2 its whole height, both by the object's scale at `+10h` where
/// that is neither zero nor `100h` (the low word of height times scale,
/// shifted right by 9 and by 8). Without an object the mode is 2 and the
/// place `A0h` and row `80h`, or row `0Ah` where the pointer's row
/// `[2AFEh]` is `3Ch` or more. Answers the block's word `+2`.
pub(crate) fn start(api: &mut dyn Engine, index: u16, speaker: Far) -> u16 {
    open(api, index);
    let block = global(api, BLOCK);
    if api.far_word(block.at(2)) == 1 && api.far_word(block.at(6)) == 0x3E7 {
        if api.word(0x2200) == 0 {
            api.panel_register(); // 0x058ED
            close(api);
            return 0;
        }
        let sound = global(api, 0x2F64);
        api.effect_play(sound, 1, 0); // 0x0587C
        let (names, limit) = (api.ds(NAMES), api.word(ROOM));
        let buffer = global(api, BUFFER);
        let block = global(api, BLOCK);
        let text = block.at(api.far_word(block.at(8)));
        let (_, stored) = words::expand(api, names, text, buffer, limit);
        let buffer = global(api, BUFFER);
        api.set_far_byte(buffer.at(stored), 0);
        let colors = Far {
            off: 0,
            seg: api.segment(0x19A5),
        };
        store(api, COLORS, colors);
        api.set_word(PENDING, 4);
        api.set_word(PENDING_X, 0xA0);
        api.set_word(PENDING_Y, 0x40);
        api.set_word(MODE, 1);
        api.set_word(TIME, 0);
        close(api);
        return 1;
    }
    if speaker == Far::NULL {
        // 0x059EA
        api.set_word(FROM_MODE, 2);
        store(api, ROUTINE, Far::NULL);
        api.set_word(FROM_X, 0xA0);
        let low = api.word(0x2AFE).cast_signed() < 0x3C;
        api.set_word(FROM_Y, if low { 0x80 } else { 0xA });
    } else {
        speak_from(api, speaker);
    }
    queue_first(api);
    answer(api)
}

/// `0x05905`–`0x059E8`: the place an object speaks from (see [`start`]).
fn speak_from(api: &mut dyn Engine, speaker: Far) {
    api.set_word(FROM_MODE, 0);
    let x = api.far_word(speaker.at(4));
    api.set_word(FROM_X, x);
    let y = api.far_word(speaker.at(6));
    api.set_word(FROM_Y, y);
    let routine = pointer(api, speaker.at(0x18));
    store(api, ROUTINE, routine);
    let bank = u16::from(api.far_byte(speaker.at(8)));
    let sprites = global(api, 0x3419u16.wrapping_add(bank << 2));
    let frame = api.far_word(speaker.at(0xA));
    let sprite = pointer(api, sprites.at(frame << 2));
    let scale = api.far_word(speaker.at(0x10));
    let whole = scale == 0 || scale == 0x100;
    let half = |a: u16| (a.cast_signed() >> 1).cast_unsigned();
    match api.far_byte(speaker.at(3)) {
        0 => {
            // 0x0596F
            let width = api.far_word(sprite);
            let x = api.word(FROM_X).wrapping_add(half(width));
            api.set_word(FROM_X, x);
        }
        kind @ (1 | 2) => {
            let height = api.far_word(sprite.at(2));
            let up = match (kind, whole) {
                (1, true) => half(height),                     // 0x059A3
                (1, false) => height.wrapping_mul(scale) >> 9, // 0x05990
                (_, true) => height,                           // 0x059DD
                (_, false) => height.wrapping_mul(scale) >> 8, // 0x059C0
            };
            let y = api.word(FROM_Y).wrapping_sub(up);
            api.set_word(FROM_Y, y);
        }
        _ => {}
    }
}

/// `04B4h:0EFFh(index, x, y)` (`0x05A3F`–`0x05A91`): begins dialogue
/// `index`, spoken from column `x` and row `y` in mode 2, with no routine
/// told of it. Answers the block's word `+2`.
pub(crate) fn start_at(api: &mut dyn Engine, index: u16, x: u16, y: u16) -> u16 {
    open(api, index);
    api.set_word(FROM_MODE, 2);
    store(api, ROUTINE, Far::NULL);
    api.set_word(FROM_X, x);
    api.set_word(FROM_Y, y);
    queue_first(api);
    answer(api)
}

/// `04B4h:10A2h(line)` (`0x05BE2`–`0x05C78`): has a line said that
/// belongs to no dialogue. The line is written out to the buffer at
/// `[33CCh]`, in the colors at `19A4h:0009h`. With a nonzero `[2EDAh]`
/// it comes as state 2 at the column `[224Ch]` and the row `[224Eh]`
/// less the high byte of `[2258h]` times `3Ch` (the product's low word),
/// in mode 0; else as state 3 at the pointer's place `[2AFCh]`,
/// `[2AFEh]`, the row `40h` where the pointer's is `80h` or more, in
/// mode 2. Answers how many bytes were written out.
pub(crate) fn queue(api: &mut dyn Engine, line: Far) -> u16 {
    let (names, limit) = (api.ds(NAMES), api.word(ROOM));
    let buffer = global(api, BUFFER);
    let (_, stored) = words::expand(api, names, line, buffer, limit);
    let buffer = global(api, BUFFER);
    api.set_far_byte(buffer.at(stored), 0);
    let colors = Far {
        off: 9,
        seg: api.segment(0x19A4),
    };
    store(api, COLORS, colors);
    if api.word(FLAG) != 0 {
        api.set_word(PENDING, 2);
        let x = api.word(0x224C);
        api.set_word(PENDING_X, x);
        let up = api.word(0x2258).wrapping_mul(0x3C) >> 8;
        let y = api.word(0x224E).wrapping_sub(up);
        api.set_word(PENDING_Y, y);
        api.set_word(MODE, 0);
    } else {
        // 0x05C49
        api.set_word(PENDING, 3);
        let x = api.word(0x2AFC);
        api.set_word(PENDING_X, x);
        let y = api.word(0x2AFE);
        api.set_word(PENDING_Y, if y.cast_signed() < 0x80 { y } else { 0x40 });
        api.set_word(MODE, 2);
    }
    api.set_word(TIME, 0);
    stored
}

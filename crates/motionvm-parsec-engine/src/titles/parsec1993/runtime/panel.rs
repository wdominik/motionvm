//! The panel under the picture: routines of segment `044Eh`.

use super::room::{global, pointer};
use super::{Engine, helpers};
use crate::titles::parsec1993::Far;

/// The segment of the panel's regions: `11h` records of `12h` bytes from
/// offset 0.
const REGIONS: u16 = 0x1980;

/// `044Eh:0008h()` (`0x044E8`–`0x04529`): puts the panel's regions into the
/// list (`102Ch:0210h`), sets `[02BCh]` and `[02BEh]` to `FFFFh` and clears
/// `[02C0h]`. Returns zero.
pub(crate) fn register(api: &mut dyn Engine) -> u16 {
    let mut region = Far {
        off: 0,
        seg: api.segment(REGIONS),
    };
    for _ in 0..0x11 {
        api.region_add(region); // 0x04502
        region = region.at(0x12);
    }
    api.set_word(0x2BC, 0xFFFF);
    api.set_word(0x2BE, 0xFFFF);
    api.set_word(0x2C0, 0);
    0
}

/// `[02BCh]`: what of the panel is to be drawn: bit 7 the whole strip,
/// bits 6 down to 0 the slots from the first to the seventh, bit 8 the
/// line of text.
const DIRTY: u16 = 0x2BC;
/// `[02BEh]`: which of those bits count.
const SHOWN: u16 = 0x2BE;
/// `[02BAh]`: the column the line of text begins at.
const TEXT_X: u16 = 0x2BA;
/// Byte `[33D0h]`: how many items the list has; byte `[33D1h]`: the place
/// in the list of the item in the first slot; `33D2h`: the list, a byte an
/// item.
const COUNT: u16 = 0x33D0;
const FIRST: u16 = 0x33D1;
const LIST: u16 = 0x33D2;
/// `[33EBh]`: the far pointer to the panel's graphics, far pointers to the
/// strip's image and, from the fourth on, to the items' sprites.
const GRAPHICS: u16 = 0x33EB;
/// `[2AF6h]`: the kind of the event the pointer brought, and `[2AFAh]`: the
/// code of the region it was in.
const EVENT: u16 = 0x2AF6;
const CODE: u16 = 0x2AFA;

/// `1980h:0132h`: the line of text.
fn line(api: &dyn Engine) -> Far {
    Far {
        off: 0x132,
        seg: api.segment(REGIONS),
    }
}

/// The slots that have an item, from the seventh to the first, with their
/// places in the list; with `all` clear only those whose bit of `[02BCh]`
/// is set (`0x045A1`–`0x045DF` and its three copies).
fn slots(api: &mut dyn Engine, all: bool, each: &mut dyn FnMut(&mut dyn Engine, u16, u16)) {
    let first = u16::from(api.byte(FIRST));
    for slot in (0..7u16).rev() {
        let place = first + slot;
        if u16::from(api.byte(COUNT)) <= place {
            continue;
        }
        if !all && api.word(DIRTY) & (0x40 >> slot) == 0 {
            continue;
        }
        each(api, slot, place);
    }
}

/// The item of a slot drawn (`0x045AA`–`0x045CE`).
fn item(api: &mut dyn Engine, slot: u16, place: u16) {
    let item = u16::from(api.byte(LIST.wrapping_add(place)));
    let graphics = global(api, GRAPHICS);
    let sprite = pointer(api, graphics.at(item << 2).at(0xC));
    api.sprite_draw(slot * 0x27 + 0x18, 0xAD, sprite);
}

/// `044Eh:004Ah()` (`0x0452A`–`0x047BB`): draws what of the panel is to be
/// drawn, on the surface of `[2E7Ch]`, and marks its tiles.
///
/// Nothing happens where `[02BCh]` and `[02BEh]` have no bit in common.
/// Else the surface is set to 320 by 200 with its pixels behind its
/// descriptor and selected (`1383h:029Ch`), and the word `+6` at the far
/// pointer `[33EFh]` to 200. Bit 7 draws the strip's image at row `8Eh`
/// (`1383h:004Ch`) and every slot's item; without it the bits 0 to 6 draw
/// the items of their slots. Bit 8 clears the line at row `80h`
/// (`1383h:00D6h`) and, for a text at `1980h:0132h`, sets the color text
/// is drawn in, the byte `+4` at the far pointer `[2B38h]`, to `FEh` and
/// draws the text from column `[02BAh]` on (`16BCh:0F8Fh`). The tiles under all that are marked
/// (`1458h:2036h`), a nonzero `[02C0h]` darkens the strip
/// (`0A1Fh:00F3h`), and `[02BCh]` is cleared.
pub(crate) fn refresh(api: &mut dyn Engine) {
    if api.word(DIRTY) & api.word(SHOWN) == 0 {
        return;
    }
    let descriptor = global(api, 0x2E7C);
    api.set_far_word(descriptor, 0x140);
    api.set_far_word(descriptor.at(2), 0xC8);
    api.set_far_word(descriptor.at(6), descriptor.seg);
    api.set_far_word(descriptor.at(4), descriptor.off.wrapping_add(8));
    api.surface_select(descriptor); // 0x0455E
    let window = global(api, 0x33EF);
    api.set_far_word(window.at(6), 0xC8);
    let dirty = api.word(DIRTY);
    if dirty & 0x80 != 0 {
        let graphics = global(api, GRAPHICS);
        let strip = pointer(api, graphics);
        api.image_draw(0, 0x8E, strip); // 0x04588
        slots(api, true, &mut item);
    } else if dirty & 0x7F != 0 {
        slots(api, dirty & 0x7F == 0x7F, &mut item);
    }
    if api.word(DIRTY) & 0x100 != 0 {
        api.rect_fill(0, 0x80, 0x140, 0xE, 0); // 0x046C0
        let text = line(api);
        if api.far_byte(text) != 0 {
            let style = global(api, 0x2B38);
            api.set_far_byte(style.at(4), 0xFE);
            let x = api.word(TEXT_X);
            api.text_draw(x, 0x80, text); // 0x046E9
        }
    }
    marks(api);
    if api.word(0x2C0) != 0 {
        let descriptor = global(api, 0x2E7C);
        api.rect_dim(0, 0x8E, 0x140, 0x3A, descriptor); // 0x047AB
    }
    api.set_word(DIRTY, 0);
}

/// `0x046F1`–`0x0478A`: the tiles under what [`refresh`] drew.
fn marks(api: &mut dyn Engine) {
    let dirty = api.word(DIRTY);
    if dirty & 0x80 != 0 {
        api.tiles_mark(0, 0x8E, 0x140, 0x3A);
    } else if dirty & 0x7F == 0x7F {
        api.tiles_mark(0x18, 0xAD, 0x10E, 0x18);
    } else if dirty & 0x7F != 0 {
        slots(api, false, &mut |api, slot, _| {
            api.tiles_mark(slot * 0x27 + 0x18, 0xAD, 0x24, 0x18); // 0x04765
        });
    }
    if api.word(DIRTY) & 0x100 != 0 {
        api.tiles_mark(0, 0x80, 0x140, 0xE);
    }
}

/// `044Eh:02F0h()` (`0x047D0`–`0x048D2`): what the pointer did on the
/// panel.
///
/// `FFFFh` and nothing else for an event that is not 5, 6 or 7 or a code
/// outside `100h` to `124h`. A code below `114h` answers itself. One from
/// `11Eh` on answers the item in its slot, and `FFFFh` for a slot without
/// one. `115h` moves the list back, by one item for event 5 and by up to
/// six else, and `116h` moves it on alike while items remain behind the
/// seventh slot; a list that moved has all slots drawn again. Both and the
/// codes between answer `FFFFh`. Every answer but the first clears the
/// event and its code.
pub(crate) fn input(api: &mut dyn Engine) -> u16 {
    let event = api.word(EVENT);
    let code = api.word(CODE);
    if !(5..=7).contains(&event) || !(0x100..=0x124).contains(&code.cast_signed()) {
        return 0xFFFF;
    }
    let (first, count) = (u16::from(api.byte(FIRST)), u16::from(api.byte(COUNT)));
    let answer = if code < 0x114 {
        code
    } else if code >= 0x11E {
        let place = code.wrapping_add(first).wrapping_add(0xFEE2);
        if count.cast_signed() > place.cast_signed() {
            u16::from(api.byte(LIST.wrapping_add(place))) // 0x04828
        } else {
            0xFFFF
        }
    } else {
        let by = |most: u16| if event == 5 { 1 } else { most.min(6) };
        let moved = match code {
            0x115 if first != 0 => first - by(first), // 0x04846
            0x116 if first + 7 < count => first + by(count - first - 7), // 0x04873
            _ => first,
        };
        if moved != first {
            let [moved, _] = moved.to_le_bytes();
            api.set_byte(FIRST, moved);
            let dirty = api.word(DIRTY);
            api.set_word(DIRTY, dirty | 0x7F);
        }
        0xFFFF
    };
    api.set_word(EVENT, 0); // 0x048C4
    api.set_word(CODE, 0);
    answer
}

/// `044Eh:05D4h(text, centered)` (`0x04AB4`–`0x04B44`): sets the panel's
/// line of text.
///
/// The text is copied to `1980h:0132h`, `FFh` bytes of it at most
/// (`184Ah:00B4h`), and cut at its end until it is no wider than 320
/// pixels (`16BCh:100Dh`, and `16BCh:1062h` for each byte taken off, which
/// gets the byte under the high byte of the segment). `[02BAh]` becomes
/// the column that centers it for a nonzero `centered`, and zero else and
/// for no text. Sets bit 8 of `[02BCh]`. Returns `1980h:0132h`.
pub(crate) fn status(api: &mut dyn Engine, text: Far, centered: u16) -> Far {
    let line = line(api);
    helpers::string_copy(api, text, line, 0xFF); // 0x04AC8
    let mut length = api.string_length(line);
    let mut x = 0;
    if length != 0 {
        let mut width = api.text_width(line); // 0x04AEA
        while width.cast_signed() > 0x140 {
            length = length.wrapping_sub(1);
            let [_, high] = line.seg.to_le_bytes();
            let code = u16::from_le_bytes([api.far_byte(line.at(length)), high]);
            width = width.wrapping_sub(api.glyph_width(code)); // 0x04B04
        }
        api.set_far_byte(line.at(length), 0);
        if centered != 0 {
            x = (0x140u16.wrapping_sub(width).cast_signed() >> 1).cast_unsigned();
        }
    }
    api.set_word(TEXT_X, x);
    let dirty = api.word(DIRTY);
    api.set_word(DIRTY, dirty | 0x100);
    line
}

/// `[02C0h]`: set where the panel is to be drawn anew as a whole.
const ANEW: u16 = 0x2C0;

/// `044Eh:02DCh()` (`0x047BC`–`0x047C8`): has all of the panel drawn
/// anew: every bit of `[02BCh]` set, and `[02C0h]` 1.
pub(crate) fn suspend(api: &mut dyn Engine) {
    api.set_word(DIRTY, 0xFFFF);
    api.set_word(ANEW, 1);
}

/// `044Eh:02E9h()` (`0x047C9`–`0x047CF`): none of the panel's parts
/// counts any more: `[02BEh]` zero.
pub(crate) fn hide(api: &mut dyn Engine) {
    api.set_word(SHOWN, 0);
}

/// The byte of the list at `place`, wide.
fn entry(api: &dyn Engine, place: u16) -> u16 {
    u16::from(api.byte(LIST.wrapping_add(place)))
}

/// The place the search for `item` ends at, from the list's last entry
/// down to the first that is not above it, signed; `None` where all are.
fn search(api: &dyn Engine, item: u16) -> Option<u16> {
    (0..u16::from(api.byte(COUNT)))
        .rev()
        .find(|&place| entry(api, place).cast_signed() <= item.cast_signed())
}

/// `[33D1h]` stored and all seven slots marked.
fn scroll(api: &mut dyn Engine, first: u16) {
    let [first, _] = first.to_le_bytes();
    api.set_byte(FIRST, first);
    mark(api, 0x7F);
}

/// Bits of [`DIRTY`] set.
fn mark(api: &mut dyn Engine, bits: u16) {
    api.set_word(DIRTY, api.word(DIRTY) | bits);
}

/// The slots from the one that shows `place` to the last marked: `80h`
/// shifted right by the slot, less 1.
fn mark_from(api: &mut dyn Engine, place: u16) {
    let slot = place.wrapping_sub(u16::from(api.byte(FIRST)));
    mark(api, (0x80u16 >> slot.min(15)).wrapping_sub(1));
}

/// `044Eh:059Bh(item)` (`0x04A7B`–`0x04AB3`): 1 where the list has the
/// item, and else 0. The list is in rising order, and the search from its
/// end stops at the first entry that is not above the item.
pub(crate) fn has(api: &dyn Engine, item: u16) -> u16 {
    u16::from(search(api, item).is_some_and(|place| entry(api, place) == item))
}

/// `044Eh:03F3h(item)` (`0x048D3`–`0x04958`): puts an item into the list,
/// behind the last entry below it, and counts it. An item the list has is
/// answered with 0, any other with 1.
///
/// The slots follow it: where the item lies ahead of the first slot, that
/// becomes the item's (`0x04924`), where it lies behind the seventh, the
/// seventh does (`0x0493B`), and all are marked. Else those from the
/// item's on are (`0x04944`).
pub(crate) fn give(api: &mut dyn Engine, item: u16) -> u16 {
    if has(api, item) == 1 {
        return 0; // 0x048E4
    }
    let mut place = u16::from(api.byte(COUNT));
    while place != 0 {
        let above = entry(api, place - 1);
        if above.cast_signed() < item.cast_signed() {
            break; // 0x048FE
        }
        let [above, _] = above.to_le_bytes();
        api.set_byte(LIST.wrapping_add(place), above); // 0x04902
        place -= 1;
    }
    let [low, _] = item.to_le_bytes();
    api.set_byte(LIST.wrapping_add(place), low); // 0x04913
    api.set_byte(COUNT, api.byte(COUNT).wrapping_add(1));
    let first = u16::from(api.byte(FIRST));
    if first > place {
        scroll(api, place);
    } else if first + 6 < place {
        scroll(api, place - 6);
    } else {
        mark_from(api, place);
    }
    1
}

/// `044Eh:0479h(item)` (`0x04959`–`0x04A09`): takes an item out of the
/// list and closes the gap; the place behind the new last entry gets a
/// zero. An item the list does not have is answered with 0, any other
/// with 1.
///
/// With entries for more than the seven slots left, the first slot goes
/// one back where the item lay ahead of it, unmarked (`0x049E0`), and the
/// slots from the item's on are marked where it was in one (`0x049F3`).
/// With no more than that the first slot goes one back wherever it can,
/// and all are marked where the item lay behind the new first
/// (`0x049B9`–`0x049C7`); where it cannot, the whole strip is
/// (`0x049CE`).
pub(crate) fn take(api: &mut dyn Engine, item: u16) -> u16 {
    if has(api, item) == 0 {
        return 0; // 0x0496C
    }
    let mut place = u16::from(api.byte(COUNT));
    api.set_byte(COUNT, api.byte(COUNT).wrapping_sub(1)); // 0x04979
    let mut behind = 0;
    while place != 0 {
        place -= 1;
        let here = api.byte(LIST.wrapping_add(place));
        api.set_byte(LIST.wrapping_add(place), behind); // 0x0498C
        if u16::from(here) == item {
            break;
        }
        behind = here;
    }
    let first = u16::from(api.byte(FIRST));
    if first + 7 > u16::from(api.byte(COUNT)) {
        if first == 0 {
            mark(api, 0x80); // 0x049CE
        } else {
            let [back, _] = (first - 1).to_le_bytes();
            api.set_byte(FIRST, back); // 0x049B9
            if first - 1 < place {
                mark(api, 0x7F); // 0x049C7
            }
        }
    } else if first > place {
        let [back, _] = (first - 1).to_le_bytes();
        api.set_byte(FIRST, back); // 0x049E0
    } else if first + 7 > place {
        mark_from(api, place); // 0x049F3
    }
    1
}

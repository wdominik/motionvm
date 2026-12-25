//! The picture brought to the screen: routines of segment `0795h`.

use super::Engine;
use super::room::{global, pointer};
use crate::titles::parsec1993::Far;

/// `[2E7Ch]`: the far pointer to the descriptor of the surface the picture
/// is drawn on; the far pointer to its pixels is at `+4`.
const SURFACE: u16 = 0x2E7C;
/// `[01BEh]`: the far pointer to the mouse pointer's image, whose first two
/// words are its width and height.
const IMAGE: u16 = 0x1BE;

/// The surface's pixels.
pub(super) fn pixels(api: &mut dyn Engine) -> Far {
    let descriptor = global(api, SURFACE);
    pointer(api, descriptor.at(4))
}

/// The buffer for what the mouse pointer covers: the far pointer at
/// `[024Ah]` + `024Ch`.
fn covered(api: &dyn Engine) -> Far {
    let at = api.word(0x24A).wrapping_add(0x24C);
    global(api, at)
}

/// `0795h:000Bh()` (`0x0795B`–`0x07A3C`): copies the marked tiles of the
/// surface to the screen at `A000h:0000h`.
///
/// The marks are put into runs first (`1458h:21EAh`), and the copy is
/// `1458h:226Eh`. With bit 0 of `[01A8h]` set, the mouse pointer is held
/// still meanwhile (`102Ch:0B8Ah`, `102Ch:0B9Ah`), and where a tile under
/// its rectangle, at `[0280h]` and `[0282h]`, is marked
/// (`1458h:20C1h`), what it covers on the surface is saved
/// (`102Ch:03CAh`), the pointer drawn there (`102Ch:0409h`), and what was
/// saved drawn back after the copy.
pub(crate) fn tiles(api: &mut dyn Engine) {
    let screen = Far {
        off: 0,
        seg: 0xA000,
    };
    api.tiles_encode(); // 0x0795B
    if api.word(0x1A8) & 1 == 0 {
        let from = pixels(api);
        api.tiles_copy(from, screen); // 0x07A34
        return;
    }
    api.pointer_freeze(); // 0x0796B
    let image = global(api, IMAGE);
    let (width, height) = (api.far_word(image), api.far_word(image.at(2)));
    let (x, y) = (api.word(0x280), api.word(0x282));
    if api.tiles_test(x, y, width, height) == 0 {
        let from = pixels(api);
        api.tiles_copy(from, screen); // 0x07A14
    } else {
        let (buffer, surface) = (covered(api), pixels(api));
        api.pointer_save(buffer, surface); // 0x079A7
        let (image, surface) = (global(api, IMAGE), pixels(api));
        api.pointer_draw(image, surface); // 0x079C3
        let from = pixels(api);
        api.tiles_copy(from, screen); // 0x079DC
        let (buffer, surface) = (covered(api), pixels(api));
        api.pointer_draw(buffer, surface); // 0x079FC
    }
    api.pointer_unfreeze(); // 0x07A1C
}

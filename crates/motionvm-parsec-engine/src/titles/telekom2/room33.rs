//! Slot 33 of the table at `DS:250Ch`, `0FBBh:0000h`: a dialogue on a
//! cleared picture, after which the program goes on in room 12.
//!
//! Re-expressed from `0xFBB0`–`0xFD40` against [`Api`] alone. The routine
//! is slot 32's with other constants and without that routine's stores in
//! the walker record, its test of `[2202h]` and its test of the variant
//! word; the stretches the two have alike are functions of `room32`.

use super::room32::{begin, draw, finish, prepare, tick};
use crate::titles::parsec1993::logic::{no_callback, no_head};
use crate::titles::parsec1993::{Api, Far, Logic};

/// The routine's parts as the runner takes a table entry.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: no_head,
    frame,
    leave: finish,
    callback: no_callback,
};

/// `0xFBB0`–`0xFC7F`. Calls `044Eh:0008h`, does as `room32`'s `prepare`
/// with room 12 and entry 2, and hands `04B4h:0CFDh` the number `39h` and
/// a null pointer (`0xFC6B`–`0xFC71`).
fn enter(api: &mut dyn Api) {
    api.panel_register(); // 0xFBB5
    prepare(api, 0, 12, 2);
    api.dialogue_start(0x39, Far::NULL); // 0xFC71
    begin(api);
}

/// One turn of the loop, `0xFC82`–`0xFD09`.
fn frame(api: &mut dyn Api) -> bool {
    tick(api);
    draw(api)
}

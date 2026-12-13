//! Location handlers. Each takes `(cursor, slot)` as the original's handler
//! ABI does: the cursor in `eax`, `-1` for entering the room. Handlers own
//! their music calls, and rooms that only animate keep the original's empty
//! dispatch branches.

use crate::subtitles;

pub(crate) mod loc00;
pub(crate) mod loc01;
pub(crate) mod loc02;
pub(crate) mod loc03;
pub(crate) mod loc04;
pub(crate) mod loc09;
pub(crate) mod loc10;
pub(crate) mod loc11;
pub(crate) mod loc12;
pub(crate) mod loc13;
pub(crate) mod loc14;
pub(crate) mod loc15;
pub(crate) mod loc16;
pub(crate) mod loc17;
pub(crate) mod loc18;
pub(crate) mod loc19;
pub(crate) mod loc20;
pub(crate) mod loc21;
pub(crate) mod loc22;
pub(crate) mod loc23;
pub(crate) mod loc24;
pub(crate) mod loc25;
pub(crate) mod loc26;
pub(crate) mod loc27;
pub(crate) mod loc28;
pub(crate) mod loc29;
pub(crate) mod loc30;
pub(crate) mod loc31;
pub(crate) mod loc32;
pub(crate) mod loc33;
pub(crate) mod loc34;
pub(crate) mod loc35;
pub(crate) mod loc36;
pub(crate) mod loc37;
pub(crate) mod loc38;
pub(crate) mod loc39;
pub(crate) mod loc40;
pub(crate) mod loc41;
pub(crate) mod loc42;
pub(crate) mod loc43;
pub(crate) mod loc45;
pub(crate) mod loc46;
pub(crate) mod loc47;

use crate::Result;
use crate::game::Game;

/// `0x3FA28` jump table. Out-of-range locations return without side effects.
pub(crate) fn dispatch(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor != -1 && game.scene.location == 45 {
        // Handlers set the PlayLine box color before dispatching lines
        // (`0x40F70(0, 0xE0, 0x99, 0x80)` at every click entry).
        let c = &mut game.subtitles.channels[subtitles::NARRATION];
        c.color = 0xE0;
        c.cardinal_outline = 0x99;
        c.diagonal_outline = 0x80;
    }
    match game.scene.location {
        0 => loc00::handle(game, cursor, slot)?,
        1 => loc01::handle(game, cursor, slot),
        2 => loc02::handle(game, cursor, slot),
        3 => loc03::handle(game, cursor, slot),
        4..=8 => loc04::handle(game, cursor, slot)?,
        9 => loc09::handle(game, cursor, slot)?,
        10 => loc10::handle(game, cursor, slot)?,
        11 => loc11::handle(game, cursor, slot)?,
        12 => loc12::handle(game, cursor, slot)?,
        13 => loc13::handle(game, cursor, slot)?,
        14 => loc14::handle(game, cursor, slot)?,
        15 => loc15::handle(game, cursor, slot)?,
        16 => loc16::handle(game, cursor, slot)?,
        17 => loc17::handle(game, cursor, slot)?,
        18 => loc18::handle(game, cursor, slot)?,
        19 => loc19::handle(game, cursor, slot)?,
        20 => loc20::handle(game, cursor, slot)?,
        21 => loc21::handle(game, cursor, slot)?,
        22 => loc22::handle(game, cursor, slot)?,
        23 => loc23::handle(game, cursor, slot)?,
        24 => loc24::handle(game, cursor, slot)?,
        25 => loc25::handle(game, cursor, slot)?,
        26 => loc26::handle(game, cursor, slot)?,
        27 => loc27::handle(game, cursor, slot)?,
        28 => loc28::handle(game, cursor, slot)?,
        29 => loc29::handle(game, cursor, slot)?,
        30 => loc30::handle(game, cursor, slot)?,
        31 => loc31::handle(game, cursor, slot)?,
        32 => loc32::handle(game, cursor, slot)?,
        33 => loc33::handle(game, cursor, slot)?,
        34 => loc34::handle(game, cursor, slot)?,
        35 => loc35::handle(game, cursor, slot)?,
        36 => loc36::handle(game, cursor, slot)?,
        37 => loc37::handle(game, cursor, slot)?,
        38 => loc38::handle(game, cursor, slot)?,
        39 => loc39::handle(game, cursor, slot)?,
        40 => loc40::handle(game, cursor, slot)?,
        41 => loc41::handle(game, cursor, slot)?,
        42 => loc42::handle(game, cursor, slot)?,
        43 => loc43::handle(game, cursor, slot)?,
        45 => loc45::handle(game, cursor, slot)?,
        46 => loc46::handle(game, cursor, slot)?,
        47 => loc47::handle(game, cursor, slot)?,
        // 44: table leaf 0x3FCEF. 48 and larger: unsigned bounds return.
        _ => {}
    }
    Ok(())
}

/// `0x3FDB4` per-location frame routines (jump table `0x2FCF4`), called
/// from `0x18590` while no room-change timer runs.
pub(crate) fn frame(game: &mut Game) -> Result<()> {
    match game.scene.location {
        0 => loc00::frame(game)?,
        1 => loc01::frame(game)?,
        2 => loc02::frame(game),
        3 => loc03::frame(game),
        4..=8 => loc04::frame(game)?,
        9 => loc09::frame(game)?,
        10 => loc10::frame(game),
        11 => loc11::frame(game)?,
        12 => loc12::frame(game)?,
        13 => loc13::frame(game)?,
        14 => loc14::frame(game)?,
        15 => loc15::frame(game)?,
        16 => loc16::frame(game)?,
        17 => loc17::frame(game)?,
        18 => loc18::frame(game)?,
        19 => loc19::frame(game)?,
        20 => loc20::frame(game)?,
        21 => loc21::frame(game)?,
        22 => loc22::frame(game)?,
        23 => loc23::frame(game)?,
        24 => loc24::frame(game)?,
        25 => loc25::frame(game)?,
        26 => loc26::frame(game)?,
        27 => loc27::frame(game)?,
        28 => loc28::frame(game)?,
        29 => loc29::frame(game)?,
        30 => loc30::frame(game)?,
        31 => loc31::frame(game)?,
        32 => loc32::frame(game)?,
        33 => loc33::frame(game)?,
        34 => loc34::frame(game)?,
        36 => loc36::frame(game)?,
        37 => loc37::frame(game)?,
        38 => loc38::frame(game)?,
        39 => loc39::frame(game)?,
        40 => loc40::frame(game)?,
        42 => loc42::frame(game)?,
        43 => loc43::frame(game)?,
        45 => loc45::frame(game),
        47 => loc47::frame(game)?,
        _ => {}
    }
    Ok(())
}

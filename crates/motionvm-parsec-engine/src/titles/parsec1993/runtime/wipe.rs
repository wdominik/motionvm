//! The picture wiped onto the screen: routines of segment `0795h`.
//!
//! `0795h:0B53h()` (`0x084A3`–`0x0855B`) brings the surface's first `80h`
//! rows to the screen at `[00B6h]` from both sides. In `20h` steps
//! `0A1Fh:0270h` copies a strip of the step's number times ten bytes
//! twice: the right end of the surface's even rows to the left edge of
//! the screen's, and the left end of its odd rows to the right edge of
//! the screen's. Last `1872h:0022h` copies the `A000h` bytes whole.
//!
//! The routine waits three times a step, and nothing else of the program
//! runs meanwhile: each of the two strips waits for the screen's next
//! retrace first (`0x0A47C`), and the step lasts until the timer has
//! counted two hundredths of a second into `[2E4Eh]`, which the step
//! zeroes first (`0x08525`–`0x0852F`, calling `11DBh:1949h`). Here the
//! routine is taken apart at those waits: [`begin`] is what comes before
//! the first of them, and every [`Wipe::turn`] goes on from where the one
//! before left off, as far as the next wait that is not over.
//!
//! `0795h:039Fh()` (`0x07CEF`–`0x07CF4`) is `0795h:0B53h` and nothing
//! else.
//!
//! `0795h:0C0Ch()` (`0x0855C`–`0x085D8`) takes the picture off the screen
//! the same way: in `20h` steps `0A1Fh:02D1h` clears a strip of the
//! step's number times ten bytes twice, the left edge of the screen's
//! even rows and the right edge of its odd rows, and last `1872h:0004h`
//! clears the `A000h` bytes whole. Its waits are the same three a step
//! ([`begin_out`], [`WipeOut::turn`]).

use super::present::pixels;
use super::room::global;
use super::{Engine, helpers, screen};
use crate::titles::parsec1993::Far;

/// `[00B6h]`: the far pointer to the screen's pixels.
const SCREEN: u16 = 0xB6;
/// `[2E4Eh]`: a word the timer counts the hundredths of a second into.
const HUNDREDTHS: u16 = 0x2E4E;

/// What the wipe waits for between two turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Waits {
    /// The screen's next retrace, ahead of a strip.
    Retrace,
    /// `[2E4Eh]` to be 2 or more, at the end of a step.
    Hundredths,
}

/// Where in a step the wipe stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Before the strip of the even rows (`0x084F1`, `0x08588`).
    Even,
    /// Before the strip of the odd rows (`0x08506`, `0x08597`).
    Odd,
    /// Both strips drawn (`0x0852A`, `0x085B1`).
    Drawn,
}

/// The wipe between two of its turns: what the routine keeps in its frame
/// and its registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wipe {
    /// BP−4: where in the surface the strip for the even rows begins.
    even: Far,
    /// BP−8: the surface's second row, where the strip for the odd rows
    /// begins.
    odd: Far,
    /// BP−0Ch: the screen, where the even rows' strip goes.
    left: Far,
    /// BP−10h: where on the screen the odd rows' strip goes.
    right: Far,
    /// SI: the strip's width.
    width: u16,
    /// DI: the steps left.
    steps: u16,
    phase: Phase,
}

/// `0x084A9`–`0x084EB`: the wipe as far as its first wait, the retrace
/// ahead of the first strip. The first step's time begins.
pub(crate) fn begin(api: &mut dyn Engine) -> Wipe {
    let (surface, screen) = (pixels(api), global(api, SCREEN));
    api.set_word(HUNDREDTHS, 0); // 0x084EB
    Wipe {
        even: surface.at(0x136),
        odd: surface.at(0x140),
        left: screen,
        right: screen.at(0x276),
        width: 0xA,
        steps: 0x20,
        phase: Phase::Even,
    }
}

impl Wipe {
    /// Goes on as far as the next wait that is not over, and says which it
    /// is; `None` once the last step is over and the surface is copied
    /// whole (`0x08539`–`0x08550`). Every retrace it waited for comes off
    /// `retraces`, the ones that have come since the turn before.
    pub(crate) fn turn(&mut self, api: &mut dyn Engine, retraces: &mut u8) -> Option<Waits> {
        loop {
            match self.phase {
                Phase::Even | Phase::Odd => {
                    let Some(left) = retraces.checked_sub(1) else {
                        return Some(Waits::Retrace);
                    };
                    *retraces = left;
                    if self.phase == Phase::Even {
                        screen::strip(api, self.even, self.left, self.width); // 0x084FE
                        self.phase = Phase::Odd;
                    } else {
                        screen::strip(api, self.odd, self.right, self.width); // 0x08513
                        self.even.off = self.even.off.wrapping_sub(0xA);
                        self.right.off = self.right.off.wrapping_sub(0xA);
                        self.phase = Phase::Drawn;
                    }
                }
                Phase::Drawn => {
                    if api.word(HUNDREDTHS) < 2 {
                        return Some(Waits::Hundredths); // 0x0852A
                    }
                    self.steps = self.steps.wrapping_sub(1);
                    self.width = self.width.wrapping_add(0xA);
                    if self.steps.cast_signed() <= 0 {
                        let (surface, screen) = (pixels(api), global(api, SCREEN));
                        helpers::movmem(api, surface, screen, 0xA000); // 0x08550
                        return None;
                    }
                    api.set_word(HUNDREDTHS, 0); // 0x084EB
                    self.phase = Phase::Even;
                }
            }
        }
    }
}

/// The wipe off the screen between two of its turns: what `0795h:0C0Ch`
/// keeps in its frame and its registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WipeOut {
    /// BP−4: the screen, where the even rows' strip is cleared.
    left: Far,
    /// BP−8: where on the screen the odd rows' strip is cleared.
    right: Far,
    /// SI: the strip's width.
    width: u16,
    /// DI: the steps left.
    steps: u16,
    phase: Phase,
}

/// `0x08562`–`0x08582`: the wipe off the screen as far as its first
/// wait, the retrace ahead of the first strip. The first step's time
/// begins.
pub(crate) fn begin_out(api: &mut dyn Engine) -> WipeOut {
    let screen = global(api, SCREEN);
    api.set_word(HUNDREDTHS, 0); // 0x08582
    WipeOut {
        left: screen,
        right: screen.at(0x276),
        width: 0xA,
        steps: 0x20,
        phase: Phase::Even,
    }
}

impl WipeOut {
    /// Goes on as far as the next wait that is not over, and says which it
    /// is; `None` once the last step is over and the screen's `A000h`
    /// bytes are cleared whole (`0x085C0`–`0x085CD`). Every retrace it
    /// waited for comes off `retraces`, the ones that have come since the
    /// turn before.
    pub(crate) fn turn(&mut self, api: &mut dyn Engine, retraces: &mut u8) -> Option<Waits> {
        loop {
            match self.phase {
                Phase::Even | Phase::Odd => {
                    let Some(left) = retraces.checked_sub(1) else {
                        return Some(Waits::Retrace);
                    };
                    *retraces = left;
                    if self.phase == Phase::Even {
                        screen::clear_strip(api, self.left, self.width); // 0x0858F
                        self.phase = Phase::Odd;
                    } else {
                        screen::clear_strip(api, self.right, self.width); // 0x0859E
                        self.right.off = self.right.off.wrapping_sub(0xA);
                        self.phase = Phase::Drawn;
                    }
                }
                Phase::Drawn => {
                    if api.word(HUNDREDTHS) < 2 {
                        return Some(Waits::Hundredths); // 0x085B1
                    }
                    self.steps = self.steps.wrapping_sub(1);
                    self.width = self.width.wrapping_add(0xA);
                    if self.steps.cast_signed() <= 0 {
                        let screen = global(api, SCREEN);
                        helpers::setmem(api, screen, 0, 0xA000); // 0x085CD
                        return None;
                    }
                    api.set_word(HUNDREDTHS, 0); // 0x08582
                    self.phase = Phase::Even;
                }
            }
        }
    }
}

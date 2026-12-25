//! How a title's room logic meets the runtime.
//!
//! The program's main loop calls the handler of the room in its room word
//! through a table of far pointers (in *Das Telekommando kehrt zurück*
//! `0x0662`–`0x067A`, the table at `DS:250Ch`); the handler enters, runs
//! its own frame loop until the room word names another room, and leaves.
//! Here the loop is turned inside out once: a room's [`Logic`] has the
//! handler's `enter`, the `frame` the runtime calls once per picture, and
//! its `leave`, run in the order the original runs them.
//!
//! A handler may hand the engine routines of its own as far pointers —
//! into an object's record at `+18h`, where the engine finds the routine to
//! call when the object is spoken to — and the engine calls them with one
//! word. They live in the handler's segment, so a room's logic answers for
//! them by offset ([`Logic::callback`]).

use super::Api;

/// Where a turn of a [`Sequence`] ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Turn {
    /// At a wait for the screen's next retrace (`1383h:019Ah`).
    Retrace,
    /// At the end of the turn of the handler's loop the sequence was a part
    /// of, with what [`Logic::frame`] would answer there.
    Over(bool),
}

/// What a handler does inside one turn of its loop that waits for the
/// screen, taken apart at the waits: what it keeps on its stack across them
/// lies here. The first turn starts it, each of the others follows a
/// retrace. The last runs the rest of the turn of the handler's loop as
/// well, which the original comes to without a picture between.
pub(crate) trait Sequence: Send {
    /// As far as the next wait, or the end.
    fn turn(&mut self, api: &mut dyn Api) -> Turn;
}

/// The logic of one routine of the table of rooms: a room's, or that of
/// a routine of the table that is no room, which may have no loop and
/// hands the engine no routine of its own.
#[derive(Clone, Copy)]
pub(crate) struct Logic {
    /// Everything before the frame loop.
    pub enter: fn(&mut dyn Api),
    /// The head of a turn of the frame loop, up to where the handler calls
    /// the shared dispatcher (in *Das Telekommando kehrt zurück*
    /// `05C7h:16EFh`): `true` where it calls it and [`Self::frame`]
    /// follows on that, `false` where it calls none. The call lies between
    /// two parts since the options may open inside it, which stay up for
    /// many pictures: the rest of the turn comes when they have closed.
    pub head: fn(&mut dyn Api) -> bool,
    /// The rest of a turn of the frame loop; `false` when the room word
    /// has moved on and the handler leaves.
    pub frame: fn(&mut dyn Api) -> bool,
    /// Everything after the frame loop.
    pub leave: fn(&mut dyn Api),
    /// A routine of the room's own, by its offset in the handler's
    /// segment, called with the word at its `[bp+6]`; `false` for an
    /// offset the room has no routine at. The routine answers nothing:
    /// after each of the engine's calls (`0x4DAD`, `0x4F13`, `0x4FFD`,
    /// `0x507F`, `0x5134`, `0x559C` through `[2EA0h]`, and `0x646B`) `AX`
    /// is loaded anew before it is read.
    pub callback: fn(&mut dyn Api, u16, u16) -> bool,
}

impl Logic {
    /// A turn of the frame loop as a whole, over an engine whose options
    /// run from their call to their end.
    #[cfg(test)]
    pub(crate) fn turn(&self, api: &mut dyn Api) -> bool {
        if (self.head)(api) {
            api.dispatch();
        }
        (self.frame)(api)
    }
}

/// The head of the turn most handlers have: the input polled
/// (`102Ch:01B0h`), and the dispatcher called.
pub(crate) fn polled(api: &mut dyn Api) -> bool {
    api.input_poll();
    true
}

/// The head of the turn of a routine that calls no dispatcher.
pub(crate) fn no_head(_api: &mut dyn Api) -> bool {
    false
}

/// The callback of a room that hands the engine no routine of its own.
pub(crate) fn no_callback(_api: &mut dyn Api, _off: u16, _code: u16) -> bool {
    false
}

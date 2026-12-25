//! A title's logic, run case by case against a stand-in engine and
//! digested.
//!
//! A case is one entry point of the original logic and one set of inputs:
//! the entry, the routine's address, and what the data segment and the
//! engine hold when it runs. An entry is a routine of the program's table
//! of rooms (`L<slot>h`: a room's handler, or one of the table's routines
//! that are no rooms), a routine a handler hands the engine as a far
//! pointer (`L<slot>k`), or a routine that belongs to no slot and is named
//! by its address alone (`G`): one the rooms share, the program's main
//! routine, one of the saved game's. A title keeps
//! its cases in the crate's `tests/`, one head line each; they are inputs,
//! not data of the game. For each, [`Recording`] runs the logic against an
//! [`Api`] that writes down every call (target, argument words) and keeps
//! the data segment as a plain 64 KiB image taken from the program's
//! `DGROUP`, and the case's digest folds in what the logic did: the calls
//! in order, the bytes it changed, and how it ended. The title holds the
//! digests against its table in `tests/digests/`, where every line is
//! anchored to the original routine run on the same inputs and traced the
//! same way. Where the program has each routine is the title's
//! ([`Routines`]).
//!
//! A head's keys, each a list of `:`-separated hexadecimal fields joined
//! by commas:
//!
//! - `frames=n` (decimal): the engine asks for an exit at the `n`th poll,
//!   by writing `FFh` to the room word; the write is the engine's and is
//!   no part of the diff.
//! - `set=addr:byte`, `wset=addr:word`: what the data segment holds
//!   before the routine runs.
//! - `rset=id:off:byte`, `rwset=id:off:word`: a field of the record a
//!   lookup of `id` answers with.
//! - `ret=seg:off:v`: what that engine routine answers in `AX`, every
//!   time; every other routine answers 0.
//! - `byarg=seg:off:arg:v`: what it answers when it is called with the
//!   one word `arg`, ahead of its `ret=`.
//! - `second=seg:off:v`: what it answers at its second call and at no
//!   other, for logic that asks the same routine twice and goes on only
//!   where the answers differ.
//! - `dx=seg:off:v`: the high word of its answer, where the logic reads
//!   the answer as a pair (`DX:AX`).
//! - `absent=seg:off:id`: that lookup answers null for that id.
//! - `poke=n:addr:word` (`n` decimal): a word the engine writes at the
//!   `n`th poll.
//! - `oncall=seg:off:n:addr:word` (`n` decimal): a word the engine writes
//!   at the `n`th call of that routine and at every later one, for a loop
//!   that waits on a word without polling.
//!   For a routine the program calls through its table of rooms,
//!   `seg:off` is the address the table's slot holds.
//! - `fset=seg:off:word`: what a word outside the data segment holds
//!   before the routine runs, such as the random routine's own state.
//! - `clock=cx:dx`: the two words the DOS time request stores; both are
//!   zero without it.
//! - `framefill=byte`: what every byte of the routine's stack frame holds
//!   before the routine stores to it; 0 without the key.
//! - `loaded=lo:hi:off:seg`: what a load of a file leaves in the
//!   descriptor it is handed, one set per load in the order of the calls:
//!   the file's length at `+51h`:`+53h` and the far pointer to its bytes
//!   at `+59h`:`+5Bh`. Without a set the descriptor stays as it is. What
//!   the bytes are is an `oncall=` on the load, for a file read into the
//!   data segment.
//! - `args=w,…`: the words the routine itself is called with.
//!
//! A record lookup of id `n` answers `(4000h + 4n):0000`, a window of 64
//! bytes of its own, so a record's fields land where the diff can name
//! them. The answers follow from the head alone, which is what lets a
//! digest of our run be held against one of the original's.
//!
//! Two kinds of head are left out, because the two runs would differ
//! over them for reasons that are no part of the logic. A head does not
//! aim a far pointer into the stack segment `9000h`: where in its frame a
//! routine has a buffer is not modeled, so a store through such a pointer
//! would land on the buffer in one run and beside it in the other. And a
//! head does not put a word across the end of a segment: an 8086 wraps
//! such an access within the segment, as the stand-in does, a later
//! processor faults on it, and the run the original is traced in does
//! neither.
//!
//! Seven routines do their work here instead of answering from the head,
//! because the logic reads what they leave behind: the random routine
//! advances its state and answers from it, the routine that seeds it
//! stores the state it is handed, the two memory routines fill and copy,
//! the palette scaler scales, the time request stores the head's two
//! words, and the long shift answers the low word of the pair it is
//! handed, shifted. Each does on the stand-in's memory what the body
//! of the original does on its own. The shift takes its operands in
//! registers; its call line names them as the words `AX`, `DX` and `CL`.
//!
//! A call through a far pointer the logic has read from a record or from
//! the program's table of rooms goes to no fixed routine; its line is
//! written `indirect`, with the pointer's two words ahead of the argument
//! words.
//!
//! The stack frame a routine builds its buffers in ([`Api::frame_ptr`]) is
//! a segment of its own. A far pointer into it is written `stk,stk` in a
//! call, and its bytes are no part of the diff: where the frame lies and
//! what a routine leaves in it says nothing about the logic. What it
//! hands on does: the colors the palette loader is called with follow its
//! argument words after a `;`, and so do, for the text a panel is handed,
//! its first byte and how far under the frame's base it lies. The buffer a
//! path is built in and the descriptor a file is loaded through are
//! followed by that distance as well, and the descriptor by its four
//! words at `+55h` to `+5Bh` as they stand at the call, each after a `/`.
//! Under `framefill=` the path's line has those four words too, and a
//! copy's line the distance of each of its pointers into the frame. The locals
//! a routine keeps in registers and in its frame ([`Api::local`]) are no
//! part of it either, and start at zero. So three things are held by the
//! reading of the listing alone and by no case: which slot a local has, a
//! clearing of one that nothing was stored to before, and, for every
//! buffer without a distance in its call, how far under the frame's base
//! it lies.
//!
//! Every call line ends in `@` and eight digits, the low half of FNV-1a 64
//! over the diff as it stands at that call, so whether a store comes
//! before a call or after it is part of what is digested.
//!
//! One case and what it digests:
//!
//! ```text
//! case L0h_0b06_0002 0b06:0002 frames=2 rset=8c:2:1 wset=2f98:1,2f9a:0,3388:5,338e:ff9d
//!   call 05c7:0009() @84222325
//!   call 05c7:0157(0000,0001) @84222325
//!   call 03f1:0433(008c) @84222325
//!   …
//!   call 05c7:0129() @a9b0862f
//!   …
//!   diff 3388:05>01 3396:00>5b 3397:00>1a
//!   end returned frames=2
//! ```

use super::logic::Logic;
use super::{Api, Far};
use crate::num;
pub(crate) use crate::titles::trace_case::{Case, Outcome, hex, parse};
use std::collections::BTreeMap;

/// Where a title's program has the engine routines the logic calls, as the
/// trace writes them (`seg:off`, lower case), one per [`Api`] method.
pub(crate) struct Routines {
    pub room_call: &'static str,
    pub save_write: &'static str,
    pub song_setup: &'static str,
    pub relocate_table: &'static str,
    pub sprite_state: &'static str,
    pub heap_allocate: &'static str,
    pub palette_block: &'static str,
    pub end_finish: &'static str,
    pub end_display: &'static str,
    pub surface_clear: &'static str,
    pub save_load: &'static str,
    pub file_read: &'static str,
    pub file_open: &'static str,
    pub string_compare: &'static str,
    pub sound_entry: &'static str,
    pub load_panel_data: &'static str,
    pub engine_start: &'static str,
    pub file_close: &'static str,
    pub file_write: &'static str,
    pub file_create: &'static str,
    pub restore_slot: &'static str,
    pub random_seed: &'static str,
    pub string_length: &'static str,
    pub load_file: &'static str,
    pub make_path: &'static str,
    pub heap_release: &'static str,
    pub tiles_test: &'static str,
    pub tiles_set: &'static str,
    pub song_lookup: &'static str,
    pub terminate: &'static str,
    pub visit_setup: &'static str,
    pub visit_enter: &'static str,
    pub visit_finish_entry: &'static str,
    pub dispatch: &'static str,
    pub frame_pass: &'static str,
    pub visit_leave: &'static str,
    pub objs_save_state: &'static str,
    pub slot_unload: &'static str,
    pub default_response: &'static str,
    pub pair_response: &'static str,
    pub fixed_response: &'static str,
    pub input_poll: &'static str,
    pub obj_find: &'static str,
    pub obj_invalidate: &'static str,
    pub obj_frame: &'static str,
    pub hotspot_follow: &'static str,
    pub figure_face: &'static str,
    pub inv_has: &'static str,
    pub dialogue_start: &'static str,
    pub effect_play: &'static str,
    pub graphics_load: &'static str,
    pub graphics_free: &'static str,
    pub walker_snap: &'static str,
    pub walker_walk_to: &'static str,
    pub pointer_show: &'static str,
    pub random: &'static str,
    pub dos_time: &'static str,
    pub node_block: &'static str,
    pub node_open: &'static str,
    pub region_add: &'static str,
    pub region_remove: &'static str,
    pub player_pose_begin: &'static str,
    pub player_pose_end: &'static str,
    pub inv_give: &'static str,
    pub inv_take: &'static str,
    pub cancel_action: &'static str,
    pub randomize_digits: &'static str,
    pub select_substitutions: &'static str,
    pub dialogue_at: &'static str,
    pub pointer_shape_resync: &'static str,
    pub room_redraw: &'static str,
    pub dialogue_paint: &'static str,
    pub panel_refresh: &'static str,
    pub pointer_hide: &'static str,
    pub pointer_unfreeze: &'static str,
    pub tiles_encode: &'static str,
    pub tiles_copy: &'static str,
    pub surface_select: &'static str,
    pub setmem: &'static str,
    pub pal_set: &'static str,
    pub rect_fill: &'static str,
    pub movmem: &'static str,
    pub palette_scale: &'static str,
    pub wait_retrace: &'static str,
    pub timer_check: &'static str,
    pub sprite_draw: &'static str,
    pub screen_copy: &'static str,
    pub tiles_mark: &'static str,
    pub key_flush: &'static str,
    pub effects_stop: &'static str,
    /// The main loop's room word, which the stand-in sets to `FFh` when it
    /// asks for an exit, as the engine does after `frames` pictures.
    pub exit_word: u16,
    /// The low word of the double word the random routine keeps in its own
    /// code segment.
    pub random_state: Far,
    pub room_load: &'static str,
    pub objs_restore_state: &'static str,
    pub entry_wipe: &'static str,
    pub entry_transition: &'static str,
    pub song_start: &'static str,
    pub heap_available: &'static str,
    pub shift_right_signed: &'static str,
    pub song_fade: &'static str,
    pub exit_wipe: &'static str,
    pub exit_transition: &'static str,
    pub song_stop: &'static str,
    pub present_tiles: &'static str,
    pub tiles_clear: &'static str,
    pub panel_register: &'static str,
    pub walker_restore: &'static str,
    pub dialogue_setup: &'static str,
    pub room26_go: &'static str,
    pub room28_go: &'static str,
    pub object_call: &'static str,
    pub options: &'static str,
    pub queue_line: &'static str,
    pub record_find: &'static str,
    pub dialogue_input: &'static str,
    pub panel_input: &'static str,
    pub timer_period: &'static str,
    pub format_status: &'static str,
    pub panel_status: &'static str,
    pub dialogue_tick: &'static str,
    pub advance_objects: &'static str,
    pub advance_walkers: &'static str,
    pub panel_suspend: &'static str,
}

/// What the runner needs of a title: its routines' addresses, which
/// logic each slot of the table of rooms has, and its routines that are
/// entered at their own addresses.
pub(crate) struct TraceTitle {
    pub routines: &'static Routines,
    pub logic: fn(u16) -> Option<Logic>,
    /// A routine entered at its own address whose caller reads what it
    /// answers in `AX`, run by segment, offset and argument words; `None`
    /// for an address the title has none at. Its end line is followed by
    /// ` ax=` and the answer.
    pub function: fn(&mut dyn Api, u16, u16, &[u16]) -> Option<u16>,
    /// The other routines entered at their own addresses, such as those
    /// the rooms share, run the same way; `false` for an address the title
    /// has none at, or none that takes that many words.
    pub shared: fn(&mut dyn Api, u16, u16, &[u16]) -> bool,
}

/// `oncall=`: a word the engine writes from one call of a routine onward.
struct Signal {
    target: String,
    remaining: u32,
    address: u16,
    value: u16,
}

/// The stand-in engine.
pub(crate) struct Recording {
    /// Where the title's program has the engine's routines.
    routines: &'static Routines,
    ds: Vec<u8>,
    dgroup: u16,
    /// The program's image, for what a write outside `DGROUP` overwrites.
    image: Vec<u8>,
    /// Bytes written outside `DGROUP`, by physical address: first value
    /// and last.
    far: BTreeMap<usize, (u8, u8)>,
    /// The handler's own locals (see `Api::local`).
    locals: [u16; 8],
    /// First value of every byte the logic wrote, by address.
    written: BTreeMap<u16, u8>,
    calls: Vec<String>,
    /// `framefill=`: what a byte of the frame holds before a store to it.
    framefill: Option<u8>,
    /// `loaded=`: what the loads to come leave in their descriptors.
    loaded: std::collections::VecDeque<[u16; 4]>,
    rets: BTreeMap<String, u16>,
    by_arg: BTreeMap<String, u16>,
    /// `dx=`: the high word of a routine's answer, by routine.
    high: BTreeMap<String, u16>,
    /// `second=`: what a routine answers at its second call alone, and
    /// whether its first call has been made.
    second: BTreeMap<String, (bool, u16)>,
    signals: Vec<Signal>,
    clock: [u16; 2],
    frames: u32,
    frame: u32,
    pokes: Vec<(u32, u16, u16)>,
    /// `absent=seg:off:id`: that record routine answers null for that id.
    absent: Vec<(String, u16)>,
}

/// The physical address of the window a lookup of `id` answers with.
const WINDOWS: usize = 0x40000;
/// A window's size.
const WINDOW: usize = 64;

/// The segment of the handler's stack frame: one of its own, so that a
/// buffer in the frame is never a record's window.
const STACK: u16 = 0x9000;
/// The most calls a case may record. No case of the original comes to a
/// hundredth of it; logic that never leaves a loop would otherwise record
/// calls until memory is gone.
const CALL_LIMIT: usize = 100_000;

impl Recording {
    /// A stand-in over the program's data segment, with the case's inputs
    /// applied.
    pub(crate) fn new(routines: &'static Routines, image: &[u8], dgroup: u16, case: &Case) -> Self {
        let at = usize::from(dgroup) * 16;
        let mut ds = vec![0u8; 0x10000];
        let n = image.len().saturating_sub(at).min(0x10000);
        ds[..n].copy_from_slice(&image[at..at + n]);
        let mut r = Recording {
            routines,
            ds,
            dgroup,
            image: image.to_vec(),
            far: BTreeMap::new(),
            locals: [0; 8],
            written: BTreeMap::new(),
            calls: Vec::new(),
            framefill: case.params.get("framefill").map(|v| num::low8(hex(v))),
            loaded: std::collections::VecDeque::new(),
            rets: BTreeMap::new(),
            by_arg: BTreeMap::new(),
            high: BTreeMap::new(),
            second: BTreeMap::new(),
            signals: Vec::new(),
            clock: [0; 2],
            frames: case
                .params
                .get("frames")
                .map_or(2, |v| v.parse().unwrap_or(2)),
            frame: 0,
            pokes: Vec::new(),
            absent: Vec::new(),
        };
        for (k, v) in &case.params {
            for p in v.split(',') {
                let q: Vec<&str> = p.split(':').collect();
                match k.as_str() {
                    "loaded" if q.len() == 4 => {
                        r.loaded
                            .push_back([hex(q[0]), hex(q[1]), hex(q[2]), hex(q[3])]);
                    }
                    "oncall" if q.len() == 5 => r.signals.push(Signal {
                        target: format!("{:04x}:{:04x}", hex(q[0]), hex(q[1])),
                        remaining: q[2].parse().unwrap_or(1),
                        address: hex(q[3]),
                        value: hex(q[4]),
                    }),
                    "fset" if q.len() == 3 => {
                        let at = (usize::from(hex(q[0])) * 16 + usize::from(hex(q[1]))) & 0xF_FFFF;
                        for (i, b) in hex(q[2]).to_le_bytes().into_iter().enumerate() {
                            r.far.insert(at + i, (b, b));
                        }
                    }
                    "byarg" if q.len() == 4 => {
                        let key = format!("{:04x}:{:04x}({:04x})", hex(q[0]), hex(q[1]), hex(q[2]));
                        r.by_arg.insert(key, hex(q[3]));
                    }
                    "clock" if q.len() == 2 => r.clock = [hex(q[0]), hex(q[1])],
                    "set" if q.len() == 2 => r.ds[usize::from(hex(q[0]))] = num::low8(hex(q[1])),
                    "wset" if q.len() == 2 => r.poke(hex(q[0]), hex(q[1])),
                    "ret" if q.len() == 3 => {
                        let name = format!("{:04x}:{:04x}", hex(q[0]), hex(q[1]));
                        r.rets.insert(name, hex(q[2]));
                    }
                    "rset" | "rwset" if q.len() == 3 => {
                        let at = WINDOWS + usize::from(hex(q[0])) * WINDOW + usize::from(hex(q[1]));
                        let n = if k == "rset" { 1 } else { 2 };
                        for (i, b) in hex(q[2]).to_le_bytes().into_iter().take(n).enumerate() {
                            r.far.insert(at + i, (b, b));
                        }
                    }
                    "dx" if q.len() == 3 => {
                        let name = format!("{:04x}:{:04x}", hex(q[0]), hex(q[1]));
                        r.high.insert(name, hex(q[2]));
                    }
                    "second" if q.len() == 3 => {
                        let name = format!("{:04x}:{:04x}", hex(q[0]), hex(q[1]));
                        r.second.insert(name, (false, hex(q[2])));
                    }
                    "absent" if q.len() == 3 => {
                        let name = format!("{:04x}:{:04x}", hex(q[0]), hex(q[1]));
                        r.absent.push((name, hex(q[2])));
                    }
                    "poke" if q.len() == 3 => {
                        r.pokes
                            .push((q[0].parse().unwrap_or(0), hex(q[1]), hex(q[2])));
                    }
                    _ => {}
                }
            }
        }
        r
    }

    /// Where a far pointer points: an offset into `DGROUP`, whichever
    /// segment word reaches it, or else a physical address. Segment times
    /// sixteen plus offset wraps at one megabyte, as it does on the 8086.
    fn place(&self, at: Far) -> Result<u16, usize> {
        let a = (usize::from(at.seg) * 16 + usize::from(at.off)) & 0xF_FFFF;
        let base = usize::from(self.dgroup) * 16;
        match a.checked_sub(base).map(u16::try_from) {
            Some(Ok(offset)) => Ok(offset),
            _ => Err(a),
        }
    }

    /// A word the engine writes: no part of the diff.
    fn poke(&mut self, addr: u16, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.ds[usize::from(addr)] = lo;
        self.ds[usize::from(addr.wrapping_add(1))] = hi;
    }

    /// A byte the logic writes.
    fn write(&mut self, addr: u16, v: u8) {
        let old = self.ds[usize::from(addr)];
        self.written.entry(addr).or_insert(old);
        self.ds[usize::from(addr)] = v;
    }

    /// Notes a call and answers it by the head's rule: what `byarg=` names
    /// for its one argument, else what `ret=` names for its target, else 0.
    fn call(&mut self, name: &str, args: &[u16]) -> u16 {
        self.call_with(name, args, "")
    }

    /// [`Self::call`] for a routine whose far-pointer argument names bytes
    /// that belong to the call: `content` follows the argument words.
    fn call_with(&mut self, name: &str, args: &[u16], content: &str) -> u16 {
        // What the logic has changed up to this call is part of the call.
        let state = state_of(&self.diff());
        let slot = if let [off, seg] = args
            && name == self.routines.room_call
        {
            Some(format!("{seg:04x}:{off:04x}"))
        } else {
            None
        };
        for signal in &mut self.signals {
            if signal.target == slot.as_deref().unwrap_or(name) {
                signal.remaining = signal.remaining.saturating_sub(1);
                if signal.remaining == 0 {
                    // The engine's write: no part of the diff.
                    let [lo, hi] = signal.value.to_le_bytes();
                    self.ds[usize::from(signal.address)] = lo;
                    self.ds[usize::from(signal.address.wrapping_add(1))] = hi;
                }
            }
        }
        let mut a: Vec<String> = args.iter().map(|w| format!("{w:04x}")).collect();
        for (i, pair) in args.windows(2).enumerate() {
            if pair[1] == STACK {
                a[i] = "stk".into();
                a[i + 1] = "stk".into();
            }
        }
        let plain = format!("{name}({})", a.join(","));
        let call = format!("{name}({}{content}) @{state:08x}", a.join(","));
        let answer = self
            .by_arg
            .get(&plain)
            .or_else(|| self.rets.get(name))
            .copied()
            .unwrap_or(0);
        self.calls.push(call);
        assert!(
            self.calls.len() <= CALL_LIMIT,
            "more than {CALL_LIMIT} calls: the logic does not return"
        );
        if let Some((seen, value)) = self.second.get_mut(name) {
            if *seen {
                let v = *value;
                self.second.remove(name);
                return v;
            }
            *seen = true;
        }
        answer
    }

    /// A lookup of a record by id: the routine's `ret=` as an offset in
    /// segment 0, null for an id the head names `absent=`, and else the
    /// id's own window.
    fn record_lookup(&mut self, name: &str, id: u16) -> Far {
        self.call(name, &[id]);
        match self.rets.get(name) {
            Some(&v) => Far { off: v, seg: 0 },
            None if self.absent.iter().any(|(n, i)| n == name && *i == id) => Far::NULL,
            None => Far {
                off: 0,
                seg: 0x4000u16.wrapping_add(id.wrapping_mul(4)),
            },
        }
    }

    /// The bytes changed, ordered by physical address: `DS` offsets for
    /// `DGROUP`, `recN+off` for the window a looked-up record `N` stands
    /// in, `physNNNNN` elsewhere.
    pub(crate) fn diff(&self) -> String {
        let base = usize::from(self.dgroup) * 16;
        // Ids up to FFFh: segments 4000h to 7FFCh.
        let windows = WINDOWS..0x8_0000;
        let mut all: Vec<(usize, String)> = self
            .far
            .iter()
            .filter(|&(&at, (old, new))| old != new && !in_frame(at))
            .map(|(&a, (old, new))| {
                let name = if windows.contains(&a) {
                    format!(
                        "rec{:x}+{:x}",
                        (a - WINDOWS) / WINDOW,
                        (a - WINDOWS) % WINDOW
                    )
                } else {
                    format!("phys{a:05x}")
                };
                (a, format!("{name}:{old:02x}>{new:02x}"))
            })
            .collect();
        all.extend(
            self.written
                .iter()
                .filter(|&(&a, &old)| old != self.ds[usize::from(a)])
                .map(|(&a, &old)| {
                    (
                        base + usize::from(a),
                        format!("{a:04x}:{old:02x}>{:02x}", self.ds[usize::from(a)]),
                    )
                }),
        );
        all.sort_by_key(|&(a, _)| a);
        all.into_iter()
            .map(|(_, t)| t)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Whether a physical address lies in the handler's stack frame.
fn in_frame(at: usize) -> bool {
    let base = usize::from(STACK) * 16;
    (base..base + 0x1_0000).contains(&at)
}

/// The low half of FNV-1a 64 over a diff text: what a call line says of the
/// bytes changed so far.
fn state_of(diff: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in diff.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h & 0xFFFF_FFFF
}

mod recording;

/// Runs one case; `None` for an entry the title's logic has no routine
/// for.
pub(crate) fn run_case(
    title: &TraceTitle,
    image: &[u8],
    dgroup: u16,
    case: &Case,
) -> Option<Outcome> {
    let mut api = Recording::new(title.routines, image, dgroup, case);
    let parts: Vec<&str> = case.entry.split('_').collect();
    let head = parts.first()?;
    let off = hex(parts.get(2)?);
    let args: Vec<u16> = case
        .params
        .get("args")
        .map(|a| a.split(',').map(hex).collect())
        .unwrap_or_default();
    if *head == "G" {
        let seg = hex(parts.get(1)?);
        if let Some(ax) = (title.function)(&mut api, seg, off, &args) {
            return Some(Outcome {
                diff: api.diff(),
                end: format!("returned frames={} ax={ax:04x}", api.frame),
                calls: api.calls,
            });
        }
        if !(title.shared)(&mut api, seg, off, &args) {
            return None;
        }
        return Some(Outcome {
            diff: api.diff(),
            end: format!("returned frames={}", api.frame),
            calls: api.calls,
        });
    }
    let (room, kind) = head.strip_prefix('L')?.split_at(head.len().checked_sub(2)?);
    let logic = (title.logic)(room.parse().ok()?)?;
    match kind {
        "h" => {
            (logic.enter)(&mut api);
            let mut guard = 0;
            while logic.turn(&mut api) && guard < 1000 {
                guard += 1;
            }
            (logic.leave)(&mut api);
        }
        "k" => {
            if !(logic.callback)(&mut api, off, args.first().copied().unwrap_or(0)) {
                return None;
            }
        }
        _ => return None,
    }
    Some(Outcome {
        diff: api.diff(),
        end: format!("returned frames={}", api.frame),
        calls: api.calls,
    })
}

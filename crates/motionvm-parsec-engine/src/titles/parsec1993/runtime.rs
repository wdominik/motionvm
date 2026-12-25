//! The runtime behind the boundary: the library as the logic meets it.
//!
//! The title's logic is the original's compiled C, written against
//! [`Api`]; an [`Adventure`] is what answers it. It keeps a copy of the
//! program's `DGROUP`, which the logic reads and writes by address, the
//! frames the logic's routines build their buffers in, and the screen and
//! its colors. Nothing of the program is executed: a routine of the
//! library is either built here, from its listing, or reports itself as
//! not built ([`Adventure::unbuilt`]) and answers nothing.

mod boundary;
mod colors;
mod cursor;
mod dialogue;
mod draw;
mod ending;
mod files;
mod font;
mod graphics;
mod heap;
mod helpers;
mod input;
mod mouse;
mod music;
mod objects;
mod options;
mod panel;
mod panel_file;
mod paths;
mod picture;
mod present;
mod random;
mod regions;
mod riddle;
mod rings;
mod room;
mod scale;
mod screen;
mod song_clock;
pub(crate) mod sound;
mod sprites;
mod start;
mod surface;
mod textbox;
mod tiles;
mod timer;
pub(crate) mod title;
mod walkers;
mod wipe;
mod words;

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

use motionvm_playable::{Button, Diagnostic, ExactDuration, KeyPress};
use motionvm_render::{Framebuffer, Palette};

use self::ending::Ending;
use super::{Api, Far, Logic, Sequence, Turn};
use crate::error::Result;
use crate::exe::Image;
use crate::music_sink::MusicSink;
use crate::titles::pc::{BIOS_TICKS_PER_DAY, PIT_HZ, RETRACE_DEN, RETRACE_NUM};

/// The screen: mode 13h.
const SCREEN: (u16, u16) = (320, 200);
/// How far under its caller's a routine's frame lies here. The original's
/// frames lie where its calls leave the stack; the logic keeps no address
/// of one beyond the call it builds a buffer for, so the frames here are
/// evenly spaced and wide enough for the largest buffer, 200 bytes.
const FRAME_STEP: u16 = 0x300;
/// `[006Fh]`: the segment of the program's prefix, as the start-up code
/// leaves it. The main routine and the visit take it into the statistics
/// of the memory used (`0x0611`, `0x5D03`).
const PREFIX: u16 = 0x6F;
/// The handler's locals: more than any handler keeps.
const LOCALS: usize = 16;

/// What a title on this generation brings to the runtime.
pub(crate) struct Build {
    /// The game program's name and the length it unpacks to.
    pub program: (&'static str, usize),
    /// The segment of the program's stack, as its header has it.
    pub stack: u16,
    /// The base of the main routine's frame.
    pub base: u16,
    /// A routine of the title's own, by segment and offset, with the words
    /// it is called with; `false` for an address there is none at.
    pub routine: fn(&mut dyn Api, u16, u16, &[u16]) -> bool,
    /// Image offset of the word the heap fills a new block with
    /// (`187Ah:0034h`).
    pub heap_fill: usize,
    /// The bytes `187Ah:0870h` answers as free: a machine's, fixed here.
    pub free_memory: u32,
    /// How often the options' dissolve draws, each time they open: as
    /// often as the machine the program runs on can in the second it takes
    /// (`0x08C2A`–`0x08C76`). The number is that machine's, not the
    /// game's.
    pub dissolve_draws: u32,
    /// The screen's mode before the program sets its own, which the
    /// library's start keeps at `[00B0h]`: that machine's, text mode 3.
    pub mode_before: u16,
    /// The segment of the program's prefix, which the start-up code keeps
    /// at `[006Fh]`: where that machine loaded the program.
    pub prefix: u16,
    /// The saved game's name (`DS:1244h`), and its file as the title
    /// program writes it for a new game.
    pub saved: &'static str,
    /// See [`Self::saved`].
    pub fresh: &'static [u8],
    /// The saved game written as soon as it is taken, and the program's
    /// memory left as it was.
    pub keep: fn(&mut dyn Api),
    /// The logic of a slot of the table of rooms.
    pub logic: fn(u16) -> Option<Logic>,
    /// Whether a slot of that table is a place a host may ask for.
    pub place: fn(u16) -> bool,
    /// The word of the room the main loop calls next.
    pub room: u16,
    /// Names the next room for a host's jump, by the way in asked for or,
    /// without one, by one the game has, as a room does that names
    /// another.
    pub send: fn(&mut dyn Api, u16, Option<u16>),
    /// The logic a far pointer to a room's own routine leads to.
    pub owner: fn(Far) -> Option<Logic>,
    /// The main routine up to its loop, given the argument count and the
    /// arguments; what it answers is handed to [`Self::end`].
    pub begin: fn(&mut dyn Api, u16, Far) -> bool,
    /// The main loop's test: the room whose handler it calls next, or
    /// `None` when the loop is over.
    pub next: fn(&mut dyn Api) -> Option<u16>,
    /// What the word the loop ended on asks for ahead of [`Self::end`].
    pub ending: fn(&mut dyn Api),
    /// The main routine from there on.
    pub end: fn(&mut dyn Api, bool) -> u16,
}

/// One routine's frame.
#[derive(Debug, Clone)]
struct Frame {
    /// Its base, the `BP` its buffers are counted down from.
    base: u16,
    /// The words a handler keeps across its loop.
    locals: [u16; LOCALS],
}

/// The library's state.
pub(crate) struct Adventure {
    /// What the title brings.
    build: &'static Build,
    /// The game program, read as data.
    image: Image,
    /// The program's own memory from the start of `DGROUP` to the end of
    /// its stack segment, which lies inside the 64 KiB `DS` reaches: as
    /// the image has it and the run has left it.
    low: Vec<u8>,
    /// The segment of `DGROUP` in an image laid out for base 0.
    dgroup: u16,
    /// The install's directory, which the program's paths start from.
    root: PathBuf,
    /// The directory of the files the program and the programs run
    /// before it write beside it, the saved game.
    saves: Option<PathBuf>,
    /// The saved game's file as the title program writes it for a new
    /// game, read in place of the one in [`Self::saves`].
    fresh: Option<Vec<u8>>,
    /// The files the program has created and not closed, by their handles.
    written: BTreeMap<u16, std::fs::File>,
    /// Whether the start finds a machine without a sound card, for a test
    /// that looks at the picture alone.
    #[cfg(test)]
    pub(crate) silent: bool,
    /// The far heap.
    heap: heap::Heap,
    /// The marks of the tiles the screen is brought up to date by.
    tiles: tiles::Map,
    /// The mouse's driver.
    mouse: Mouse,
    /// What the BIOS has for the key whose interrupt is running.
    typing: Option<u16>,
    /// The interrupt vectors the program has set.
    vectors: BTreeMap<u8, Far>,
    /// See [`Adventure::options_inside`].
    #[cfg(test)]
    inside: Option<fn(&mut Adventure, u32)>,
    /// The surface the drawing routines draw on.
    target: surface::Target,
    /// What the timer's handler keeps between two interrupts.
    timer: timer::Timer,
    /// The record the timer counts into, once one is registered
    /// (`11DBh:170Fh`).
    timed: Option<Far>,
    /// The timer's slot for the pointer's callback, once it is registered
    /// (`11DBh:1402h`).
    slot: Option<timer::Slot>,
    /// The sound drivers' side.
    pub(crate) sound: sound::Sound,
    /// Whether the program waits for a song to fade ([`music::fade`]).
    fading: bool,
    /// The blocks to let go once it has faded.
    released: Vec<Far>,
    /// The effect on the screen, while it plays.
    effect: Option<Effect>,
    /// The routines of the game's end the main routine has called, the
    /// first as far as it has run. They play like the effects.
    endings: VecDeque<Ending>,
    /// What the running handler does in a turn of its loop that waits for
    /// the screen, while it goes on.
    sequence: Option<Box<dyn Sequence>>,
    /// The options, while they are up.
    options: Option<Options>,
    /// The chip's cycles towards the screen's next retrace, times
    /// [`RETRACE_DEN`]: counted while an effect or a sequence plays.
    retrace: u64,
    /// Whether the rest of a room's entry waits for its effect to end
    /// (`05C7h:006Dh`, `0x5CDD`).
    entry_tail: bool,
    /// Whether the rest of a room's leaving waits for its effect to end
    /// (`05C7h:0119h`, `0x5D89`).
    exit_tail: bool,
    /// Whether the room's file is let go once the rest of the leaving
    /// has run: the handler's call after its leaving (`0251h:03C6h`),
    /// which in the original comes when the effect is over.
    unload: bool,
    /// The image ahead of `DGROUP`, by its linear address in it: the code
    /// segments, in which the library keeps records it hands out far
    /// pointers to, and the rooms' own data, with their texts.
    loaded: Vec<u8>,
    /// What the program reads of the machine's own memory, each piece by
    /// its linear address there. The image counts from segment 0 here, so
    /// up to [`BIOS_END`] an address is the machine's and not the image's,
    /// whose first bytes are code nothing reads.
    machine: Vec<(usize, Vec<u8>)>,
    /// The text the program stopped with, once it has: the original ends
    /// there and then, through DOS.
    stopped: Option<String>,
    /// Why the game last saved could not be written.
    notice: Option<String>,
    /// The frames of the routines running, the innermost last.
    frames: Vec<Frame>,
    /// The handler running, for the routines of its own it hands out.
    handler: Option<Logic>,
    /// The screen.
    screen: Framebuffer,
    /// The DAC.
    palette: Palette,
    /// The routines called that are not built, each with its address and
    /// how often it was called.
    unbuilt: BTreeMap<&'static str, (&'static str, u32)>,
    /// The far bytes asked for at a place nothing is kept at.
    stray: BTreeMap<(u16, u16), u32>,
}

/// How long a step of the host lasts: one interrupt, a tick's cycles
/// ([`timer::TICK`]).
pub(crate) fn tick_duration() -> ExactDuration {
    const SECOND: std::num::NonZeroU64 = std::num::NonZeroU64::new(PIT_HZ).unwrap();
    ExactDuration::new(u64::from(timer::TICK), SECOND)
}

impl Adventure {
    /// The runtime of the install at `dir`, as the program's image leaves
    /// it before its first instruction.
    pub(crate) fn open(dir: &Path, build: &'static Build) -> Result<Self> {
        let image = Image::open(dir, build.program.0, build.program.1)?;
        let at = image.at(0);
        let dgroup = u16::try_from(at >> 4)
            .map_err(|_| format!("{}: its data segment is past the megabyte", build.program.0))?;
        // What the image does not reach is the zeroed rest.
        let end = (usize::from(build.stack) << 4) + 0x1_0000;
        let mut low = vec![0u8; end.saturating_sub(at).max(0x1_0000)];
        let stored = &image.bytes()[at..];
        let n = stored.len().min(low.len());
        low[..n].copy_from_slice(&stored[..n]);
        let loaded = image.bytes()[..at].to_vec();
        let machine = vec![
            // The vector of interrupt `33h`: not null, a mouse's driver
            // is there.
            (0xCC, vec![1, 0, 0, 0]),
            // `0040h:0017h`: the BIOS's byte of the shift keys.
            (0x417, vec![0]),
            // `0040h:006Ch`: the BIOS's count of its clock.
            (CLOCK_AT, vec![0; 4]),
            // `0040h:001Ah`: the BIOS's buffer of keys, where it is read
            // and written and its sixteen words; `0040h:0080h`: where it
            // begins and ends.
            (0x41A, [vec![0x1E, 0, 0x1E, 0], vec![0; 0x20]].concat()),
            (0x480, vec![0x1E, 0, 0x3E, 0]),
        ];
        let mut me = Adventure {
            build,
            image,
            low,
            dgroup,
            root: dir.to_path_buf(),
            saves: None,
            fresh: None,
            written: BTreeMap::new(),
            #[cfg(test)]
            silent: false,
            heap: heap::Heap::new(),
            loaded,
            machine,
            target: surface::Target::SCREEN,
            timer: TIMER_AT_START,
            timed: None,
            slot: None,
            sound: sound::Sound::default(),
            fading: false,
            released: Vec::new(),
            effect: None,
            endings: VecDeque::new(),
            sequence: None,
            options: None,
            retrace: 0,
            entry_tail: false,
            exit_tail: false,
            unload: false,
            #[cfg(test)]
            inside: None,
            tiles: tiles::Map::new(),
            mouse: Mouse::default(),
            typing: None,
            vectors: BTreeMap::new(),
            stopped: None,
            notice: None,
            frames: vec![Frame {
                base: build.base,
                locals: [0; LOCALS],
            }],
            handler: None,
            screen: Framebuffer::new(SCREEN.0, SCREEN.1),
            palette: Palette::from_6bit(&[0; Palette::BYTES]),
            unbuilt: BTreeMap::new(),
            stray: BTreeMap::new(),
        };
        me.arguments();
        Ok(me)
    }

    /// What the start-up code and the library's start leave of the
    /// command line: the table of arguments at `[0061h]`, its first entry
    /// the program's own path cut off behind its last backslash
    /// (`0x0B52`–`0x0B7C`). The path here is the root alone, since the
    /// install's directory is where every path of the program starts.
    fn arguments(&mut self) {
        let block = self.heap.allocate(16, 0);
        let path = block.at(8);
        self.set_far_word(block, path.off);
        self.set_far_word(block.at(2), path.seg);
        self.set_far_byte(path, b'\\');
        self.set_word(paths::ARGUMENTS, block.off);
        self.set_word(paths::ARGUMENTS + 2, block.seg);
        self.set_word(PREFIX, self.build.prefix);
    }

    /// The program's end with a text, `00B2h:0908h` (`0x1428`–`0x14AA`):
    /// the original prints it and leaves through DOS. Here the text is
    /// kept and the run is over at the step's end.
    fn stop(&mut self, text: Far, argument: Option<Far>) {
        let mut said = self.text_at(text);
        if let Some(argument) = argument {
            said = said.replacen("%s", &self.text_at(argument), 1);
        }
        self.stopped.get_or_insert(said);
    }

    /// The text at `at`, none for a null pointer.
    fn text_at(&mut self, mut at: Far) -> String {
        let mut said = String::new();
        while at != Far::NULL && said.len() <= 200 {
            let b = self.far_byte(at);
            if b == 0 {
                break;
            }
            said.push_str(&motionvm_parsec_formats::cp437_to_string(&[b]));
            at = at.at(1);
        }
        said
    }

    /// The game just taken, written at once. The original writes it when
    /// the program is left (`0x06AF`), and a window closed ahead of that
    /// would lose it. The writer seeds the random numbers, which go on as
    /// they were. Where the original ends the program because the file
    /// cannot be written, the game goes on with the text as a notice.
    fn keep_saved(&mut self) {
        let state = random::state(self);
        let numbers = [self.far_word(state), self.far_word(state.at(2))];
        let stopped = self.stopped.take();
        let keep = self.build.keep;
        self.framed(|me| keep(me));
        self.random_seed(numbers[0], numbers[1]);
        self.notice = self.stopped.take();
        self.stopped = stopped;
    }

    /// The saved game read as the program starts. Where the original ends
    /// the program because the file does not hold, the text is a notice and
    /// a new game begins; the file stays as it is. The reader seeds the
    /// random numbers, which are put back for that.
    fn read_saved(&mut self) {
        // What stopped the start before this is no saved game's doing.
        if self.stopped.is_some() {
            return;
        }
        let state = random::state(self);
        let numbers = [self.far_word(state), self.far_word(state.at(2))];
        self.title(0x0A89, 0x000A, &[]);
        if !self.has_file(self.build.saved) {
            return;
        }
        if let Some(text) = self.stopped.take() {
            self.random_seed(numbers[0], numbers[1]);
            self.hand_over(self.build.fresh.to_vec());
            self.title(0x0A89, 0x000A, &[]);
            self.notice = Some(text);
        }
    }

    /// The options' saving, for a test that saves without them.
    #[cfg(test)]
    pub(crate) fn save_now(&mut self) {
        Engine::save_capture(self);
    }

    /// What went wrong as the game was read or last saved.
    pub(crate) fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// The player has seen it.
    pub(crate) fn notice_seen(&mut self) {
        self.notice = None;
    }

    /// Has the start read the saved game's file with these bytes.
    pub(crate) fn hand_over(&mut self, file: Vec<u8>) {
        self.fresh = Some(file);
    }

    /// Has the BIOS's count of its clock stand at `seed`, taken modulo a
    /// day of ticks. On the original's machine it is the time since
    /// midnight, which a host may tell; without a seed it is 0.
    pub(crate) fn seed(&mut self, seed: u64) {
        let count = seed % u64::from(BIOS_TICKS_PER_DAY);
        self.set_clock(u32::try_from(count).unwrap_or(0));
    }

    /// The install's directory.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// The BIOS's count, `0000h:046Ch`.
    fn clock(&mut self) -> u32 {
        let [low, high] = [0, 2].map(|i| self.far_word(CLOCK.at(i)));
        (u32::from(high) << 16) | u32::from(low)
    }

    /// Stores the BIOS's count.
    fn set_clock(&mut self, count: u32) {
        let [a, b, c, d] = count.to_le_bytes();
        self.set_far_word(CLOCK, u16::from_le_bytes([a, b]));
        self.set_far_word(CLOCK.at(2), u16::from_le_bytes([c, d]));
    }

    /// The hour, minute, second and hundredth DOS answers (INT `21h`,
    /// function `2Ch`), which it takes from the BIOS's count: a count is
    /// 65 536 cycles of the timer's chip.
    fn time_of_day(&mut self) -> [u8; 4] {
        let hundredths = u64::from(self.clock()) * 6_553_600 / 1_193_182;
        [
            hundredths / 360_000 % 24,
            hundredths / 6_000 % 60,
            hundredths / 100 % 60,
            hundredths % 100,
        ]
        .map(|part| u8::try_from(part).unwrap_or(0))
    }

    /// Names the directory of the saved game.
    pub(crate) fn set_saves(&mut self, dir: &Path) {
        self.saves = Some(dir.to_path_buf());
    }

    /// The first megabyte as the original would have it, for a test to
    /// hold against the original's: everything the runtime keeps, each
    /// at its address, the image loaded at segment 0.
    #[cfg(test)]
    pub(crate) fn megabyte(&self) -> Vec<u8> {
        let mut mem = vec![0u8; 0x10_0000];
        let mut put = |at: usize, bytes: &[u8]| mem[at..at + bytes.len()].copy_from_slice(bytes);
        put(0, &self.loaded);
        put(usize::from(self.dgroup) << 4, &self.low);
        for (at, bytes) in self.heap.blocks() {
            put(at, bytes);
        }
        for (at, bytes) in &self.machine {
            put(*at, bytes);
        }
        put(surface::SCREEN_AT, &self.screen.pixels);
        // The marks of the tiles and their runs, which the original
        // keeps at `1458h:0000h` and `1458h:0FA0h`.
        put(0x1_4580, &self.tiles.marks);
        // The surface drawn on, which the original keeps at
        // `1383h:03A2h`.
        let target = &self.target;
        let words = [
            target.pixels.off,
            target.pixels.seg,
            target.width,
            target.height,
        ];
        put(0x1_3BD2, &words.map(u16::to_le_bytes).concat());
        put(0x1_4580 + self.tiles.marks.len(), &self.tiles.runs);
        mem
    }

    /// Has the options run inside their call from now on, as they do in
    /// the original, with an interrupt ahead of each pass and `hand` ahead
    /// of that, given how many passes there have been.
    #[cfg(test)]
    pub(crate) fn options_inside(&mut self, hand: fn(&mut Self, u32)) {
        self.inside = Some(hand);
    }

    /// Puts the pointer at a place, with these buttons held down.
    #[cfg(test)]
    pub(crate) fn point(&mut self, x: u16, y: u16, buttons: u16) {
        self.hand(x, y);
        for bit in [1, 2] {
            self.button(bit, buttons & bit != 0);
        }
    }

    /// The program puts the pointer at a place, as a menu does for a key.
    #[cfg(test)]
    pub(crate) fn placed(&mut self, x: u16, y: u16) {
        Engine::pointer_move(self, x, y);
    }

    /// Types a key, given as the BIOS has it: the character low and the
    /// scan code high.
    pub(crate) fn typed(&mut self, key: u16) {
        let [_, scan] = key.to_le_bytes();
        self.key(scan, Some(key), 0);
    }

    /// Begins the dialogue `index` with nobody speaking, as a room's
    /// routine does.
    #[cfg(test)]
    pub(crate) fn say(&mut self, index: u16) {
        Api::dialogue_start(self, index, Far::NULL);
    }

    /// `DGROUP` as it stands, for a test to hold against the original's.
    #[cfg(test)]
    pub(crate) fn dgroup_bytes(&self) -> &[u8] {
        &self.low[..0x1_0000]
    }

    /// The text the program stopped with, if it has.
    pub(crate) fn stopped(&self) -> Option<&str> {
        self.stopped.as_deref()
    }

    /// The bytes of the far heap handed out and held.
    #[cfg(test)]
    pub(crate) fn heap_held(&self) -> u32 {
        self.heap.held()
    }

    /// The screen as it stands.
    pub(crate) fn screen(&self) -> &Framebuffer {
        &self.screen
    }

    /// The DAC as it stands.
    pub(crate) fn palette(&self) -> &Palette {
        &self.palette
    }

    /// The routines called so far that are not built: name, address, how
    /// often.
    pub(crate) fn unbuilt_calls(&self) -> Vec<(&'static str, &'static str, u32)> {
        self.unbuilt
            .iter()
            .map(|(&name, &(at, times))| (name, at, times))
            .collect()
    }

    /// The far bytes asked for where nothing is kept: segment, offset, how
    /// often.
    pub(crate) fn stray_bytes(&self) -> Vec<(u16, u16, u32)> {
        self.stray
            .iter()
            .map(|(&(seg, off), &times)| (seg, off, times))
            .collect()
    }

    /// What the run could not do as the program does, and the text the
    /// program has ended with, if it has.
    pub(crate) fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        if let Some(text) = self.stopped().filter(|text| !text.is_empty()) {
            out.push(Diagnostic {
                subject: "the program ended with",
                detail: text.trim().to_owned(),
            });
        }
        let mut line = |subject, items: Vec<String>| {
            if !items.is_empty() {
                out.push(Diagnostic {
                    subject,
                    detail: items.join(", "),
                });
            }
        };
        line(
            "engine routines not built",
            self.unbuilt_calls()
                .into_iter()
                .map(|(name, at, times)| format!("{name} ({at}) ×{times}"))
                .collect(),
        );
        line(
            "far bytes at no known place",
            self.stray_bytes()
                .into_iter()
                .map(|(seg, off, times)| format!("{seg:04X}h:{off:04X}h ×{times}"))
                .collect(),
        );
        out
    }

    /// Notes a call of a routine that is not built.
    fn unbuilt(&mut self, name: &'static str, at: &'static str) {
        self.unbuilt.entry(name).or_insert((at, 0)).1 += 1;
    }

    /// Runs `body` in a frame of its own under the caller's, as a far call
    /// gives a routine one.
    fn framed<T>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        let base = self.below();
        self.framed_at(base, body)
    }

    /// Where the frame of a routine called now lies: under the running
    /// one's, and under that of the options while they are up, whose
    /// regions lie in it.
    fn below(&self) -> u16 {
        let base = self.frames.last().map_or(self.build.base, |f| f.base);
        self.options
            .as_ref()
            .map_or(base, |options| options.base.min(base))
            .wrapping_sub(FRAME_STEP)
    }

    /// Runs `body` in a frame with this base.
    fn framed_at<T>(&mut self, base: u16, body: impl FnOnce(&mut Self) -> T) -> T {
        self.frames.push(Frame {
            base,
            locals: [0; LOCALS],
        });
        let answer = body(self);
        self.frames.pop();
        answer
    }

    /// Calls the title's routine at `seg:off` with `words`.
    fn title(&mut self, seg: u16, off: u16, words: &[u16]) {
        let routine = self.build.routine;
        if !self.framed(|me| routine(me, seg, off, words)) {
            self.unbuilt("a routine of the title", "no logic at its address");
        }
    }

    /// The entry of the routine in `slot` of the table of rooms, called
    /// as a routine of its own and not by the main loop: one that runs
    /// from its entry to its return.
    fn slot_entry(&mut self, slot: u16) {
        match (self.build.logic)(slot) {
            Some(logic) => self.framed(|me| (logic.enter)(me)),
            None => self.unbuilt("a slot of the table of rooms", "no logic in the slot"),
        }
    }

    /// A handler's entry: everything before its loop, in a frame that
    /// lasts until [`Self::leave`].
    pub(crate) fn enter(&mut self, logic: Logic) {
        let base = self.build.base.wrapping_sub(FRAME_STEP);
        self.frames.truncate(1);
        self.frames.push(Frame {
            base,
            locals: [0; LOCALS],
        });
        self.handler = Some(logic);
        (logic.enter)(self);
    }

    /// What interrupt 8 does between two turns of a handler's loop: one
    /// tick counted into the registered record, and the pointer's
    /// callback called where its slot runs out (`11DBh:02ACh`). The music
    /// driver's tick is another callback of the timer's.
    ///
    /// The original's interrupt comes every period the library runs the
    /// chip on, `952h` cycles unless a client asks for a shorter one, and
    /// counts by the cycles gone by, so that its rates hold whatever the
    /// period. Here an interrupt is one period of the tick's group,
    /// [`timer::TICK`] cycles: each counts one tick, and the other groups
    /// count what falls into those cycles. A turn of a handler's loop
    /// takes the ticks since the last (`[2E42h]`, `0x5D99`), so a turn
    /// after one interrupt takes one.
    pub(crate) fn interrupt(&mut self) {
        self.interrupt_after(timer::TICK);
    }

    /// An interrupt `cycles` of the chip after the one before.
    fn interrupt_after(&mut self, cycles: u16) {
        let counted = self.timer.interrupt(cycles);
        if let Some(record) = self.timed {
            timer::count(self, record, &counted);
        }
        if counted.machine {
            let count = self.clock() + 1;
            self.set_clock(if count >= BIOS_TICKS_PER_DAY {
                0
            } else {
                count
            });
        }
        let called = self
            .slot
            .as_mut()
            .and_then(|slot| slot.advance(counted.callbacks));
        if let Some(count) = called {
            self.framed(|me| me.pointer_called(count));
        }
        self.sound.advance(cycles);
    }

    /// The timer's call of the pointer's routine, `102Ch:0D10h`. The host's
    /// hand gives a place where the driver counted a motion: the pointer is
    /// there when the routine looks.
    fn pointer_called(&mut self, count: u16) {
        let asked = match self.mouse.hand {
            Some((x, y)) => mouse::follow(self, x, y),
            None => !mouse::is_held(self),
        };
        mouse::tick(self, count);
        if asked {
            self.mouse.hand = None;
            self.mouse.tapped = 0;
        }
    }

    /// The host's pointer is at a place of the screen. Where the program
    /// has put it before is out of date with that.
    pub(crate) fn hand(&mut self, x: u16, y: u16) {
        self.mouse.hand = Some((x, y));
        self.mouse.jump = None;
    }

    /// A button of the mouse, bit 0 the left one and bit 1 the right, goes
    /// down or comes up.
    pub(crate) fn button(&mut self, bit: u16, down: bool) {
        if down {
            self.mouse.buttons |= bit;
            self.mouse.tapped |= bit;
        } else {
            self.mouse.buttons &= !bit;
        }
    }

    /// The host's pointer, in the game's own coordinates.
    pub(crate) fn pointer_at_hand(&mut self, x: i32, y: i32) {
        let place = |at: i32| u16::try_from(at.clamp(0, 0x7FFF)).unwrap_or(0);
        self.hand(place(x), place(y));
    }

    /// The same for a host's button. The library reads two.
    pub(crate) fn button_of(&mut self, which: Button, down: bool) {
        match which {
            Button::Left => self.button(1, down),
            Button::Right => self.button(2, down),
            _ => {}
        }
    }

    /// A host's key going down or coming up, as the keyboard's interrupt
    /// has it.
    pub(crate) fn key_press(&mut self, press: &KeyPress, down: bool) {
        let held = [(press.shift, 2), (press.ctrl, 4), (press.alt, 8)];
        let shift = held.iter().filter(|key| key.0).map(|key| key.1).sum();
        let word = crate::keys::word(press).filter(|_| down);
        // A key with a character alone has no scan code to tell.
        let code = crate::keys::scan(press.key).unwrap_or(0);
        self.key(if down { code } else { code | 0x80 }, word, shift);
    }

    /// Where the program itself has put the pointer since this was last
    /// asked, for the host's to go there too.
    pub(crate) fn take_jump(&mut self) -> Option<(u16, u16)> {
        self.mouse.jump.take()
    }

    /// The keyboard's interrupt: `code` is the byte at port `60h`, `word`
    /// what the BIOS has for the key and `shift` its byte of the shift
    /// keys. Before the program has taken the interrupt the BIOS alone
    /// hears of it.
    pub(crate) fn key(&mut self, code: u8, word: Option<u16>, shift: u8) {
        self.set_far_byte(
            Far {
                off: 0x17,
                seg: 0x40,
            },
            shift,
        );
        self.typing = word;
        if self.vectors.contains_key(&9) {
            self.framed(|me| input::interrupt(me, code));
        } else {
            Engine::keys_before(self);
        }
        self.typing = None;
    }

    /// One turn of the running handler's loop; `false` when it leaves.
    /// Where the options open in the shared dispatcher the turn stands
    /// there, and [`Self::frame_on`] is its rest.
    pub(crate) fn frame(&mut self) -> bool {
        let Some(logic) = self.handler else {
            return false;
        };
        if (logic.head)(self) {
            Api::dispatch(self);
            if self.options_up() {
                return true;
            }
        }
        (logic.frame)(self)
    }

    /// The rest of a turn the options stopped, once they have closed: the
    /// dispatcher's from where they return to it (`0x64BF`), and the
    /// handler's after that.
    pub(crate) fn frame_on(&mut self) -> bool {
        self.title(0x05C7, 0x084F, &[]);
        self.handler.is_some_and(|logic| (logic.frame)(self))
    }

    /// Whether the options are up. In the original their loop runs inside
    /// the call that opens them, and nothing else of the program does.
    pub(crate) fn options_up(&self) -> bool {
        self.options.is_some()
    }

    /// Whether the options are up and have dissolved in.
    pub(crate) fn options_dissolved(&self) -> bool {
        self.options.as_ref().is_some_and(|o| o.menu.is_whole())
    }

    /// `0865h:03E5h()` up to its first loop, in a frame that lasts until
    /// the options close. Whether they have closed: they have not, but
    /// where a test has them run inside the call.
    fn options_begin(&mut self) -> bool {
        let opened = if self.idle() {
            Opened::Start
        } else {
            Opened::Turn
        };
        let base = self.below();
        let menu = self.framed_at(base, |me| options::begin(me));
        self.options = Some(Options { menu, base, opened });
        #[cfg(test)]
        if let Some(hand) = self.inside {
            for pass in 0..1000 {
                hand(self, pass);
                self.interrupt();
                if self.options_tick().is_some() {
                    return true;
                }
            }
            panic!("the options stay up");
        }
        false
    }

    /// One step of the host while the options are up: a pass of their
    /// loop. What they were opened from once they have closed, for the
    /// caller to go on with what follows their call.
    pub(crate) fn options_tick(&mut self) -> Option<Opened> {
        let mut options = self.options.take()?;
        let draws = self.build.dissolve_draws;
        let closed = self.framed_at(options.base, |me| options.menu.turn(me, draws));
        if closed {
            return Some(options.opened);
        }
        self.options = Some(options);
        None
    }

    /// The running handler's end, and its frame's.
    pub(crate) fn leave(&mut self) {
        if let Some(logic) = self.handler.take() {
            (logic.leave)(self);
        }
        self.frames.truncate(1);
    }

    /// Where a far pointer's byte is kept, if it is: by the address the
    /// pointer comes to, whichever segment it names it through.
    fn place(&mut self, at: Far) -> Option<&mut u8> {
        let address = ((usize::from(at.seg) << 4) + usize::from(at.off)) & 0xF_FFFF;
        let base = usize::from(self.dgroup) << 4;
        if (base..base + self.low.len()).contains(&address) {
            return self.low.get_mut(address - base);
        }
        if let Some(i) = self
            .machine
            .iter()
            .position(|(base, bytes)| (*base..*base + bytes.len()).contains(&address))
        {
            let (base, bytes) = &mut self.machine[i];
            return bytes.get_mut(address - *base);
        }
        if (BIOS_END..self.loaded.len()).contains(&address) {
            return self.loaded.get_mut(address);
        }
        if let Some(i) = address.checked_sub(surface::SCREEN_AT)
            && i < self.screen.pixels.len()
        {
            return self.screen.pixels.get_mut(i);
        }
        if self.heap.byte(at).is_some() {
            return self.heap.byte(at);
        }
        *self.stray.entry((at.seg, at.off)).or_default() += 1;
        None
    }

    /// The slot's logic, for the main loop.
    pub(crate) fn logic(&self, room: u16) -> Option<Logic> {
        (self.build.logic)(room)
    }

    /// Whether an effect plays, or a song fades that is waited for. Both
    /// are synchronous in the original: the program draws straight onto the
    /// screen, or does nothing, and waits in a loop, and nothing else of it
    /// runs, while the timer goes on.
    pub(crate) fn effects_busy(&self) -> bool {
        self.effect.is_some() || self.fading || !self.endings.is_empty()
    }

    /// Whether the last routine of the game's end plays, and how many
    /// passes of the makers' names there have been, while they roll.
    #[cfg(test)]
    pub(crate) fn names_roll(&self) -> (bool, Option<u32>) {
        let last = self.endings.front().filter(|_| self.endings.len() == 1);
        (last.is_some(), last.and_then(Ending::rolls))
    }

    /// Where the sound goes from now on.
    pub(crate) fn set_music(&mut self, sink: Box<dyn MusicSink>) {
        self.sound.set_sink(sink);
    }

    /// One step of the host while a song fades that is waited for: once it
    /// is silent, the rest of the routine and what its caller does next.
    fn fade_tick(&mut self) {
        if music::fades(self) {
            return;
        }
        self.fading = false;
        music::faded(self);
        for block in std::mem::take(&mut self.released) {
            self.heap.release(block);
        }
    }

    /// Whether a sequence of the running handler's own goes on, in a turn
    /// of its loop that is not over yet.
    pub(crate) fn sequence_goes_on(&self) -> bool {
        self.sequence.is_some()
    }

    /// Starts a sequence: it runs as far as its first wait at once, and on
    /// from there in [`Self::sequence_tick`].
    fn sequence_begin(&mut self, mut sequence: Box<dyn Sequence>) -> bool {
        match sequence.turn(self) {
            Turn::Retrace => {
                self.sequence = Some(sequence);
                true
            }
            Turn::Over(stays) => stays,
        }
    }

    /// One step of the host while a sequence goes on: a turn for each of
    /// the screen's retraces that came. At its end the answer of the
    /// handler's turn, whether it stays; `None` before.
    ///
    /// A turn runs in the handler's own frame, where the sequence keeps
    /// its buffers from one to the next.
    pub(crate) fn sequence_tick(&mut self) -> Option<bool> {
        let retraces = self.retraces();
        let mut sequence = self.sequence.take()?;
        for _ in 0..retraces {
            if let Turn::Over(stays) = sequence.turn(self) {
                return Some(stays);
            }
        }
        self.sequence = Some(sequence);
        None
    }

    /// How many of the screen's retraces came with the host's step.
    fn retraces(&mut self) -> u8 {
        self.retrace += u64::from(timer::TICK) * RETRACE_DEN;
        let retraces = u8::try_from(self.retrace / RETRACE_NUM).unwrap_or(u8::MAX);
        self.retrace %= RETRACE_NUM;
        retraces
    }

    /// One step of the host while an effect plays: the timer went on in
    /// the interrupt, the screen's retraces come as the chip's cycles
    /// bring them, and the effect goes on as far as its next wait. Once
    /// it is over, the rest of the routine that called it runs: of the
    /// entry, or of the leaving and then the handler's call after it.
    pub(crate) fn effects_tick(&mut self) {
        if self.fading {
            self.fade_tick();
            return;
        }
        let mut retraces = self.retraces();
        if let Some(mut effect) = self.effect.take() {
            let waits = self.framed(|me| match &mut effect {
                Effect::In(wipe) => wipe.turn(me, &mut retraces),
                Effect::Out(wipe) => wipe.turn(me, &mut retraces),
                Effect::Rings(rings) => rings.turn(me, &mut retraces),
            });
            if waits.is_some() {
                self.effect = Some(effect);
                return;
            }
        }
        if !self.endings.is_empty() {
            self.ending_turn(&mut retraces);
            return;
        }
        if std::mem::take(&mut self.entry_tail) {
            self.title(0x05C7, 0x006D, &[]);
        }
        if std::mem::take(&mut self.exit_tail) {
            self.title(0x05C7, 0x0119, &[]);
            if std::mem::take(&mut self.unload) {
                self.slot_unloaded();
            }
        }
    }

    /// The game's end as far as its next wait: the routine that plays, and
    /// behind it the one called next.
    fn ending_turn(&mut self, retraces: &mut u8) {
        while let Some(mut ending) = self.endings.pop_front() {
            if self.framed(|me| ending.turn(me, retraces)).is_some() {
                self.endings.push_front(ending);
                return;
            }
        }
    }

    /// `0251h:03C6h`: the room's file let go.
    fn slot_unloaded(&mut self) {
        room::unload(self);
    }

    /// The main routine's own frame alone: no handler runs.
    pub(crate) fn idle(&self) -> bool {
        self.handler.is_none()
    }
}

/// The options between two passes of their loop.
#[derive(Debug, Clone, Copy)]
struct Options {
    /// What they are at.
    menu: options::Menu,
    /// The base of their call's frame.
    base: u16,
    /// Where they were called.
    opened: Opened,
}

/// Where the options were called, and so what follows when they close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opened {
    /// In the main routine, ahead of its loop (`0x065B`).
    Start,
    /// In a handler's turn, by the shared dispatcher (`0x64BA`).
    Turn,
}

/// An effect on the screen between two of its turns.
#[derive(Debug, Clone, Copy)]
enum Effect {
    /// `0795h:0B53h`: a room's picture wiped onto the screen.
    In(wipe::Wipe),
    /// `0795h:0C0Ch`: the picture wiped off the screen.
    Out(wipe::WipeOut),
    /// `0795h:0212h`: the picture taken off the screen in rings.
    Rings(rings::Rings),
}

/// Where the machine's vectors and the BIOS's data end, `0050h:0000h`.
pub(super) const BIOS_END: usize = 0x500;

/// What the mouse's driver holds for the program, interrupt `33h`: the
/// host counts the motion and the buttons in.
#[derive(Debug, Default)]
pub(crate) struct Mouse {
    /// How far the mouse has moved since it was last asked, across and
    /// down, in the driver's own steps.
    pub(crate) moved: (i16, i16),
    /// The buttons that are down: bit 0 the left one, bit 1 the right.
    pub(crate) buttons: u16,
    /// The buttons that went down since the pointer last asked. One that
    /// is up again by then still counts as down once, so that a short press
    /// is not lost between two calls of the timer.
    pub(crate) tapped: u16,
    /// Where the host's hand is, until the pointer has gone there.
    pub(crate) hand: Option<(u16, u16)>,
    /// Where the program has put the pointer itself.
    pub(crate) jump: Option<(u16, u16)>,
}

/// What the library's routines call of one another, beyond what a room's
/// logic may call.
pub(super) trait Engine: Api {
    /// `16BCh:0E24h(left, top, width, height, columns, rows, data)`
    /// (`0x179E4`–`0x17A1E`): fills the record the sprite routines draw
    /// by, the one [`Api::sprite_state`] answers. The right edge is
    /// `left` plus `width` and the bottom one `top` plus `height`;
    /// `columns`, `rows` and the far pointer are stored as they come.
    #[expect(clippy::too_many_arguments, reason = "the routine's seven arguments")]
    fn sprite_window(
        &mut self,
        left: u16,
        top: u16,
        width: u16,
        height: u16,
        columns: u16,
        rows: u16,
        data: Far,
    );

    /// `1458h:23C0h(cells, width, height, columns, rows)`: says for each
    /// cell of a grid, a byte a cell at `cells`, whether marked tiles lie
    /// on it ([`tiles::Map::cells`]). `width` is not read.
    fn tiles_cells(&mut self, cells: Far, width: u16, height: u16, columns: u16, rows: u16) -> u16;

    /// `0000h:01C8h` (`0x01C8`–`0x01DE`), with its operands in registers:
    /// the product of `DX:AX` and `CX:BX`, its low 32 bits, as `DX:AX`,
    /// each pair its low word first.
    fn long_multiply(&mut self, a: (u16, u16), b: (u16, u16)) -> (u16, u16);

    /// The segment a segment of the program's image lies at.
    fn segment(&self, image: u16) -> u16;

    /// `1383h:004Ch(x, y, image)`: copies an image, a word of width, a
    /// word of height and its rows, to the selected surface
    /// ([`draw::image`]).
    fn image_draw(&mut self, x: u16, y: u16, image: Far);

    /// `1383h:0086h(x, y, image, from_x, from_y, width, height)`: copies
    /// a part of an image, `size` from its column and row `from` on, to
    /// the selected surface at `at` ([`draw::part`]).
    fn image_part(&mut self, at: (u16, u16), image: Far, from: (u16, u16), size: (u16, u16));

    /// `0A1Fh:00F3h(x, y, width, height, descriptor)`: clears every
    /// second pixel of a rectangle of the surface the descriptor names.
    fn rect_dim(&mut self, x: u16, y: u16, width: u16, height: u16, descriptor: Far);

    /// `16BCh:0F8Fh(x, y, text)`: draws a string with the font
    /// ([`font::draw`]).
    fn text_draw(&mut self, x: u16, y: u16, text: Far);

    /// `16BCh:100Dh(text)`: how wide a string is drawn
    /// ([`font::width`]).
    fn text_width(&mut self, text: Far) -> u16;

    /// `16BCh:1062h(code)`: how wide the glyph of a code is
    /// ([`font::glyph_width`]).
    fn glyph_width(&mut self, code: u16) -> u16;

    /// `16BCh:1175h(sprite, delta)`: adds the low byte of `delta` to
    /// the pixels a sprite stores.
    fn sprite_recolor(&mut self, sprite: Far, delta: u16);

    /// `16BCh:0F74h(x, y, code)`: draws the glyph of one byte
    /// ([`font::draw_code`]).
    fn glyph_draw(&mut self, x: u16, y: u16, code: u8);

    /// `1383h:01AAh(x, y, length, color)`: a line to the right on the
    /// selected surface ([`draw::across`]).
    fn line_across(&mut self, x: u16, y: u16, length: u16, color: u16);

    /// `1383h:01DAh(x, y, length, color)`: a line down on the selected
    /// surface ([`draw::down`]).
    fn line_down(&mut self, x: u16, y: u16, length: u16, color: u16);

    /// `1383h:02E2h(x, y, width, height, first, second)`: a rectangle
    /// of the selected surface in two colors in turn
    /// ([`draw::checker`]).
    fn rect_checker(&mut self, x: u16, y: u16, width: u16, height: u16, first: u16, second: u16);

    /// `1383h:010Eh(x, y, width, height, pattern, count)`: frames one
    /// inside the other on the selected surface ([`draw::frame`]).
    fn rect_frame(&mut self, x: u16, y: u16, width: u16, height: u16, pattern: Far, count: u16);

    /// `1383h:031Eh(x, y, width, height, color)`: the outline of a
    /// rectangle on the selected surface ([`draw::outline`]).
    fn rect_outline(&mut self, x: u16, y: u16, width: u16, height: u16, color: u16);

    /// `1188h:0445h(first, second)`: a slot of the digital driver, handed
    /// a song's samples and voices or two null pointers.
    fn sound_bank(&mut self, first: Far, second: Far);

    /// `1188h:0305h(data)`: the slot of the music driver that names the
    /// song to play.
    fn sound_song(&mut self, data: Far);

    /// `1188h:031Eh(count)`: the slot that plays it.
    fn sound_count(&mut self, count: u16);

    /// `1188h:0314h(ms)`: the slot that fades the song out.
    fn sound_fade(&mut self, ms: u16);

    /// `1188h:0319h()`: the level the song plays at, 0 to `100h`.
    fn sound_level(&mut self) -> u16;

    /// `1188h:032Dh()`: which pass of the song plays, 0 for no song.
    fn sound_pass(&mut self) -> u16;

    /// `1188h:0431h(sample, repeats)`: the slot of the digital driver that
    /// plays a sample.
    fn sound_effect(&mut self, sample: Far, repeats: u16);

    /// `1188h:0436h(wait)`: the slot that stops every sample.
    fn sound_effects_halt(&mut self, wait: u16);

    /// `1188h:021Fh(id)`: a slot of the driver of notes.
    fn sound_note(&mut self, id: u16);

    /// `1188h:0233h()`: the slot that stops the driver of notes.
    fn sound_notes_halt(&mut self);

    /// `00B2h:136Bh(name, into)`: opens an archive and answers its record
    /// ([`Adventure::archive_opened`]).
    fn archive_open(&mut self, name: Far, into: Far) -> Far;

    /// `00B2h:16CBh(archive, index, into, size)`: brings an entry of an
    /// archive into memory ([`Adventure::archive_brought`]).
    fn archive_entry(&mut self, archive: Far, index: u16, into: Far, low: u16, high: u16) -> Far;

    /// `1188h:0323h()`: the slot of the driver that stops the song.
    fn sound_halt(&mut self);

    /// `1383h:0204h(out)`: stores the descriptor of the selected surface.
    fn surface_describe(&mut self, out: Far);

    /// `0A89h:033Ch()`: the state of the game taken into the block a saved
    /// game is written from, a routine of the title's. The original writes
    /// the file as the program ends; the runtime does it here, at once.
    fn save_capture(&mut self);

    /// `0A89h:0445h()`: has the main loop load the saved game next, a
    /// routine of the title's.
    fn save_restore(&mut self);

    /// The call through the far pointer `[2EA0h]`: tells a routine of
    /// the room's logic what the dialogue does, with a number.
    fn dialogue_call(&mut self, routine: Far, code: u16);

    /// Interrupt `33h` with `function` in `AX` and `button` in `BX`:
    /// what the mouse's driver leaves in `AX`, `BX`, `CX` and `DX`.
    fn mouse_driver(&mut self, function: u16, button: u16) -> [u16; 4];

    /// The vector of an interrupt (`int 21h`, `AH` = `35h`).
    fn interrupt_vector(&mut self, number: u8) -> Far;

    /// Sets the vector of an interrupt (`int 21h`, `AH` = `25h`).
    fn set_interrupt_vector(&mut self, number: u8, handler: Far);

    /// The handler the keys' interrupt had before the program's, the
    /// BIOS's: puts the key's word, where it has one, into the buffer at
    /// `0040h:001Eh`.
    fn keys_before(&mut self);

    /// `102Ch:0B8Ah()`: holds the pointer still ([`mouse::freeze`]).
    fn pointer_freeze(&mut self) -> u16;

    /// `102Ch:03CAh(buffer, surface)`: saves what the pointer covers on
    /// a surface ([`mouse::save`]).
    fn pointer_save(&mut self, buffer: Far, surface: Far);

    /// `102Ch:0409h(image, surface)`: draws an image where the pointer
    /// is ([`mouse::draw`]).
    fn pointer_draw(&mut self, image: Far, surface: Far);

    /// `102Ch:0BE0h(from, to)`: copies a shape of the pointer
    /// ([`mouse::copy_shape`]).
    fn pointer_shape_copy(&mut self, from: Far, to: Far);

    /// `102Ch:0000h(x, y)`: puts the pointer at a place
    /// ([`mouse::move_to`]).
    fn pointer_move(&mut self, x: u16, y: u16);

    /// `102Ch:0D10h(elapsed)`: lets the time go by for the pointer
    /// ([`mouse::tick`]).
    #[expect(dead_code, reason = "the timer calls it, which is not built yet")]
    fn pointer_tick(&mut self, elapsed: u16);

    /// `00B2h:06C3h(kind)`: gives the pointer a kind and answers the one
    /// it had ([`cursor::kind`]).
    fn pointer_kind(&mut self, kind: u16) -> u16;

    /// `0000h:01E2h(dividend, divisor)` (`0x01E2`–`0x028C`): the quotient
    /// of two signed double words, the low word of each first, rounded
    /// toward zero. With the divisor's high word zero and either the
    /// dividend's high word or the divisor's low word zero, the low words
    /// are divided unsigned in one instruction (`0x0280`), which a
    /// divisor of zero faults.
    fn long_divide(&mut self, a: (u16, u16), b: (u16, u16)) -> (u16, u16);

    /// `0248h:0035h(walker, elapsed)`: moves a walker along its route
    /// ([`walkers::step`]).
    fn walker_step(&mut self, walker: Far, elapsed: u16) -> u16;

    /// `0FD5h:04C0h(sprite, out, room, x_scale, y_scale)`: writes the
    /// sprite scaled to `out`, where it fits in `room` bytes
    /// ([`scale::scale`]).
    fn sprite_scale(&mut self, sprite: Far, out: Far, room: u16, x_scale: u16, y_scale: u16)
    -> u16;
}

impl Engine for Adventure {
    fn sprite_window(
        &mut self,
        left: u16,
        top: u16,
        width: u16,
        height: u16,
        columns: u16,
        rows: u16,
        data: Far,
    ) {
        let state = start::SPRITE_AT;
        self.set_far_word(state.at(0xC), data.off); // 0x179EA
        self.set_far_word(state.at(0xE), data.seg);
        self.set_far_word(state, left);
        self.set_far_word(state.at(4), left.wrapping_add(width));
        self.set_far_word(state.at(2), top);
        self.set_far_word(state.at(6), top.wrapping_add(height));
        self.set_far_word(state.at(8), columns);
        self.set_far_word(state.at(0xA), rows);
    }

    fn segment(&self, image: u16) -> u16 {
        image
    }

    fn image_draw(&mut self, x: u16, y: u16, image: Far) {
        self.target_image(x, y, image);
    }

    fn image_part(&mut self, at: (u16, u16), image: Far, from: (u16, u16), size: (u16, u16)) {
        self.target_part(at, image, from, size);
    }

    fn rect_dim(&mut self, x: u16, y: u16, width: u16, height: u16, descriptor: Far) {
        screen::dim(self, x, y, width, height, descriptor);
    }

    fn text_draw(&mut self, x: u16, y: u16, text: Far) {
        font::draw(self, x, y, text);
    }

    fn text_width(&mut self, text: Far) -> u16 {
        font::width(self, text)
    }

    fn glyph_width(&mut self, code: u16) -> u16 {
        font::glyph_width(self, code)
    }

    fn sprite_recolor(&mut self, sprite: Far, delta: u16) {
        let [delta, _] = delta.to_le_bytes();
        if let Some(bytes) = self.span(sprite) {
            sprites::recolor(bytes, delta);
        }
    }

    fn glyph_draw(&mut self, x: u16, y: u16, code: u8) {
        font::draw_code(self, x, y, code);
    }

    fn line_across(&mut self, x: u16, y: u16, length: u16, color: u16) {
        self.on_target(|pixels, pitch| draw::across(pixels, pitch, (x, y), length, color));
    }

    fn line_down(&mut self, x: u16, y: u16, length: u16, color: u16) {
        self.on_target(|pixels, pitch| draw::down(pixels, pitch, (x, y), length, color));
    }

    fn rect_checker(&mut self, x: u16, y: u16, width: u16, height: u16, first: u16, second: u16) {
        self.on_target(|pixels, pitch| {
            draw::checker(pixels, pitch, (x, y), (width, height), (first, second));
        });
    }

    fn rect_frame(&mut self, x: u16, y: u16, width: u16, height: u16, pattern: Far, count: u16) {
        self.target_frame((x, y), (width, height), pattern, count);
    }

    fn rect_outline(&mut self, x: u16, y: u16, width: u16, height: u16, color: u16) {
        self.on_target(|pixels, pitch| {
            draw::outline(pixels, pitch, (x, y), (width, height), color);
        });
    }

    fn sound_bank(&mut self, first: Far, _second: Far) {
        // The two pointers are `+14h` and `+38h` of one module, always.
        let song = sound::module_of(first);
        let bytes = (first != Far::NULL)
            .then(|| self.span(song).map(|bytes| bytes.to_vec()))
            .flatten();
        self.sound
            .bank(bytes.as_deref().map(|bytes| (bytes, heap::linear(song))));
    }

    fn sound_song(&mut self, data: Far) {
        let song = self.span(data).map(|bytes| bytes.to_vec());
        self.sound.set_song(song.unwrap_or_default());
    }

    fn sound_count(&mut self, count: u16) {
        self.sound.play(count);
    }

    fn sound_fade(&mut self, ms: u16) {
        self.sound.fade(ms);
    }

    fn sound_level(&mut self) -> u16 {
        self.sound.clock().level()
    }

    fn sound_pass(&mut self) -> u16 {
        self.sound.clock().pass()
    }

    fn sound_effect(&mut self, sample: Far, repeats: u16) {
        if let Some(bytes) = self.span(sample).map(|bytes| bytes.to_vec()) {
            self.sound.effect(&bytes, repeats);
        }
    }

    fn sound_effects_halt(&mut self, _wait: u16) {
        self.sound.effects_stop();
    }

    fn sound_note(&mut self, _id: u16) {
        // No driver of notes is there ([`sound`]).
    }

    fn sound_notes_halt(&mut self) {
        // No driver of notes is there ([`sound`]).
    }

    fn sound_halt(&mut self) {
        self.sound.stop();
    }

    fn archive_open(&mut self, name: Far, into: Far) -> Far {
        self.framed(|me| me.archive_opened(name, into))
    }

    fn archive_entry(&mut self, archive: Far, index: u16, into: Far, low: u16, high: u16) -> Far {
        let size = (u32::from(high) << 16) | u32::from(low);
        self.archive_brought(archive, index, into, size)
    }

    fn surface_describe(&mut self, out: Far) {
        self.target_describe(out);
    }

    fn save_capture(&mut self) {
        self.title(0x0A89, 0x033C, &[]);
        self.keep_saved();
    }

    fn save_restore(&mut self) {
        self.title(0x0A89, 0x0445, &[]);
    }

    fn dialogue_call(&mut self, routine: Far, code: u16) {
        self.handed_out(routine, code);
    }

    fn mouse_driver(&mut self, function: u16, _button: u16) -> [u16; 4] {
        match function {
            // Is the driver there: it is, with two buttons.
            0 => [0xFFFF, 2, 0, 0],
            // The buttons, in `AX`.
            5 => [self.mouse.buttons | self.mouse.tapped, 0, 0, 0],
            // The motion counted since it was last asked for.
            0xB => {
                let (across, down) = std::mem::take(&mut self.mouse.moved);
                [0, 0, across.cast_unsigned(), down.cast_unsigned()]
            }
            // The driver's own pointer, which is never shown.
            _ => [0; 4],
        }
    }

    fn interrupt_vector(&mut self, number: u8) -> Far {
        self.vectors.get(&number).copied().unwrap_or(Far::NULL)
    }

    fn set_interrupt_vector(&mut self, number: u8, handler: Far) {
        self.vectors.insert(number, handler);
    }

    fn keys_before(&mut self) {
        let Some(word) = self.typing.take() else {
            return;
        };
        let bios = |off: u16| Far { off, seg: 0x40 };
        let at = self.far_word(bios(0x1C));
        let mut next = at.wrapping_add(2);
        if next >= self.far_word(bios(0x82)) {
            next = self.far_word(bios(0x80));
        }
        // A full buffer drops the key.
        if next != self.far_word(bios(0x1A)) {
            self.set_far_word(bios(at), word);
            self.set_far_word(bios(0x1C), next);
        }
    }

    fn pointer_freeze(&mut self) -> u16 {
        mouse::freeze(self)
    }

    fn pointer_save(&mut self, buffer: Far, surface: Far) {
        mouse::save(self, buffer, surface);
    }

    fn pointer_draw(&mut self, image: Far, surface: Far) {
        mouse::draw(self, image, surface);
    }

    fn pointer_shape_copy(&mut self, from: Far, to: Far) {
        mouse::copy_shape(self, from, to);
    }

    fn pointer_move(&mut self, x: u16, y: u16) {
        mouse::move_to(self, x, y);
        // The hand is where the pointer is from here on.
        self.mouse.hand = None;
        self.mouse.jump = Some((x, y));
    }

    fn pointer_tick(&mut self, elapsed: u16) {
        mouse::tick(self, elapsed);
    }

    fn pointer_kind(&mut self, kind: u16) -> u16 {
        cursor::kind(self, kind)
    }

    fn long_multiply(&mut self, a: (u16, u16), b: (u16, u16)) -> (u16, u16) {
        helpers::long_multiply(a, b)
    }

    fn long_divide(&mut self, a: (u16, u16), b: (u16, u16)) -> (u16, u16) {
        helpers::long_divide(a, b).unwrap_or_else(|| {
            // The instruction's fault, which ends the original.
            self.unbuilt("long_divide", "0000h:01E2h by zero");
            (0, 0)
        })
    }

    fn walker_step(&mut self, walker: Far, elapsed: u16) -> u16 {
        walkers::step(self, walker, elapsed)
    }

    fn sprite_scale(
        &mut self,
        sprite: Far,
        out: Far,
        room: u16,
        x_scale: u16,
        y_scale: u16,
    ) -> u16 {
        // The sprite's bytes are taken out of their block first: its
        // header and a byte a pixel.
        let sides = usize::from(self.far_word(sprite)) * usize::from(self.far_word(sprite.at(2)));
        let Some(source) = self.span(sprite).map(|bytes| {
            let most = bytes.len().min(8 + sides);
            bytes[..most].to_vec()
        }) else {
            return 0;
        };
        let Some(target) = self.span(out) else {
            return 0;
        };
        scale::scale(&source, target, room, x_scale, y_scale)
    }

    fn tiles_cells(
        &mut self,
        cells: Far,
        _width: u16,
        height: u16,
        columns: u16,
        rows: u16,
    ) -> u16 {
        let count = usize::from(columns.wrapping_mul(rows));
        let Some(grid) = self.span(cells) else {
            return 0;
        };
        let mut bytes = grid[..count.min(grid.len())].to_vec();
        let answer = self.tiles.cells(&mut bytes, height, columns, rows);
        if let Some(grid) = self.span(cells) {
            grid[..bytes.len()].copy_from_slice(&bytes);
        }
        answer
    }
}

/// The memory the logic reads and writes itself.
impl Adventure {
    /// `DS:addr`.
    fn mem_byte(&self, addr: u16) -> u8 {
        self.low[usize::from(addr)]
    }

    /// Writes `DS:addr`.
    fn set_mem_byte(&mut self, addr: u16, v: u8) {
        self.low[usize::from(addr)] = v;
    }

    /// The innermost frame.
    fn top(&self) -> &Frame {
        self.frames.last().unwrap_or(&NO_FRAME)
    }

    /// A handler's routine at `routine`, called with `code`: one a
    /// handler handed out as a far pointer. The figure's record keeps the
    /// one it was given in a room after the room is left, so that it need
    /// not be the running handler's.
    fn handed_out(&mut self, routine: Far, code: u16) {
        let Some(logic) = (self.build.owner)(routine) else {
            self.unbuilt("object_call", "no room has the routine");
            return;
        };
        if !self.framed(|me| (logic.callback)(me, routine.off, code)) {
            self.unbuilt("object_call", "the handler has no routine there");
        }
    }
}

/// The timer's countdowns as a run begins with them. The original ships
/// them as zero, and where they stand when a room is entered depends on
/// every interrupt since the library's start. Here the tick's stays at
/// zero, which has every interrupt of [`timer::TICK`] cycles count one
/// tick, and the others begin a full period away.
const TIMER_AT_START: timer::Timer = timer::Timer {
    thousandth: timer::THOUSANDTH,
    tick: 0,
    hundredth: timer::HUNDREDTH,
    tenth: 10,
    machine: 0,
    callbacks: timer::HUNDREDTH,
};

/// `0000h:046Ch`: the BIOS's count of its clock, a double word.
const CLOCK: Far = Far { off: 0x46C, seg: 0 };
/// Its linear address.
const CLOCK_AT: usize = 0x46C;

/// The frame of a run that has none: never the case, and harmless if so.
static NO_FRAME: Frame = Frame {
    base: 0,
    locals: [0; LOCALS],
};

/// What [`Api`] asks of the memory.
impl Adventure {
    /// [`Api::frame_ptr`].
    fn frame_far(&self, below: u16) -> Far {
        Far {
            off: self.top().base.wrapping_sub(below),
            seg: self.build.stack,
        }
    }

    /// [`Api::local`].
    fn frame_local(&self, i: usize) -> u16 {
        self.top().locals.get(i).copied().unwrap_or(0)
    }

    /// [`Api::set_local`].
    fn set_frame_local(&mut self, i: usize, v: u16) {
        if let Some(slot) = self.frames.last_mut().and_then(|f| f.locals.get_mut(i)) {
            *slot = v;
        }
    }
}

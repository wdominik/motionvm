//! The game's options, `0865h:03E5h`: eight rows over the room's picture
//! — music, texts of help, speed of the texts, speed of the walk, save,
//! load, quit, back to the game — and the box `0865h:00C3h` that three of
//! them ask first.
//!
//! The original runs them as a loop of its own inside the call: the screen
//! is built and dissolves in, and each pass of the loop polls the input
//! once, follows the pointer and takes one event at most, until a row
//! closes it. The box has a loop of its own inside the first one's pass.
//! Here the loops are turned inside out: [`begin`] builds the screen and
//! [`Menu::turn`] runs a pass. The regions of the rows and of the box lie
//! in the frame of the call, as do the descriptors of the surfaces it puts
//! aside, so that a turn is run in the frame [`begin`] had.
//!
//! The rows are records of the program, eight of ten bytes with a row of
//! far pointers to them: `+0` the ink, `+1` the ground, `+2` the row on
//! the screen, `+4` which of the texts stands there, `+6` a far pointer to
//! the far pointers to the texts, with a null pointer behind the last.

use super::Engine;
use super::regions;
use super::room::{global, pointer};
use crate::titles::parsec1993::Far;

/// `DS:209Eh`: the far pointers to the rows' records, with a null one
/// behind the last.
const ROWS: u16 = 0x209E;
/// `DS:14CCh`: the heading.
const HEADING: u16 = 0x14CC;
/// `DS:20F2h`: the panel's line of text meanwhile, an empty one.
const LINE: u16 = 0x20F2;
/// `DS:201Eh`, `DS:202Ah`, `DS:2036h`, `DS:2042h`: the boxes' texts, three
/// far pointers each, the question and its two answers.
const ASK_SAVE: u16 = 0x201E;
const ASK_LOAD: u16 = 0x202A;
const ASK_QUIT: u16 = 0x2036;
const ASK_SAVE_FIRST: u16 = 0x2042;

/// `[205Ch]`, `[2066h]`, `[2070h]`: which text the second, the third and
/// the fourth row show.
const SHOWN_HELP: u16 = 0x205C;
const SHOWN_TEXT: u16 = 0x2066;
const SHOWN_WALK: u16 = 0x2070;
/// `[2200h]`: whether the texts of help are shown.
const HELP: u16 = 0x2200;
/// `[21F8h]`: the four words of the speed of the texts.
const TEXT: u16 = 0x21F8;
/// `DS:20C2h`: the three speeds the third row has, four words each.
const TEXTS: u16 = 0x20C2;
/// Byte `[225Ch]`: the speed of the figure's walk, `+14h` of its walker's
/// record.
const WALK: u16 = 0x225C;
/// `DS:20DAh`: the three speeds the fourth row has, a byte each.
const WALKS: u16 = 0x20DA;

/// `[00A6h]`: bit 0 has the music play.
const MUSIC: u16 = 0xA6;
/// `[00AAh]`: the far pointer to the song, and `[00A8h]` the count it is
/// started with.
const SONG: u16 = 0xAA;
const SONG_COUNT: u16 = 0xA8;
/// `[009Eh]`: not zero where there is a driver of music, and `[00A4h]`
/// where that one wants its instruments.
const MUSIC_THERE: u16 = 0x9E;
const INSTRUMENTS: u16 = 0xA4;

/// `[2F9Ah]`: the room the main loop calls next; `FFFDh` ends the program.
const ROOM: u16 = 0x2F9A;
/// `[2E7Ch]`: the far pointer to the descriptor of the surface everything
/// is drawn on.
const SURFACE: u16 = 0x2E7C;
/// `[2B3Ch]`: the far pointer to a record of `10h` bytes with the far
/// pointer to the surface's pixels at `+0Ch`.
const PICTURE: u16 = 0x2B3C;
/// `[00B6h]`: the far pointer to the screen.
const SCREEN: u16 = 0xB6;
/// `[2B38h]`: the far pointer to the font's record: its height at `+2`,
/// and at `+4` the ink.
const FONT: u16 = 0x2B38;
/// `[2AF6h]`, `[2AFAh]`: the event of the input's last poll, and its code;
/// `[2B08h]`: the far pointer to the region under the pointer.
const EVENT: u16 = 0x2AF6;
const CODE: u16 = 0x2AFA;
const REGION: u16 = 0x2B08;
/// `[2E4Eh]`: hundredths of a second.
const HUNDREDTHS: u16 = 0x2E4E;

/// `19D3h:0000h`: a region as large as the screen, with the number 0.
const WHOLE: (u16, u16) = (0x19D3, 0);

/// Where in the frame the rows' regions begin (`[bp-BCh]`).
const ROW_REGIONS: u16 = 0xBC;
/// Where in the frame the descriptors are put aside (`[bp-2Ch]`).
const ASIDE: u16 = 0x2C;
/// Where the box's regions begin, counted from the base of the options'
/// frame: the box's own lies `CAh` below — the options' locals and two
/// saved registers, the box's argument, its return address and the saved
/// base — and they at `[bp-3Eh]` of that.
const BOX_REGIONS: u16 = 0xCA + 0x3E;
/// A region's record.
const REGION_SIZE: u16 = 0x12;

/// The part of the screen the options cover, and the pixels in it.
const WIDTH: u16 = 0x140;
const HEIGHT: u16 = 0x80;
const PIXELS: u16 = 0xA000;
/// The column everything is centered on.
const MIDDLE: u16 = 0xA0;
/// The box's height, and that of its three parts.
const BOX_HEIGHT: u16 = 0x3C;
const BOX_ROW: u16 = 0x14;
/// How long the options dissolve in, in hundredths.
const DISSOLVE: u16 = 100;

/// The colors: the ground, the ground behind the rows, the heading, the
/// row under the pointer, the box's two frames and its question's ground,
/// the frame around an answer, and the answers.
const GROUND: u16 = 0xE6;
const BAND: u16 = 0xEE;
const HEADING_INK: u8 = 0xF4;
const HOVER_INK: u8 = 0xFE;
const FRAMES: [u16; 3] = [0xFE, 0xFF, 0xEA];
const ANSWER_FRAME: u16 = 0xE7;
const QUESTION_INK: u8 = 0xFE;
const YES_INK: u8 = 0xF8;
const NO_INK: u8 = 0xFA;

/// What a box asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// Row 5: whether to save.
    Save,
    /// Row 6: whether to load.
    Load,
    /// Row 7: whether to quit.
    Quit,
    /// Row 7, once more: whether to save before.
    SaveFirst,
}

/// A box that is up.
#[derive(Debug, Clone, Copy)]
struct Question {
    /// What it asks for.
    ask: Ask,
    /// Where it lies, and how wide it is.
    left: u16,
    top: u16,
    width: u16,
    /// `[bp-8]`: the answer the pointer was on in the last pass, −1 before
    /// the first.
    on: u16,
}

/// What the options are at.
#[derive(Debug, Clone, Copy)]
enum Phase {
    /// They dissolve in.
    Dissolve,
    /// The loop over the rows.
    Rows,
    /// The loop of a box.
    Box(Question),
}

/// The options while they are up.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Menu {
    /// What they are at.
    phase: Phase,
    /// `[bp-4]`: the row the pointer was on in the last pass, from 1 on; 0
    /// for none.
    on: u16,
    /// How many times the dissolve has drawn.
    drawn: u32,
}

/// The record of a row, from 0 on; nothing behind the last.
fn row(api: &dyn Engine, number: u16) -> Option<Far> {
    let record = global(api, ROWS.wrapping_add(number << 2));
    (record != Far::NULL).then_some(record)
}

/// The record of the row with the region's number, from 1 on, that the
/// original reads at `DS:209Ah` and four times the number.
fn numbered(api: &dyn Engine, number: u16) -> Far {
    global(api, ROWS.wrapping_sub(4).wrapping_add(number << 2))
}

/// The text a row shows.
fn shown(api: &mut dyn Engine, row: Far) -> Far {
    let texts = pointer(api, row.at(6));
    let number = api.far_word(row.at(4));
    pointer(api, texts.at(number << 2))
}

/// `184Ah:0006h(list)` (`0x184A6`–`0x184CA`): how many far pointers stand
/// before the null one.
fn count(api: &mut dyn Engine, list: Far) -> u16 {
    let mut n = 0u16;
    while pointer(api, list.at(n << 2)) != Far::NULL {
        n = n.wrapping_add(1);
    }
    n
}

/// Half of a signed word, rounded down.
fn half(v: u16) -> u16 {
    (v.cast_signed() >> 1).cast_unsigned()
}

/// The height of the font.
fn line_height(api: &mut dyn Engine) -> u16 {
    let font = global(api, FONT);
    api.far_word(font.at(2))
}

/// `0795h:0443h(x, y, text)` (`0x07D93`–`0x07DBE`) after the ink is set: a
/// text in the middle of a column.
fn centered(api: &mut dyn Engine, ink: u8, x: u16, y: u16, text: Far) {
    let font = global(api, FONT);
    api.set_far_byte(font.at(4), ink);
    let width = api.text_width(text);
    api.text_draw(x.wrapping_sub(half(width)), y, text);
}

/// `0795h:046Fh(x, y, text)` (`0x07DBF`–`0x07DF7`) after the ink is set: a
/// text in the middle of a column and of a row.
fn amid(api: &mut dyn Engine, ink: u8, x: u16, y: u16, text: Far) {
    let height = line_height(api);
    centered(api, ink, x, y.wrapping_sub(height >> 1), text);
}

/// A row's text drawn in an ink.
fn write(api: &mut dyn Engine, row: Far, ink: u8) {
    let text = shown(api, row);
    let y = api.far_word(row.at(2));
    centered(api, ink, MIDDLE, y, text);
}

/// A row's text drawn in an ink, and its tiles marked, as wide as the text
/// and two columns more.
fn rewrite(api: &mut dyn Engine, row: Far, ink: u8) {
    write(api, row, ink);
    let text = shown(api, row);
    let width = api.text_width(text).wrapping_add(2);
    let y = api.far_word(row.at(2));
    let height = line_height(api);
    api.tiles_mark(half(WIDTH.wrapping_sub(width)), y, width, height);
}

/// `0865h:000Dh()` (`0x0865D`–`0x08712`): the options drawn, no row under
/// the pointer.
fn paint(api: &mut dyn Engine) {
    api.rect_fill(0, 0, WIDTH, HEIGHT, GROUND);
    api.rect_fill(0, 0xF, WIDTH, 0x62, BAND);
    let heading = api.ds(HEADING);
    centered(api, HEADING_INK, MIDDLE, 2, heading);
    let mut number = 0;
    while let Some(record) = row(api, number) {
        let ink = api.far_byte(record);
        write(api, record, ink);
        number += 1;
    }
}

/// The number of the region under the pointer (`0x08CA8`, `0x08902`), 0
/// for none.
fn under_pointer(api: &mut dyn Engine) -> u16 {
    let region = global(api, REGION);
    if region == Far::NULL {
        0
    } else {
        api.far_word(region.at(0x10))
    }
}

/// A region's record stored, active and with no kind, and put into the
/// list.
fn region(api: &mut dyn Engine, at: Far, corner: (u16, u16), size: (u16, u16), number: u16) {
    api.set_far_word(at.at(4), 1);
    api.set_far_byte(at.at(7), 0);
    api.set_far_byte(at.at(6), 0);
    let words = [corner.0, corner.1, size.0, size.1, number];
    for (word, place) in words.into_iter().zip([0x8, 0xA, 0xC, 0xE, 0x10]) {
        api.set_far_word(at.at(place), word);
    }
    regions::add(api, at);
}

/// Which of three a setting is by the middle one: 2 below it, 0 above it.
fn third(order: std::cmp::Ordering) -> u16 {
    match order {
        std::cmp::Ordering::Less => 2,
        std::cmp::Ordering::Equal => 1,
        std::cmp::Ordering::Greater => 0,
    }
}

/// `0865h:03E5h()` (`0x08A35`) up to where the dissolve starts
/// (`0x08C2A`).
///
/// The pointer is taken off the screen, and the surface drawn on and the
/// two descriptors at `[2E7Ch]` and `[2B3Ch]` are put aside
/// (`0795h:00EDh`). The rows show what is set, and each gets a region; the
/// surface becomes one of the screen's size, whose pixels lie behind its
/// descriptor, and the options are drawn on it.
pub(crate) fn begin(api: &mut dyn Engine) -> Menu {
    api.pointer_hide(); // 0x08A3B
    let aside = api.frame_ptr(ASIDE);
    api.surface_describe(aside); // 0x07A46
    let (descriptor, picture) = (global(api, SURFACE), global(api, PICTURE));
    api.movmem(descriptor, aside.at(8), 8);
    api.movmem(picture, aside.at(0x10), 0x10);
    let whole = Far {
        off: WHOLE.1,
        seg: api.segment(WHOLE.0),
    };
    regions::add(api, whole); // 0x08A53
    let line = api.ds(LINE);
    api.panel_status(line, 0);
    api.panel_suspend(); // 0x08A69
    api.panel_refresh();
    api.present_tiles(); // 0x08A73
    // 0x08A78: what the rows show.
    let help = api.word(HELP);
    api.set_word(SHOWN_HELP, help);
    let (now, middle) = (api.word(TEXT), api.word(TEXTS + 8));
    let speed = third(now.cast_signed().cmp(&middle.cast_signed()));
    api.set_word(SHOWN_TEXT, speed);
    let speed = third(api.byte(WALK).cmp(&0x12));
    api.set_word(SHOWN_WALK, speed);
    // 0x08ACA: the surface.
    api.set_far_word(descriptor, WIDTH);
    api.set_far_word(descriptor.at(2), 0xC8);
    api.set_far_word(descriptor.at(6), descriptor.seg);
    api.set_far_word(descriptor.at(4), descriptor.off.wrapping_add(8));
    api.surface_select(descriptor); // 0x08AED
    api.set_far_word(picture.at(0xE), descriptor.seg);
    api.set_far_word(picture.at(0xC), descriptor.off.wrapping_add(8));
    // 0x08B12: the rows.
    let mut number = 0u16;
    while let Some(record) = row(api, number) {
        let texts = pointer(api, record.at(6));
        let texts = count(api, texts).cast_signed();
        if texts <= api.far_word(record.at(4)).cast_signed() {
            api.set_far_word(record.at(4), 0); // 0x08B43
        }
        let at = api
            .frame_ptr(ROW_REGIONS)
            .at(number.wrapping_mul(REGION_SIZE));
        let y = api.far_word(record.at(2));
        let height = line_height(api);
        number += 1;
        region(api, at, (0, y), (WIDTH, height), number); // 0x08BE6
    }
    paint(api); // 0x08C02
    api.set_word(HUNDREDTHS, 0); // 0x08C24
    Menu {
        phase: Phase::Dissolve,
        on: 0,
        drawn: 0,
    }
}

/// `0x08C2A`–`0x08C68`: one draw of the dissolve: a pixel at random and
/// the one as far from the end, from the surface to the screen.
pub(crate) fn dissolve(api: &mut dyn Engine) {
    let at = api.random(0, PIXELS / 2);
    let (surface, screen) = (pixels(api), global(api, SCREEN));
    for at in [at, PIXELS.wrapping_sub(at).wrapping_sub(1)] {
        let color = api.far_byte(surface.at(at));
        api.set_far_byte(screen.at(at), color);
    }
}

/// The surface's pixels.
fn pixels(api: &mut dyn Engine) -> Far {
    let descriptor = global(api, SURFACE);
    pointer(api, descriptor.at(4))
}

impl Menu {
    /// A pass of the loop the options are at. Answers whether they have
    /// closed.
    ///
    /// The dissolve goes on for a hundred hundredths and draws as often as
    /// the machine can: `draws` times in all, spread over the hundredths as
    /// they pass, and once at least.
    pub(crate) fn turn(&mut self, api: &mut dyn Engine, draws: u32) -> bool {
        match self.phase {
            Phase::Dissolve => {
                let now = api.word(HUNDREDTHS).min(DISSOLVE);
                let due = u64::from(draws) * u64::from(now) / u64::from(DISSOLVE);
                while self.drawn == 0 || u64::from(self.drawn) < due {
                    dissolve(api);
                    self.drawn += 1;
                }
                if now == DISSOLVE {
                    self.dissolved(api);
                }
                false
            }
            Phase::Rows => self.over_rows(api),
            Phase::Box(question) => self.asked(api, question),
        }
    }

    /// Whether they have dissolved in.
    pub(crate) fn is_whole(&self) -> bool {
        !matches!(self.phase, Phase::Dissolve)
    }

    /// `0x08C78`–`0x08C99`: all of the options on the screen, the pointer
    /// shown and the keys not yet read dropped.
    pub(crate) fn dissolved(&mut self, api: &mut dyn Engine) {
        let (surface, screen) = (pixels(api), global(api, SCREEN));
        api.movmem(surface, screen, PIXELS); // 0x08C87
        self.on = 0;
        api.pointer_show(); // 0x08C94
        api.key_flush();
        self.phase = Phase::Rows;
    }

    /// `0x08C9E`–`0x090A8`: a pass of the loop over the rows, as far as a
    /// box where a row asks one.
    fn over_rows(&mut self, api: &mut dyn Engine) -> bool {
        api.timer_check(); // 0x08C9E
        api.input_poll();
        let on = under_pointer(api);
        if on != self.on {
            if self.on.cast_signed() > 0 {
                // 0x08CD0: the row left, in its own ink.
                let left = numbered(api, self.on);
                let ink = api.far_byte(left);
                rewrite(api, left, ink);
            }
            self.on = on; // 0x08D95
            if on != 0 {
                let entered = numbered(api, on);
                rewrite(api, entered, HOVER_INK); // 0x08DA1
            }
        }
        if on == 0 {
            return self.passed(api, 0, false); // 0x08E5B
        }
        match api.word(EVENT) {
            // 0x08F72.
            0xFFFF => {
                let escape = api.word(CODE) == 0x100;
                self.passed(api, 0, escape)
            }
            // 0x08E79.
            5..=7 => self.chosen(api, on),
            _ => self.passed(api, 0, false),
        }
    }

    /// `0x08E79`–`0x08F6E`: the row a button was pressed on.
    fn chosen(&mut self, api: &mut dyn Engine, row: u16) -> bool {
        match row {
            1 => {
                music(api);
                self.passed(api, 1, false)
            }
            2..=4 => self.passed(api, row, false),
            5 => self.ask(api, Ask::Save), // 0x08EF8
            6 => self.ask(api, Ask::Load), // 0x08F1B
            7 => self.ask(api, Ask::Quit), // 0x08F38
            _ => self.passed(api, 0, true),
        }
    }

    /// `0x08F82`–`0x090A8`: the end of a pass: the row `step` goes on to
    /// its next text, 0 for none, where the options do not close; the
    /// tiles marked are shown; and the options close.
    fn passed(&self, api: &mut dyn Engine, step: u16, closes: bool) -> bool {
        if !closes && step != 0 {
            self.step(api, step);
        }
        api.present_tiles(); // 0x0909A
        api.tiles_clear();
        if closes {
            close(api);
        }
        closes
    }

    /// `0x08F92`–`0x09097`: a row's next text, the first one behind the
    /// last.
    fn step(&self, api: &mut dyn Engine, number: u16) {
        let row = numbered(api, number);
        let ink = if self.on == number {
            HOVER_INK
        } else {
            api.far_byte(row)
        };
        let ground = api.far_byte(row.at(1));
        let y = api.far_word(row.at(2));
        let height = line_height(api);
        api.rect_fill(0, y, WIDTH, height, ground.into()); // 0x08FE0
        let next = api.far_word(row.at(4)).wrapping_add(1);
        api.set_far_word(row.at(4), next);
        if shown(api, row) == Far::NULL {
            api.set_far_word(row.at(4), 0); // 0x09028
        }
        write(api, row, ink);
        api.tiles_mark(0, y, WIDTH, height); // 0x09092
    }

    /// `0865h:00C3h(texts)` (`0x08713`) up to its loop (`0x088F5`): the
    /// options drawn anew and a box over them, as wide as the widest of
    /// its texts and 16 columns more, with a region for each answer and
    /// one of the screen's size under them.
    fn ask(&mut self, api: &mut dyn Engine, ask: Ask) -> bool {
        // 0x08EFD, 0x08F1B, 0x08F38: no row is under the pointer after.
        self.on = 0;
        let texts = ask.texts();
        paint(api);
        api.tiles_mark(0, 0, WIDTH, HEIGHT); // 0x08727
        let mut width = 0u16;
        for n in 0..3 {
            let text = global(api, texts + 4 * n);
            let own = api.text_width(text);
            if n == 0 || own.cast_signed() > width.cast_signed() {
                width = own;
            }
        }
        let width = width.wrapping_add(0x10);
        let left = half(WIDTH.wrapping_sub(width));
        let top = half(HEIGHT - BOX_HEIGHT);
        let regions = api.frame_ptr(BOX_REGIONS);
        region(api, regions, (0, 0), (WIDTH, 0xC8), 0); // 0x087C7
        for n in 1..3 {
            let (at, y) = (regions.at(n * REGION_SIZE), top + n * BOX_ROW);
            region(api, at, (left, y), (width, BOX_ROW), n); // 0x0885C
        }
        let [outer, inner, ground] = FRAMES;
        for (edge, height, color) in [(2, BOX_HEIGHT, outer), (1, BOX_HEIGHT, inner)] {
            api.rect_fill(
                left.wrapping_sub(edge),
                top - edge,
                width.wrapping_add(2 * edge),
                height + 2 * edge,
                color,
            );
        }
        api.rect_fill(left, top, width, BOX_ROW, ground); // 0x088C1
        let question = global(api, texts);
        amid(api, QUESTION_INK, MIDDLE, top + 0xA, question);
        self.phase = Phase::Box(Question {
            ask,
            left,
            top,
            width,
            on: 0xFFFF,
        });
        false
    }

    /// `0x088F8`–`0x08A34`: a pass of a box's loop. A button pressed on an
    /// answer ends it: the options are drawn anew, the box's regions leave
    /// the list, and what the box asked for is done or not.
    fn asked(&mut self, api: &mut dyn Engine, mut question: Question) -> bool {
        api.timer_check(); // 0x088F8
        api.input_poll();
        let on = under_pointer(api);
        if on != question.on {
            question.on = on;
            question.follow(api);
        }
        self.phase = Phase::Box(question);
        if !matches!(api.word(EVENT), 5..=7) || on == 0 {
            return false;
        }
        paint(api); // 0x08A07
        api.tiles_mark(0, 0, WIDTH, HEIGHT);
        regions::remove_first(api, 3); // 0x08A1E
        self.phase = Phase::Rows;
        self.answered(api, question.ask, on == 1)
    }

    /// `0x08F0D`–`0x08F6E`: what follows a box's answer.
    fn answered(&mut self, api: &mut dyn Engine, ask: Ask, yes: bool) -> bool {
        match (ask, yes) {
            (Ask::Save, true) => {
                api.save_capture(); // 0x08F11
                self.passed(api, 0, true)
            }
            (Ask::Load, true) => {
                api.save_restore(); // 0x08F2F
                self.passed(api, 0, true)
            }
            (Ask::Save | Ask::Load, false) => self.passed(api, 0, false),
            (Ask::Quit, true) => self.ask(api, Ask::SaveFirst), // 0x08F51
            // 0x08F4A: the row goes on to its next text, of which it has
            // one.
            (Ask::Quit, false) => self.passed(api, 7, false),
            (Ask::SaveFirst, yes) => {
                if yes {
                    api.save_capture(); // 0x08F5B
                }
                api.set_word(ROOM, 0xFFFD); // 0x08F60
                self.passed(api, 0, true)
            }
        }
    }
}

impl Ask {
    /// Where the far pointers to the box's texts lie.
    fn texts(self) -> u16 {
        match self {
            Ask::Save => ASK_SAVE,
            Ask::Load => ASK_LOAD,
            Ask::Quit => ASK_QUIT,
            Ask::SaveFirst => ASK_SAVE_FIRST,
        }
    }
}

impl Question {
    /// `0x08921`–`0x089E3`: the two answers drawn anew, the one under the
    /// pointer in a frame, and shown.
    fn follow(&self, api: &mut dyn Engine) {
        let (left, top, width) = (self.left, self.top, self.width);
        api.rect_fill(left, top + BOX_ROW, width, 2 * BOX_ROW, GROUND);
        if let 1 | 2 = self.on {
            let y = top + 3 + self.on * BOX_ROW;
            api.rect_outline(left + 3, y, width.wrapping_sub(6), 0xE, ANSWER_FRAME); // 0x08963
        }
        let texts = self.ask.texts();
        for (n, ink) in [(1, YES_INK), (2, NO_INK)] {
            let text = global(api, texts + 4 * n);
            amid(api, ink, MIDDLE, top + 0xA + n * BOX_ROW, text);
        }
        api.tiles_mark(left, top, width, BOX_HEIGHT); // 0x089D6
        api.present_tiles();
        api.tiles_clear();
    }
}

/// `0x08E96`–`0x08EF5`: the music on or off: the song at `[00AAh]`
/// stopped or started.
fn music(api: &mut dyn Engine) {
    let plays = api.word(MUSIC) ^ 1;
    api.set_word(MUSIC, plays);
    let song = global(api, SONG);
    if song == Far::NULL {
        return;
    }
    if plays != 0 {
        let count = api.word(SONG_COUNT);
        api.song_start(song, count); // 0x08EED
    } else if api.word(MUSIC_THERE) != 0 {
        api.sound_halt(); // 0x08EB3
        if api.word(INSTRUMENTS) != 0 {
            api.sound_bank(Far::NULL, Far::NULL); // 0x08ECA
        }
    }
}

/// `0x090AB`–`0x0911C`: what the rows show becomes what is set, the input
/// is polled once more, the regions leave the list, and the surface and the
/// descriptors are put back (`0795h:0138h`), with every tile to be shown.
fn close(api: &mut dyn Engine) {
    let help = api.word(SHOWN_HELP);
    api.set_word(HELP, help);
    let speed = TEXTS.wrapping_add(api.word(SHOWN_TEXT) << 3);
    for at in [0, 2, 4, 6] {
        let word = api.word(speed.wrapping_add(at));
        api.set_word(TEXT + at, word);
    }
    let speed = api.byte(WALKS.wrapping_add(api.word(SHOWN_WALK)));
    api.set_byte(WALK, speed);
    api.input_poll(); // 0x090F2
    regions::remove_first(api, 9);
    let aside = api.frame_ptr(ASIDE);
    api.surface_select(aside); // 0x07A91
    let (descriptor, picture) = (global(api, SURFACE), global(api, PICTURE));
    api.movmem(aside.at(8), descriptor, 8);
    api.movmem(aside.at(0x10), picture, 0x10);
    api.tiles_set(); // 0x0910C
    api.panel_register();
}

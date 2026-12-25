//! The program's main routine: its start, the loop over the room table,
//! and its end.
//!
//! Re-expressed from `0058h:0002h` (image `0x0582`–`0x06F1`), which the
//! start-up code calls at `0x010D`, and the two near routines of its
//! segment, `0058h:0172h` (`0x06F2`–`0x084F`) and `0058h:02D0h`
//! (`0x0850`–`0x0856`), against [`Api`] alone.
//!
//! The loop calls the routine in the slot of the table at `DS:250Ch` that
//! the room word `[2F9Ah]` names, for as long as the word is not negative
//! (`0x0662`–`0x0688`). A slot holding a null pointer stores `FFF6h` in the
//! word (`0x0850`). The word the loop ends on decides what follows: −1 and
//! −2 go through `0865h:0AEDh`, with 1 and with 0, and `0865h:0E9Fh`; −3
//! and every other value go on at once to the saved game's writer
//! (`0x068A`–`0x06AF`).

use super::logic::{HERE, ROOM, SAMPLES, load_far, store_far};
use crate::titles::parsec1993::{Api, Far};

/// `[2B28h]`:`[2B2Ah]`: a far pointer; the address `0Ch` on from it goes
/// to `0085h:002Bh` twice, as source and as destination (`0x06FB`–`0x0711`).
const POINTER_2B28: u16 = 0x2B28;
/// `[2B30h]`:`[2B32h]`: the far pointer handed to `00B2h:09C8h`
/// (`0x0719`–`0x0721`).
const POINTER_2B30: u16 = 0x2B30;
/// `[33F3h]`: the `1000h` the first block is asked for with (`0x072C`).
const SIZE_33F3: u16 = 0x33F3;
/// `[33F5h]`:`[33F7h]`: the first block (`0x0736`–`0x073A`).
const BLOCK_33F5: u16 = 0x33F5;
/// `[33EFh]`:`[33F1h]`: the far pointer `16BCh:0E1Eh` answers
/// (`0x0754`–`0x0758`).
const POINTER_33EF: u16 = 0x33EF;
/// `[2244h]`: the size the second block is asked for with (`0x075B`).
const SIZE_2244: u16 = 0x2244;
/// `[33CCh]`:`[33CEh]`: the second block (`0x0765`–`0x0769`).
const BLOCK_33CC: u16 = 0x33CC;
/// `[00A2h]`: where it is 0, the samples' file is not loaded (`0x077C`).
const WORD_00A2: u16 = 0xA2;
/// `DS:133Dh`: the name `RESOURCE\PSAMPL.DAT` (`0x079F`).
const SAMPLES_NAME: u16 = 0x133D;
/// `DS:1351h`: the name `RESOURCE\DIALOG.DAT` (`0x0816`).
const DIALOGUES_NAME: u16 = 0x1351;
/// `[2F54h]`:`[2F56h]`: the far pointer to the loaded dialogue file's
/// table (`0x0842`–`0x0845`).
const DIALOGUES: u16 = 0x2F54;
/// `[33EBh]`:`[33EDh]`: a far pointer to a block whose far pointer at
/// `+74h` goes to `1188h:0210h` (`0x0594`–`0x05A0`).
const POINTER_33EB: u16 = 0x33EB;
/// `DS:0088h`: the string "STAT", which the first argument of the command
/// line is compared with (`0x05AF`).
const OPTION: u16 = 0x88;
/// `DS:008Dh`: the name `XP01STAT.DMP` (`0x05D9`, `0x06BB`).
const DUMP_NAME: u16 = 0x8D;
/// `DS:2EFCh`: the `48h` bytes read from that file at the start and
/// written to it at the end (`0x05EA`–`0x05F1`, `0x06CC`–`0x06D3`). It is
/// the table of a word per room that the shared entry's end raises
/// (`0x5D30`).
const DUMP: u16 = 0x2EFC;
/// The `48h` of those two calls.
const DUMP_LENGTH: u16 = 0x48;
/// `[006Fh]`: a word whose value shifted right by 6 is taken off
/// (`0x0611`–`0x0617`).
const WORD_006F: u16 = 0x6F;
/// `[2F42h]`: 639 less the answer of `187Ah:0870h` shifted right by 10
/// and less [`WORD_006F`] shifted right by 6 (`0x0600`–`0x0619`).
const WORD_2F42: u16 = 0x2F42;
/// `DS:250Ch`: the table of room routines, a far pointer a slot
/// (`0x0669`–`0x067A`).
const ROOMS: u16 = 0x250C;

/// Runs the near routine at `0058h:offset`; `false` for an offset there
/// is none at.
#[cfg(test)]
pub(super) fn near(api: &mut dyn Api, offset: u16) -> bool {
    match offset {
        0x172 => setup(api),
        0x2D0 => missing(api),
        _ => return false,
    }
    true
}

/// `0058h:0002h(count, arguments)` (`0x0582`–`0x06F1`), the C `main`: of
/// the five words the start-up code pushes it reads the argument count and
/// the far pointer to the arguments. Starts the engine (`00B2h:000Ah`),
/// does as [`setup`], and has the panel's data loaded and the sound entry
/// called. A first argument of "STAT" reads [`DUMP`] from `XP01STAT.DMP`
/// here and writes it there after the loop. Then [`WORD_2F42`] is stored,
/// `[2F9Ch]` set to −1, the saved game read (`0x0623`), the surface
/// selected and cleared and the options called (`0x065B`), and the loop
/// runs. After it the saved game is written (`0x06AF`) and
/// `00B2h:0908h` called with two zero words (`0x06E2`–`0x06E6`).
#[cfg(test)]
pub(super) fn run(api: &mut dyn Api, count: u16, arguments: Far) -> u16 {
    let statistics = begin(api, count, arguments);
    while let Some(room) = next(api) {
        let slot = ROOMS.wrapping_add(room << 2);
        api.room_call(load_far(api, slot)); // 0x067A
    }
    ending(api);
    end(api, statistics)
}

/// The main routine up to its loop, `0x0582`–`0x065F`. Whether the first
/// argument asked for the statistics, which [`end`] is told.
pub(super) fn begin(api: &mut dyn Api, count: u16, arguments: Far) -> bool {
    api.engine_start(); // 0x0587
    setup(api); // 0x058C
    api.load_panel_data(); // 0x058F
    let panel = load_far(api, POINTER_33EB);
    let seg = api.far_word(panel.at(0x76));
    let off = api.far_word(panel.at(0x74));
    api.sound_entry(Far { seg, off }); // 0x05A0
    let statistics = count.cast_signed() > 1 && matches_option(api, arguments);
    if statistics {
        // 0x05D6
        let handle = api.file_open(api.ds(DUMP_NAME), 0);
        if handle.cast_signed() >= 0 {
            api.file_read(handle, api.ds(DUMP), DUMP_LENGTH);
            api.file_close(handle);
        }
    }
    let (low, high) = api.heap_available(); // 0x0600
    let available = api.shift_right_signed(low, high, 10);
    api.set_word(
        WORD_2F42,
        639u16
            .wrapping_sub(available)
            .wrapping_sub(api.word(WORD_006F) >> 6),
    );
    api.set_word(HERE, 0xFFFF);
    api.save_load(); // 0x0623
    super::room32::select(api); // 0x0628–0x064B
    api.surface_clear(0);
    api.options();
    statistics
}

/// The main routine behind [`ending`], `0x06AF`–`0x06F1`: the saved game
/// written, and the program's end.
pub(super) fn end(api: &mut dyn Api, statistics: bool) -> u16 {
    api.save_write(); // 0x06AF
    if statistics {
        // 0x06B8
        let handle = api.file_create(api.ds(DUMP_NAME), 0x20);
        if handle.cast_signed() >= 0 {
            api.file_write(handle, api.ds(DUMP), DUMP_LENGTH);
            api.file_close(handle);
        }
    }
    api.terminate(Far::NULL, None) // 0x06E6
}

/// Whether the first argument, the far pointer at `+4` of the argument
/// vector, compares equal to [`OPTION`] (`0x05AE`–`0x05C7`).
fn matches_option(api: &mut dyn Api, arguments: Far) -> bool {
    let seg = api.far_word(arguments.at(6));
    let off = api.far_word(arguments.at(4));
    api.string_compare(Far { seg, off }, api.ds(OPTION)) == 0
}

/// The loop's test, `0x0662`–`0x0688`: the room whose routine the loop
/// calls next, read from the room word each time round, and `None` when
/// the word has gone negative and the loop is over. A slot holding a null
/// pointer is passed as the original passes it ([`missing`], `0x0680`).
pub(super) fn next(api: &mut dyn Api) -> Option<u16> {
    while api.word(ROOM).cast_signed() >= 0 {
        let room = api.word(ROOM);
        let slot = ROOMS.wrapping_add(room << 2);
        if load_far(api, slot) != Far::NULL {
            return Some(room);
        }
        missing(api); // 0x0680
    }
    None
}

/// What follows the loop, `0x068A`–`0x06A9`, by the word it ended on.
pub(super) fn ending(api: &mut dyn Api) {
    match api.word(ROOM) {
        0xFFFE => api.end_display(0), // 0x06AB
        0xFFFF => api.end_display(1), // 0x069C
        _ => return,                  // 0x0690 and 0x069A
    }
    api.end_finish(); // 0x06A4
}

/// `0058h:02D0h` (`0x0850`–`0x0856`), the near routine called for a slot
/// that holds a null pointer: `FFF6h` in the room word.
fn missing(api: &mut dyn Api) {
    api.set_word(ROOM, 0xFFF6);
}

/// `0058h:0172h` (`0x06F2`–`0x084F`), the near routine the main routine
/// calls at `0x058C`. Scales the palette at [`POINTER_2B28`] in place,
/// hands [`POINTER_2B30`] to `00B2h:09C8h`, asks for two blocks and for
/// the far pointer of `16BCh:0E1Eh`, and stops through `00B2h:0908h` when
/// the first block is null (`0x073D`–`0x0747`). Clears the `40h` bytes of
/// the sample table at `DS:2F58h`; where [`WORD_00A2`] is not 0, loads
/// `PSAMPL.DAT` and copies as many far pointers out of its table as
/// `0085h:0147h` answers, from the last to the first (`0x0783`–`0x07F8`).
/// Loads `DIALOG.DAT`, keeps its table's pointer in [`DIALOGUES`] and
/// calls `085Dh:0009h`.
fn setup(api: &mut dyn Api) {
    let palette = load_far(api, POINTER_2B28).at(12);
    api.palette_scale(palette, palette, 12, 128); // 0x0711
    api.palette_block(load_far(api, POINTER_2B30));
    api.set_word(SIZE_33F3, 0x1000);
    let first = api.heap_allocate(0x1000); // 0x0730
    store_far(api, BLOCK_33F5, first);
    if first == Far::NULL {
        api.terminate(Far::NULL, None); // 0x0747
    }
    let state = api.sprite_state();
    store_far(api, POINTER_33EF, state);
    let second = api.heap_allocate(api.word(SIZE_2244));
    store_far(api, BLOCK_33CC, second);
    api.setmem(api.ds(SAMPLES), 0, 64); // 0x0774
    if api.word(WORD_00A2) != 0 {
        // 0x077C
        let (table, count) = load_table(api, SAMPLES_NAME);
        for index in (0..count).rev() {
            // 0x07D5–0x07F8
            let offset = index << 2;
            let source = table.at(offset);
            let seg = api.far_word(source.at(2));
            let off = api.far_word(source);
            store_far(api, SAMPLES.wrapping_add(offset), Far { seg, off });
        }
    }
    let (table, _) = load_table(api, DIALOGUES_NAME); // 0x07FA
    store_far(api, DIALOGUES, table);
    api.song_setup(); // 0x0849
}

/// `0x0783`–`0x07C5` and `0x07FA`–`0x0839`: a descriptor at BP−62h with
/// its four words at `+55h` to `+5Bh` zeroed, the path made from `name`
/// and the file loaded; the far pointer the load leaves at `+59h` goes to
/// `0085h:0147h`. The pointer, and that routine's answer.
fn load_table(api: &mut dyn Api, name: u16) -> (Far, u16) {
    let path = api.frame_ptr(0x62);
    api.set_far_word(path.at(0x57), 0);
    api.set_far_word(path.at(0x55), 0);
    api.set_far_word(path.at(0x5B), 0);
    api.set_far_word(path.at(0x59), 0);
    api.make_path(api.ds(name), path, 0x50);
    api.load_file(path);
    let table = Far {
        seg: api.far_word(path.at(0x5B)),
        off: api.far_word(path.at(0x59)),
    };
    let count = api.relocate_table(table);
    (table, count)
}

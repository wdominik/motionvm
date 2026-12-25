//! Room 21.
//!
//! Re-expressed from the handler at `0E17h:000Ch` (image `0xE17C`–`0xE60F`)
//! and its near routines — `0E17h:04E0h` (`0xE650`–`0xE6E2`), `058Fh`
//! (`0xE6FF`–`0xE70D`), `059Eh` (`0xE70E`–`0xE78F`) and `063Ch`
//! (`0xE7AC`–`0xEBAE`) — against [`Api`] alone. The room hands the engine no
//! routine of its own.
//!
//! State: `[33B0h]`: the entry stores `FFh` when the entry word less 10 is
//! 3 (`0xE1C1`). Below 2, verb 2 on one of the operands 48 to 52 whose
//! index is not `[3256h]` stores 1 and names the line `0020h`
//! (`0xE343`–`0xE36F`). At 2 with `[3256h]` at 3, verb 7 with the operands
//! 0 and 74 names the line `0199h` (`0xE558`–`0xE566`), and mode 5 with
//! operand 74 names the line `011Dh` and stores no room
//! (`0xE5A8`–`0xE5B6`).

use super::logic::{
    ENTRY, FIRST, HERE, MODE, REC_FRAME, ROOM, SAMPLES, SECOND, STATE_33B0, STATUS, STEP, VERB,
    clear_flag, flagged, keep, kept, leave, load_far, reply, say, set_flag, stays, store_far,
};
use crate::titles::parsec1993::logic::{no_callback, polled};
use crate::titles::parsec1993::{Api, Far, Logic, Sequence, Turn};

/// `[3928h]`:`[392Ah]`: where the entry keeps object 240's record
/// (`0xE1CF`).
const RECORD_240: u16 = 0x3928;
/// `[392Ch]`:`[392Eh]`: the same for object 241 (`0xE1DF`).
const RECORD_241: u16 = 0x392C;
/// `[3930h]`:`[3932h]`: the same for object 147 (`0xE1EF`).
const RECORD_147: u16 = 0x3930;
/// Object 171, whose record the entry keeps at BP−4 (`0xE1FF`).
const OBJECT_171: u16 = 171;
/// The segment of the room's lines: `1B2Ah:0000h` "Der Aufzug ist …", `0020h`
/// "Huch, was war das? …", `0075h` "Bevor ich den …", `00BBh` "Das Dach ist zu
/// hoch!", `00D1h` "Das Dach ist noch geschlossen.", `00F0h` "Vorher sollte
/// ich …", `011Dh` "Irgendwie geht diese …" and `0199h` "Der Schaden muß …".
const LINES: u16 = 0x1B2A;
/// `[3256h]`: the entry stores the entry word less 10 in it when that is 0
/// to 4 (`0xE1B7`). It is the frame handed to `02DBh:038Bh` for objects 240
/// and 241 (`0xE20E`, `0xE21F`), and it indexes the five room words at
/// `DS:29ECh` (`0xE5D9`). The transition adds 1 or −1 to it until it
/// equals `[3926h]` (`0xE9D4`, `0xEABF`).
const CURRENT: u16 = 0x3256;
/// `[3926h]`: the first operand less 48, stored at `0xE30E` and compared
/// with `[3256h]` (`0xE328`, `0xE992`, `0xEA3A`, `0xEAC2`).
const TARGET: u16 = 0x3926;
/// `DS:29ECh`: five room words, 13, 6, 7, 8 and 9, which `[3256h]`
/// indexes at `0xE5D9`.
const DESTINATIONS: u16 = 0x29EC;
/// `[3405h]`: the far pointer to a list's head: at `+0` the far pointer to
/// its records of `2Eh` bytes and at `+6` their count (`0xE678`–`0xE684`,
/// `0xE725`–`0xE731`).
const HOTSPOTS: u16 = 0x3405;
/// `[2E42h]`: zeroed at `0xE9EC` and `0xEB4F` and compared, unsigned, with
/// SI (`0xEA31`) and with 120 (`0xEAAB`).
const TICKS: u16 = 0x2E42;
/// `[00A2h]`: tested for zero at `0xEA2A`.
const DAC: u16 = 0xA2;
/// `[2E7Ch]`:`[2E7Eh]`: the far pointer to a record of two words and, at
/// `+4`, a far pointer (`0xE827`, `0xE9A3`–`0xE9C0`, `0xEB28`).
const SURFACE: u16 = 0x2E7C;
/// `[33EFh]`: the far pointer to a record whose `+0Ch`:`+0Eh` the
/// transition stores a far pointer in (`0xE83B`, `0xEB34`).
const OUTPUT: u16 = 0x33EF;
/// `[3419h]`:`[341Bh]`: the far pointer to a table of far pointers, which
/// object 241's `+0Ch` indexes (`0xE7BB`–`0xE7CA`).
const CEL_TABLE: u16 = 0x3419;
/// `A000h:0000h` (`0xE822`, `0xE83F`).
const SCREEN: Far = Far {
    seg: 0xA000,
    off: 0,
};

/// The room's logic.
pub(super) const LOGIC: Logic = Logic {
    enter,
    head: polled,
    frame,
    leave,
    callback: no_callback,
};

/// Everything before the frame loop, `0xE17C` to `0xE236`.
fn enter(api: &mut dyn Api) {
    api.graphics_free(1); // 0xE180
    api.visit_setup();
    let room = api.word(ROOM);
    api.set_word(HERE, room);
    api.visit_enter(room, 0);
    // 0xE1AC: the five entries of the table at 0xE646 are one address,
    // 0xE1B1.
    let index = api.word(ENTRY).wrapping_sub(10);
    if index <= 4 {
        api.set_word(CURRENT, index); // 0xE1B1
        if index == 3 {
            // 0xE1C1
            api.set_byte(STATE_33B0, 0xFF);
        }
    }
    // 0xE1C6, 0xE1D6, 0xE1E6
    for (id, addr) in [(240, RECORD_240), (241, RECORD_241), (147, RECORD_147)] {
        let rec = api.obj_find(id);
        store_far(api, addr, rec);
    }
    let rec = api.obj_find(OBJECT_171); // 0xE1F6
    keep(api, 0, rec);
    let first = load_far(api, RECORD_240);
    set_flag(api, first); // 0xE209
    set_frames(api);
    hotspots(api, false); // 0xE233
    api.visit_finish_entry();
}

/// `02DBh:038Bh` for objects 240 and 241, each with `[3256h]`
/// (`0xE20E`–`0xE22B`, `0xEB5E`–`0xEB7E`).
fn set_frames(api: &mut dyn Api) {
    api.obj_frame(load_far(api, RECORD_240), api.word(CURRENT)); // 0xE217, 0xEB6A
    api.obj_frame(load_far(api, RECORD_241), api.word(CURRENT)); // 0xE22B, 0xEB7E
}

/// One turn of the frame loop behind the dispatch, `0xE245` to `0xE5EC`.
pub(super) fn frame(api: &mut dyn Api) -> bool {
    match api.word(MODE) {
        0xFFFF => {
            // 0xE258
            if action(api) {
                return api.play(Box::new(Ride::new())); // 0xE397
            }
            acted(api);
        }
        5 if api.word(FIRST) == 74 => {
            // 0xE5A1
            if api.word(CURRENT) == 3 && api.byte(STATE_33B0) == 2 {
                line(api, 0x11D); // 0xE5B6
            } else {
                // 0xE5CA: the room word is loaded from the table between
                // the two stores.
                let current = api.word(CURRENT);
                api.set_word(ENTRY, current.wrapping_add(10));
                api.set_word(ROOM, api.word(DESTINATIONS.wrapping_add(current << 1)));
            }
        }
        _ => {}
    }
    api.frame_pass(); // 0xE5E0
    stays(api)
}

/// What follows an action, `0xE581`–`0xE59A`.
fn acted(api: &mut dyn Api) {
    if api.word(MODE) == 0xFFFF {
        api.set_word(MODE, 0); // 0xE588
        api.set_word(STEP, 0);
        api.set_word(VERB, 0xFFFF);
    }
    api.set_word(STATUS, api.word(STATUS) | 1); // 0xE59A
}

/// Mode 1 and then the line at `off`, the order of `0xE32E`–`0xE33A`.
fn line(api: &mut dyn Api, off: u16) {
    api.set_word(MODE, 1);
    reply(api, LINES, off);
}

/// `00B2h:08A0h` with entry `sample` of the table at `DS:2F58h`, `id` and
/// 0.
fn effect(api: &mut dyn Api, sample: u16, id: u16) {
    api.effect_play(load_far(api, SAMPLES + sample * 4), id, 0);
}

/// `0xE258`–`0xE57C`: verbs 1 to 7 through the table at `0xE638`. Verb 2
/// looks the first operand up in the ten keys at `0xE610` and jumps
/// through the offsets at `0xE624`. Whether the action is the [`Ride`],
/// which is still to begin; every other is over with the call.
fn action(api: &mut dyn Api) -> bool {
    let rec = kept(api, 0);
    match (api.word(VERB), api.word(FIRST)) {
        (2, 3) => {
            // 0xE28C
            clear_if_set(api);
            effect(api, 6, 9);
            api.inv_take(3);
            set_flag(api, rec);
            api.obj_frame(rec, 0);
            api.hotspot_follow(rec);
            api.obj_invalidate(rec);
        }
        (2, 46 | 47) | (3, 46) => {
            // 0xE2E0, 0xE51F
            effect(api, 5, 10);
            let object_147 = load_far(api, RECORD_147);
            let set = flagged(api, object_147);
            hotspots(api, !set); // 0xE53E, 0xE543
        }
        (2, 48..=52) => return select(api, rec), // 0xE308
        (2, 71) => {
            // 0xE3E3
            clear_if_set(api);
            if api.far_byte(rec.at(REC_FRAME)) == 0 {
                line(api, 0xD1); // 0xE476
            } else {
                room_22(api); // 0xE3F3
            }
        }
        (verb @ (1 | 2 | 5), 72) => operate(api, rec, verb), // 0xE405, 0xE3A0, 0xE440
        (1, 74) => api.set_word(MODE, 5),                    // 0xE434
        (6, 71) => {
            // 0xE4CD
            clear_if_set(api);
            if api.far_byte(rec.at(REC_FRAME)) != 0 {
                line(api, 0xF0); // 0xE4DA
            } else {
                effect(api, 5, 4); // 0xE4EF
                api.inv_give(3);
                clear_flag(api, rec);
                api.hotspot_follow(rec);
                api.obj_invalidate(rec);
            }
        }
        (7, 0) if api.word(SECOND) == 74 && api.word(CURRENT) == 3 && api.byte(STATE_33B0) == 2 => {
            // 0xE54A
            say(api, LINES, 0x199); // 0xE566
        }
        _ => api.default_response(), // 0xE57C
    }
    false
}

/// `0xE3F3`–`0xE3F9`: the room word 22 and then the entry word 1.
fn room_22(api: &mut dyn Api) {
    api.set_word(ROOM, 22); // 0xE3F3
    api.set_word(ENTRY, 1);
}

/// Verbs 1, 2 and 5 on operand 72 (`0xE405`, `0xE3A0`, `0xE440`), by
/// object 171's bit 0 and its `+9`.
fn operate(api: &mut dyn Api, rec: Far, verb: u16) {
    clear_if_set(api); // 0xE40C, 0xE3A0, 0xE44A
    if !flagged(api, rec) {
        line(api, 0xBB); // 0xE457
        return;
    }
    let frame = match (verb, api.far_byte(rec.at(REC_FRAME))) {
        (5, 0) => {
            // 0xE476
            line(api, 0xD1);
            return;
        }
        (5, _) => {
            // 0xE48B
            effect(api, 1, 6);
            0
        }
        (_, 0) => {
            // 0xE3BA
            effect(api, 2, 5);
            1
        }
        (2, _) => {
            // 0xE3F3
            room_22(api);
            return;
        }
        _ => {
            // 0xE4DA
            line(api, 0xF0);
            return;
        }
    };
    api.obj_invalidate(rec); // 0xE3D4, 0xE4A5
    api.obj_frame(rec, frame); // 0xE4B5
    api.obj_invalidate(rec); // 0xE2D5
}

/// Verb 2 on one of the operands 48 to 52, `0xE308`–`0xE394`. Whether the
/// [`Ride`] is called for (`0xE397`).
fn select(api: &mut dyn Api, rec: Far) -> bool {
    api.set_word(TARGET, api.word(FIRST).wrapping_sub(48)); // 0xE308
    effect(api, 6, 9);
    if api.word(TARGET) == api.word(CURRENT) {
        line(api, 0); // 0xE32E
    } else if api.byte(STATE_33B0) < 2 {
        effect(api, 9, 11); // 0xE34A
        api.set_byte(STATE_33B0, 1);
        line(api, 0x20);
    } else if flagged(api, rec) {
        line(api, 0x75); // 0xE382
    } else {
        return true;
    }
    false
}

/// The near routine `0E17h:058Fh` (`0xE6FF`–`0xE70D`): calls `0xE70E` when
/// object 147's bit 0 is set.
fn clear_if_set(api: &mut dyn Api) {
    let rec = load_far(api, RECORD_147);
    if flagged(api, rec) {
        // 0xE70A
        hotspots(api, false);
    }
}

/// The far pointer stored at `at` (`0xE680`, `0xE72D`, `0xE7E4`, `0xE82B`,
/// `0xEA80`, `0xEB2C`).
fn pointer(api: &mut dyn Api, at: Far) -> Far {
    Far {
        off: api.far_word(at),
        seg: api.far_word(at.at(2)),
    }
}

/// The near routines `0E17h:04E0h` (`0xE650`–`0xE6E2`), for `on`, and
/// `059Eh` (`0xE70E`–`0xE78F`). They set or clear bit 0 of objects 147 and
/// 241, and bit 0 of `+4` of each record of the list at `[3405h]` whose
/// `+10h`, twelve bits of it, is one of seven keys: 15 and 147 to 152, the
/// same in the tables at `0xE6E3` and `0xE790`.
fn hotspots(api: &mut dyn Api, on: bool) {
    let object_147 = load_far(api, RECORD_147);
    // 0xE659, 0xE717
    if on {
        set_flag(api, object_147);
    } else {
        clear_flag(api, object_147);
    }
    let object_241 = load_far(api, RECORD_241);
    // 0xE662, 0xE720
    if on {
        set_flag(api, object_241);
    } else {
        clear_flag(api, object_241);
    }
    if on {
        // 0xE667
        api.obj_frame(object_241, api.word(CURRENT));
    }
    let list = load_far(api, HOTSPOTS);
    let count = api.far_word(list.at(6));
    let mut rec = pointer(api, list);
    for _ in 0..count {
        let id = api.far_word(rec.at(0x10)) & 0xFFF; // 0xE692, 0xE73F
        if matches!(id, 15 | 147..=152) {
            let flags = api.far_word(rec.at(4));
            api.set_far_word(rec.at(4), if on { flags | 1 } else { flags & !1 }); // 0xE6BB, 0xE768
        }
        rec = rec.at(0x2E);
    }
    api.obj_invalidate(load_far(api, RECORD_147)); // 0xE6D3, 0xE780
    api.pointer_shape_resync();
}

/// The values kept in DI and the locals at BP−6 through BP−0Eh by
/// `0xE7C2`–`0xE7F1`.
#[derive(Clone, Copy)]
struct Cels {
    /// DI: object 241's `+4`.
    x: u16,
    /// BP−6: object 241's `+6`.
    y: u16,
    /// BP−8: word 0 of what the table's entry points to.
    width: u16,
    /// BP−0Ah: word 2 of the same.
    height: u16,
    /// BP−0Eh: the far pointer at `[3419h]`, moved on by four times object
    /// 241's `+0Ch`.
    table: Far,
}

/// Where the ride stands: what comes at its next turn.
#[derive(Clone, Copy)]
enum At {
    /// `0xE7AC`: its start.
    Start,
    /// `0xE973`: the stripes shown at this many 256ths, on the way up.
    Up(u16),
    /// `0xEA07`: a picture of the way to the next floor.
    Shaft,
    /// `0xEAEB`: the stripes shown at this many 256ths, on the way down.
    Down(u16),
}

/// The near routine `0E17h:063Ch` (`0xE7AC`–`0xEBAE`), the ride from floor
/// to floor, and the rest of the turn of the frame loop behind its call
/// (`0xE39A`), taken apart at its three waits for the retrace (`0xE96E`,
/// `0xEA02`, `0xEAE6`).
///
/// Its frame holds three buffers of 48 bytes, at BP−9Eh, BP−6Eh and
/// BP−3Eh; here they lie in the handler's frame, which lasts as long.
pub(super) struct Ride {
    at: At,
    cels: Cels,
    /// BP−4: 1 or −1, what a floor adds to `[3256h]`.
    direction: u16,
    /// BP−2: the stripes' phase.
    phase: u16,
    /// SI: the count of `[2E42h]` the next sound comes at.
    next: u16,
}

/// The full factor of `0085h:002Bh`, 256 of 256ths, and a fade's step.
const FULL: u16 = 0x100;
const FADE: u16 = 0x10;

impl Ride {
    pub(super) fn new() -> Self {
        Self {
            at: At::Start,
            cels: Cels {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
                table: Far::NULL,
            },
            direction: 0,
            phase: 0,
            next: 0,
        }
    }

    /// `0xE98F`–`0xE9C6`: the way to go, and the surface's descriptor set
    /// to 320 by 200 with its pixels behind it and selected.
    fn set_off(&mut self, api: &mut dyn Api) {
        self.direction = if api.word(CURRENT).cast_signed() < api.word(TARGET).cast_signed() {
            1
        } else {
            0xFFFF
        }; // 0xE98F
        let surface = load_far(api, SURFACE);
        api.set_far_word(surface, 320); // 0xE9A7
        api.set_far_word(surface.at(2), 200);
        api.set_far_word(surface.at(6), surface.seg);
        api.set_far_word(surface.at(4), surface.off.wrapping_add(8));
        api.surface_select(surface);
    }

    /// `0xEABF`: on to the next floor (`0xE9D1`–`0xE9FA`), or, at the last,
    /// the stripes down from [`FULL`].
    fn floor(&mut self, api: &mut dyn Api) -> Turn {
        if api.word(CURRENT) == api.word(TARGET) {
            return self.down(api, FULL); // 0xEACB
        }
        api.set_word(CURRENT, api.word(CURRENT).wrapping_add(self.direction));
        effect(api, 8, 12); // 0xE9D8
        api.set_word(TICKS, 0); // 0xE9EC
        self.phase = 0;
        self.next = 50;
        self.shaft(api)
    }

    /// `0xEAAB`–`0xEABC`: another picture of the way for as long as
    /// `[2E42h]` is below 120 or the low four bits of the phase are not
    /// zero. The loop calls `11DBh:1949h` and `1383h:019Ah`, and not
    /// `102Ch:01B0h`.
    fn shaft(&mut self, api: &mut dyn Api) -> Turn {
        if api.word(TICKS) >= 120 && self.phase & 15 == 0 {
            return self.floor(api);
        }
        api.timer_check(); // 0xE9FD
        self.at = At::Shaft;
        Turn::Retrace
    }

    /// `0xEA07`–`0xEAA8`: a picture of the way behind its retrace.
    fn picture(&mut self, api: &mut dyn Api) {
        let colors = api.frame_ptr(COLORS);
        api.pal_set(colors.at((self.phase & 15) * 3), 192, 16);
        self.phase = self.phase.wrapping_sub(self.direction); // 0xEA27
        if api.word(DAC) != 0 && api.word(TICKS) >= self.next {
            if api.word(CURRENT) == api.word(TARGET) {
                self.next = 200; // 0xEA50
            } else {
                self.next = self.next.wrapping_add(api.random(10, 30)); // 0xEA40
            }
            effect(api, 8, 12); // 0xEA53
        }
        if self.phase & 15 != 0 {
            return;
        }
        let Cels {
            x,
            y,
            width,
            height,
            table,
        } = self.cels;
        if self.phase & 16 != 0 {
            let at = table.at(api.word(CURRENT) << 2); // 0xEA75
            let sprite = pointer(api, at);
            api.sprite_draw(x, y, sprite);
        } else {
            api.screen_copy(x, y, width, height, x, y); // 0xEA95
        }
    }

    /// `0xE958`–`0xE96E`: the stripes at `factor` worked out, to be shown
    /// at the retrace.
    fn up(&mut self, api: &mut dyn Api, factor: u16) -> Turn {
        scale(api, factor);
        self.at = At::Up(factor);
        Turn::Retrace
    }

    /// `0xEB01`, `0xEAD0`–`0xEAE6`: the same on the way down; at 0 the ride
    /// is over, and the rest of the handler's turn runs.
    fn down(&mut self, api: &mut dyn Api, factor: u16) -> Turn {
        if factor == 0 {
            arrive(api);
            clear_if_set(api); // 0xE39A
            acted(api);
            api.frame_pass(); // 0xE5E0
            return Turn::Over(stays(api));
        }
        scale(api, factor);
        self.at = At::Down(factor);
        Turn::Retrace
    }
}

impl Sequence for Ride {
    fn turn(&mut self, api: &mut dyn Api) -> Turn {
        match self.at {
            At::Start => {
                self.cels = board(api);
                self.up(api, 0)
            }
            At::Up(factor) => {
                show(api);
                if factor + FADE < FULL {
                    return self.up(api, factor + FADE);
                }
                self.set_off(api);
                self.floor(api)
            }
            At::Shaft => {
                self.picture(api);
                self.shaft(api)
            }
            At::Down(factor) => {
                show(api);
                self.down(api, factor - FADE)
            }
        }
    }
}

/// BP−9Eh, BP−6Eh, BP−3Eh: the stripes' colors as they are shown, the
/// colors at their full brightness, and those once more behind them.
const SCALED: u16 = 0x9E;
const COLORS: u16 = 0x6E;
const AGAIN: u16 = 0x3E;

/// `0xE7AC`–`0xE953`: the ride up to its first loop. The room is drawn
/// without object 241 and copied to the screen, which then takes the place
/// of the surface.
fn board(api: &mut dyn Api) -> Cels {
    let rec = load_far(api, RECORD_241);
    clear_flag(api, rec); // 0xE7B6
    let first = api.far_word(rec.at(0x0C));
    let table = load_far(api, CEL_TABLE).at(first << 2);
    let x = api.far_word(rec.at(4));
    let y = api.far_word(rec.at(6));
    let header = pointer(api, table);
    let cels = Cels {
        x,
        y,
        width: api.far_word(header),
        height: api.far_word(header.at(2)),
        table,
    };
    api.obj_invalidate(rec); // 0xE7FC
    api.room_redraw();
    api.dialogue_paint();
    api.panel_refresh();
    api.pointer_hide();
    api.pointer_unfreeze();
    api.tiles_encode();
    let surface = load_far(api, SURFACE);
    let src = pointer(api, surface.at(4));
    api.tiles_copy(src, SCREEN); // 0xE833
    redirect(api, SCREEN);
    api.surface_select(Far::NULL);
    stripes(api);
    cels
}

/// `0xEB05`–`0xEBAE`: the ride behind its last loop.
fn arrive(api: &mut dyn Api) {
    api.tiles_mark(0, 0, 62, 128); // 0xEB05
    api.tiles_mark(258, 0, 62, 128);
    let surface = load_far(api, SURFACE);
    let pixels = pointer(api, surface.at(4));
    redirect(api, pixels);
    api.input_poll(); // 0xEB40
    api.key_flush();
    api.pointer_show();
    api.set_word(TICKS, 0);
    let rec = load_far(api, RECORD_241);
    set_flag(api, rec); // 0xEB59
    set_frames(api);
    api.obj_invalidate(load_far(api, RECORD_240));
    api.obj_invalidate(load_far(api, RECORD_241));
    api.effects_stop(); // 0xEBA6
}

/// Stores `pixels` in `+0Ch`:`+0Eh` of the record at `[33EFh]`, the
/// segment first (`0xE83B`–`0xE845`, `0xEB34`–`0xEB3C`).
fn redirect(api: &mut dyn Api, pixels: Far) {
    let out = load_far(api, OUTPUT);
    api.set_far_word(out.at(0x0E), pixels.seg); // 0xE83F, 0xEB38
    api.set_far_word(out.at(0x0C), pixels.off);
}

/// `0xE857`–`0xE953`: zeroes the 48 bytes at BP−9Eh and sets colors 192 to
/// 207 from them; then, for BP−2 from 0 to 15, stores BP−2 and its double
/// and triple in entry 15 − BP−2 of the 16 at BP−6Eh and fills four
/// rectangles, 62 by 4, with color 192 + BP−2. Before the second, third
/// and fourth fill only AL is loaded (`0xE8DD`, `0xE8F9`, `0xE917`); AH is
/// what the fill before answered with.
fn stripes(api: &mut dyn Api) {
    let (scaled, colors) = (api.frame_ptr(SCALED), api.frame_ptr(COLORS));
    api.setmem(scaled, 0, 48); // 0xE861
    api.pal_set(scaled, 192, 16);
    for i in 0u8..16 {
        let row = u16::from(i) * 4;
        let rgb = colors.at(u16::from(15 - i) * 3);
        api.set_far_byte(rgb, i); // 0xE892
        api.set_far_byte(rgb.at(1), 2 * i);
        api.set_far_byte(rgb.at(2), 3 * i);
        let color = u16::from(i) + 192;
        let mut high = 0;
        // 0xE8D5, 0xE8F1, 0xE90F, 0xE92E
        for (x, y) in [(0, row), (258, row), (0, row + 64), (258, row + 64)] {
            high = api.rect_fill(x, y, 62, 4, high | color) & 0xFF00;
        }
    }
    // 0xE94E copies the 48 bytes to BP−3Eh, directly behind them; the 16
    // entries read from entry `phase & 15` at 0xEA1C run on into that copy.
    api.movmem(colors, api.frame_ptr(AGAIN), 48);
}

/// `0xE958`–`0xE966`, `0xEAD0`–`0xEADE`: `0085h:002Bh` scales the 16
/// entries at BP−6Eh into BP−9Eh by `factor`.
fn scale(api: &mut dyn Api, factor: u16) {
    api.palette_scale(api.frame_ptr(COLORS), api.frame_ptr(SCALED), 16, factor);
}

/// `0xE973`–`0xE97E`, `0xEAEB`–`0xEAF6`: sets colors 192 to 207 from
/// BP−9Eh.
fn show(api: &mut dyn Api) {
    api.pal_set(api.frame_ptr(SCALED), 192, 16);
}

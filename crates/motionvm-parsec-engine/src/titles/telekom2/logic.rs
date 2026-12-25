//! Which logic each room has, and the words every room's handler shares.

use crate::titles::parsec1993::{Api, Far, Logic};

/// `[2F9Ah]`: the room the main loop calls next. It calls the handler of
/// the room in this word for as long as the word is not negative
/// (`0x0662`–`0x0688`), and a handler leaves when the word is no longer its
/// own room.
pub(super) const ROOM: u16 = 0x2F9A;
/// `[2F9Ch]`: the room whose handler is running, which every handler sets
/// from [`ROOM`] at its entry.
pub(super) const HERE: u16 = 0x2F9C;
/// `[2F98h]`: where the room is entered, handed to the shared entry: a
/// number above 0 that is a node's and may be an object's id, or −1.
pub(super) const ENTRY: u16 = 0x2F98;
/// `DS:2FA6h`: a row of 32 bytes per room, the object states a handler
/// writes on its way out.
pub(super) const ROOM_ROWS: u16 = 0x2FA6;

/// `[3386h]`: the node a walk is still under way to; 0 for none.
pub(super) const PENDING: u16 = 0x3386;
/// `[3388h]`: the mode. The rooms test it for −1, an action left to
/// their own rules, and 5, an exit asked for; in mode 1 the shared turn
/// queues the line in [`REPLY`] (`0x64D7`–`0x64ED`). 0 is the mode at
/// rest; a room writes 11 after it begins a dialogue of its own, which
/// `0x7625`–`0x7637` turns back into 0.
pub(super) const MODE: u16 = 0x3388;
/// `[338Ah]`: the action's step, which the shared layer moves between 0
/// and 5 (`0x66C0`–`0x7455`). A room only clears it.
pub(super) const STEP: u16 = 0x338A;
/// `[338Ch]`: the verb, −1 for none.
pub(super) const VERB: u16 = 0x338C;
/// `[338Eh]`: the first operand. A hotspot's id comes less 100 (`add ax,
/// FF9Ch`, `0x6CD0`–`0x6CD3`), so an exit with id 1 reads −99.
pub(super) const FIRST: u16 = 0x338E;
/// `[3390h]`: the second operand, less 100 the same way (`0x6CAD`–`0x6CB0`).
pub(super) const SECOND: u16 = 0x3390;
/// `[3392h]`: bit 0 asks for the status line to be redrawn.
pub(super) const STATUS: u16 = 0x3392;
/// `[3394h]`:`[3396h]`: the far pointer to the line mode 1 speaks.
pub(super) const REPLY: u16 = 0x3394;

/// `DS:2248h`: the figure's walker record, `30h` bytes.
pub(super) const WALKER: u16 = 0x2248;
/// `[225Ah]`: byte `+12h` of the figure's walker record, which the pose
/// routines set to 3 and clear (`0x3ED2`, `0x3EF2`).
pub(super) const POSE: u16 = WALKER + 0x12;
/// `DS:2278h`: the walker record behind the figure's.
pub(super) const OTHER: u16 = 0x2278;
/// `[2260h]`:`[2262h]`: `+18h` of the figure's walker record, the far
/// pointer to a routine, as in an object's record.
pub(super) const WALKER_ROUTINE: u16 = WALKER + 0x18;
/// `[2290h]`:`[2292h]`: the same of [`OTHER`].
pub(super) const OTHER_ROUTINE: u16 = OTHER + 0x18;
/// `[2266h]`: `+1Eh` of the figure's walker record, the variant
/// `0771h:0003h` loads cel bank 1 with (`0x7781`, `0x7796`).
pub(super) const VARIANT: u16 = WALKER + 0x1E;

/// `DS:2F58h`: the table of far pointers to the game's digital samples.
pub(super) const SAMPLES: u16 = 0x2F58;
/// `[2F60h]`:`[2F62h]`: entry 2 of [`SAMPLES`].
pub(super) const SAMPLE_2: u16 = SAMPLES + 2 * 4;
/// `[2F68h]`:`[2F6Ah]`: entry 4 of [`SAMPLES`].
pub(super) const SAMPLE_4: u16 = SAMPLES + 4 * 4;
/// `[2F70h]`:`[2F72h]`: entry 6 of [`SAMPLES`].
pub(super) const SAMPLE_6: u16 = SAMPLES + 6 * 4;
/// `[2F78h]`:`[2F7Ah]`: entry 8 of [`SAMPLES`].
pub(super) const SAMPLE_8: u16 = SAMPLES + 8 * 4;
/// The driver's own effect the rooms name beside [`SAMPLE_4`], played
/// where the sample cannot be.
pub(super) const EFFECT_13: u16 = 0x0D;

/// `[2202h]`: a word the rooms' dialogue routines clear on code 4 (as at
/// `0xB4EE`) and their handlers test.
pub(super) const RESULT: u16 = 0x2202;
/// `[2F9Eh]`: how many rooms are noted in the words behind it, the last
/// of them the room [`exit_back`] goes to.
pub(super) const BACK: u16 = 0x2F9E;
/// `[33A0h]`:`[33A2h]`: the far pointer to an object's record that the
/// lookup at `0x6D81`–`0x6D8B` stores.
pub(super) const SELECTED: u16 = 0x33A0;
/// The exit with id 1, as an operand.
pub(super) const EXIT_1: u16 = 0xFF9D;

// --- the state bytes ---------------------------------------------------
//
// The bytes at `33ACh`–`33C1h` are state the rooms share: one room tests
// what another has set. Each room's module says what it does with its own.
// The handlers of slots 31 and 32, which are no rooms, read `[33BDh]`
// (`0xADFB`) and `[33BFh]` (`0xFAA4`) and set `[33C1h]` (`0xFAEC`).

/// `[33ACh]`: a state byte of rooms 8, 12, 14, 15 and 28.
pub(super) const STATE_33AC: u16 = 0x33AC;
/// `[33ADh]`: a state byte of rooms 1, 6, 13 and 29.
pub(super) const STATE_33AD: u16 = 0x33AD;
/// `[33AEh]`: a state byte of rooms 2, 13, 15, 16 and 25.
pub(super) const STATE_33AE: u16 = 0x33AE;
/// `[33AFh]`: a state byte of room 13.
pub(super) const STATE_33AF: u16 = 0x33AF;
/// `[33B0h]`: a state byte of rooms 8, 13, 16, 21 and 22.
pub(super) const STATE_33B0: u16 = 0x33B0;
/// `[33B1h]`: a state byte of rooms 1, 4, 10, 13, 15, 16, 25, 28 and 30.
pub(super) const STATE_33B1: u16 = 0x33B1;
/// `[33B2h]`: a state byte of rooms 3, 8, 13 and 25.
pub(super) const STATE_33B2: u16 = 0x33B2;
/// `[33B3h]`: a state byte of rooms 4, 10, 13, 15, 16, 20 and 30.
pub(super) const STATE_33B3: u16 = 0x33B3;
/// `[33B4h]`: a state byte of room 2.
pub(super) const STATE_33B4: u16 = 0x33B4;
/// `[33B5h]`: a state byte of rooms 4, 10, 15, 16 and 30.
pub(super) const STATE_33B5: u16 = 0x33B5;
/// `[33B6h]`: a state byte of rooms 1, 6 and 28.
pub(super) const STATE_33B6: u16 = 0x33B6;
/// `[33B7h]`: a state byte of rooms 6 and 29.
pub(super) const STATE_33B7: u16 = 0x33B7;
/// `[33B8h]`: a state byte of rooms 1 and 28.
pub(super) const STATE_33B8: u16 = 0x33B8;
/// `[33B9h]`: a state byte of rooms 9, 11 and 25.
pub(super) const STATE_33B9: u16 = 0x33B9;
/// `[33BAh]`: a state byte of rooms 4, 10, 15, 16 and 30.
pub(super) const STATE_33BA: u16 = 0x33BA;
/// `[33BBh]`: a state byte of rooms 4, 10, 15, 16 and 30.
pub(super) const STATE_33BB: u16 = 0x33BB;
/// `[33BCh]`: a state byte of rooms 15, 25 and 28.
pub(super) const STATE_33BC: u16 = 0x33BC;
/// `[33BEh]`: a state byte of rooms 9 and 25.
pub(super) const STATE_33BE: u16 = 0x33BE;
/// `[33BFh]`: a state byte of rooms 8 and 14.
pub(super) const STATE_33BF: u16 = 0x33BF;
/// `[33C0h]`: a state byte of rooms 12, 14 and 25.
pub(super) const STATE_33C0: u16 = 0x33C0;
/// `[33C1h]`: a state byte of room 12.
pub(super) const STATE_33C1: u16 = 0x33C1;

/// The segment of the line an object's routine names when it has nothing else
/// to say: `19D5h:0000h` "Ich wüßte nicht …".
pub(super) const LINES_TALK: u16 = 0x19D5;

/// An object's record: `+2`, whose bit 0 the rooms test and set.
pub(super) const REC_FLAGS: u16 = 0x02;
/// An object's record: `+9`, the frame number `02DBh:038Bh` stores
/// (`0x3144`).
pub(super) const REC_FRAME: u16 = 0x09;
/// An object's record: `+0Ch`, the cel its frame number is added to
/// (`0x314E`).
pub(super) const REC_FIRST_CEL: u16 = 0x0C;
/// An object's record: `+18h`, the far pointer to the routine the engine
/// calls for it — with 0 when the object is spoken to (the call at
/// `0x646B`), and with the dialogue's own words while a dialogue it speaks
/// in runs (the calls through `[2EA0h]` at `0x4DAD`, `0x4F13` and
/// `0x4FFD`).
pub(super) const REC_ROUTINE: u16 = 0x18;

/// Stores a far pointer in `DGROUP`: the offset at `addr`, the segment
/// behind it.
pub(super) fn store_far(api: &mut dyn Api, addr: u16, p: Far) {
    api.set_word(addr.wrapping_add(2), p.seg);
    api.set_word(addr, p.off);
}

/// The far pointer at `DS:addr` (`les bx, [addr]`).
pub(super) fn load_far(api: &dyn Api, addr: u16) -> Far {
    Far {
        off: api.word(addr),
        seg: api.word(addr.wrapping_add(2)),
    }
}

/// Keeps a far pointer in the handler's locals `i` and `i + 1`, the
/// offset in the first.
pub(super) fn keep(api: &mut dyn Api, i: usize, p: Far) {
    api.set_local(i, p.off);
    api.set_local(i + 1, p.seg);
}

/// The far pointer [`keep`] put there (`les bx, [bp-4]`).
pub(super) fn kept(api: &dyn Api, i: usize) -> Far {
    Far {
        off: api.local(i),
        seg: api.local(i + 1),
    }
}

/// Whether bit 0 of an object's `+2` is set (`test byte es:[bx+2], 1`).
pub(super) fn flagged(api: &mut dyn Api, rec: Far) -> bool {
    api.far_byte(rec.at(REC_FLAGS)) & 1 != 0
}

/// Names the line at `seg:off` as the one mode 1 speaks.
pub(super) fn reply(api: &mut dyn Api, seg: u16, off: u16) {
    api.set_word(REPLY.wrapping_add(2), seg);
    api.set_word(REPLY, off);
}

/// [`reply`], and then mode 1 (`mov [3396h], seg ; mov [3394h], off ;
/// mov [3388h], 1`, as at `0xAF10`–`0xAF1C`).
pub(super) fn say(api: &mut dyn Api, seg: u16, off: u16) {
    reply(api, seg, off);
    api.set_word(MODE, 1);
}

/// Hands the engine the room's routine at `seg:off` for the object `rec`
/// (`mov es:[bx+1Ah], seg ; mov es:[bx+18h], off`).
pub(super) fn install(api: &mut dyn Api, rec: Far, seg: u16, off: u16) {
    api.set_far_word(rec.at(REC_ROUTINE + 2), seg);
    api.set_far_word(rec.at(REC_ROUTINE), off);
}

/// The frame loop's end: whether the room word is still the handler's own
/// (`mov ax, [2F9Ah] ; cmp ax, [2F9Ch]`).
pub(super) fn stays(api: &dyn Api) -> bool {
    api.word(ROOM) == api.word(HERE)
}

/// Everything after the frame loop, the same words in every handler
/// (`0xB134` in room 0): the object states go to the room's row, the visit
/// is left and the room's file let go.
pub(super) fn leave(api: &mut dyn Api) {
    let here = api.word(HERE);
    let out = api.ds(ROOM_ROWS.wrapping_add(here << 5));
    api.objs_save_state(out);
    api.visit_leave();
    api.slot_unload();
}

/// The logic of the routine in this slot of the table at `DS:250Ch`, a
/// room's handler or one of the three further routines in slots 31 to 33;
/// `None` for a slot that holds none.
pub(super) fn logic(room: u16) -> Option<Logic> {
    match room {
        0 => Some(super::room00::LOGIC),
        1 => Some(super::room01::LOGIC),
        2 => Some(super::room02::LOGIC),
        3 => Some(super::room03::LOGIC),
        4 => Some(super::room04::LOGIC),
        5 => Some(super::room05::LOGIC),
        6 => Some(super::room06::LOGIC),
        7 => Some(super::room07::LOGIC),
        8 => Some(super::room08::LOGIC),
        9 => Some(super::room09::LOGIC),
        10 => Some(super::room10::LOGIC),
        11 => Some(super::room11::LOGIC),
        12 => Some(super::room12::LOGIC),
        13 => Some(super::room13::LOGIC),
        14 => Some(super::room14::LOGIC),
        15 => Some(super::room15::LOGIC),
        16 => Some(super::room16::LOGIC),
        19 => Some(super::room19::LOGIC),
        20 => Some(super::room20::LOGIC),
        21 => Some(super::room21::LOGIC),
        22 => Some(super::room22::LOGIC),
        23 => Some(super::room23::LOGIC),
        24 => Some(super::room24::LOGIC),
        25 => Some(super::room25::LOGIC),
        26 | 27 => Some(super::room26::LOGIC),
        28 => Some(super::room28::LOGIC),
        29 => Some(super::room29::LOGIC),
        30 => Some(super::room30::LOGIC),
        31 => Some(super::room31::LOGIC),
        32 => Some(super::room32::LOGIC),
        33 => Some(super::room33::LOGIC),
        _ => None,
    }
}

/// Whether a host may ask for the slot: one with a routine, but for slot
/// 31, which applies a saved game and is no place.
pub(super) fn place(room: u16) -> bool {
    room != 31 && logic(room).is_some()
}

/// The way into a room by one of the doors the game has there: the entry
/// word another room stores with this one's number. Where there is more
/// than one it is the one a player comes by first.
fn way_in(room: u16) -> u16 {
    match room {
        0 => 0, // the start, `0xB06B`
        2 | 14 | 24 | 25 | 30 | 33 => 2,
        5 | 15 | 20 => 3,
        19 => 4,
        23 => 8,
        21 => 10,
        26..=28 => 99,
        32 => 0xFFFF,
        _ => 1,
    }
}

/// Names the next room for a host's jump, by `entry` or else by
/// [`way_in`].
///
/// The rooms 26 to 28 go back to the room noted last in [`BACK`], so a
/// jump there notes the one the player is in, as [`go_and_note`] does, or
/// the first where there is none yet, and a jump out of them, which passes
/// their own way back by, takes the notes away. The list has room for
/// three.
pub(super) fn send(api: &mut dyn Api, room: u16, entry: Option<u16>) {
    let noted = matches!(room, 26..=28);
    if noted && api.word(BACK) == 0 {
        let here = api.word(HERE);
        api.set_word(BACK + 2, if place(here) { here } else { 0 });
    }
    api.set_word(BACK, u16::from(noted));
    exit_to(api, entry.unwrap_or_else(|| way_in(room)), room);
}

/// The logic of the room that has its routine at `routine`, by the
/// segment, which is the room's own.
///
/// A saved game keeps the two walkers' records as they stand in memory,
/// the far pointer at `+18h` with them, and the original's has the segment
/// it was loaded at added to it. Only two rooms store one there, room 12
/// (`0x0CEA7`) and room 16 (`0x0DBD3`), at different offsets; so a segment
/// that is no room's is told by the offset.
pub(super) fn owner(routine: Far) -> Option<Logic> {
    let room = match routine.seg {
        super::room01::SEGMENT => 1,
        super::room02::SEGMENT => 2,
        super::room03::SEGMENT => 3,
        super::room06::SEGMENT => 6,
        super::room09::SEGMENT => 9,
        super::room10::SEGMENT => 10,
        super::room11::SEGMENT => 11,
        super::room12::SEGMENT => 12,
        super::room13::SEGMENT => 13,
        super::room14::SEGMENT => 14,
        super::room15::SEGMENT => 15,
        super::room16::SEGMENT => 16,
        super::room25::SEGMENT => 25,
        _ => match routine.off {
            super::room12::ROUTINE => 12,
            super::room16::ROUTINE => 16,
            _ => return None,
        },
    };
    logic(room)
}

/// Clears bit 0 of an object's `+2` (`and byte es:[bx+2], FEh`, as at
/// `0xB57C`).
pub(super) fn clear_flag(api: &mut dyn Api, rec: Far) {
    let flags = api.far_byte(rec.at(REC_FLAGS));
    api.set_far_byte(rec.at(REC_FLAGS), flags & 0xFE);
}

/// Sets bit 0 of an object's `+2` (`or byte es:[bx+2], 1`, as at
/// `0xB623`).
pub(super) fn set_flag(api: &mut dyn Api, rec: Far) {
    let flags = api.far_byte(rec.at(REC_FLAGS));
    api.set_far_byte(rec.at(REC_FLAGS), flags | 1);
}

/// Stores the entry word and then the room word (`mov [2F98h], entry ;
/// mov [2F9Ah], room`, as at `0xBF56`–`0xBF5C`).
pub(super) fn exit_to(api: &mut dyn Api, entry: u16, room: u16) {
    api.set_word(ENTRY, entry);
    api.set_word(ROOM, room);
}

/// Goes to the room noted last in [`BACK`], with −1 for the entry word,
/// and counts the note off (`0xA7E3`–`0xA7F6` in rooms 26 and 27,
/// `0xAF9D`–`0xAFB0` in room 28).
pub(super) fn exit_back(api: &mut dyn Api) {
    api.set_word(ENTRY, 0xFFFF);
    let count = api.word(BACK);
    let room = api.word(BACK.wrapping_add(count << 1));
    api.set_word(ROOM, room);
    api.set_word(BACK, count.wrapping_sub(1));
}

/// Notes the room the figure is in on [`BACK`] and asks for `room` with
/// the entry word 99 and mode 5 (`0xA84C`–`0xA867` for rooms 26 and 27,
/// `0xB03E`–`0xB05B` for room 28).
pub(super) fn go_and_note(api: &mut dyn Api, room: u16) {
    let count = api.word(BACK).wrapping_add(1);
    api.set_word(BACK, count);
    api.set_word(BACK.wrapping_add(count << 1), api.word(HERE));
    api.set_word(ROOM, room);
    api.set_word(ENTRY, 99);
    api.set_word(MODE, 5);
}

/// With the entry word `[2F98h]` at `entry`, clears bit 0 of the object at
/// [`SELECTED`] (`0xC4D6`, `0xC5ED`, `0xC7CC`, `0xCA09`, `0xD21A`); then
/// [`leave`].
pub(super) fn leave_through(api: &mut dyn Api, entry: u16) {
    if api.word(ENTRY) == entry {
        let rec = load_far(api, SELECTED);
        clear_flag(api, rec);
    }
    leave(api);
}

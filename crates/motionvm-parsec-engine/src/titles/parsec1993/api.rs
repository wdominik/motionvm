//! What a parsec1993 title's logic asks of the rest of the program.
//!
//! The rooms of *Das Telekommando kehrt zurück* — a handler each, and the
//! routines a handler hands the engine as far pointers — and the routines
//! the rooms share are compiled C that reaches the rest of the program
//! through far calls alone and keeps its state in globals in `DGROUP`.
//! [`Api`] is that boundary: one method per routine the logic calls far,
//! with the routine's own argument words in the original's order and the
//! answer the logic reads, and accessors for the data segment, the far
//! bytes the logic reads and writes and a routine's own locals.
//!
//! The logic is written against this trait and nothing else, so the same
//! code runs against a recording stand-in that holds every call against a
//! trace of the original routine (`trace.rs`). That is also why a routine
//! of the logic that another part of it calls far has a method here like
//! any engine routine: each is held to the original on its own, up to its
//! next far call.
//!
//! Each method carries the routine's address in the game's `XP01.EXE` and
//! what its body was read to do. The trait has the routines the logic
//! written so far calls, and grows with it.

use super::Sequence;

/// A far pointer the logic only passes on: a record the engine found
/// (`03F1h:0433h`), or one of the program's own in `DGROUP`, which is what
/// [`Api::ds`] is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Far {
    /// Offset word, the one pushed last and found at `[bp+6]`.
    pub off: u16,
    /// Segment word.
    pub seg: u16,
}

impl Far {
    /// The null pointer a lookup answers with when it finds nothing.
    pub(crate) const NULL: Far = Far { off: 0, seg: 0 };

    /// The pointer `n` bytes on in the same segment (`es:[bx+n]`).
    pub(crate) fn at(self, n: u16) -> Far {
        Far {
            off: self.off.wrapping_add(n),
            seg: self.seg,
        }
    }
}

/// The rest of the program as the logic sees it.
pub(crate) trait Api {
    // --- the data segment and far memory ---------------------------------

    /// The byte at `DS:addr`.
    fn byte(&self, addr: u16) -> u8;
    /// Writes the byte at `DS:addr`.
    fn set_byte(&mut self, addr: u16, v: u8);
    /// The word at `DS:addr`.
    fn word(&self, addr: u16) -> u16;
    /// Writes the word at `DS:addr`.
    fn set_word(&mut self, addr: u16, v: u16);
    /// A far pointer into `DGROUP`, as `push ds ; push off` builds it.
    fn ds(&self, off: u16) -> Far;
    /// A far pointer into the running routine's own stack frame, `below` bytes
    /// under its base (`push ss ; lea ax, [bp-n]`, as for the two time words at
    /// `0xD5A6`): a buffer the routine builds and hands to another.
    fn frame_ptr(&self, below: u16) -> Far;
    /// A byte read through a far pointer (`les bx, … ; … es:[bx+n]`).
    fn far_byte(&mut self, at: Far) -> u8;
    /// A byte written through a far pointer.
    fn set_far_byte(&mut self, at: Far, v: u8);
    /// A word read through a far pointer (`les bx, … ; mov ax, es:[bx+n]`, as at
    /// `0xF64A`).
    fn far_word(&mut self, at: Far) -> u16 {
        u16::from_le_bytes([self.far_byte(at), self.far_byte(at.at(1))])
    }
    /// A word written through a far pointer.
    fn set_far_word(&mut self, at: Far, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.set_far_byte(at, lo);
        self.set_far_byte(at.at(1), hi);
    }
    /// Local `i` of the running handler's own stack frame: a `[bp-n]` the
    /// original keeps from its entry across its frame loop. Each visit
    /// starts them at zero.
    fn local(&self, i: usize) -> u16;
    /// Writes local `i`.
    fn set_local(&mut self, i: usize, v: u16);

    /// Runs a part of the handler's loop that waits for the screen. It has
    /// to be the last thing [`super::Logic::frame`] does, which answers what
    /// this answers: whether the handler stays, or `true` where the sequence
    /// goes on between pictures and answers later.
    fn play(&mut self, sequence: Box<dyn Sequence>) -> bool;

    // --- the visit: 05C7h, 0251h -----------------------------------------

    /// `05C7h:0009h` (`0x5C79`–`0x5CAE`): the visit's setup. For a room
    /// below 17 the figure's cel bank 1 is loaded (`0771h:0003h`, with
    /// `[21F6h]` less 2); then the room's file by the room word `[2F9Ah]`
    /// (`0251h:000Eh`), and the object states are read back out of the
    /// room's row of 32 bytes at `2FA6h` (`0251h:04FEh`, `0x2A0E`), the
    /// bytes [`Api::objs_save_state`] wrote.
    fn visit_setup(&mut self);
    /// `05C7h:0157h(room, entry)` (`0x5DC7`–`0x5ED1`): the shared entry.
    /// The action block is reset — mode `[3388h]`, step `[338Ah]` and the
    /// pending node `[3386h]` 0, verb `[338Ch]` and both operands
    /// `[338Eh]`, `[3390h]` −1, the two name pointers at `[3398h]` and
    /// `[339Ch]` null, bit 0 of `[3392h]` set — `[2EFAh]` is zeroed,
    /// `[2EF6h]` says whether the room is below 17, the ones the figure
    /// walks in, and `044Eh:0008h` is called (`0x5DCF`–`0x5E26`). An
    /// `entry` above 0 names where the room is entered.
    /// The object with that id, when the room has one, has its bit 0 set
    /// for an id below 9 and cleared for 9 to 14, and is invalidated; and
    /// the figure is placed at node `entry` + 2000 and sent walking to node
    /// `entry`, or, when that placing answers 0, placed at node `entry`
    /// outright. Room 0 enters at 999, which is no object's id: the id is
    /// a byte. For −1 the figure goes through `0316h:0D28h` instead. Last,
    /// the dialogue's state is reset (`04B4h:0643h`).
    fn visit_enter(&mut self, room: u16, entry: u16);
    /// `05C7h:003Fh` (`0x5CAF`–`0x5D3A`): the entry's end. The room is
    /// drawn once and the panel refreshed, the picture revealed
    /// (`0795h:0B53h` for rooms 26 to 30, whose five table words at
    /// `05C7h:00CBh` are one address; `0795h:039Fh` for every other), the
    /// keys flushed and the input polled once, and the room's music
    /// started. Then the room's word of the table at `DS:2EFCh` is raised
    /// to 639 less the answer of `187Ah:0870h` shifted right by 10 and
    /// less `[006Fh]` shifted right by 6, where it is below that, unsigned
    /// (`0x5D03`–`0x5D30`), and the tick count `[2E42h]` zeroed.
    fn visit_finish_entry(&mut self);
    /// `05C7h:16EFh` (`0x735F`–`0x74A0`): the shared half of a picture's turn,
    /// before the room's own tests. It calls `11DBh:1949h` and asks `04B4h:0660h`.
    /// While a line or a choice is up (an answer of 1 or 2) only `[2EFAh]`
    /// changes: its bit 0 is set for 1 (`0x7375`), and it becomes 2 for 2
    /// (`0x737D`). Otherwise what the mode word asks is carried out (`0x6471`),
    /// the panel's answer taken (`044Eh:02F0h`) and the poll's event decoded into
    /// the action block.
    fn dispatch(&mut self);
    /// `05C7h:0129h` (`0x5D99`–`0x5DC6`): the picture. The ticks since the
    /// last one are taken out of `[2E42h]` and given to the shared step
    /// (`0x75E0`), the room redrawn, the text painted, the panel refreshed
    /// unless the text has it, the dirty tiles presented and cleared.
    fn frame_pass(&mut self);
    /// `05C7h:00D5h` (`0x5D45`–`0x5D8E`): the way out. The pointer is
    /// hidden, the music faded over 2000 and the picture taken away:
    /// `0795h:0C0Ch` for rooms 26 to 30 (the five table words at
    /// `05C7h:011Fh` are one address), and for every other
    /// `0795h:0212h` with a number drawn from 1 to 6.
    fn visit_leave(&mut self);
    /// `0251h:070Dh(out)` (`0x2C1D`–`0x2CC2`): the room's object states
    /// written to `out`, layer by layer, a byte per object of kind 0, 1, 4
    /// or 5 (the table at `0251h:07B3h`): bit 0 of `+2` plus 1 for kind 0,
    /// and for the others 1 for an object whose `+2` is 0, else its frame
    /// `+9` plus 2. Answers how many bytes. A room hands it its row at
    /// `2FA6h`, the one [`Api::visit_setup`] reads back.
    fn objs_save_state(&mut self, out: Far) -> u16;
    /// `0251h:03C6h` (`0x28D6`–`0x2A0D`): the room's file let go. Its
    /// regions are taken out of the input's list (`102Ch:09B0h`), and its
    /// blocks, its music and its two samples freed and their pointers
    /// nulled.
    fn slot_unload(&mut self);

    // --- the shared answers: 05C7h ----------------------------------------

    /// `05C7h:03FAh` (`0x606A`–`0x61FF`): the answer to an action the
    /// room has no rule for, by the verb `[338Ch]` through the table at
    /// `0x6200`: a far pointer to a line in `[3394h]`:`[3396h]`, most
    /// drawn at random out of the verb's pool, and mode 1. A verb above 7
    /// is cancelled instead: verb −1, mode 0.
    fn default_response(&mut self);
    /// `05C7h:036Ah` (`0x5FDA`–`0x6051`): the answer to two operands that
    /// do nothing together. Three lines are picked by the operands
    /// themselves; the rest are drawn at random out of the pool at
    /// `2454h`. The mode becomes 1.
    fn pair_response(&mut self);
    /// `05C7h:03E2h` (`0x6052`–`0x6069`): the line at `19A8h:011Bh` as the
    /// answer, mode 1.
    fn fixed_response(&mut self);

    // --- input: 102Ch ------------------------------------------------------

    /// `102Ch:01B0h` (`0x10470`–`0x104CA`): the poll. The BIOS shift state
    /// goes to `[2AF8h]` and the next event into the block at `2AF6h`,
    /// which is what it answers with; no room reads the answer.
    fn input_poll(&mut self);

    // --- objects: 03F1h, 02DBh, 0251h -------------------------------------

    /// `03F1h:0433h(id)` (`0x4343`–`0x43B3`): the room's object with this
    /// id, searched layer by layer (`+13h` of each 32-byte record), or null.
    fn obj_find(&mut self, id: u16) -> Far;
    /// `02DBh:000Bh(rec)` (`0x2DBB`–`0x2ECE`): the object marked for the
    /// next picture (`+2` bit 7) and the tiles under its scaled rectangle
    /// with it (`1458h:2036h`).
    fn obj_invalidate(&mut self, rec: Far);
    /// `02DBh:038Bh(rec, frame)` (`0x313B`–`0x316A`): `frame`'s low byte
    /// to `+9`, and the cel `+0Ah` set to the first cel `+0Ch` plus it; a
    /// cel that changed invalidates the object.
    fn obj_frame(&mut self, rec: Far, frame: u16);
    /// `0251h:07BFh(rec)` (`0x2CCF`–`0x2DB2`): the object's state carried
    /// to the first hotspot whose id (`+10h`, twelve bits) is the object's
    /// (`+13h`). Nothing happens for id 0, for an object of kind 1, 2 or 3,
    /// or for one of kind 4 unless its id is 7 (the table at
    /// `0251h:08A3h`). The hotspot's bit 0 of `+4` follows the object's
    /// bit 0. With it set, an object of kind 5 with an id from 200 on gives
    /// the hotspot's name `+12h` and the first of its texts `+16h` the far
    /// pointer its frame `+9` selects in the table at `22A8h`; and id 7
    /// clears bit 0 of the hotspot's `+32h` when the object's bit is set
    /// and sets it when it is not.
    fn hotspot_follow(&mut self, rec: Far);

    // --- the figure: 0316h -------------------------------------------------

    /// `0316h:0A37h(walker, dir)` (`0x3B97`–`0x3BB3`): the walker turned
    /// to face `dir`, after `0x3EEB` has ended a pose of the figure's.
    fn figure_face(&mut self, walker: Far, dir: u16);

    // --- the panel: 044Eh --------------------------------------------------

    /// `044Eh:059Bh(item)` (`0x4A7B`–`0x4AB3`): 1 when the item is among
    /// the `[33D0h]` carried at `33D2h`, a list in rising order; else 0.
    fn inv_has(&mut self, item: u16) -> u16;

    // --- dialogue: 04B4h ---------------------------------------------------

    /// `04B4h:0CFDh(index, speaker)` (`0x583D`): the dialogue `index` of
    /// the dialogue file begun, spoken from the record `speaker` (its
    /// position `+4`, `+6` and the routine it keeps at `+18h`), or from
    /// the figure for a null one. No room reads its answer.
    fn dialogue_start(&mut self, index: u16, speaker: Far);

    // --- sound: 00B2h ------------------------------------------------------

    /// `00B2h:08A0h(sample, id, arg)` (`0x13C0`–`0x1402`): an effect. With
    /// sound on (`[00A6h]`), the digital `sample` is played with `arg` when
    /// the card has a DAC (`[00A2h]`) and the pointer is not null; else
    /// the driver's own effect `id`, when it has effects (`[00A0h]`) and
    /// `id` is not 0.
    fn effect_play(&mut self, sample: Far, id: u16, arg: u16);

    // --- graphics banks, walkers and input --------------------------------

    /// `0771h:0003h(bank, variant)` (`0x7713`–`0x77DC`). With a non-null pointer
    /// at `[3419h + 4 × bank]`, a negative variant returns at once and any other
    /// variant first frees the bank through `0x77DD`. Then `00B2h:0D70h` gets
    /// `DS:0CB0h` (the name `RESOURCE\FIGUR%.DAT`), a buffer of the routine's own
    /// and `50h`, and `184Ah:005Ch(buffer, 25h)` answers a far pointer. A negative
    /// variant is replaced by `[2266h]` for bank 1 or `[2296h]` otherwise; a
    /// nonnegative one is stored to that word. The variant's low byte plus `30h`
    /// is written through the answered pointer, the buffer goes to `00B2h:0B6Dh`,
    /// and a far pointer the routine holds beside the buffer goes to `0085h:0147h`
    /// and then to `[3419h + 4 × bank]`. What the four callees do is not described
    /// here.
    fn graphics_load(&mut self, bank: u16, variant: u16);

    /// `0771h:00CDh(bank)` (`0x77DD`–`0x781B`). Passes a non-null pointer at
    /// `[3419h + 4 × bank]` to `187Ah:0840h` and clears both of its words
    /// (`0x77E9`–`0x7813`).
    fn graphics_free(&mut self, bank: u16);

    /// `0316h:0A54h(walker, node, facing)` (`0x3BB4`–`0x3D40`). Calls `0x3EEB`
    /// ([`Api::player_pose_end`]'s body). A negative facing is replaced by `((+10h
    /// sar 12) and 3) xor 2` of the first record in the list at `[3405h]` whose
    /// `+10h and 0FFFh` equals the node, or by 2. Loads `[2E80h]`–`[2E8Ah]` from
    /// the record at walker `+24h`, calls `0x3196` and looks up the node
    /// (`0x316B`); a negative index returns 0. Otherwise copies the node record's
    /// words 0, 2 and 4 and its byte 6 to walker `+4`, `+6`, `+0Eh` and `+10h`,
    /// and `+2Ah`, stores the node at `+28h`, writes `+14h` = index, `+12h` =
    /// `+16h` = `FFFFh` and `+10h` = `+1Ah` = 0 in the record at `[2E88h]`, calls
    /// `0x32C1` and `0x3320` with facing plus 3, clears byte `+12h`, sets byte
    /// `+9` to byte `+15h` and word `+0Ah` to `+0Ch` plus that byte, invalidates
    /// the record and returns 1.
    fn walker_snap(&mut self, walker: Far, node: u16, facing: u16) -> u16;

    /// `0316h:051Ch(walker, node, facing)` (`0x367C`–`0x38CF`). Calls `0x3EEB`. If
    /// `+28h` equals the node, passes facing plus 3 to `0x3320` and returns 2.
    /// Otherwise loads `[2E80h]`–`[2E8Ah]` from the record at walker `+24h` and
    /// looks up the node; a negative index returns 0. Stores the facing at `+2Eh`
    /// and branches on word `+10h` of the record at `[2E88h]`: 0 or 1 resets
    /// `+0Ch` and `+0Eh` of all node records, calls `0x33BB` and `0x348C` and, for
    /// a result 3 to 6, invalidates the walker, passes the result to `0x3320` and
    /// returns 2, else returns 0; 2 returns 1, or negates `+18h`, passes 2 to
    /// `0x3320` and returns 2; any other value returns 0.
    fn walker_walk_to(&mut self, walker: Far, node: u16, facing: u16) -> u16;

    /// `102Ch:0AB0h()` (`0x10D70`–`0x10DC1`). With bit 15 of `[01A8h]` set and
    /// `[01AAh]` nonzero, calls `0x11807` when twice `[01AAh]` is not below
    /// `[0256h]`, then `0x10FF2`. With bit 0 clear, sets `[01A8h]` to `FFFFh` and
    /// calls `0x10530` and `0x105F8`. Clears bit 15 and sets bit 0 of `[01A8h]`
    /// and returns the previous bit 0, which no room reads. The four callees are
    /// not described here.
    fn pointer_show(&mut self);

    /// `1842h:002Eh(lo, hi)` (`0x1844E`–`0x184A5`). Returns `lo` unchanged, and
    /// leaves its state alone, when `lo` is not below `hi`, unsigned (`0x18456`).
    /// Otherwise multiplies the double word at `CS:000Ch` by `0019660Dh` and adds
    /// `36191149h`, keeping 32 bits (`0x1845B`–`0x1848C`), divides the new high
    /// word, unsigned, by `hi − lo + 1` and returns the remainder plus `lo`
    /// (`0x18497`–`0x184A0`).
    fn random(&mut self, lo: u16, hi: u16) -> u16;

    /// `1974h:0021h(out)` (`0x19761`–`0x19776`). Asks DOS for the time (INT `21h`,
    /// AH = `2Ch`) and stores CX and DX to `out` and `out + 2`
    /// (`0x19764`–`0x19771`).
    fn dos_time(&mut self, out: Far);

    /// `0316h:0C87h(walker, node)` (`0x3DE7`–`0x3E37`). Loads `[2E80h]`–`[2E8Ah]`
    /// from the record at walker `+24h` (`0x3DED`–`0x3E1D`), looks up the node
    /// (`0x316B`) and, for a nonnegative index, calls `0x3D99` with that index and
    /// `0FFFh` (`0x3E21`–`0x3E30`): its loop (`0x3DB4`–`0x3DE3`) writes the value
    /// to `+8` of each edge at the node, starting from the node record's `+0Ah`
    /// and following `+4` or `+6` until it is back at the first.
    fn node_block(&mut self, walker: Far, node: u16);

    /// `0316h:0CD8h(walker, node)` (`0x3E38`–`0x3E87`). As [`Api::node_block`],
    /// with 0 for the value (`0x3E7D`): `+8` of each edge at the node is cleared.
    fn node_open(&mut self, walker: Far, node: u16);

    /// `102Ch:0210h(region)` (`0x104D0`–`0x104F2`). Holds `[01A8h]` at `FFFFh`
    /// meanwhile. `0x10CE0` unlinks the region if the list at `[0288h]` has it,
    /// stores the old head in the region's first two words and makes the region
    /// the head; `[0188h]` becomes `FFFFh` (`0x104D8`–`0x104EB`).
    fn region_add(&mut self, region: Far);

    /// `102Ch:09B0h(region)` (`0x10C70`–`0x10C95`). Holds `[01A8h]` at `FFFFh`
    /// meanwhile, sets `[0188h]` to `FFFFh` and has `0x10CC7` unlink the region
    /// from the list at `[0288h]` (`0x10C78`–`0x10C8E`). Returns 1 for a region it
    /// found and 0 otherwise, which no room reads.
    fn region_remove(&mut self, region: Far);

    /// `0316h:0D58h()` (`0x3EB8`–`0x3EEA`). When `[2266h]` is below 2, unsigned,
    /// and byte `[225Ah]` is zero, calls `0x3320` with `DS:2248h` and 3 and sets
    /// byte `[225Ah]` to 3, byte `[225Dh]` to 4, byte `[2251h]` to 0 and the words
    /// `[2252h]` and `[2254h]` to `15h`.
    fn player_pose_begin(&mut self);

    /// `0316h:0D8Bh()` (`0x3EEB`–`0x3F19`). For byte `[225Ah]` equal to 3: clears
    /// it, sets bytes `[225Dh]` and `[2251h]` to 6, word `[2252h]` to 6 and word
    /// `[2254h]` to zero and calls `0x3320` with `DS:2248h` and 5.
    fn player_pose_end(&mut self);

    // --- inventory, actions and dialogue ----------------------------------

    /// `044Eh:03F3h(item)` (`0x48D3`–`0x4958`). Returns 0 when `0x4A7B` finds the
    /// item. Otherwise moves every entry of the list at `33D2h` that is not below
    /// the item up one byte, puts the item's low byte in the gap and increments
    /// byte `[33D0h]` (`0x48DB`–`0x4917`). Then, with the gap's index against byte
    /// `[33D1h]`, signed: a smaller index becomes `[33D1h]` and sets bits 0–6 of
    /// `[02BCh]`; an index above `[33D1h]` + 6 sets `[33D1h]` to the index less 6
    /// and the same bits; any other sets the bits `(80h sar (index − [33D1h])) −
    /// 1` (`0x491B`–`0x4950`). Returns 1. No room reads the answer.
    fn inv_give(&mut self, item: u16);

    /// `044Eh:0479h(item)` (`0x4959`–`0x4A09`). Returns 0 when `0x4A7B` does not
    /// find the item. Otherwise decrements byte `[33D0h]` and moves the entries
    /// above the item down one byte, the old top becoming 0 (`0x4964`–`0x499E`).
    /// Then, with `s` byte `[33D1h]`, `n` the new count and `i` the item's index,
    /// signed: for `s + 7 > n`, a zero `s` sets bit 7 of `[02BCh]` and a nonzero
    /// one is decremented and, if then below `i`, sets bits 0–6; for `s + 7 <= n`,
    /// an `s` above `i` is decremented, and an `s` with `s <= i < s + 7` sets the
    /// bits `(80h sar (i − s)) − 1` (`0x49A0`–`0x4A00`). Returns 1. No room reads
    /// the answer.
    fn inv_take(&mut self, item: u16);

    /// `05C7h:1843h()` (`0x74B3`–`0x74C4`). Sets bit 0 of `[3392h]`, clears
    /// `[3388h]` and writes 1 to `[2EF8h]` (`0x74B3`–`0x74BE`).
    fn cancel_action(&mut self);

    /// `0781h:000Ch()` (`0x781C`–`0x786B`). For each of the five far pointers at
    /// `222Ch`, takes the address one byte past it, gets a count from `0x1870A`
    /// (the bytes before the first zero byte) and overwrites that many bytes with
    /// the low byte of [`Api::random`]'s body called with `30h` and `39h`
    /// (`0x7824`–`0x7866`).
    fn randomize_digits(&mut self);

    /// `0781h:005Ch(case_id)` (`0x786C`–`0x7950`). A count starts at 5 and a list
    /// pointer at null; cases 7 to 11 set them through the table at `0x7951`
    /// (`0x7882`–`0x78BF`): 7 and 8 to 2 with the lists `DS:0D04h` and `DS:0D10h`,
    /// 9 to 4 without one, 10 to 3 with `DS:0D1Ch`, 11 to 4 with `DS:0D24h`. For
    /// each of the count's slots at `2218h` it picks a far pointer from the
    /// sixteen at `0CC4h` by [`Api::random`]'s body, again when the pick equals an
    /// earlier slot (`0x78CA`–`0x7920`), and fills the slots after them from the
    /// list's successive far pointers when there is a list (`0x7922`–`0x794B`).
    fn select_substitutions(&mut self, case_id: u16);

    /// `04B4h:0EFFh(index, second, third)` (`0x5A3F`–`0x5A91`). Calls
    /// `0x4B65(index)`, which answers 1. Sets `[2ED4h]` to 2, clears the pointer
    /// at `2EA0h`, stores the second argument at `[2ED8h]` and the third at
    /// `[2ED6h]`, points `2EACh` four bytes into the record at `[2EB8h]`, sets
    /// `[2EE6h]` to 5 and `[2EF2h]` to 0. Returns word `+2` of that record, which
    /// no room reads.
    fn dialogue_at(&mut self, index: u16, second: u16, third: u16);

    // --- screen transitions and timing ------------------------------------

    /// `102Ch:1297h()` (`0x11557`–`0x11582`). Sets bit 15 of `[01A8h]` meanwhile.
    /// Copies `[01AEh]` to `[01B8h]`, or for the value `40h` writes `FFFFh` to
    /// both `[0188h]` and `[01B8h]`, calls `0x114B8` and `0x11807` and restores
    /// `[01A8h]`. The two callees are not described here.
    fn pointer_shape_resync(&mut self);

    /// `03F1h:01E6h()` (`0x40F6`–`0x4342`). Follows `[33FDh]`, saves the pointer
    /// at its `+18h` and copies the word at `+2` to `+6` through `[33EFh]`
    /// (`0x40FC`–`0x4122`). Then, once for each `14h`-byte record at that pointer,
    /// `+0Ch` of them: asks `1458h:23C0h` about the rectangle at `+4`–`+0Ah` with
    /// the buffer at `[21DCh]`; for a nonzero answer walks the record's grid of
    /// bytes (word 0 is 1) or words (2), `+0Ah` rows of `+8` cells, and for each
    /// cell that has a bit in common with the buffer's next byte draws the cel
    /// that value selects through [`Api::sprite_draw`]'s body and marks its tiles
    /// (`0x4171`–`0x42A8`); then calls `0x3F1A` for every `20h`-byte record of the
    /// two lists at the record's `+0Ch` and `+10h` whose byte `+2` has bit 0 set,
    /// and clears byte `+2` of the others (`0x42AA`–`0x432C`). The callees are not
    /// described here.
    fn room_redraw(&mut self);

    /// `04B4h:0CC6h()` (`0x5806`–`0x583C`). Returns zero while `[2EE6h]` is
    /// nonzero or `[2EF4h]` is zero. Otherwise state 1 at `[2EF4h]` calls `0x5681`
    /// and returns −1, state 8 calls `0x56FF` and returns 2, and any other state
    /// calls `0x5681` and returns 1.
    fn dialogue_paint(&mut self) -> u16;

    /// `044Eh:004Ah()` (`0x452A`–`0x47BB`). Returns at once when `[02BCh]` and
    /// `[02BEh]` have no bit in common. Otherwise sets up a 320 by 200 surface
    /// from `[2E7Ch]` and selects it (`0x452F`–`0x455E`); for bit 7 of `[02BCh]`
    /// draws the strip's picture and then the seven item slots from the list index
    /// `[33D1h]` on, else for bits 0–6 only the slots whose bit is set; for bit 8
    /// fills the line at row `80h` and sets its text; marks the tiles of what it
    /// drew; with `[02C0h]` nonzero hands the strip's rectangle to `0A1Fh:00F3h`;
    /// and clears `[02BCh]` (`0x4566`–`0x47B3`). The drawing callees are not
    /// described here.
    fn panel_refresh(&mut self);

    /// `102Ch:0B02h()` (`0x10DC2`–`0x10DE9`). With bit 0 of `[01A8h]` set, sets
    /// `[01A8h]` to `FFFFh` and calls `0x10678`. Then clears bit 0 and sets bit 15
    /// of the value read at entry, stores it and returns the previous bit 0, which
    /// no room reads.
    fn pointer_hide(&mut self);

    /// `102Ch:0B9Ah()` (`0x10E5A`–`0x10E92`). With bit 15 of `[01A8h]` set and
    /// `[01AAh]` nonzero, calls `0x11807` when `[01AAh]` is not below `[0256h]`,
    /// then `0x10FF2`. Clears bit 15 of `[01A8h]` and returns `8000h` when it was
    /// set and 0 otherwise, which no room reads.
    fn pointer_unfreeze(&mut self);

    /// `1458h:21EAh()` (`0x1676A`–`0x167ED`). With DS and ES at its own code
    /// segment, scans 50 rows of 80 bytes from offset zero and writes, from
    /// `0FA0h`, one record a row: a count byte, a skip byte, then that many pairs
    /// of a word count and a skip. A skip is a run of zero bytes times 4 and a
    /// word count a run of nonzero bytes times 2; a zero run of `40h` or more is
    /// written as the skip `FCh`, a pair with no words and the rest
    /// (`0x1676D`–`0x167E8`). The body does not set the direction flag.
    fn tiles_encode(&mut self);

    /// `1458h:226Eh(src, dst)` (`0x167EE`–`0x16835`). For each of 50 rows reads
    /// that row's record at `0FA0h` in its own code segment four times over,
    /// advancing both pointers by each skip and copying each run with repeated
    /// word moves; a zero count byte ends the routine (`0x167F4`–`0x1682F`).
    fn tiles_copy(&mut self, src: Far, dst: Far);

    /// `1383h:029Ch(descriptor)` (`0x13ACC`–`0x13B11`). Copies the descriptor's
    /// words 0 and 2 and the far pointer at `+4` to its own code segment (`03A6h`,
    /// `03A8h`, `03A2h`). A null descriptor selects 320 by 200 at `A000h:0000h`
    /// (`0x13AD2`–`0x13B0A`).
    fn surface_select(&mut self, descriptor: Far);

    /// `1872h:0004h(dst, value, n_bytes)` (`0x18724`–`0x18740`). Fills forward
    /// with the value's low byte: `n_bytes / 2` words and one more byte for an odd
    /// size (`0x18727`–`0x1873B`).
    fn setmem(&mut self, dst: Far, value: u16, n_bytes: u16);

    /// `00B2h:098Bh(rgb, start, count)` (`0x14AB`–`0x14E7`). Passes the three to
    /// `0085h:0008h`, then copies three bytes for each entry to the table at
    /// `2B40h`, from three times the start index on (`0x14B0`–`0x14DC`).
    fn pal_set(&mut self, rgb: Far, start: u16, count: u16);

    /// `1383h:00D6h(x, y, width, height, color)` (`0x13906`–`0x1393D`). Fills
    /// `height` rows of `width` bytes of the selected surface with the color's low
    /// byte, from `y` times the pitch plus `x` (`0x1390B`–`0x13939`). Returns that
    /// byte in both halves of `AX`; the caller at `0xE8DD` builds its next color
    /// word on the high half.
    fn rect_fill(&mut self, x: u16, y: u16, width: u16, height: u16, color: u16) -> u16;

    /// `1872h:0022h(src, dst, n_bytes)` (`0x18742`–`0x18764`). Copies forward,
    /// `n_bytes / 2` words and then one more byte for an odd size, without regard
    /// to overlap (`0x18745`–`0x1875B`).
    fn movmem(&mut self, src: Far, dst: Far, n_bytes: u16);

    /// `0085h:002Bh(src, dst, count, factor_8_8)` (`0x87B`–`0x8C2`). For each of
    /// three times `count` bytes: the byte times the factor, plus `80h`, shifted
    /// right by 8 and held to `3Fh` at most; a product of `10000h` or more gives
    /// `3Fh` (`0x89D`–`0x8B6`). A zero factor fills with zero (`0x8BA`–`0x8BC`).
    /// With a nonzero factor a zero count runs 65,536 bytes, the loop testing
    /// after its store.
    fn palette_scale(&mut self, src: Far, dst: Far, count: u16, factor_8_8: u16);

    /// `1383h:019Ah()` (`0x139CA`–`0x139D9`). Waits for bit 3 of port `03DAh` to
    /// clear and then to set (`0x139CA`–`0x139D7`).
    fn wait_retrace(&mut self);

    /// `11DBh:1949h()` (`0x136F9`–`0x1377C`). Returns zero when `CS:0086h` is
    /// zero. Otherwise exchanges byte `CS:019Eh` with zero. If it was nonzero,
    /// clears `CS:1946h` and returns zero, for a nonzero byte `CS:1948h` after
    /// setting `CS:1944h` to `CS:0096h` shifted right by that byte less 1, or
    /// `1Fh`. If it was zero: with byte `CS:1948h` zero, latches and reads the
    /// counter through ports `43h` and `40h` and compares it with the previous
    /// reading in `CS:1946h`; with it nonzero, decrements `CS:1944h`. An equal
    /// reading, or a count that reaches zero, reloads the counter from `CS:0096h`
    /// through the same ports and returns `FFFFh`; anything else returns zero. No
    /// room reads the answer.
    fn timer_check(&mut self);

    /// `16BCh:0E5Fh(x, y, sprite)` (`0x17A1F`–`0x17A82`). Computes the destination
    /// from `x`, `y` and the pitch in its own code segment, reads the sprite's two
    /// header words and calls `0x16CB0`. With carry clear, picks a drawing routine
    /// by the byte that follows them (`0x17A26`–`0x17A5A`, `0x17A67`, `0x17A74`).
    /// Returns 1 with carry set and for bytes 0 and 1, and 0 for any other byte;
    /// no room reads it. The drawing routines are not described here.
    fn sprite_draw(&mut self, x: u16, y: u16, sprite: Far);

    /// `1383h:0224h(src_x, src_y, width, height, dst_x, dst_y)`
    /// (`0x13A54`–`0x13AA6`). Copies `height` rows of `width` bytes from the
    /// selected surface to segment `A000h` at a pitch of 320, from the low byte of
    /// `dst_y` times 320 plus `dst_x` (`0x13A5B`–`0x13AA0`).
    fn screen_copy(
        &mut self,
        src_x: u16,
        src_y: u16,
        width: u16,
        height: u16,
        dst_x: u16,
        dst_y: u16,
    );

    /// `1458h:2036h(x, y, width, height)` (`0x165B6`–`0x165E2`). `0x16556` turns
    /// the rectangle into tiles of four pixels, held to 320 by 200, and sets carry
    /// when nothing is left; on clear carry the body writes the byte 1 across each
    /// of its rows in the 80-column grid at offset zero of its own code segment
    /// (`0x165CA`–`0x165DE`).
    fn tiles_mark(&mut self, x: u16, y: u16, width: u16, height: u16);

    /// `102Ch:099Dh()` (`0x10C5D`–`0x10C60`). Calls `0x10A73`, which calls
    /// `0x10A61` unless `CS:0454h` is `0720h` and then zeroes the words at code
    /// offsets `0710h` and `0712h` (`0x10A73`–`0x10A85`). `0x10A61` calls through
    /// `[2AECh]` and sets `[2AECh]` to `07BFh` and `CS:0454h` to `0720h`.
    fn key_flush(&mut self);

    /// `00B2h:08E3h()` (`0x1403`–`0x1427`). Returns at once when `[00A6h]` is
    /// zero. Otherwise calls `0x11CB6` with 1 for a nonzero `[00A2h]`, else
    /// `0x11AB3` if `[00A0h]` is nonzero (`0x1403`–`0x1422`).
    fn effects_stop(&mut self);

    // --- what the routines the rooms share call ---------------------------

    /// `0251h:000Eh(room)` (`0x251E`–`0x28D5`). Has `0x1890` build a name of at
    /// most `50h` bytes from the pattern at `DS:1261h` (`RESOURCE\ROOM%%.DAT`) in a
    /// buffer of its frame, writes the room's two decimal digits where `0x184FC`
    /// finds the first `%` (`0x254C`–`0x259A`) and passes the buffer to `0x168D`,
    /// which leaves a far pointer H in the frame; `0x241C` answers a number n for
    /// it. H is a table of far pointers. With the first, `0xA70` answers the record
    /// R, and `0xA19` is called for R `+14h`, for R's far pointer at `+20h` and for
    /// each of the word `+0Ch` entries of `14h` bytes at R's `+18h`
    /// (`0x25D7`–`0x2666`). In every entry's word `+2` records of `20h` bytes at
    /// its `+0Ch`, and in R's word `+0Eh` records of `30h` bytes at `+14h`, byte
    /// `+1` becomes 1 where byte `+15h` is above 1, unsigned, and 0 otherwise
    /// (`0x266E`–`0x26FF`). Then stores H to `[33F9h]`, R to `[33FDh]`, the answer
    /// of `0x18F30` for R's word `+8` times word `+0Ah` to `[21DCh]` and R's far
    /// pointer at `+20h` to `[3419h]` (`0x2701`–`0x2742`). The further entries of H
    /// count only when n is above their index, signed, and they are not null. The
    /// second goes to `[3405h]`, and `0xA19` is called for it and for `+12h` of
    /// each of its word `+6` records of `2Eh` bytes; otherwise `[3405h]` is cleared
    /// (`0x2746`–`0x27CF`). The third, U, goes to `[3411h]` and to `0x2480`;
    /// `[226Ch]` becomes U `+4`, U's far pointer at `+10h` `DS:2248h` and `[229Ch]`
    /// U `+2Ch`, and where U's first word is above 1, signed, its far pointer at
    /// `+38h` becomes `DS:2278h`; otherwise `[226Ch]`, `[229Ch]` and `[3411h]` are
    /// cleared (`0x27D5`–`0x2860`). The fourth, or null, goes to `[2F78h]` and
    /// `[340Dh]`, the fifth, or null, to `[2F7Ch]` and `[3415h]`
    /// (`0x2866`–`0x28BE`). Last, stores the pair `0x8632` answers for the room to
    /// `[3409h]` (`0x28C2`–`0x28CF`). Returns that pair, which is not read. The
    /// callees are not described here.
    fn room_load(&mut self, room: u16);

    /// `0251h:04FEh(row)` (`0x2A0E`–`0x2C10`). Follows `[33FDh]` to the room's
    /// record and walks its word `+0Ch` entries of `14h` bytes at `+18h`, and in
    /// each the word `+2` records of `20h` bytes at the entry's `+0Ch`
    /// (`0x2A14`–`0x2AF6`). A record whose byte `+0` is 0, 1, 4 or 5 takes the next
    /// byte b of `row` (the table at `0x2C11`). For 0, a b of 1 or 2 stores b − 1
    /// in the record's byte `+2` and any other b stores nothing (`0x2A67`). For 1,
    /// 4 and 5, a b of 0 stores nothing, a b of 1 clears byte `+2`, and a larger b
    /// sets byte `+2` to 1, byte `+9` to b − 2 and word `+0Ah` to word `+0Ch` plus
    /// b − 2 (`0x2A8F`). Every record, whatever its byte `+0`, then goes to
    /// `0x2CCF`. After the walk, calls `0x139CA` and `0x14E8` for each of the
    /// record's word `+10h` far pointers at `+1Ch` (`0x2AF9`–`0x2B30`), sets the
    /// descriptor at `[2E7Ch]` to `140h` by `C8h` with its data at its own `+8` and
    /// selects it (`0x2B32`–`0x2B5A`), calls `0x179E4` with the record's first far
    /// pointer and the descriptor's data (`0x2B5D`–`0x2B83`) and, where `[3405h]`
    /// is not null, passes `0x104D0` each of its word `+6` records of `2Eh` bytes
    /// at its far pointer `+0` and each of its word `+4` records of `12h` bytes
    /// from its own `+8` (`0x2B86`–`0x2C06`). Last calls `0x16544` and returns its
    /// `AX`, which is not read. The callees are not described here.
    fn objs_restore_state(&mut self, row: Far);

    /// `0795h:0B53h()` (`0x84A3`–`0x855B`). Works on the data of the descriptor at
    /// `[2E7Ch]` and on the far pointer at `[00B6h]`. Makes `20h` passes
    /// (`0x84E6`–`0x8537`): each clears `[2E4Eh]`, calls `0xA460` twice with a pair
    /// of the two pointers and a count that starts at `0Ah` and grows by `0Ah` —
    /// the first pair starts at offsets `136h` and 0 and moves the first down by
    /// `0Ah` a pass, the second at `140h` and `276h` and moves the second down —
    /// and then calls `0x136F9` until `[2E4Eh]` is 2 or more, unsigned. Last has
    /// `0x18742` copy `A000h` bytes from the descriptor's data to `[00B6h]`
    /// (`0x8539`–`0x8555`). Returns that call's `AX`, which is not read.
    fn entry_wipe(&mut self);

    /// `0795h:039Fh()` (`0x7CEF`–`0x7CF4`). Calls [`Api::entry_wipe`]'s routine
    /// (`0x84A3`) and returns.
    fn entry_transition(&mut self);

    /// `00B2h:071Fh(song, count)` (`0x123F`–`0x134C`). Returns at once when
    /// `[009Eh]` is zero or `song` is null. Stores the count to `[00A8h]` and, to
    /// `[00AAh]`, `song` for a count of `FFFFh` and null for any other
    /// (`0x125C`–`0x1276`), and returns when `[00A6h]` is zero. Otherwise compares
    /// the song's first three bytes with those at `DS:02AAh` (`PLX`, `0x18766`).
    /// For a song that begins so, calls `0x11CC5` with four zero words if `[00A2h]`
    /// is nonzero, and takes `song` itself. For any other, first calls `0xA19` for
    /// the song's `+10h` and sets its words `+34h` and `+36h` to `FFFFh` if both
    /// are zero (`0x12C8`–`0x12F6`), then calls `0x11CC5` with the song's `+14h`
    /// and `+38h` if `[00A4h]` is nonzero, or else with four zero words if
    /// `[00A2h]` is nonzero, and takes the far pointer at the song's `+10h`. Last
    /// passes what it took to `0x11B85` and the count to `0x11B9E`
    /// (`0x133B`–`0x1349`). What it returns is not read.
    fn song_start(&mut self, song: Far, count: u16);

    /// `187Ah:0870h()` (`0x19010`–`0x19072`). Calls the near routine at `CS:[4]`
    /// with `CX` zero and, for a nonzero answer, returns what the one at `CS:[0]`
    /// leaves in `DX:AX` (`0x19013`–`0x1901C`, `0x1906D`). Otherwise takes the word
    /// at `000Eh` of the segment named by the last nonzero word of
    /// `CS:[10h]`–`CS:[2Eh]`, or zero if all are zero (`0x1901E`–`0x19030`), and
    /// asks DOS for a block of `FFFFh` paragraphs (INT `21h`, AH = `48h`). An
    /// answer other than 8 returns what `CS:[0]` leaves for an `AX` of 4. For 8,
    /// with b the largest block DOS reports, the size is b − 2 where that does not
    /// borrow and the word taken is not above it, unsigned, and else the word taken
    /// (`0x19044`–`0x1904D`). Returns zero for a size of zero and else the size
    /// less 1, times `10h`, plus 6, as `DX:AX` (`0x1904F`–`0x19064`).
    fn heap_available(&mut self) -> (u16, u16);

    /// `0000h:02B1h` (`0x02B1`–`0x02CD`), with its operands in registers: shifts
    /// `DX:AX` right by `CL`, the sign kept. For a `CL` below `10h`, `AX` becomes
    /// `AX` shifted right, without sign, or'd with `DX` shifted left by `10h` less
    /// `CL`, and `DX` is shifted right with its sign (`0x02B6`–`0x02C5`); for a
    /// larger `CL`, `AX` becomes the old `DX` shifted right with its sign by `CL`
    /// less `10h`, and `DX` its sign (`0x02C6`–`0x02CD`). Answers `AX`; the one
    /// call, at `0x5D0A`, has `CL` at `0Ah` and reads `AX` alone.
    fn shift_right_signed(&mut self, low: u16, high: u16, count: u16) -> u16;

    /// `00B2h:082Dh(duration)` (`0x134D`–`0x139D`). With `[00A6h]` and `[009Eh]`
    /// both nonzero: passes a duration that is not negative to `0x11B94`
    /// (`0x1365`–`0x136C`); for a negative one passes its negation, then calls
    /// `0x11BAD` and `0x11B99` again and again for as long as the first answers
    /// nonzero and the second after it above zero, signed, and calls
    /// [`Api::song_stop`]'s routine (`0x136E`–`0x138D`). In every case clears
    /// `[00AAh]` and `[00ACh]` (`0x1390`–`0x1396`). What it returns is not read.
    fn song_fade(&mut self, duration: u16);

    /// `0795h:0C0Ch()` (`0x855C`–`0x85D8`). Works on the far pointer at `[00B6h]`.
    /// Makes `20h` passes (`0x857A`–`0x85BE`): each clears `[2E4Eh]`, calls
    /// `0xA4C1` with the pointer and with the pointer plus an offset that starts at
    /// `276h` and falls by `0Ah` a pass, each time with a count that starts at
    /// `0Ah` and grows by `0Ah`, and then calls `0x136F9` until `[2E4Eh]` is 2 or
    /// more, unsigned. Last has `0x18724` fill `A000h` bytes at `[00B6h]` with zero
    /// (`0x85C0`–`0x85D2`). Returns that call's `AX`, which is not read.
    fn exit_wipe(&mut self);

    /// `0795h:0212h(effect)` (`0x7B62`–`0x7CEE`). Stores `140h` and `80h` to the
    /// words `+4` and `+6` of the descriptor at `[2E7Ch]` and works with a far
    /// pointer Q to them (`0x7B68`–`0x7B8D`). An `effect` of zero counts as 7.
    /// Clears `30h` bytes of its frame and writes sixteen triples there, the `i`th
    /// with `4i` in its first byte if bit 0 of the effect is set, in its second for
    /// bit 1 and in its third for bit 2 (`0x7B94`–`0x7BE5`), and passes them to
    /// `0x14AB` with `C0h` and `10h`. Calls `0xA32F` with `DS:2B40h`, `C0h` and Q
    /// twice, `0xA38E` with Q twice and 4 and 4, and `0x13ACC` with a null
    /// descriptor (`0x7BF9`–`0x7C45`). Then makes passes while a counter that
    /// starts at `9Bh` and falls by 5 is not negative (`0x7C4F`–`0x7CBE`): each
    /// clears `[2E4Eh]`, has `0x87B` scale the triples into a second buffer by a
    /// factor that starts at `FCh` and falls by 4, calls `0x139CA`, passes the
    /// second buffer to `0x14AB`, calls `0x7AD3` with Q, the counter and three more
    /// words that start at `3Eh`, `0Ah` and 4 and change by −2, `0Ah` and 4, and
    /// then 5 and 2, and calls `0x136F9` until `[2E4Eh]` is 3 or more, unsigned.
    /// Last sets the descriptor at `[2E7Ch]` to `140h` by `C8h` with its data at
    /// its own `+8` and selects it (`0x7CC0`–`0x7CE8`). Returns that call's `AX`,
    /// which is not read.
    fn exit_transition(&mut self, effect: u16);

    /// `00B2h:087Eh()` (`0x139E`–`0x13BF`). Calls `0x11BA3`, calls `0x11CC5` with
    /// four zero words and clears `[00ACh]` and `[00AAh]`. What it returns is not
    /// read.
    fn song_stop(&mut self);

    /// `0795h:000Bh()` (`0x795B`–`0x7A3C`). Calls `0x1676A`. With bit 0 of
    /// `[01A8h]` clear, has `0x167EE` take the data of the descriptor at `[2E7Ch]`
    /// to `A000h:0000h` and returns (`0x7A23`–`0x7A3C`). With it set, calls
    /// `0x10E4A` and asks `0x16641` about the words `[0280h]` and `[0282h]` and the
    /// first two words of the record at `[01BEh]` (`0x796B`–`0x798D`). For an
    /// answer of zero it calls `0x167EE` alike. For any other, with B the far
    /// pointer at `[024Ah]` + `024Ch`, it calls `0x1068A` with B and the
    /// descriptor's data, `0x106C9` with the record at `[01BEh]` and that data,
    /// `0x167EE`, and `0x106C9` with B and that data (`0x798F`–`0x7A01`). Then
    /// calls `0x10E5A`. What it returns is not read. The callees are not described
    /// here.
    fn present_tiles(&mut self);

    /// `1458h:1FA4h()` (`0x16524`–`0x16534`). Clears the `07D0h` words at
    /// `CS:0000h` and returns zero.
    fn tiles_clear(&mut self);

    /// `044Eh:0008h()` (`0x44E8`–`0x4529`). Passes `0x104D0` each of the `11h`
    /// records of `12h` bytes from `1980h:0000h` (`0x44ED`–`0x4513`), sets
    /// `[02BCh]` and `[02BEh]` to `FFFFh` and clears `[02C0h]`. Returns zero.
    fn panel_register(&mut self);

    /// `0316h:0D28h(walker)` (`0x3E88`–`0x3EB7`). Calls `0x3EEB`, then
    /// [`Api::walker_snap`]'s routine (`0x3BB4`) with the walker, its word `+28h`
    /// and its word `+2Ch` divided, signed, by its byte `+15h` plus 1. Returns that
    /// call's answer, which is not read.
    fn walker_restore(&mut self, walker: Far);

    /// `04B4h:0643h(flag)` (`0x5183`–`0x519F`). Calls `0x4B45`, stores the flag to
    /// `[2EDAh]`, clears `[2EF4h]` and `[2EE6h]` and calls `0x4B8F`, which passes
    /// `0x11E3` 1 for a nonzero `[2EDAh]` and 2 otherwise. What it returns is not
    /// read.
    fn dialogue_setup(&mut self, enabled: u16);

    /// `0A78h:00ACh(room)` (`0xA82C`–`0xA899`), a routine of the game's own in the
    /// segment of rooms 26 and 27, which the routines the rooms share call far with
    /// 26 or 27 (`0x5FAE`). With bit 0 of byte `+2` of the record at `[33A0h]`
    /// clear, stores 3 to `[3388h]`, 0 to `[338Ah]` and `FFFFh` to `[338Ch]`
    /// (`0xA881`); with it set and a null far pointer for the room in the table at
    /// `DS:250Ch`, 1 to `[3388h]` and `DS:2694h` to `[3394h]` (`0xA86F`); both set
    /// bit 0 of `[3392h]` (`0xA893`). Otherwise counts `[2F9Eh]` up, stores
    /// `[2F9Ch]` to the word that count picks after `[2F9Eh]`, the room to
    /// `[2F9Ah]`, `63h` to `[2F98h]` and 5 to `[3388h]`.
    fn room26_go(&mut self, room: u16);

    /// `0AE1h:0212h()` (`0xB022`–`0xB061`), a routine of the game's own in room
    /// 28's segment, which the routines the rooms share call far (`0x623D`). With
    /// `[2F9Ch]` at `1Ch`, calls `05C7h:036Ah` (`0x5FDA`). Otherwise, for a
    /// `[2F9Ch]` below `14h`, signed, and a nonzero byte `[225Ah]`, does nothing,
    /// and else counts `[2F9Eh]` up, stores `[2F9Ch]` to the word that count picks
    /// after `[2F9Eh]`, `1Ch` to `[2F9Ah]`, `63h` to `[2F98h]` and 5 to `[3388h]`
    /// (`0xB03E`).
    fn room28_go(&mut self);

    /// The call at `0x646B` (`05C7h:07FBh`), `lcall [bp-4]`: a call of the far
    /// pointer the logic has read from `+18h` of a record, with the one word
    /// `code`, which that call site has at zero (`0x6469`). What the routine leaves
    /// in `AX` is not read (`0x646E`–`0x6470`).
    fn object_call(&mut self, routine: Far, code: u16);

    /// `0865h:03E5h()` (`0x8A35`–`0x911C`), a loop of its own. Before it
    /// (`0x8A3B`–`0x8C99`): calls `0x10DC2`, has `0x7A3D` fill a buffer of its
    /// frame, passes `0x104D0` the record at `19D3h:0000h`, calls `0x4AB4` with
    /// `DS:20F2h` and 0, `0x47BC`, `0x452A` and `0x795B`, and takes three settings:
    /// `[205Ch]` from `[2200h]`, `[2066h]` 2, 1 or 0 as `[21F8h]` is below, at or
    /// above `[20CAh]`, signed, and `[2070h]` 2, 1 or 0 as byte `[225Ch]` is below,
    /// at or above `12h`. Then sets the descriptor at `[2E7Ch]` to `140h` by `C8h`
    /// with its data at its own `+8`, selects it and stores the data's address to
    /// `+0Ch` of the record at `[2B3Ch]`, passes `0x104D0` one record of its frame
    /// for each far pointer of the table at `DS:209Eh` up to the first null, calls
    /// `0x865D`, copies bytes at random offsets from the descriptor's data to
    /// `[00B6h]` until `[2E4Eh]` is `64h` or more and then all `A000h` of them
    /// (`0x18742`), and calls `0x10D70` and `0x10C5D`. Each pass of the loop
    /// (`0x8C9E`–`0x90A8`) calls `0x136F9` and `0x10470` and takes word `+10h` of
    /// the record at `[2B08h]`, or zero for a null `[2B08h]`, as the entry. For an
    /// entry that is not zero it branches on the event at `[2AF6h]`
    /// (`0x8E5E`–`0x8F7D`). An event of `FFFFh` with the code `100h` at `[2AFAh]`
    /// leaves. An event of 5, 6 or 7 acts on the entry: 1 flips bit 0 of `[00A6h]`
    /// and, for the song at `[00AAh]`, calls `0x11BA3` and `0x11CC5` or
    /// [`Api::song_start`]'s routine (`0x8E96`–`0x8EF5`); 5 asks `0x8713` with
    /// `DS:201Eh` and on a nonzero answer calls `0xABCC` and leaves; 6 asks it with
    /// `DS:202Ah` and on a nonzero answer calls `0xACD5` and leaves; 7 asks it with
    /// `DS:2036h` and on a nonzero answer sets the room word `[2F9Ah]` to `FFFDh`
    /// and leaves, after `0xABCC` if `0x8713` answers nonzero for `DS:2042h` too
    /// (`0x8F38`–`0x8F6E`); an entry above 7 leaves. Entries 1 to 4 then step word
    /// `+4` of their far pointer in the table at `DS:209Eh`, back to zero where the
    /// list at its `+6` has a null there (`0x9007`–`0x9028`). Each pass ends with
    /// `0x795B` and `0x16524`. On leaving (`0x90AB`–`0x9111`) stores `[205Ch]` to
    /// `[2200h]`, the four words at `[20C2h]` + 8 × `[2066h]` to
    /// `[21F8h]`–`[21FEh]` and the byte at `[20DAh]` + `[2070h]` to byte `[225Ch]`,
    /// calls `0x10470`, `0x104F3` with 9, `0x7A88` with the buffer, `0x16544` and
    /// [`Api::panel_register`]'s routine, and returns 1, which is not read. What
    /// the loop draws is not described here.
    ///
    /// Answers whether the options have closed when the call is back. An
    /// engine that plays picture by picture leaves them up and answers
    /// `false`: the caller then does nothing more, and what follows the call
    /// is called for when they close.
    fn options(&mut self) -> bool;

    /// `04B4h:10A2h(line)` (`0x5BE2`–`0x5C78`). Has `0xA535` expand the line into
    /// the buffer at `[33CCh]`, with the table at `DS:2204h` and at most `[2244h]`
    /// bytes, and stores a zero byte after what it wrote (`0x5BE5`–`0x5C0B`). Sets
    /// the far pointer at `[2EA8h]` to `19A4h:0009h`. For a nonzero `[2EDAh]`, sets
    /// `[2EE6h]` to 2, `[2EEAh]` to `[224Ch]`, `[2EE8h]` to `[224Eh]` less the high
    /// byte of `[2258h]` times `3Ch`, and `[2EF0h]` to 0 (`0x5C22`–`0x5C41`);
    /// otherwise `[2EE6h]` to 3, `[2EEAh]` to `[2AFCh]`, `[2EE8h]` to `[2AFEh]`, or
    /// to `40h` where that is `80h` or more, signed, and `[2EF0h]` to 2
    /// (`0x5C49`–`0x5C69`). Clears `[2EF2h]`. Returns the length it wrote, which is
    /// not read.
    fn queue_line(&mut self, line: Far);

    /// `03F1h:04A4h(id)` (`0x43B4`–`0x445B`). Follows `[33FDh]` to the room's
    /// record. Looks first through its word `+0Eh` records of `30h` bytes at `+14h`
    /// (`0x43C6`–`0x43FE`), then, for each of its word `+0Ch` entries of `14h`
    /// bytes at `+18h`, along the list from the entry's far pointer at `+10h`,
    /// linked through `+20h` (`0x4400`–`0x4453`). Returns a far pointer to the
    /// first record whose byte `+13h` is the id, or null.
    fn record_find(&mut self, id: u16) -> Far;

    /// `04B4h:0660h()` (`0x51A0`–`0x53F1`). Branches on `[2EF4h]` (the table at
    /// `0x5438`). For 2 to 7: clears `[2EF2h]` if the event at `[2AF6h]` is
    /// `FFFFh`, 5, 6 or 7, clears `[2AF6h]` and returns 1 (`0x51BE`–`0x51DE`). For
    /// 0 and 1 (`0x5206`–`0x5286`): with `[2AF6h]` zero, copies the far pointer at
    /// `[2B08h]` to `[2ECEh]`; if it is not null, bit 15 of its record's word
    /// `+10h` is set and the record's far pointer at `+16h` is not null, a word
    /// `+10h` other than `[2ED2h]` is stored there and the far pointer passed to
    /// `0x4C0E`; if not, a nonzero `[2ED2h]` is cleared together with `[2EF2h]`.
    /// Returns 0 for 0 and `FFFFh` for 1. For 8 (`0x5289`–`0x53EC`): for a record
    /// at `[2B08h]` whose word `+10h` is `200h`, takes the word of the table at
    /// `[02CEh]` indexed by `[2B06h]` divided by `[02CCh]`, and zero otherwise, and
    /// where that differs from `[02C4h]` stores it there and sets bit 2 of
    /// `[2EECh]`. An event of 5, 6 or 7 copies `[02C4h]` to `[2EE2h]` and, where
    /// that is zero, returns 2 with the event left standing. An event of `FFFFh`
    /// branches on the code at `[2AFAh]`: `20h` and `101h` copy `[02C4h]` to
    /// `[2EE2h]`; `105h` raises `[02C4h]` by 1, and sets it to 1 where that is
    /// above `[2EE0h]`, signed, and `106h` lowers it by 1, and sets it to `[2EE0h]`
    /// where that is not above zero (`0x531C`–`0x5343`), and for these two
    /// `0x102C0` is called with a place computed from `[02C2h]`–`[02CEh]` and bit 2
    /// of `[2EECh]` set (`0x5355`–`0x53BB`). Then clears `[2AF6h]`, and for a
    /// nonzero `[2EE2h]` stores the nonzero word found through the tables at
    /// `[2EB4h]` and `[2EB8h]` to `[2202h]` (`0x53C0`–`0x53E8`). Returns 2.
    fn dialogue_input(&mut self) -> u16;

    /// `044Eh:02F0h()` (`0x47D0`–`0x48D2`). Answers `FFFFh`, and stores nothing,
    /// unless the event at `[2AF6h]` is 5, 6 or 7 and the code at `[2AFAh]` lies in
    /// `100h`–`124h`, signed (`0x47DA`–`0x47FB`). A code below `114h` is the
    /// answer. A code c from `11Eh` answers the byte of the list at `33D2h` at
    /// index c − `11Eh` + byte `[33D1h]` where that index is below byte `[33D0h]`,
    /// signed, and `FFFFh` otherwise (`0x480F`–`0x4832`). The codes between answer
    /// `FFFFh`; of them, `115h` with a nonzero byte `[33D1h]` lowers that byte, by
    /// 1 for event 5 and else by itself or 6, whichever is less
    /// (`0x4846`–`0x4871`), and `116h` with `[33D1h]` + 7 below `[33D0h]` raises
    /// it, by 1 for event 5 and else by `[33D0h]` − `[33D1h]` − 7 or 6, whichever
    /// is less (`0x4873`–`0x48B0`); both set bits 0–6 of `[02BCh]`. Every answer
    /// but the first kind clears `[2AF6h]` and `[2AFAh]` (`0x48B9`–`0x48CA`).
    fn panel_input(&mut self) -> u16;

    /// `11DBh:166Dh(period)` (`0x1341D`–`0x134B2`). Calls `0x136F9` and, with
    /// interrupts off, does nothing more for a period below `64h`, unsigned.
    /// Otherwise stores it to `CS:0098h` and compares it with `CS:009Ah`
    /// (`0x13437`–`0x13443`). A smaller one becomes `CS:009Ah`. A larger one counts
    /// only if the old `CS:0098h` was `CS:009Ah`: then the least of the period and
    /// of `CS:00D4h`, `CS:00EEh` and `CS:0192h`, each only if its bit of `CS:0088h`
    /// is set (bit 2, bit 8, bit 11), becomes `CS:009Ah` unless it is `CS:009Ah`
    /// already (`0x13445`–`0x1348B`). Where `CS:009Ah` was stored and bits 0, 1 and
    /// 6 of `CS:0088h` are clear, programs timer 0 with it (`34h` to port `43h`,
    /// the two bytes to port `40h`) and stores it to `CS:0094h` and `CS:0096h`
    /// (`0x13495`–`0x134AB`). Returns the old `CS:0098h`, which is not read.
    fn timer_period(&mut self, period: u16);

    /// `1977h:003Ch(out, format, …)` (`0x197AC`–`0x197D3`). Stores a zero byte at
    /// `out` and has `0x19224` format into it, with the format and the address of
    /// the words that follow it on the stack. The call at `0x7587` passes one far
    /// pointer after the format and the one at `0x75B6` two; `second` is that
    /// second pointer. What it returns is not read.
    fn format_status(&mut self, out: Far, format: Far, first: Far, second: Option<Far>);

    /// `044Eh:05D4h(text, centered)` (`0x4AB4`–`0x4B44`). Has `0x18554` copy at
    /// most `FFh` bytes of the text to `1980h:0132h` and `0x1870A` answer the
    /// length of what is there. For a length that is not zero, has `0x17BCD` answer
    /// its width and, while that is above `140h`, signed, takes the width `0x17C22`
    /// answers for the last byte off it and drops that byte (`0x4AE4`–`0x4B10`),
    /// ends the text there and stores to `[02BAh]` half of `140h` less the width,
    /// for a nonzero second argument, and zero for a zero one; for a length of zero
    /// it stores zero (`0x4B12`–`0x4B2F`). Sets bit 8 of `[02BCh]`. Returns
    /// `1980h:0132h`, which is not read.
    fn panel_status(&mut self, text: Far, mode: u16);

    /// `04B4h:090Ah(elapsed)` (`0x544A`–`0x5660`). Takes the elapsed count off
    /// `[2EF2h]`. While the rest is above zero, signed, only state 8 acts: with a
    /// nonzero `[2EE2h]` and a zero answer of `0x50DC` it ends as below. Otherwise
    /// branches on the state at `[2EF4h]` (the table at `0x566F`): 0 clears
    /// `[2EF2h]`; 1 calls `0x4BA3` and clears `[2EF4h]` and `[2EF2h]` and calls
    /// `0x4B8F`; 2 to 4 do the same unless, with `[2EE6h]` zero, `0x4C90` answers
    /// nonzero (`0x547A`–`0x549D`); 5 to 7 call `0x4BA3` and, with `[2EE6h]` zero
    /// and `0x4C90` and `0x4D77` both answering zero, end; 8 sets `[2EF2h]` to
    /// `7FFFh` and, with a nonzero `[2EE2h]` and a zero answer of `0x50DC`, ends.
    /// To end is to call `0x4B8F`, clear `[2EF4h]`, `[2EE6h]`, the far pointers at
    /// `[2EACh]` and `[2EB0h]` and `[2EF2h]`, and, if the far pointer at `[2EA0h]`
    /// is not null, call it with the one word 5 (`0x559A`). Then, for a nonzero
    /// `[2EE6h]` (`0x55A8`–`0x5638`): it becomes the state and is cleared,
    /// `[2EEAh]` goes to `[2EDEh]`, `[2EE8h]` to `[2EDCh]` and the far pointer at
    /// `[33CCh]` to `[2EA4h]`; states 2 to 4 call `0x47BC`, clear `[2ED2h]` and
    /// pass 4 to `0x11E3`, and they and state 1 clear `[2EF4h]` and `[2EF2h]` and
    /// call `0x4B8F` if `0x4C90` answers zero; states 5 to 7 call `0x47BC`, clear
    /// `[2ED2h]` and the far pointer at `[2EB0h]` and call `0x4D77`; any other
    /// clears `[2EF2h]`, `[2EF4h]` and `[2ED2h]` and calls `0x4B8F`. Returns 0 for
    /// a state of 0, `FFFFh` for 1, 2 for 8 and 1 for any other
    /// (`0x563B`–`0x565C`).
    fn dialogue_tick(&mut self, elapsed: u16) -> u16;

    /// `02DBh:02B4h(elapsed)` (`0x3064`–`0x313A`). Returns at once for a count of
    /// zero. Otherwise follows `[33FDh]` to the room's record and, for each of its
    /// word `+0Ch` entries of `14h` bytes at `+18h`, goes through the entry's word
    /// `+2` records of `20h` bytes at its `+0Ch` and then along the list from its
    /// far pointer at `+10h`, linked through `+20h`. In each record with bit 0 of
    /// byte `+2` set and a nonzero byte `+12h`, takes the count off word `+16h`
    /// and, where the rest is not above zero, signed, calls `0x2ECF` with the
    /// record. What it returns is not read.
    fn advance_objects(&mut self, elapsed: u16);

    /// `0316h:0778h(elapsed)` (`0x38D8`–`0x3B88`). Returns at once for a count of
    /// zero. Otherwise follows `[33FDh]` to the room's record and, for each of its
    /// word `+0Ch` entries of `14h` bytes at `+18h`, goes along the list from the
    /// entry's far pointer at `+10h`, linked through `+20h`. Each record W's far
    /// pointer at `+24h`, M, goes to `[2E88h]`; W counts if bit 0 of its byte `+2`
    /// is set and M is not null, and `[2E80h]` and `[2E84h]` then take M's far
    /// pointers at `+4` and `+8`. For a word `+10h` of M of 1 (`0x3978`–`0x39D9`):
    /// invalidates W (`0x2DBB`), clears its byte `+12h` and word `+16h`, sets byte
    /// `+9` to byte `+15h` and word `+0Ah` to word `+0Ch` plus that byte, clears
    /// M's word `+10h` and, for a word `+2Eh` of W that is not negative, passes it
    /// plus 3 to `0x3320`, and else invalidates W again. For 2: calls `0x24B5` with
    /// W and the count. On `FFFFh`, if W's words `+4`, `+6` or `+0Eh` have changed,
    /// it invalidates W, invalidates it again with the three as they were before
    /// the call, and puts the new ones back, word `+10h` set as `+0Eh` both times
    /// (`0x3A17`–`0x3A8A`). On 1 (`0x3A8D`–`0x3B55`): invalidates W, stores to M's
    /// word `+14h` the word `+0` or `+2` — `+0` for a negative word `+18h` of M —
    /// of the record of `10h` bytes that M's word `+12h` picks at `[2E84h]`, and
    /// from the record of `10h` bytes that this picks at `[2E80h]` W's word `+28h`
    /// (its `+8`), `+4` (`+0`), `+6` (`+2`) and `+0Eh` and `+10h` (`+4`),
    /// invalidates W again and asks `0x348C`: 0 sets M's word `+10h` to 1, and 2 to
    /// 6 go to `0x3320`. What it returns is not read.
    fn advance_walkers(&mut self, elapsed: u16);

    /// `044Eh:02DCh()` (`0x47BC`–`0x47C8`). Sets `[02BCh]` to `FFFFh` and `[02C0h]`
    /// to 1.
    fn panel_suspend(&mut self);
    // --- what slots 31 to 33, the saved game and the program's main routine call ---

    /// `00B2h:0908h(format, …)` (`0x1428`–`0x14AA`), the program's end. Makes
    /// eleven far calls (`0x1433`–`0x146B`) and, for a `[00B0h]` that is not
    /// negative, calls `0x0AFB`, which has an INT `10h` at `0x0B04`, and
    /// `0x183AE` (`0x1477`, `0x1480`). A format that is not null goes with the
    /// address of the words behind it to `0x1D0B`, and `[00AEh]` becomes `FFFFh`
    /// (`0x1486`–`0x1499`). Then `[00AEh]` goes to `0x19075`, which ends the
    /// program through DOS (`0x0118`, INT `21h` with AH = `4Ch` at `0x0129`). The
    /// routine does not come back, and the answer here stands for the `AX` a
    /// caller would go on with. The saved game's routines hand it a text alone
    /// (`0xAA3D`, `0xAD96`) or a text and a path (`0xAB92`, `0xABBA`), the main
    /// routine a null format (`0x06E6`). The callees are not described here.
    fn terminate(&mut self, message: Far, argument: Option<Far>) -> u16;

    /// `085Dh:0028h(index)` (`0x85F8`–`0x8631`). Returns a null pointer where
    /// `[009Eh]` is 0. Else calls [`Api::song_setup`]'s routine first where the
    /// far pointer at `[2F48h]` is null (`0x860C`), and returns what `0x21EB`
    /// answers in `DX:AX` for that pointer, the index and four zero words
    /// (`0x860F`–`0x8627`).
    fn song_lookup(&mut self, index: u16) -> Far;

    /// `1458h:1FC4h()` (`0x16544`–`0x16555`). Fills the 2,000 words at offset 0
    /// of its own code segment with `0101h` (`0x16545`–`0x16552`).
    fn tiles_set(&mut self);

    /// `1458h:20C1h(x, y, width, height)` (`0x16641`–`0x16671`). Has `0x16556`
    /// convert the rectangle and returns 0 where that routine sets the carry
    /// (`0x1659B`). Else scans the rows it names, 80 bytes apart, for a byte that
    /// is not 0 (`0x1665C`–`0x1666B`), and returns how many rows were left when
    /// it found one, that row among them, and 0 where there is none (`0x1666D`).
    fn tiles_test(&mut self, x: u16, y: u16, width: u16, height: u16) -> u16;

    /// `187Ah:0840h(block)` (`0x18FE0`–`0x19007`). Calls the routine at `CS:[4]`
    /// with the pointer in `DS:SI`. Where that answers 0, calls `0x188B0` and
    /// returns 0; else hands the answer in `BX` to the routine at `CS:[0]` and
    /// returns what that leaves in `BX` (`0x18FFE`–`0x19005`). What it returns
    /// is not read.
    fn heap_release(&mut self, block: Far);

    /// `00B2h:0D70h(name, buffer, limit)` (`0x1890`–`0x1900`). A name that begins
    /// with an asterisk is copied to the buffer without it (`0x189B`–`0x18A4`).
    /// Any other is copied behind the string that the first far pointer of the
    /// table at `[0061h]` names, and the limit is less by the length of what
    /// was copied of that string (`0x18A6`–`0x18DD`). Each copy is `0x18554`'s, which copies no more than
    /// the limit, and a zero byte is stored at the limit behind it (`0x18C5`,
    /// `0x18FA`). What it returns is not read.
    fn make_path(&mut self, name: Far, buffer: Far, limit: u16);

    /// `00B2h:0B6Dh(descriptor)` (`0x168D`–`0x1829`). The descriptor begins with
    /// the file's path. Has `0x18265` answer the file's length (`0x1699`),
    /// opens the file and stores the length at `+51h`:`+53h`
    /// (`0x16CE`–`0x16FC`). Of a file above eight bytes
    /// it reads the first eight and compares four of them with the "RIB" and its
    /// zero byte at `DS:02AEh` (`0x170E`–`0x174A`). Where they match, the length
    /// to read loses 8 and `+51h`:`+53h` becomes the second double word read
    /// (`0x174C`–`0x1764`); where they do not, `0x1E05` seeks back to the start
    /// (`0x176A`–`0x1775`). With a null far pointer at `+59h`, the address of
    /// `+55h` and the length at `+51h` go to `0x182A` (`0x1788`–`0x179C`); with
    /// any other, a length above the one at `+55h`:`+57h`, the high words taken
    /// signed, ends the program (`0x17A4`–`0x17C5`). Then `0x08C3` reads the
    /// length to read to the far pointer at `+59h` (`0x17CB`–`0x17DD`), the file
    /// is closed (`0x17FB`) and, where the four bytes matched, `0x16A00` gets the
    /// pointer, the length read and the length at `+51h` (`0x1808`–`0x181E`). A
    /// file that does not open or read ends the program through
    /// [`Api::terminate`]'s routine. The callees are not described here. What it
    /// returns is not read.
    fn load_file(&mut self, descriptor: Far);

    /// `184Ah:026Ah(text)` (`0x1870A`–`0x18722`). Returns how many bytes come
    /// before the first zero byte (`0x18718`–`0x1871F`).
    fn string_length(&mut self, text: Far) -> u16;

    /// `1842h:0010h(low, high)` (`0x18430`–`0x1844D`). Stores the two words as
    /// the double word at `CS:000Ch`, the state [`Api::random`]'s routine
    /// advances (`0x18442`–`0x18447`). Returns the state it replaces in `DX:AX`,
    /// which no caller in the logic reads.
    fn random_seed(&mut self, low: u16, high: u16);

    /// `0A89h:044Ch()` (`0xACDC`–`0xAE1C`), a routine of the game's own: slot 31
    /// of the table at `DS:250Ch`, which the saved game's reader calls with a
    /// `push cs` and a near call (`0xAA46`–`0xAA47`). Hands 1 to
    /// [`Api::graphics_free`]'s routine (`0xACE2`). By `[26FEh]`: for 1, stores the word at `DS:343Eh` to
    /// `[2266h]` and 0 to `[2F9Ah]` and `[2F98h]` (`0xAD00`–`0xAD10`); for 2,
    /// copies 8 bytes from `DS:384Ah` to `DS:2F9Eh`, `30h` from `DS:3852h` to
    /// `DS:2248h`, `30h` from `DS:3882h` to `DS:2278h` and `0Ah` from `DS:38B2h`
    /// to `DS:21F8h`, stores the word that the count at `[2F9Eh]` picks behind
    /// it to `[2F9Ah]`, counts `[2F9Eh]` down and stores `FFFFh` to `[2F98h]`
    /// (`0xAD19`–`0xAD8A`); for any other, hands the text at `DS:269Ch` to
    /// [`Api::terminate`]'s routine (`0xAD96`). Then copies `16h` bytes from
    /// `DS:342Ah` to `DS:21E2h`, `20h` from `DS:344Ah` to `DS:33ACh`, `3E0h`
    /// from `DS:346Ah` to `DS:2FA6h` and `1Bh` from `DS:38BCh` to `DS:33D0h`
    /// (`0xADAA`–`0xADF3`). Last, where the byte `[33BDh]` is not 0, copies the
    /// far pointer it picks in the table at `DS:2204h` to `[2208h]`
    /// (`0xADFB`–`0xAE17`).
    fn restore_slot(&mut self);

    /// `180Fh:003Ah(path, attributes)` (`0x1812A`–`0x18160`). Creates the file
    /// through DOS (INT `21h` with AH = `3Ch` at `0x1813A`) with the low byte of
    /// the attributes, notes the handle's low byte in the first free one of the
    /// 20 bytes at `CS:0108h` and returns the handle (`0x18145`–`0x1815B`); with
    /// none free it returns its code segment with a low byte of 0. Where DOS
    /// sets the carry it returns what the routine at `CS:[0125h]` answers, which
    /// in the image is `0x18217` and begins by negating the error.
    fn file_create(&mut self, path: Far, attributes: u16) -> u16;

    /// `180Fh:00BEh(handle, source, count)` (`0x181AE`–`0x181D0`). Returns 0
    /// for a count of 0. Else writes through DOS (INT `21h` with AH = `40h` at
    /// `0x181C3`) and returns how many bytes DOS says it wrote, or, where DOS
    /// sets the carry, what the routine at `CS:[0125h]` answers.
    fn file_write(&mut self, handle: u16, source: Far, count: u16) -> u16;

    /// `180Fh:0071h(handle)` (`0x18161`–`0x1818E`). Clears the first of the 20
    /// bytes at `CS:0108h` that equals the handle's low byte, where there is
    /// one (`0x1816B`–`0x18179`), and closes the file through DOS (INT `21h`
    /// with AH = `3Eh` at `0x18181`). What it returns is not read.
    fn file_close(&mut self, handle: u16);

    /// `00B2h:000Ah()` (`0x0B2A`–`0x11B6`), the engine's start. It tests the DOS
    /// version (`0x0B2F`–`0x0B44`), stores what `0x13AB6` answers in `[00B0h]`
    /// (`0x0BA3`–`0x0BA8`), has `0x13633` take the timer interrupt (`0x0C92`),
    /// calls four routines of segment `1188h` (`0x0CAD`, `0x0D51`, `0x0DCE`,
    /// `0x0E21`) and ends with four calls, a 1 in `[2B26h]` and a call of
    /// `0x1081F` with `DS:00BAh` (`0x118E`–`0x11AC`). The rest of the body and
    /// the callees are not described here. What it returns is not read.
    fn engine_start(&mut self);

    /// `0445h:000Ch()` (`0x445C`–`0x44E7`). Loads `RESOURCE\PANELS.DAT`, the name
    /// at `DS:1301h`, through a descriptor in its frame whose words at `+55h` to
    /// `+5Bh` it zeroes (`0x4460`–`0x448C`), and has [`Api::relocate_table`]'s
    /// routine convert the table the file begins with (`0x449A`). Stores the far
    /// pointer to the file at `[33EBh]` and the address `0Ch` on from it at
    /// `[3425h]` (`0x44A8`–`0x44B5`), waits for the vertical retrace through
    /// `0x139CA` (`0x44B9`), and hands the far pointers at `+4` and at `+8` of
    /// the file to [`Api::palette_block`]'s routine (`0x44CA`, `0x44DE`). What
    /// it returns is not read.
    fn load_panel_data(&mut self);

    /// `1188h:0210h(data)` (`0x11A90`–`0x11A92`). In the image the routine is two
    /// `nop` and a jump to `0x11990`, which returns 0 in `DX:AX`. It is one of a
    /// row of such slots, each five bytes, over which `0x11954`–`0x11959` writes
    /// far jumps. The main routine hands it the far pointer at `+74h` of the
    /// panel's file (`0x0598`–`0x05A0`) and does not read what it returns.
    fn sound_entry(&mut self, data: Far);

    /// `184Ah:0108h(first, second)` (`0x185A8`–`0x185E4`). Compares the two
    /// strings byte by byte up to the end of the shorter, its zero byte
    /// included. Returns 0 where they are equal, 1 where the first has the
    /// higher byte at the first difference, unsigned, and `FFFFh` where the
    /// second has (`0x185CF`–`0x185DE`).
    fn string_compare(&mut self, first: Far, second: Far) -> u16;

    /// `180Fh:0005h(path, mode)` (`0x180F5`–`0x18129`). Opens the file through
    /// DOS (INT `21h` with AH = `3Dh` at `0x18103`) with the low byte of the
    /// mode, notes the handle's low byte in the first free one of the 20 bytes at
    /// `CS:0108h` and returns the handle (`0x1810E`–`0x18124`); with none free
    /// it returns its code segment with a low byte of 0. Where DOS sets the carry
    /// it returns what the routine at `CS:[0125h]` answers, which in the image is
    /// `0x18217` and begins by negating the error.
    fn file_open(&mut self, path: Far, mode: u16) -> u16;

    /// `180Fh:009Fh(handle, destination, count)` (`0x1818F`–`0x181AD`). Reads
    /// through DOS (INT `21h` with AH = `3Fh` at `0x181A0`). It returns how many
    /// bytes DOS says it read, or, where DOS sets the carry, what the routine at
    /// `CS:[0125h]` answers; the main routine does not read the answer.
    fn file_read(&mut self, handle: u16, destination: Far, count: u16);

    /// `0A89h:000Ah()` (`0xA89A`–`0xAA4D`), a routine of the game's own: the
    /// saved game's reader, which the main routine calls at `0x0623`. Clears
    /// the `4AEh` bytes at `DS:342Ah` and loads the file named at `DS:1244h`
    /// into them (`0xA8A8`–`0xA8E5`). By the length the load left: `16h` bytes
    /// store 1 to `[26FEh]` and are tested as a short block
    /// (`0xA91C`–`0xA950`); `4AEh` bytes store 2 and are unscrambled and tested
    /// (`0xA958`–`0xAA37`). Any other length, and a block that fails its test,
    /// hands the text at `DS:269Ch` to [`Api::terminate`]'s routine (`0xAA3D`).
    /// Last it calls [`Api::restore_slot`]'s routine (`0xAA47`).
    fn save_load(&mut self);

    /// `1383h:0174h(color)` (`0x139A4`–`0x139C9`). Multiplies the two words at
    /// `CS:03A8h` and `CS:03A6h`, the size [`Api::surface_select`]'s routine
    /// stores, and fills as many bytes as the product's low word says, from the
    /// far pointer at `CS:03A2h` on, with the color's low byte
    /// (`0x139A7`–`0x139C5`).
    fn surface_clear(&mut self, color: u16);

    /// `0865h:0AEDh(which)` (`0x913D`–`0x94EE`). Calls `0x10DC2`, `0x10E5A`
    /// and `0x10C5D` (`0x9143`–`0x914D`). The argument picks one of two far
    /// pointers, each by four times `[21F6h]`: the table at `DS:15F2h` for 0 and
    /// the one at `DS:15FAh` for any other (`0x91D0`–`0x91F2`). Its place in the
    /// frame is then stored to, 1 where `0x11BAD` answers other than 0 and else
    /// 0 (`0x9293`–`0x92A3`); that routine is a jump slot that answers 0 in the
    /// image. At its end the routine clears the surface to 0 (`0x94CC`), calls
    /// `0x139E` where that stored word is not 0 (`0x94D2`–`0x94D8`) and hands a
    /// far pointer of its frame to `0x18EC0` (`0x94E3`). The rest of the body
    /// and the callees are not described here. What it returns is not read.
    fn end_display(&mut self, which: u16);

    /// `0865h:0E9Fh()` (`0x94EF`–`0x9B55`). Calls `0x10DC2` and `0x10E5A`
    /// (`0x94F5`–`0x94FA`). At its end it selects the null surface, clears it to
    /// 0, and calls `0x7D5F`, `0x139E` and, with a far pointer of its frame,
    /// `0x843F` (`0x9B2A`–`0x9B4A`). The rest of the body and the callees are
    /// not described here. What it returns is not read.
    fn end_finish(&mut self);

    /// `00B2h:09C8h(block)` (`0x14E8`–`0x1522`). Takes the block's first byte as
    /// a first color and its second as a count, 0 standing for 256, and hands
    /// the address behind them with both to `0x14AB` (`0x14EF`–`0x151B`). What
    /// it returns is not read.
    fn palette_block(&mut self, block: Far);

    /// `187Ah:0790h(size)` (`0x18F30`–`0x18F6D`). A size of 0, and a size for
    /// which `0x18AA0` answers other than 0, goes to the routine at `CS:[0]`,
    /// the first with an `AX` of 0, and what that leaves in `DX:AX` is returned
    /// (`0x18F66`–`0x18F6D`); in the image that routine is `0x18825`, which
    /// answers a null pointer. Else fills the block with the word at `CS:[34h]`,
    /// eight times the word at `ES:[0Eh]` less 3 words of it, and returns
    /// offset 0 of the segment one above `ES` (`0x18F46`–`0x18F5F`).
    fn heap_allocate(&mut self, size: u16) -> Far;

    /// `16BCh:0E1Eh()` (`0x179DE`–`0x179E3`). Returns the far pointer to `00D4h`
    /// of its own code segment.
    fn sprite_state(&mut self) -> Far;

    /// `0085h:0147h(table)` (`0x0997`–`0x09DB`). Takes the table as double
    /// words up to the first that is 0, each an offset from the table's own
    /// address, and turns each in place into the far pointer to that address,
    /// with an offset below `10h` (`0x09AB`–`0x09C6`). Returns how many it
    /// turned (`0x09C7`–`0x09D5`).
    fn relocate_table(&mut self, table: Far) -> u16;

    /// `085Dh:0009h()` (`0x85D9`–`0x85F7`). Where `[009Eh]` is not 0, hands
    /// `RESOURCE\PMUSIC.DAT`, the name at `DS:1329h`, and two zero words to
    /// `0x1E8B` and stores what that answers in `DX:AX` at `[2F48h]`:`[2F4Ah]`
    /// (`0x85E0`–`0x85F4`).
    fn song_setup(&mut self);

    /// `0A89h:01CAh()` (`0xAA5A`–`0xABCB`), a routine of the game's own: the
    /// saved game's writer, which the main routine calls at `0x06AF`. Returns
    /// at once where `[26FCh]` is 0 (`0xAA5F`). Else stores the BIOS tick count
    /// at `0000h:046Ch` in the block at `DS:342Ah` as its seed, scrambles the
    /// block in place and writes its `4AEh` bytes to the file named at
    /// `DS:1244h`. A file that is not created, and one of which other than
    /// `4AEh` bytes were written, hand a text and the path to
    /// [`Api::terminate`]'s routine (`0xAB92`, `0xABBA`).
    fn save_write(&mut self);

    /// The call at `0x067A` (`0058h:00FAh`), `lcall [bx+250Ch]`: a call of the
    /// far pointer the main routine has read from the table of rooms, with no
    /// argument words. What the routine leaves in `AX` is not read
    /// (`0x067E`–`0x068A`). Only the main routine run as a whole makes it,
    /// against a trace: a program that is played enters the rooms itself.
    #[cfg(test)]
    fn room_call(&mut self, routine: Far);
}

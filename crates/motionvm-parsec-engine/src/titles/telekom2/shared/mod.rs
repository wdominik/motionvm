//! The routines the rooms share: segment `05C7h` of the program.
//!
//! Re-expressed from the segment's 21 routines (image `0x5C79`–`0x770A`)
//! against [`Api`] alone.
//!
//! Ten of them end in `retf` and are called far from the room segments:
//! - `05C7h:0009h` (`0x5C79`–`0x5CAE`), 28 calls: [`visit::visit_setup`].
//! - `05C7h:003Fh` (`0x5CAF`–`0x5D3A`), 28 calls:
//!   [`visit::visit_finish_entry`].
//! - `05C7h:00D5h` (`0x5D45`–`0x5D8E`), 28 calls: [`visit::visit_leave`].
//! - `05C7h:0129h` (`0x5D99`–`0x5DC6`), 28 calls: [`frame::frame_pass`].
//! - `05C7h:0157h` (`0x5DC7`–`0x5ED1`), 28 calls: [`visit::visit_enter`].
//! - `05C7h:036Ah` (`0x5FDA`–`0x6051`), 7 calls:
//!   [`response::pair_response`].
//! - `05C7h:03E2h` (`0x6052`–`0x6069`), 2 calls:
//!   [`response::fixed_response`].
//! - `05C7h:03FAh` (`0x606A`–`0x61FF`), 26 calls:
//!   [`response::default_response`].
//! - `05C7h:16EFh` (`0x735F`–`0x74A0`), 28 calls: [`dispatch::dispatch`].
//! - `05C7h:1843h` (`0x74B3`–`0x74C4`), 4 calls: [`action::cancel_action`].
//!
//! Ten end in `ret` and are called near, from the segment alone:
//! - `05C7h:0262h` (`0x5ED2`–`0x5F70`), from `0x65E8`: [`action::put_down`].
//! - `05C7h:0301h` (`0x5F71`–`0x5FC5`), from `0x65EE`: [`action::use_one`].
//! - `05C7h:05A0h` (`0x6210`–`0x6393`), from `0x65F4`: [`action::use_pair`].
//! - `05C7h:076Ah` (`0x63DA`–`0x6470`), from `0x65FA` and `0x6660`:
//!   [`action::talk`].
//! - `05C7h:0801h` (`0x6471`–`0x667D`), from `0x7386`:
//!   [`action::execute_mode`].
//! - `05C7h:0A44h` (`0x66B4`–`0x672F`), from `0x739A`:
//!   [`selection::toggle_verb`].
//! - `05C7h:0AC0h` (`0x6730`–`0x6A2C`), from `0x73A5`:
//!   [`selection::select_item`].
//! - `05C7h:0DCDh` (`0x6A3D`–`0x6C67`), from `0x7446`:
//!   [`selection::region_8000`].
//! - `05C7h:1008h` (`0x6C78`–`0x72BC`), from `0x744B`: [`hit::hit`].
//! - `05C7h:1855h` (`0x74C5`–`0x75D5`), from `0x7660` and `0x769C`:
//!   [`frame::update_status`].
//!
//! The last, `05C7h:1970h` (`0x75E0`–`0x770A`, [`frame::advance`]), ends in
//! `retf`; the image holds no far call of it, and `0x5DA3`–`0x5DA4` calls
//! it with `push cs` and a near `call`. `036Ah` is called that way as well,
//! at `0x60C4`–`0x60C5`, `0x6236`–`0x6237` and `0x72B5`–`0x72B6`, and
//! `03FAh` at `0x7294`–`0x7295`.
//!
//! The segment calls two routines of room segments, `0A78h:00ACh` at
//! `0x5FAE` and `0AE1h:0212h` at `0x623D`.
//!
//! [`Api`]: crate::titles::parsec1993::Api

mod action;
mod dispatch;
mod frame;
mod hit;
mod response;
mod selection;
mod visit;
use super::logic;
use crate::titles::parsec1993::Api;

/// `[3398h]`:`[339Ah]`: the far pointer to the string that fills the first
/// `%s` of the verb's format (`0x756A`–`0x756E`, `0x7599`–`0x759D`). It is
/// loaded from `+12h` of the record at [`REGION`] (`0x6C4D`–`0x6C5C`,
/// `0x6CBB`–`0x6CCA`) or from [`ITEM_NAMES`] (as at `0x67B8`–`0x67C8`), and
/// `0x5E0E`–`0x5E14` and `0x66F6`–`0x66FC` store null.
const FIRST_NAME: u16 = 0x3398;
/// `[339Ch]`:`[339Eh]`: the same for the second `%s` (`0x7591`–`0x7595`).
/// It is loaded from `+12h` of the record at [`REGION`] (`0x6C98`–`0x6CA7`),
/// from [`ITEM_NAMES`] (`0x68CA`–`0x68DA`) or from [`FIRST_NAME`]
/// (`0x687B`–`0x6885`), and `0x5E1A`–`0x5E20` and `0x6702`–`0x6708` store
/// null.
const SECOND_NAME: u16 = 0x339C;
/// `[2EF6h]`: the entry stores 1 for a room below 17 and 0 for any other
/// (`0x5DD5`–`0x5DE2`) and hands the word to `04B4h:0643h` (`0x5EC5`).
/// Where it is 0, `0x5E6B`, `0x5EB0`, `0x6A43`, `0x6D2F`, `0x6ED5` and
/// `0x709C` skip their calls of segment `0316h`, and `0x706E`, `0x70E4`,
/// `0x7145` and `0x7227` go on to a store of 0 in `[338Ah]`; `0x64B0` tests
/// it beside `[225Ah]`.
const WORD_2EF6: u16 = 0x2EF6;
/// `[2EFAh]`: the entry stores 0 (`0x5DCF`). An answer of 1 from
/// `04B4h:0660h` sets its bit 0 (`0x7375`) and an answer of 2 stores 2
/// (`0x737D`); mode 11 stores 1 (`0x762C`). `05C7h:1970h` calls
/// `044Eh:0008h` and stores 0 where it is not 0 (`0x7649`–`0x7655`), and
/// calls `044Eh:0008h`, `044Eh:02DCh` and `102Ch:1297h` and stores 1 where
/// it is above 1 (`0x767B`–`0x7691`).
const WORD_2EFA: u16 = 0x2EFA;
/// `[2EF8h]`: set to 1 at `0x6463`, `0x64ED`, `0x6653` and `0x74BE`. Where
/// it is not 0, `0x7600`–`0x761F` sets bit 0 of `[3392h]`, stores 0 in a
/// step that is not 0 and −1 in the verb with it, and stores 0 in the word
/// itself.
const WORD_2EF8: u16 = 0x2EF8;
/// `[2E42h]`: zeroed at the entry's end (`0x5D34`). `0x5D99`–`0x5D9D` takes
/// its value out of it, and that value is the argument of `05C7h:1970h`
/// (`0x5DA1`).
const TICKS: u16 = 0x2E42;
/// `[2AFAh]`: a word of the block `102Ch:01B0h` fills at `2AF6h`. With
/// [`EVENT`] at −1 it is compared with `0100h` and `040Ah`
/// (`0x73BD`–`0x73C8`). With [`REGION`] not null its bits 15 and 14 select
/// the routine (`0x7418`–`0x742B`), its low twelve bits are an id
/// (`0x6A4A`–`0x6A4E`, `0x6C89`–`0x6C8D`), and its bits 13 and 12 are the
/// third argument of `0316h:051Ch` (`0x6A58`–`0x6A5E`, `0x6D3E`–`0x6D44`).
const CODE: u16 = 0x2AFA;
/// `[2AF6h]`: the first word of that block. Plus 1, it indexes the nine
/// entries of the table at `0x74A1` (`0x73A9`–`0x73B8`); `0x6C83` and
/// `0x7498` store 0.
const EVENT: u16 = 0x2AF6;
/// `[2B08h]`:`[2B0Ah]`: a far pointer stored at `0x103BF`–`0x103C3`, tested
/// for null at `0x7401`–`0x7408` and copied to [`SELECTED_REGION`]. The
/// record it points to holds far pointers at `+12h` ([`REGION_NAME`]) and
/// at `+1Ah` to `+2Ah`, which `0x6AF3`–`0x6C55` and `0x6C98`–`0x6FC1` read.
const REGION: u16 = 0x2B08;
/// `[33A8h]`:`[33AAh]`: the copy of [`REGION`] that `0x740A`–`0x7414`
/// stores. `0x6554`–`0x6558` clears bit 0 of the word at `+4` of the record
/// it points to.
const SELECTED_REGION: u16 = 0x33A8;
/// `[33A4h]`:`[33A6h]`: the far pointer `03F1h:04A4h` answers with for the
/// id, which `0x6D94`–`0x6D9F` stores where `03F1h:0433h` has answered
/// null; null where it has not (`0x6DA4`–`0x6DAA`). `0x6410`–`0x6421` and
/// `0x6E60`–`0x6E71` read `+18h`:`+1Ah` of the record it points to.
const RECORD_33A4: u16 = 0x33A4;
/// `[21E0h]`: tested for 0 at `0x60CB`, `0x6755`, `0x694C` and `0x6D20`.
/// The handler of rooms 26 and 27 stores 1 in it with its first instruction
/// (`0xA787`) and 0 with its last store (`0xA825`).
const WORD_21E0: u16 = 0x21E0;
/// `DS:22A8h`: far pointers indexed by an item's number, copied to
/// [`FIRST_NAME`] (as at `0x6111`–`0x611F` and `0x67B8`–`0x67C8`) and to
/// [`SECOND_NAME`] (`0x68CA`–`0x68DA`). Entry 0 points to "Werkzeug" and
/// entry 3 to "Leiter".
const ITEM_NAMES: u16 = 0x22A8;
/// `DS:031Ch`: far pointers indexed by an item's number, which
/// `0x60F3`–`0x6103` and `0x69B6`–`0x69C6` copy to `[3394h]`:`[3396h]`.
/// Entry 0 points to "Mein Werkzeug. …" and entry 10 to "Der Bauplan dieses
/// Gebäudes.".
const ITEM_LINES: u16 = 0x031C;
/// Item 13: `0x677F` compares an item with it, and `0x750A`–`0x750C` and
/// `0x76E6`–`0x76E8` hand it to `044Eh:03F3h`. Entry 13 of [`ITEM_NAMES`]
/// points to "Fälschung".
const ITEM_13: u16 = 13;
/// The segment of the lines the routines name: `19A8h:0000h` "Sollte ich
/// vorher …", `0022h` "Hier kann ich etwas ablegen.", `003Fh` "Hier ist kein
/// Platz mehr.", `0059h` "Da komme ich …", `0077h` "Geschafft! Die S.T.Ö.R …",
/// `00A6h` "Diese Tür mache …", `0100h` "Die Tür ist abgeschlossen.", `011Bh`
/// "Ich bekomme keine Verbindung! …", `015Ah` "Ist doch schon offen!", `0170h`
/// "Ist doch schon zu!", `0183h` "Wieso? Ist doch in Ordnung!", `019Fh` "Was
/// sollte ich schreiben? …", `01E4h` "Ich wüßte nicht …", `0221h` "Hier ziehe
/// ich …" and `023Fh` "Hmm... Das ist …".
const LINES: u16 = 0x19A8;
/// 2000: the entry asks `0316h:0A54h` for the node of the entry word plus
/// 2000 (`0x5E74`–`0x5E7E`), and `0x6EDE`–`0x6EE8` and `0x70A5`–`0x70AF`
/// ask `0316h:051Ch` for the node of an id plus 2000. A pending node of
/// 2000 or more goes to `0316h:051Ch` less 2000 (`0x670E`–`0x6726`,
/// `0x6A7F`–`0x6A94`, `0x7478`–`0x7490`).
const NODE_2000: u16 = 2000;
/// The low twelve bits of [`CODE`], the id (`and si, 0FFFh`, `0x6A4E` and
/// `0x6C8D`).
const ID_BITS: u16 = 0x0FFF;
/// The record at [`REGION`]: `+12h`, the far pointer `0x6C4D`–`0x6C5C` and
/// `0x6CBB`–`0x6CCA` copy to [`FIRST_NAME`] and `0x6C98`–`0x6CA7` to
/// [`SECOND_NAME`].
const REGION_NAME: u16 = 0x12;
/// The record at [`REGION`]: `+1Ah`, the far pointer copied to
/// `[3394h]`:`[3396h]` by verb 1's entries of two jump tables, the
/// tables at `0x6C68` and `0x734F` (`0x6AF3`–`0x6B02`, `0x6DF4`–`0x6DFC`),
/// and ahead of the store of verb 1 at `0x6F3D` (`0x6F2A`–`0x6F39`).
const REGION_LINE_1: u16 = 0x1A;
/// The record at [`REGION`]: `+1Eh`, the same for verb 2
/// (`0x6B35`–`0x6B44`, `0x6E11`–`0x6E19`) and ahead of the store of verb 2
/// at `0x6F59` (`0x6F46`–`0x6F55`).
const REGION_LINE_2: u16 = 0x1E;
/// The record at [`REGION`]: `+22h`, the same for verb 3
/// (`0x6B78`–`0x6B87`, `0x6E1F`–`0x6E27`) and ahead of the store of verb 3
/// at `0x6FCC` (`0x6FB9`–`0x6FC8`).
const REGION_LINE_3: u16 = 0x22;
/// The record at [`REGION`]: `+26h`, the same for verb 5
/// (`0x6BD3`–`0x6BE2`, `0x6E2D`–`0x6E35`).
const REGION_LINE_5: u16 = 0x26;
/// The record at [`REGION`]: `+2Ah`, the same for verb 6
/// (`0x6C0D`–`0x6C1C`, `0x6E3B`–`0x6E43`).
const REGION_LINE_6: u16 = 0x2A;

/// Far pointers to lines, and the word that holds the highest index among
/// them: `1842h:002Eh` is called with 0 and that word, and its answer times
/// 4 indexes the pointers (as at `0x6082`–`0x6099`).
#[derive(Clone, Copy)]
struct Pool {
    /// The `DS` address of the word with the highest index.
    limit: u16,
    /// The `DS` address of the first far pointer.
    table: u16,
}

/// `DS:230Ch` with `[24F8h]`, 19 in the image: verb 0 (`0x6082`, `0x6ACE`,
/// `0x6DCF`). Entry 0 points to `19D5h:0185h` "Häh???" and entry 19 to
/// `0380h` "Hab' ich doch gar nicht!".
const POOL_230C: Pool = Pool {
    limit: 0x24F8,
    table: 0x230C,
};
/// `DS:235Ch` with `[24FAh]`, 14 in the image: verb 4 (`0x618B`, `0x6433`,
/// `0x68E1`, `0x6BB5`, `0x6E94`). Entry 0 points to `19D5h:0173h` "Wie bitte?"
/// and entry 14 to `0460h` "Vielleicht sollte ich …".
const POOL_235C: Pool = Pool {
    limit: 0x24FA,
    table: 0x235C,
};
/// `DS:2398h` with `[24FCh]`, 12 in the image: verb 6 (`0x61C7`, `0x6C29`).
/// Entry 0 points to `19D5h:0173h` "Wie bitte?" and entry 12 to `0303h`
/// "Nein, ich will nicht!".
const POOL_2398: Pool = Pool {
    limit: 0x24FC,
    table: 0x2398,
};
/// `DS:23D8h` with `[2500h]`, 25 in the image: verb 5 (`0x61A9`, `0x68FE`,
/// `0x6BEF`). Entry 10 points to `19D5h:04E3h` "Schließen???" and entry 25 to
/// `04F0h` "Da gibt es …".
const POOL_23D8: Pool = Pool {
    limit: 0x2500,
    table: 0x23D8,
};
/// `DS:2470h` with `[2506h]`, 25 in the image: verb 1 (`0x60A7`, `0x67CF`,
/// `0x6B12`). Entry 20 points to `19D5h:066Eh` "Öffnen???" and entry 25 to
/// `0678h` "Das bleibt zu!".
const POOL_2470: Pool = Pool {
    limit: 0x2506,
    table: 0x2470,
};
/// `DS:24D8h` with `[2508h]`, 2 in the image: verb 3 (`0x616D`, `0x6B97`,
/// `0x71D2`). Entry 0 points to `19D5h:0687h` "Sieht ganz normal aus.", entry
/// 1 to `069Eh` "Ich sehe... ...nichts besonderes" and entry 2 to `06BFh` "Bei
/// näherer Betrachtung …".
const POOL_24D8: Pool = Pool {
    limit: 0x2508,
    table: 0x24D8,
};

/// The eight verbs, the word `[338Ch]` below 8. The names are those of the
/// format strings at `DS:02F4h`, which `0x7572`–`0x757D` and
/// `0x75A1`–`0x75AC` index with the verb: "Gib %s", "Öffne %s", "Benutze
/// %s", "Betrachte %s", "Sprich mit %s", "Schließe %s", "Nimm %s" and
/// "Benutze %s mit %s". The strings go on with "Lege %s ab", for the 8 that
/// `0x5F63`, `0x6762` and `0x6977` store, and "Spieloptionen anzeigen", for
/// the 9 of `0x73E8`. Four jump tables hold one entry for each verb: the
/// tables at `0x6200`, `0x6A2D`, `0x6C68` and `0x734F`.
#[derive(Clone, Copy)]
enum Verb {
    /// Verb 0, "Gib %s".
    Give,
    /// Verb 1, "Öffne %s".
    Open,
    /// Verb 2, "Benutze %s".
    Use,
    /// Verb 3, "Betrachte %s".
    Look,
    /// Verb 4, "Sprich mit %s".
    Talk,
    /// Verb 5, "Schließe %s".
    Close,
    /// Verb 6, "Nimm %s".
    Take,
    /// Verb 7, "Benutze %s mit %s".
    Combine,
}

/// The verb of a word below 8, and `None` for a word above 7, which the
/// three routines send past their tables (`cmp bx, 7 ; jbe`, `0x6740`,
/// `0x6ABF` and `0x6DC0`).
fn verb(word: u16) -> Option<Verb> {
    use Verb::{Close, Combine, Give, Look, Open, Take, Talk, Use};
    /// Verbs 0 to 7, in the order of the format strings at `DS:02F4h`.
    const VERBS: &[Verb] = &[Give, Open, Use, Look, Talk, Close, Take, Combine];
    VERBS.get(usize::from(word)).copied()
}

/// Runs the routine at `seg:off` with the words `args`: one of segment
/// `05C7h`, or one of the two in the segments of rooms 26 and 28 that the
/// shared routines call. `false` for an address there is none at, or none
/// that takes that many words.
///
/// `05C7h:003Fh` runs as far as its effect, and `05C7h:006Dh` (`0x5CDD`)
/// is where it goes on once the effect has played; `05C7h:00D5h` and
/// `05C7h:0119h` (`0x5D89`) likewise.
pub(super) fn run(api: &mut dyn Api, seg: u16, off: u16, args: &[u16]) -> bool {
    match (seg, off, args) {
        (0x0A78, 0x00AC, [room]) => super::room26::go(api, *room),
        (0x0AE1, 0x0212, []) => super::room28::go(api),
        (0x05C7, 0x0009, []) => visit::visit_setup(api),
        (0x05C7, 0x003F, []) => visit::visit_finish_entry(api),
        (0x05C7, 0x006D, []) => visit::visit_entered(api),
        (0x05C7, 0x00D5, []) => visit::visit_leave(api),
        (0x05C7, 0x0119, []) => visit::visit_left(api),
        (0x05C7, 0x0129, []) => frame::frame_pass(api),
        (0x05C7, 0x0157, [room, entry]) => visit::visit_enter(api, *room, *entry),
        (0x05C7, 0x0262, []) => action::put_down(api),
        (0x05C7, 0x0301, []) => action::use_one(api),
        (0x05C7, 0x036A, []) => response::pair_response(api),
        (0x05C7, 0x03E2, []) => response::fixed_response(api),
        (0x05C7, 0x03FA, []) => response::default_response(api),
        (0x05C7, 0x05A0, []) => action::use_pair(api),
        (0x05C7, 0x076A, []) => action::talk(api),
        (0x05C7, 0x0801, []) => {
            action::execute_mode(api);
        }
        (0x05C7, 0x084F, []) => dispatch::resumed(api),
        (0x05C7, 0x0A44, [verb]) => selection::toggle_verb(api, *verb),
        (0x05C7, 0x0AC0, [item]) => selection::select_item(api, *item),
        (0x05C7, 0x0DCD, []) => selection::region_8000(api),
        (0x05C7, 0x1008, []) => hit::hit(api),
        (0x05C7, 0x16EF, []) => dispatch::dispatch(api),
        (0x05C7, 0x1843, []) => action::cancel_action(api),
        (0x05C7, 0x1855, []) => frame::update_status(api),
        (0x05C7, 0x1970, [elapsed]) => frame::advance(api, *elapsed),
        _ => return false,
    }
    true
}

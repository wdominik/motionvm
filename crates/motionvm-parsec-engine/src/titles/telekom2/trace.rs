//! The logic held to the original's traces: the generation's runner
//! ([`parsec1993::trace`]) with this program's routines, over the cases of
//! the rooms in `tests/telekom2_logic_cases.txt` and those of the routines
//! the rooms share in `tests/telekom2_shared_cases.txt`; slots 31 to 33 of
//! the room table are among the first, and the main routine and the saved
//! game have `tests/telekom2_program_cases.txt`.
//!
//! [`parsec1993::trace`]: crate::titles::parsec1993::trace

use super::logic;
use crate::titles::parsec1993::trace::{Case, Routines, TraceTitle, parse, run_case};
use crate::titles::parsec1993::{Api, Far};

/// Where `XP01.EXE` has the routines its logic calls far.
static ROUTINES: Routines = Routines {
    room_call: "indirect",
    save_write: "0a89:01ca",
    song_setup: "085d:0009",
    relocate_table: "0085:0147",
    sprite_state: "16bc:0e1e",
    heap_allocate: "187a:0790",
    palette_block: "00b2:09c8",
    end_finish: "0865:0e9f",
    end_display: "0865:0aed",
    surface_clear: "1383:0174",
    save_load: "0a89:000a",
    file_read: "180f:009f",
    file_open: "180f:0005",
    string_compare: "184a:0108",
    sound_entry: "1188:0210",
    load_panel_data: "0445:000c",
    engine_start: "00b2:000a",
    file_close: "180f:0071",
    file_write: "180f:00be",
    file_create: "180f:003a",
    restore_slot: "0a89:044c",
    random_seed: "1842:0010",
    string_length: "184a:026a",
    load_file: "00b2:0b6d",
    make_path: "00b2:0d70",
    heap_release: "187a:0840",
    tiles_test: "1458:20c1",
    tiles_set: "1458:1fc4",
    song_lookup: "085d:0028",
    terminate: "00b2:0908",
    visit_setup: "05c7:0009",
    visit_enter: "05c7:0157",
    visit_finish_entry: "05c7:003f",
    dispatch: "05c7:16ef",
    frame_pass: "05c7:0129",
    visit_leave: "05c7:00d5",
    objs_save_state: "0251:070d",
    slot_unload: "0251:03c6",
    default_response: "05c7:03fa",
    pair_response: "05c7:036a",
    fixed_response: "05c7:03e2",
    input_poll: "102c:01b0",
    obj_find: "03f1:0433",
    obj_invalidate: "02db:000b",
    obj_frame: "02db:038b",
    hotspot_follow: "0251:07bf",
    figure_face: "0316:0a37",
    inv_has: "044e:059b",
    dialogue_start: "04b4:0cfd",
    effect_play: "00b2:08a0",
    graphics_load: "0771:0003",
    graphics_free: "0771:00cd",
    walker_snap: "0316:0a54",
    walker_walk_to: "0316:051c",
    pointer_show: "102c:0ab0",
    random: "1842:002e",
    dos_time: "1974:0021",
    node_block: "0316:0c87",
    node_open: "0316:0cd8",
    region_add: "102c:0210",
    region_remove: "102c:09b0",
    player_pose_begin: "0316:0d58",
    player_pose_end: "0316:0d8b",
    inv_give: "044e:03f3",
    inv_take: "044e:0479",
    cancel_action: "05c7:1843",
    randomize_digits: "0781:000c",
    select_substitutions: "0781:005c",
    dialogue_at: "04b4:0eff",
    pointer_shape_resync: "102c:1297",
    room_redraw: "03f1:01e6",
    dialogue_paint: "04b4:0cc6",
    panel_refresh: "044e:004a",
    pointer_hide: "102c:0b02",
    pointer_unfreeze: "102c:0b9a",
    tiles_encode: "1458:21ea",
    tiles_copy: "1458:226e",
    surface_select: "1383:029c",
    setmem: "1872:0004",
    pal_set: "00b2:098b",
    rect_fill: "1383:00d6",
    movmem: "1872:0022",
    palette_scale: "0085:002b",
    wait_retrace: "1383:019a",
    timer_check: "11db:1949",
    sprite_draw: "16bc:0e5f",
    screen_copy: "1383:0224",
    tiles_mark: "1458:2036",
    key_flush: "102c:099d",
    effects_stop: "00b2:08e3",
    // `[2F9Ah]`.
    exit_word: 0x2F9A,
    room_load: "0251:000e",
    objs_restore_state: "0251:04fe",
    entry_wipe: "0795:0b53",
    entry_transition: "0795:039f",
    song_start: "00b2:071f",
    heap_available: "187a:0870",
    shift_right_signed: "0000:02b1",
    song_fade: "00b2:082d",
    exit_wipe: "0795:0c0c",
    exit_transition: "0795:0212",
    song_stop: "00b2:087e",
    present_tiles: "0795:000b",
    tiles_clear: "1458:1fa4",
    panel_register: "044e:0008",
    walker_restore: "0316:0d28",
    dialogue_setup: "04b4:0643",
    room26_go: "0a78:00ac",
    room28_go: "0ae1:0212",
    object_call: "indirect",
    options: "0865:03e5",
    queue_line: "04b4:10a2",
    record_find: "03f1:04a4",
    dialogue_input: "04b4:0660",
    panel_input: "044e:02f0",
    timer_period: "11db:166d",
    format_status: "1977:003c",
    panel_status: "044e:05d4",
    dialogue_tick: "04b4:090a",
    advance_objects: "02db:02b4",
    advance_walkers: "0316:0778",
    panel_suspend: "044e:02dc",
    random_state: Far {
        seg: 0x1842,
        off: 0x000C,
    },
};

/// This title, as the runner takes it.
static TITLE: TraceTitle = TraceTitle {
    routines: &ROUTINES,
    logic: logic::logic,
    // The main routine, with the five words the start-up code pushes
    // (`0x00F9`–`0x0109`): the argument count, the far pointer to the
    // arguments and a far pointer it does not read.
    function: |api, seg, off, args| match (seg, off, args) {
        (0x0058, 0x0002, [count, offset, segment, _, _]) => Some(super::program::run(
            api,
            *count,
            Far {
                off: *offset,
                seg: *segment,
            },
        )),
        _ => None,
    },
    shared: run_routine,
};

/// The cases of the room table's routines, in the order the file lists
/// them.
fn cases() -> Vec<Case> {
    parse(include_str!("../../../tests/telekom2_logic_cases.txt"))
}

/// The cases of the shared routines, in the order the file lists them.
fn shared_cases() -> Vec<Case> {
    parse(include_str!("../../../tests/telekom2_shared_cases.txt"))
}

/// The cases of the main routine and the saved game, in the order the
/// file lists them.
fn program_cases() -> Vec<Case> {
    parse(include_str!("../../../tests/telekom2_program_cases.txt"))
}

/// Every case has a name of its own: two heads with one name would share a
/// line of the table.
#[test]
fn every_case_has_a_name_of_its_own() {
    for (cases, count) in [
        (cases(), 7459),
        (shared_cases(), 3079),
        (program_cases(), 1029),
    ] {
        let names: std::collections::BTreeSet<String> = cases.iter().map(Case::name).collect();
        assert_eq!(names.len(), cases.len());
        assert_eq!(cases.len(), count);
    }
}

/// A room answers for the routines it hands the engine and for no other
/// offset: asked for one it does not have, it says so, whatever the code.
#[test]
fn a_room_refuses_a_routine_it_does_not_have() {
    let mut own = std::collections::BTreeSet::new();
    for case in &cases() {
        let parts: Vec<&str> = case.entry.split('_').collect();
        if let [head, _, off] = parts.as_slice()
            && let Some(room) = head.strip_suffix('k')
        {
            own.insert((room.to_owned(), (*off).to_owned()));
        }
    }
    // Nothing of the program is read on the way to a refusal.
    let blank = vec![0u8; 0x2_0000];
    for room in 0..34 {
        if logic::logic(room).is_none() {
            continue;
        }
        for off in 0..0x400u16 {
            let (head, off) = (format!("L{room}"), format!("{off:04x}"));
            if own.contains(&(head.clone(), off.clone())) {
                continue;
            }
            for code in [0, 5] {
                let line = format!("case {head}k_0000_{off} 0000:{off} args={code}");
                let case = parse(&line).pop().expect("a case line");
                assert!(
                    run_case(&TITLE, &blank, 0x1BB0, &case).is_none(),
                    "room {room} answers for {off}h"
                );
            }
        }
    }
}

/// Holds every case's digest against the table `label`: the same calls
/// with the same arguments in the same order, the same bytes changed and
/// the same end as the original routine's, whose traces the table's lines
/// are anchored to.
///
/// Needs the program's `DGROUP`, for the bytes the logic reads, and so the
/// game's files — `MOTIONVM_GAMEDATA_TELEKOM2` — and skips without them.
fn held(label: &str, cases: &[Case]) {
    use motionvm_parsec_testutil::digest::Digest;
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let exe = motionvm_parsec_testutil::game_file(&dir, "XP01.EXE");
    let unpacked =
        motionvm_parsec_formats::Unpacked::parse(&std::fs::read(exe).expect("XP01.EXE reads"))
            .expect("XP01.EXE unpacks");
    let dgroup = u16::try_from(unpacked.dgroup().expect("a DGROUP") / 16).unwrap();
    let table = motionvm_parsec_testutil::Digests::of(env!("CARGO_MANIFEST_DIR"), label);
    for case in cases {
        let outcome = run_case(&TITLE, &unpacked.image, dgroup, case)
            .unwrap_or_else(|| panic!("{}: the logic has no routine for it", case.entry));
        let digest = Digest::new().bytes(outcome.text().as_bytes()).value();
        table.check(&case.name(), digest);
    }
}

/// The routines of the room table — the 28 rooms' handlers with the
/// routines they hand the engine, and slots 31 to 33 — do what the
/// original routines do in every case.
#[test]
fn the_room_logic_does_what_the_original_does_in_every_case() {
    held("telekom2-logic", &cases());
}

/// The routines the rooms share, each run alone on its cases like a room's
/// handler.
#[test]
fn the_shared_logic_does_what_the_original_does_in_every_case() {
    held("telekom2-shared", &shared_cases());
}

/// The main routine with its two near routines, and the saved game's four.
#[test]
fn the_program_does_what_the_original_does_in_every_case() {
    held("telekom2-program", &program_cases());
}

/// Runs a routine entered at its own address: a near routine of the main
/// routine's segment, one of the saved game's, or one of those the rooms
/// share.
fn run_routine(api: &mut dyn Api, seg: u16, off: u16, args: &[u16]) -> bool {
    match (seg, args) {
        (0x0058, []) => super::program::near(api, off),
        (0x0A89, []) => super::save::run(api, off),
        // The original runs the entry's end and the leaving in one: the
        // part before the effect, and then the part after it.
        (0x05C7, []) if off == 0x003F => {
            super::shared::run(api, seg, off, args) && super::shared::run(api, seg, 0x006D, args)
        }
        (0x05C7, []) if off == 0x00D5 => {
            super::shared::run(api, seg, off, args) && super::shared::run(api, seg, 0x0119, args)
        }
        _ => super::shared::run(api, seg, off, args),
    }
}

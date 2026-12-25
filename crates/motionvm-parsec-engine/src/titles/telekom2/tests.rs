//! The game's tests over a running program, on the game's own files: the
//! rooms and what lies between them, the options, the mouse and the keys.
//! The saved game, the sound, the end and the game as a host has it are in
//! modules of their own.

mod end;
mod host;
mod saves;
mod sound;

use crate::titles::Start;
use crate::titles::parsec1993::program::Program;

/// The screen's size.
const WIDTH: usize = 320;
const HEIGHT: usize = 200;
/// The row that goes on to the game, the last of the options.
const TO_THE_GAME: i32 = 0x76;

/// Where `DGROUP` lies in the runtime's megabyte and in the original's.
const OUR_DS: usize = 0x1_BB00;

/// The program's steps up to and with the first turn of its first room:
/// the entry, the entry's effect played to its end, and the turn. `false`
/// where the program ends before.
fn first_turn(program: &mut Program) -> bool {
    let mut goes = program.tick();
    while goes && program.inner.effects_busy() {
        goes = program.tick();
    }
    goes && program.tick()
}

/// Every dialogue of the game's file begun with nobody speaking, as room
/// 4's routine begins number 41, and three turns of the room's loop after
/// it. Nothing here is held against the original: its dialogue runs on
/// the timer and ends on a click, and neither is built. What is held is
/// that the program goes on, that no far pointer names no memory, and
/// where the picture changes: in the text's rectangle, or for a menu in
/// the panel's rows, and where the pointer stands.
#[test]
fn a_dialogue_begins_and_is_drawn() {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let word = |bytes: &[u8], at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let mut sorts = std::collections::BTreeMap::<u16, u32>::new();
    let mut ended = 0;
    for index in 0..66u16 {
        let mut program = super::open(&dir).expect("the program");
        program.choose(Start::New);
        program.inner.silent = true;
        program.past_options();
        assert!(
            first_turn(&mut program),
            "the program ends before its first picture"
        );
        let before = program.render().pixels;
        program.inner.say(index);
        for _ in 0..3 {
            assert!(program.tick(), "the program ends in dialogue {index}");
        }
        let after = program.render().pixels;
        let changed: Vec<usize> = (0..WIDTH * HEIGHT)
            .filter(|&i| before[i] != after[i])
            .collect();
        let cells = program.inner.dgroup_bytes();
        let state = word(cells, 0x2EF4);
        let [left, top, width, height] =
            [0x2EBE, 0x2EC0, 0x2EC2, 0x2EC4].map(|at| usize::from(word(cells, at)));
        eprintln!(
            "dialogue {index}: state {state}, mode {}, text at {left}, {top}, {width} by \
             {height}; {} pixels changed",
            word(cells, 0x2EF0),
            changed.len(),
        );
        assert_eq!(
            program.inner.stopped(),
            None,
            "dialogue {index} stops the program"
        );
        let stray = program.inner.stray_bytes();
        assert!(
            stray.iter().all(|s| s.0 == 0),
            "dialogue {index}: a far pointer names no memory"
        );
        let place = (state != 8).then_some([left, top, width, height]);
        let stray = changed
            .iter()
            .map(|i| (i % WIDTH, i / WIDTH))
            .find(|&(x, y)| !dialogue_draws_at(x, y, place, &after));
        if state != 8 {
            assert!(
                strip_darkened(&after),
                "dialogue {index}: the panel is not darkened"
            );
        }
        assert_eq!(stray, None, "dialogue {index} draws outside its place");
        assert!(!changed.is_empty(), "dialogue {index} draws nothing");
        *sorts.entry(state).or_default() += 1;
        // Time goes by: a text is over when it has been shown long
        // enough, and the picture is the one before it again. A menu
        // waits for a click.
        let mut turns = 0;
        let mut last = state;
        while last != 0 && last != 8 && turns < 6_000 {
            assert!(program.tick(), "the program ends in dialogue {index}");
            turns += 1;
            last = word(program.inner.dgroup_bytes(), 0x2EF4);
        }
        eprintln!("  after {turns} more turns: state {last}");
        if last == 0 {
            let over = program.render().pixels;
            let left = (0..WIDTH * HEIGHT)
                .filter(|&i| before[i] != over[i])
                .count();
            assert_eq!(left, 0, "dialogue {index} leaves pixels behind");
            ended += 1;
        }
    }
    eprintln!("66 dialogues begun, by the state they come to: {sorts:?}; {ended} ran to their end");
    assert!(sorts.len() >= 4, "a sort of dialogue is missing");
}

/// Whether a dialogue may have changed the pixel at `x`, `y`: within the
/// text's `place` (left, top, width and height), or from row 128 on where
/// there is none and the answers stand in the panel's place; where the
/// pointer stands, at 160, 100, which takes another shape; or a pixel of
/// the panel's strip that is darkened in `after`.
fn dialogue_draws_at(x: usize, y: usize, place: Option<[usize; 4]>, after: &[u8]) -> bool {
    let within = match place {
        Some([left, top, width, height]) => {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        }
        None => y >= 128,
    };
    let pointer = (144..176).contains(&x) && (84..116).contains(&y);
    let darkened = y >= 0x8E && (x + y - 0x8E).is_multiple_of(2) && after[y * WIDTH + x] == 0;
    within || pointer || darkened
}

/// Whether the panel's strip is darkened, as it is while a text is up
/// (`0A1Fh:00F3h` from row `8Eh` on): every second pixel black, the even
/// columns of its first row, the odd ones of the next.
fn strip_darkened(shown: &[u8]) -> bool {
    (0x8E..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| (x + y - 0x8E).is_multiple_of(2))
        .all(|(x, y)| shown[y * WIDTH + x] == 0)
}

/// How often the song was stopped, and whether a room's file is loaded:
/// what the rest of a room's leaving and the handler's call after it change.
fn left_behind(program: &Program) -> (usize, bool) {
    use crate::titles::parsec1993::{Api, runtime::sound::Request};
    let stops = program.inner.sound.sent.iter();
    (
        stops.filter(|sent| **sent == Request::Stop).count(),
        program.inner.word(0x33F9) | program.inner.word(0x33FB) != 0,
    )
}

/// The screen after `strips` of the strips of the wipe off the screen
/// (`0795h:0C0Ch`), from the screen it began on: step by step ten columns
/// more cleared, at the left edge of the even rows and at the right edge
/// of the odd ones, over the first 128 rows.
fn wiped_off_so_far(began: &[u8], strips: usize) -> Vec<u8> {
    let mut screen = began.to_vec();
    for strip in 0..strips {
        let width = 10 * (strip / 2 + 1);
        for row in (strip % 2..128).step_by(2) {
            let at = row * WIDTH + if strip % 2 == 0 { 0 } else { WIDTH - width };
            screen[at..at + width].fill(0);
        }
    }
    screen
}

/// A room of the kind that is wiped off the screen is left as the
/// original leaves it (`05C7h:00D5h` with `0795h:0C0Ch`): strip by strip,
/// each after a retrace of the screen, while the main loop waits. The
/// rest of the leaving (`0x5D89`) and the handler's call after it come
/// when the wipe is over, not before, and the next handler's entry after
/// them.
///
/// The first room is none of that kind; the word the handler leaves by is
/// set to one that is, 26, which also has the handler's loop end.
#[test]
fn a_room_is_wiped_off() {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.inner.silent = true;
    program.past_options();
    assert!(
        first_turn(&mut program),
        "the program ends before its first turn"
    );
    crate::titles::parsec1993::Api::set_word(&mut program.inner, 0x2F9C, 26);
    assert!(program.tick(), "the program ends at the leaving");
    assert!(program.inner.effects_busy(), "no effect at the leaving");
    let began = program.render().pixels;
    let mut strips = 0;
    let mut steps = 0;
    while program.inner.effects_busy() {
        assert!(steps < 1000, "the wipe does not end");
        // Neither the rest of the leaving nor what follows it has run.
        assert_eq!(left_behind(&program), (0, true));
        assert!(program.tick(), "the program ends in the wipe");
        steps += 1;
        if program.inner.effects_busy() {
            let screen = program.render().pixels;
            let next = (strips..=strips + 1).find(|&n| screen == wiped_off_so_far(&began, n));
            strips = next.unwrap_or_else(|| panic!("step {steps}: no state of the wipe"));
        }
    }
    eprintln!("the wipe off the screen took {steps} steps of the host");
    assert_eq!((strips, steps), (63, 110));
    assert_eq!(left_behind(&program), (1, false));
    // The screen's first 128 rows are empty, and the rest is as it was.
    let screen = program.render().pixels;
    assert!(screen[..128 * WIDTH].iter().all(|&pixel| pixel == 0));
    assert_eq!(screen[128 * WIDTH..], began[128 * WIDTH..]);
}

/// A room of the other kind is left as the original leaves it
/// (`05C7h:00D5h` with `0795h:0212h`): the picture goes to 16 shades in
/// blocks and comes onto the screen ring by ring from the middle while
/// the shades darken to half, and the main loop waits. The rest of the
/// leaving (`0x5D89`) and the handler's call after it come when the
/// rings are over, not before.
///
/// The word of the room to go to is set to another, which has the first
/// room's loop end. Which of the three parts of a color the shades have
/// is a number from 1 to 6 the leaving draws at random (`0x5D76`); the
/// test takes it from the double word the numbers come from as it stands
/// ahead of the leaving, by the rule of `1842h:002Eh`.
#[test]
fn a_room_is_left_in_rings() {
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.inner.silent = true;
    program.past_options();
    assert!(
        first_turn(&mut program),
        "the program ends before its first turn"
    );
    crate::titles::parsec1993::Api::set_word(&mut program.inner, 0x2F9A, 1);
    let megabyte = program.inner.megabyte();
    let state = u32::from_le_bytes([0, 1, 2, 3].map(|i| megabyte[0x1_842C + i]));
    let drawn = state.wrapping_mul(0x0019_660D).wrapping_add(0x3619_1149);
    let mask = (drawn >> 16) % 6 + 1;
    assert!(program.tick(), "the program ends at the leaving");
    let megabyte = program.inner.megabyte();
    let after = u32::from_le_bytes([0, 1, 2, 3].map(|i| megabyte[0x1_842C + i]));
    assert_eq!(after, drawn, "the leaving draws one number");
    assert!(program.inner.effects_busy(), "no effect at the leaving");
    let began = program.render().pixels;
    // The picture in its blocks: the surface's first 128 rows, which the
    // effect has made an image of 320 by 128 where they lie.
    let megabyte = program.inner.megabyte();
    let descriptor = far_in(&megabyte, OUR_DS, 0x2E7C);
    let word = |bytes: &[u8], at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    assert_eq!(
        (
            word(&megabyte, descriptor + 4),
            word(&megabyte, descriptor + 6)
        ),
        (0x140, 0x80)
    );
    let blocks = &megabyte[descriptor + 8..descriptor + 8 + 128 * WIDTH];
    assert!(blocks.iter().all(|pixel| (0xC0..0xD0).contains(pixel)));
    for block in 0..(128 / 4) * (WIDTH / 4) {
        let (x, y) = (block % (WIDTH / 4) * 4, block / (WIDTH / 4) * 4);
        let first = blocks[y * WIDTH + x];
        let even = (0..16).all(|i| blocks[(y + i / 4) * WIDTH + x + i % 4] == first);
        assert!(even, "the block at {x}, {y} is not of one shade");
    }
    // After `rings` rings the screen shows the picture from the middle
    // out: ten columns and four rows, and ten and four more with each.
    let ringed = |rings: usize| {
        let mut screen = began.clone();
        if let Some(last) = rings.checked_sub(1) {
            let (x, y) = (155 - 5 * last, 62 - 2 * last);
            for row in y..y + 4 + 4 * last {
                let at = row * WIDTH + x;
                let width = 10 + 10 * last;
                screen[at..at + width].copy_from_slice(&blocks[at..at + width]);
            }
        }
        screen
    };
    let (mut rings, mut steps) = (0, 0);
    while program.inner.effects_busy() {
        assert!(steps < 2000, "the rings do not end");
        assert_eq!(left_behind(&program), (0, true));
        assert!(program.tick(), "the program ends in the rings");
        steps += 1;
        let screen = program.render().pixels;
        let next = (rings..=rings + 1).find(|&n| n <= 32 && screen == ringed(n));
        rings = next.unwrap_or_else(|| panic!("step {steps}: no state of the rings"));
        // The shades: 0, 4, … 60 in the parts the mask names, 252, 248, …
        // of 256 of that, rounded, with the first, the second, … ring.
        let raw = &program.palette().raw;
        let shades = raw[0xC0 * 3..0xD0 * 3].as_chunks::<3>().0;
        for (shade, color) in shades.iter().enumerate() {
            let scaled = (4 * shade * (256 - 4 * rings) + 128) >> 8;
            for (bit, part) in color.iter().enumerate() {
                let want = if mask & (1 << bit) == 0 { 0 } else { scaled };
                assert_eq!(usize::from(*part), want, "step {steps}, shade {shade}");
            }
        }
    }
    eprintln!("the rings took {steps} steps of the host");
    assert_eq!(rings, 32);
    assert_eq!(left_behind(&program), (1, false));
    eprintln!("the shades have the parts of mask {mask}");
    // The surface's descriptor is what it was: 320 by 200, its pixels
    // behind it.
    let megabyte = program.inner.megabyte();
    assert_eq!(
        (word(&megabyte, descriptor), word(&megabyte, descriptor + 2)),
        (0x140, 0xC8)
    );
    assert_eq!(far_in(&megabyte, descriptor, 4), descriptor + 8);
}

/// Room 21's ride from floor 0 to floor 2, asked for by its button: the
/// handler's turn waits for the screen in it and is over with it, while
/// the timer goes on.
///
/// The ride comes in the host's steps, a floor takes its 120 ticks, and the
/// rest of the handler's turn follows in the ride's last step.
#[test]
fn the_ride_goes_with_the_time() {
    use crate::titles::parsec1993::Api;
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.inner.silent = true;
    program.past_options();
    assert!(first_turn(&mut program), "no first turn");
    // Room 21, entered at its floor 0.
    program.inner.set_word(0x2F98, 10);
    program.inner.set_word(0x2F9A, 21);
    assert!(program.tick());
    while program.inner.word(0x2F9C) != 21 || program.inner.effects_busy() {
        assert!(program.tick(), "the program ends ahead of room 21");
    }
    assert!(program.tick(), "no first turn of room 21");
    let settled = program.render().pixels;
    // Verb 2 on the button of floor 2, with the way free.
    program.inner.set_byte(0x33B0, 2);
    let rec = program.inner.obj_find(171);
    let flags = program.inner.far_word(rec.at(2));
    program.inner.set_far_word(rec.at(2), flags & !1);
    for (cell, v) in [(0x3388, 0xFFFF), (0x338C, 2), (0x338E, 50)] {
        program.inner.set_word(cell, v);
    }
    assert!(program.tick());
    assert!(program.inner.sequence_goes_on(), "no ride at the button");
    let (mut steps, mut floors) = (0, vec![(0, 0)]);
    // The sign of the floor as the screen shows it, and the room without
    // it, which the surface has.
    let sign = |pixels: &[u8]| -> Vec<u8> {
        (35..51)
            .flat_map(|y| pixels[y * WIDTH + 187..y * WIDTH + 199].to_vec())
            .collect()
    };
    let mut signs = vec![sign(&program.render().pixels)];
    let megabyte = program.inner.megabyte();
    let bare = sign(&megabyte[far_in(&megabyte, OUR_DS, 0x2E7C) + 8..]);
    while program.inner.sequence_goes_on() {
        assert!(steps < 2000, "the ride does not end");
        // The turn is not over: the mode it is in stands.
        assert_eq!(program.inner.word(0x3388), 0xFFFF);
        assert!(program.tick(), "the program ends in the ride");
        steps += 1;
        let floor = program.inner.word(0x3256);
        if floors.last().is_none_or(|last| last.0 != floor) {
            floors.push((floor, steps));
        }
        if program.inner.sequence_goes_on() {
            let shown = sign(&program.render().pixels);
            if signs.last() != Some(&shown) {
                signs.push(shown);
            }
        }
    }
    eprintln!("the ride took {steps} steps of the host, floors {floors:?}");
    // The steps end in the turn's rest: the mode at rest, the ticks taken
    // by the frame pass, the object back in the room.
    assert_eq!(program.inner.word(0x3388), 0);
    assert_eq!(program.inner.word(0x2E42), 0);
    assert_eq!(program.inner.word(0x3256), 2);
    assert_eq!(program.inner.word(0x2F9A), 21);
    let numbers: Vec<u16> = floors.iter().map(|floor| floor.0).collect();
    assert_eq!(numbers, [0, 1, 2]);
    // A floor takes 120 ticks, a tick a step, and then as many retraces as
    // the stripes need to come round: 70 come in 120 steps, so 80 of them,
    // 137 steps. The stripes go up and down in 16 retraces each.
    assert!((136..=138).contains(&(floors[2].1 - floors[1].1)));
    assert!((328..=330).contains(&steps), "a ride of {steps} steps");
    // With every round of the stripes the sign is drawn or the room put
    // back in its place, the floor's number first.
    let order: Vec<usize> = signs
        .iter()
        .map(|shown| match shown {
            shown if *shown == bare => 0,
            shown if *shown == signs[1] => 1,
            _ => 2,
        })
        .collect();
    assert_eq!(order, [0, 1, 0, 1, 0, 1, 2, 0, 2, 0, 2]);
    assert!(signs[7..].iter().all(|s| *s == bare || *s == signs[6]));
    assert!(program.tick());
    let after = program.render().pixels;
    let differing = settled.iter().zip(&after).filter(|(a, b)| a != b).count();
    eprintln!("the room behind the ride: {differing} pixels unlike the room ahead of it");
    // The stripes are gone and the room is what it was, but for the sign,
    // which is the last floor's now (`02DBh:038Bh` for the object).
    assert_eq!(sign(&after), signs[6]);
    assert_ne!(sign(&settled), signs[6]);
    for (i, _) in settled
        .iter()
        .zip(&after)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
    {
        let (x, y) = (i % WIDTH, i / WIDTH);
        assert!((187..199).contains(&x) && (35..51).contains(&y), "{x}, {y}");
    }
    let stray = program.inner.stray_bytes();
    assert!(stray.iter().all(|s| s.0 == 0), "bytes with no place");
}

/// The options opened in a room, where the shared
/// dispatcher calls them in the middle of the handler's turn: a pass a
/// step, and the rest of the turn when they close, leaves what running
/// them inside the call leaves, as the original does. In room 14, too,
/// whose handler drops the event between the poll and the dispatcher: the
/// key the closing poll found is still there for the rest of the
/// dispatcher, which has the options open again.
#[test]
fn the_options_open_inside_a_turn() {
    use crate::titles::parsec1993::Api;
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    type Hand = fn(&mut crate::titles::parsec1993::runtime::Adventure, u32);
    // The mode the turn ends in: at rest, or the options asked for again.
    let cases: [(u16, u16, Hand, u16); 4] = [
        (0, 1, hand_at_options, 0),
        (0, 1, hand_at_options_and_key, 14),
        (14, 0xFFFF, hand_at_options, 0),
        (14, 0xFFFF, hand_at_options_and_key, 14),
    ];
    let drawn_on = |inner: &crate::titles::parsec1993::runtime::Adventure| {
        inner.megabyte()[0x1_3BD2..0x1_3BDA].to_vec()
    };
    for (room, entry, hand, mode) in cases {
        let ends = [false, true].map(|whole| {
            let mut program = super::open(&dir).expect("the program");
            program.choose(Start::New);
            program.inner.silent = true;
            program.past_options();
            program.inner.set_word(0x2F9A, room);
            program.inner.set_word(0x2F98, entry);
            assert!(
                first_turn(&mut program),
                "the program ends ahead of room {room}"
            );
            assert_eq!(program.inner.word(0x2F9C), room);
            // Room 14 begins with a dialogue of its own.
            let mut turns = 0;
            while program.inner.word(0x3388) != 0 {
                assert!(program.tick(), "the program ends in room {room}");
                turns += 1;
                assert!(turns < 6_000, "room {room} does not come to rest");
            }
            let speed = program.inner.word(0x21F8);
            let room_shown = program.render().pixels;
            if room == 14 {
                // The key does not reach the dispatcher while this handler
                // drops the events: what it would set (`0x73E2`).
                for (cell, v) in [(0x3388, 14), (0x338C, 9), (0x338A, 1)] {
                    program.inner.set_word(cell, v);
                }
            } else {
                program.inner.typed(0x011B);
                assert!(program.tick(), "the program ends at the key");
            }
            assert_eq!(program.inner.word(0x3388), 14, "no options are asked for");
            let mut passes = 0;
            let surface = drawn_on(&program.inner);
            if whole {
                program.inner.options_inside(hand);
                assert!(program.tick(), "the program ends in the options");
            } else {
                assert!(program.tick(), "the program ends at the options");
                assert!(program.inner.options_up(), "no options in room {room}");
                while program.inner.options_up() {
                    assert_eq!(program.inner.word(0x3388), 14, "the dispatcher went on");
                    hand(&mut program.inner, passes);
                    assert!(program.tick(), "the program ends in the options");
                    passes += 1;
                    assert!(passes < 400, "the options stay up");
                }
                eprintln!("room {room}: the options took {passes} passes");
            }
            assert!(!program.inner.options_up());
            assert_ne!(program.inner.word(0x21F8), speed, "the texts' speed stays");
            assert_eq!(program.inner.word(0x26FC), 1, "the game was not taken");
            assert_eq!(program.inner.word(0x3388), mode, "what the last poll found");
            assert_eq!(
                drawn_on(&program.inner),
                surface,
                "another surface is drawn on"
            );
            // The room is drawn over the options again as a whole.
            let shown = program.render().pixels;
            // The panel's line of text names the options now, which the
            // key chose for the next command.
            let apart = room_shown[..128 * WIDTH]
                .iter()
                .zip(&shown)
                .filter(|(a, b)| a != b)
                .count();
            eprintln!("room {room}: {apart} pixels unlike the room before");
            (program.inner.megabyte(), shown, apart)
        });
        let [(ours, _, apart), (whole, _, _)] = &ends;
        assert!(*apart < 1_000, "the options are left on the screen");
        let differing: Vec<usize> = (0..ours.len()).filter(|&i| ours[i] != whole[i]).collect();
        assert!(
            differing.is_empty(),
            "room {room}: {} bytes differ from {:05X?} on",
            differing.len(),
            differing.first()
        );
    }
}

/// What the hand does while the options are up, by their passes: the third
/// row's text goes on, the row that saves is chosen and its box answered
/// with yes.
fn hand_at_options(inner: &mut crate::titles::parsec1993::runtime::Adventure, pass: u32) {
    match pass {
        130 => inner.point(160, 0x2C + 3, 0),
        132 => inner.point(160, 0x2C + 3, 1),
        136 => inner.point(160, 0x48 + 3, 0),
        140 => inner.point(160, 0x48 + 3, 1),
        144 => inner.point(160, 60, 0),
        148 => inner.point(160, 60, 1),
        _ => {}
    }
}

/// The same with the escape key typed again and again while the answer is
/// given, so that the poll the options close with finds one.
fn hand_at_options_and_key(inner: &mut crate::titles::parsec1993::runtime::Adventure, pass: u32) {
    hand_at_options(inner, pass);
    if pass > 148 {
        inner.typed(0x011B);
    }
}

/// The options the program opens ahead of its main loop, a step of the host
/// a pass: the first room is entered in the very step they close in.
#[test]
fn the_options_at_the_start_lead_into_the_first_room() {
    use crate::titles::parsec1993::Api;
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.inner.silent = true;
    let mut steps = 0;
    while !program.inner.options_dissolved() {
        assert!(program.tick(), "the program ends at its options");
        steps += 1;
        assert!(steps < 200, "the options do not dissolve in");
    }
    // A hundred hundredths are 120 ticks.
    assert!((120..=122).contains(&steps), "{steps} steps");
    assert!(!program.inner.effects_busy());
    program.inner.typed(0x011B);
    assert!(program.tick(), "the program ends with its options");
    assert!(!program.inner.options_up(), "the options stay up");
    assert_eq!(program.inner.word(0x2F9C), 0);
    assert!(program.inner.effects_busy(), "no entry in the same step");
}

/// The program with its options up and dissolved in, `steps` steps of the
/// host on, so that the timer's calls fall differently; `None` without
/// the game's files.
fn at_options(steps: u32) -> Option<Program> {
    let dir = motionvm_parsec_testutil::gamedata_telekom2()?;
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.inner.silent = true;
    while !program.inner.options_dissolved() {
        assert!(program.tick(), "the program ends at its options");
    }
    for _ in 0..steps {
        assert!(program.tick(), "the program ends at its options");
    }
    Some(program)
}

/// A key of the host's, without a modifier.
fn host_key(program: &mut Program, key: motionvm_playable::Key, down: bool) {
    let press = motionvm_playable::KeyPress {
        key,
        text: None,
        shift: false,
        ctrl: false,
        alt: false,
    };
    program.inner.key_press(&press, down);
}

/// Steps until the options have closed; how many it took, up to `most`.
fn closes(program: &mut Program, most: u32) -> Option<u32> {
    (0..most).find(|_| {
        assert!(program.tick(), "the program ends with its options");
        !program.inner.options_up()
    })
}

/// A press that is over before the host's next step still counts, and one
/// made while the hand moves on is not lost: at every place of the step
/// between two of the timer's calls.
#[test]
fn a_short_press_of_a_moving_hand_counts() {
    use motionvm_playable::Button;
    for steps in 0..6 {
        let Some(mut program) = at_options(steps) else {
            eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
            return;
        };
        program.inner.pointer_at_hand(160, TO_THE_GAME);
        assert_eq!(closes(&mut program, 12), None, "closed without a press");
        program.inner.button_of(Button::Left, true);
        program.inner.button_of(Button::Left, false);
        let mut left = None;
        for step in 0..12 {
            program.inner.pointer_at_hand(150 + step, TO_THE_GAME);
            assert!(program.tick(), "the program ends with its options");
            if !program.inner.options_up() {
                left = Some(step);
                break;
            }
        }
        assert!(left.is_some(), "{steps} steps on: the press was lost");
    }
}

/// The keys as the host has them: one into the ring, one that is a button,
/// one that moves the pointer.
#[test]
fn the_keys_of_the_host_reach_the_program() {
    use crate::titles::parsec1993::Api;
    use motionvm_playable::Key;
    // Escape goes the BIOS's way into the ring.
    let Some(mut program) = at_options(0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    program.inner.pointer_at_hand(160, TO_THE_GAME);
    assert_eq!(closes(&mut program, 6), None);
    host_key(&mut program, Key::Escape, true);
    host_key(&mut program, Key::Escape, false);
    assert!(closes(&mut program, 6).is_some(), "Escape does not close");
    // The space bar is the left button.
    let mut program = at_options(0).expect("the files are there");
    program.inner.pointer_at_hand(160, TO_THE_GAME);
    assert_eq!(closes(&mut program, 6), None);
    host_key(&mut program, Key::Space, true);
    assert!(
        closes(&mut program, 6).is_some(),
        "the space bar does not press"
    );
    // An arrow moves the pointer while it is down, faster and faster.
    let mut program = at_options(0).expect("the files are there");
    let place = |program: &Program| (program.inner.word(0x278), program.inner.word(0x27A));
    let from = place(&program);
    host_key(&mut program, Key::Right, true);
    let mut across = vec![from.0];
    for _ in 0..40 {
        assert!(program.tick());
        across.push(place(&program).0);
    }
    assert!(across.windows(2).all(|pair| pair[0] <= pair[1]));
    assert!(
        across[40] - across[20] > across[20] - across[0],
        "{across:?}"
    );
    assert_eq!(place(&program).1, from.1);
    host_key(&mut program, Key::Right, false);
    for _ in 0..3 {
        assert!(program.tick());
    }
    let rest = place(&program);
    assert_eq!(closes(&mut program, 12), None);
    assert_eq!(place(&program), rest, "the pointer goes on");
}

/// The pointer is where the hand is, held between its limits, and where
/// the program puts it until the hand moves again; the host is told.
#[test]
fn the_pointer_follows_the_hand() {
    use crate::titles::parsec1993::Api;
    let Some(mut program) = at_options(0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let place = |program: &Program| (program.inner.word(0x278), program.inner.word(0x27A));
    for (hand, want) in [
        ((37, 141), (37, 141)),
        ((38, 141), (38, 141)),
        ((-5, 400), (0, 0xC2)),
        ((4_000, -1), (0x13A, 0)),
        ((40_000, 7), (0x13A, 7)),
    ] {
        program.inner.pointer_at_hand(hand.0, hand.1);
        assert_eq!(closes(&mut program, 3), None);
        assert_eq!(place(&program), want);
    }
    assert_eq!(program.inner.take_jump(), None);
    program.inner.pointer_at_hand(10, 10);
    program.inner.placed(100, 50);
    assert_eq!(program.inner.take_jump(), Some((100, 50)));
    assert_eq!(program.inner.take_jump(), None);
    assert_eq!(closes(&mut program, 6), None);
    assert_eq!(place(&program), (100, 50), "the hand took it back");
}

/// A key goes into the ring once, when it goes down, and the modifiers are
/// in the byte the BIOS keeps of them.
#[test]
fn a_key_is_typed_once_with_its_modifiers() {
    use motionvm_playable::{Key, KeyPress};
    let Some(mut program) = at_options(0) else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    // `102Ch:0712h`, where the ring is written, and `0040h:0017h`.
    let written = |program: &Program| program.inner.megabyte()[0x1_0000 + 0x2C0 + 0x712];
    let shift = |program: &Program| program.inner.megabyte()[0x417];
    let before = written(&program);
    let mut press = KeyPress {
        key: Key::Letter(b'Q'),
        text: Some('q'),
        shift: false,
        ctrl: false,
        alt: false,
    };
    program.inner.key_press(&press, true);
    assert_eq!(written(&program), (before + 2) & 0x3E);
    program.inner.key_press(&press, false);
    assert_eq!(written(&program), (before + 2) & 0x3E, "typed on release");
    for (held, want) in [
        ((true, false, false), 2),
        ((false, true, false), 4),
        ((false, false, true), 8),
    ] {
        (press.shift, press.ctrl, press.alt) = held;
        program.inner.key_press(&press, true);
        assert_eq!(shift(&program), want);
    }
}

/// The linear address the far pointer at `ds + cell` of a megabyte comes
/// to.
fn far_in(mem: &[u8], ds: usize, cell: usize) -> usize {
    let word = |at: usize| usize::from(u16::from_le_bytes([mem[at], mem[at + 1]]));
    (word(ds + cell + 2) << 4) + word(ds + cell)
}

/// Room 16 links a region of its own data segment into the pointer's list
/// and takes it out again: the regions behind it stay in the list, and the
/// list is what it was once the room is left.
#[test]
fn a_room_s_own_region_is_linked_and_taken_out() {
    use crate::titles::parsec1993::{Api, Far};
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    // The far pointers from the head at `[0288h]` on.
    let list = |program: &mut Program| {
        let mut at = program.inner.ds(0x288);
        let mut list = Vec::new();
        loop {
            let next = Far {
                off: program.inner.far_word(at),
                seg: program.inner.far_word(at.at(2)),
            };
            if next == Far::NULL {
                return list;
            }
            list.push(next);
            at = next;
            assert!(list.len() < 100, "the list has no end");
        }
    };
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.past_options();
    assert!(first_turn(&mut program), "no first turn");
    // The panel's regions, in segment `1980h`, are there in every room; the
    // others come with the room.
    let panel = |list: &[Far]| list.iter().filter(|r| r.seg == 0x1980).count();
    let own = Far {
        seg: 0x1AED,
        off: 0,
    };
    for (room, linked) in [(0, false), (16, true), (5, false)] {
        program.go(room, None);
        for _ in 0..900 {
            assert!(program.tick(), "the program ends");
        }
        assert_eq!(program.inner.word(0x2F9C), room);
        let now = list(&mut program);
        assert_eq!(panel(&now), 17, "room {room}");
        assert_eq!(now.contains(&own), linked, "room {room}");
        assert!(now.len() > 17, "room {room} has no regions");
    }
    assert!(program.inner.stray_bytes().is_empty());
}

/// A room's own line, which lies in the room's own data segment, stands in
/// the picture.
#[test]
fn a_room_s_own_line_is_shown() {
    use crate::titles::parsec1993::{Api, Far};
    let Some(dir) = motionvm_parsec_testutil::gamedata_telekom2() else {
        eprintln!("skipping: no Das Telekommando kehrt zurück gamedata directory");
        return;
    };
    let mut program = super::open(&dir).expect("the program");
    program.choose(Start::New);
    program.past_options();
    assert!(first_turn(&mut program), "no first turn");
    program.go(19, None);
    // `1B06h:0000h`, the first of its lines, shown in a white box.
    let line = Far {
        seg: 0x1B06,
        off: 0,
    };
    assert_eq!(program.inner.far_byte(line), b'D');
    while program.inner.word(0x2F9C) != 19 || program.inner.effects_busy() {
        assert!(program.tick(), "the program ends ahead of room 19");
    }
    for _ in 0..60 {
        assert!(program.tick(), "the program ends");
    }
    // The box, its border and the letters on it.
    let shown = &program.render().pixels;
    let colors = &program.palette().raw;
    let white = (70..90)
        .flat_map(|y| (110..210).map(move |x| usize::from(shown[y * WIDTH + x]) * 3))
        .filter(|&i| colors[i..i + 3].iter().all(|&part| part >= 60))
        .count();
    assert!((700..1_900).contains(&white), "{white} pixels of the box");
}

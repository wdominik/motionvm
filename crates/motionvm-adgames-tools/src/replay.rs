//! A recorded run, replayed through the front door.

use crate::Replay;
use motionvm_adgames::Front;
use motionvm_adgames_engine::Game;
use motionvm_adgames_engine::input::{Action, ChildKey, Event};
use motionvm_adgames_engine::{HEIGHT, WIDTH};
use motionvm_adgames_formats::palette::rgb888;
use motionvm_playable::{AudioConfig, LocalDateTime, PcmSink, Playable, StartConfig};
use motionvm_render::write_indexed_png;
use std::io::Write;
use std::num::NonZeroU32;
use std::path::Path;

/// The recorded input in `text`: one event a line, `#` starting a comment.
///
/// `T move X Y` moves the pointer to a 320×200 position, `T click left|right`
/// presses a button and lets it go two ticks later, `T key NAME` types a key
/// (`esc`, `enter`, `backspace`, `space`, `f1`, `f4`, `f5`, `alt-q`, or a
/// letter or digit), and `T keydown|keyup NAME` holds or lets go of a key the
/// child programs read (`esc`, `space`, `r`, `alt`, `x`, `control`). Ticks
/// count from zero and never go back; events of one tick keep their order.
/// Anything else is refused rather than read as something near it.
pub(crate) fn parse(text: &str) -> Result<Vec<Event>, String> {
    let mut events = Vec::new();
    let mut previous = 0;
    for (index, line) in text.lines().enumerate() {
        let words: Vec<_> = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        if words.is_empty() {
            continue;
        }
        let invalid = || format!("line {}: {line:?} is not an event", index + 1);
        let tick = words[0].parse::<u32>().map_err(|_| invalid())?;
        if tick < previous {
            return Err(invalid());
        }
        let mut release = |action| -> Result<(), String> {
            let tick = tick.checked_add(2).ok_or_else(invalid)?;
            events.push(Event { tick, action });
            Ok(())
        };
        let action = match words.as_slice() {
            [_, "move", x, y] => {
                let x = x.parse::<i32>().map_err(|_| invalid())?;
                let y = y.parse::<i32>().map_err(|_| invalid())?;
                if !(0..320).contains(&x) || !(0..200).contains(&y) {
                    return Err(invalid());
                }
                Action::Move { x, y }
            }
            [_, "click", "left"] => {
                release(Action::LeftRelease)?;
                Action::LeftClick
            }
            [_, "click", "right"] => {
                release(Action::RightRelease)?;
                Action::RightClick
            }
            [_, edge @ ("keydown" | "keyup"), name] => Action::ChildKey {
                key: match *name {
                    "esc" => ChildKey::Escape,
                    "space" => ChildKey::Space,
                    "r" => ChildKey::Restart,
                    "alt" => ChildKey::Alt,
                    "x" => ChildKey::X,
                    "control" => ChildKey::Control,
                    _ => return Err(invalid()),
                },
                held: *edge == "keydown",
            },
            [_, "key", "f1"] => Action::Help,
            [_, "key", "f4"] => Action::Inventory,
            [_, "key", "f5"] => Action::SaveMenu,
            [_, "key", "alt-q"] => Action::Quit,
            [_, "key", key] => Action::Key(match *key {
                "esc" => '\u{1b}',
                "enter" => '\r',
                "backspace" => '\u{8}',
                "space" => ' ',
                _ if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() => {
                    char::from(key.as_bytes()[0])
                }
                _ => return Err(invalid()),
            }),
            _ => return Err(invalid()),
        };
        events.push(Event { tick, action });
        previous = tick;
    }
    // A release can fall after later lines; a stable sort keeps one tick's
    // events in the order they were written.
    events.sort_by_key(|event| event.tick);
    Ok(events)
}

/// Counts the sound frames the game renders.
struct Count(usize);

impl PcmSink for Count {
    fn write(&mut self, frames: &[[i16; 2]]) {
        self.0 += frames.len();
    }
}

/// Replays `replay`: the game opened and started as a window starts it, the
/// recorded input handed over after the tick before its own, a trace line
/// written at each tick's first completed frame.
pub(crate) fn run(replay: &Replay) -> Result<(), String> {
    let events = match &replay.input {
        Some(path) => {
            parse(&std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?)?
        }
        None => Vec::new(),
    };
    let mut front = Front::open_at(&replay.data, replay.location).map_err(|e| e.to_string())?;
    let saves = replay
        .saves
        .clone()
        .unwrap_or_else(|| replay.out.join("saves"));
    front.set_saves(&saves).map_err(|e| e.to_string())?;
    if let Some(ticks) = replay.bios_ticks {
        front.pin_bios_ticks(ticks);
    }
    let time = replay.time;
    let local = LocalDateTime::from_ymd_hms_nano(
        2000,
        1,
        1,
        time.hour,
        time.minute,
        time.second,
        u32::from(time.centisecond) * 10_000_000,
    )
    .map_err(|e| e.to_string())?;
    let mut config = StartConfig::new(
        local,
        front.launch_switches(),
        [("wahnsinn", replay.wahnsinn)],
    )
    .map_err(|e| e.to_string())?;
    config.audio = AudioConfig {
        render_rate: front
            .preferred_audio_rate()
            .ok_or("the game names its rate")?,
        quantum_frames: NonZeroU32::new(replay.quantum.unwrap_or(u32::MAX))
            .ok_or("--quantum 0: a step renders at least one frame")?,
    };
    std::fs::create_dir_all(&replay.out).map_err(|e| e.to_string())?;
    let trace_path = replay.out.join("trace.jsonl");
    let mut trace = std::io::BufWriter::new(
        std::fs::File::create(&trace_path).map_err(|e| format!("{}: {e}", trace_path.display()))?,
    );
    let mut sound = Count(0);
    front
        .start(&config, &mut sound)
        .map_err(|e| e.to_string())?;
    let hand_over = |front: &mut Front, tick: u32| {
        for event in events.iter().filter(|event| event.tick == tick) {
            front.input(event.action);
        }
    };
    hand_over(&mut front, 0);
    let mut tick = 0;
    while tick < replay.ticks {
        front.step(&mut sound).map_err(|e| e.to_string())?;
        if !front.captured() {
            continue;
        }
        tick += 1;
        let state = front.game().inspect();
        let wanted = (replay.every > 0 && tick.is_multiple_of(replay.every))
            || replay.frames.contains(&tick)
            || tick == replay.ticks
            || state.quit;
        write_line(&mut trace, tick, front.game(), sound.0).map_err(|e| e.to_string())?;
        sound.0 = 0;
        if wanted {
            write_png(front.game(), &replay.out.join(format!("t{tick:05}.png")))?;
        }
        if front.finished() {
            break;
        }
        hand_over(&mut front, tick);
    }
    trace.flush().map_err(|e| e.to_string())?;
    for note in front.diagnostics() {
        eprintln!("{note}");
    }
    let state = front.game().inspect();
    println!(
        "tick {tick}: game tick {}, intro {}, room {}",
        state.game_ticks, state.intro_case, state.location
    );
    Ok(())
}

/// One trace line: the game's state at tick `tick`, with the sound frames
/// rendered since the line before.
fn write_line(
    out: &mut impl Write,
    tick: u32,
    game: &Game,
    sound_frames: usize,
) -> std::io::Result<()> {
    let s = game.inspect();
    let or_null = |value: Option<String>| value.unwrap_or_else(|| "null".to_owned());
    writeln!(
        out,
        "{{\"elapsed_ticks\":{tick},\"game_ticks\":{},\"last_animation_tick\":{},\
         \"elapsed_time_units\":{},\"location\":{},\"intro_case\":{},\"intro_deadline\":{},\
         \"fade\":{},\"blocked\":{},\"dialogue_id\":{},\"dialogue_line\":{},\"dialogue_lock\":{},\
         \"cursor\":{},\"opening\":{},\"name_bytes\":{:?},\"actor_base\":{},\"mouse\":[{},{}],\
         \"money\":{},\"atm_phase\":{},\"atm_submissions\":{},\"scene_fire\":{},\
         \"walk_fire\":{},\"arrive_fire\":{},\"swap_fire\":{},\"hotspot\":{},\
         \"inventory_open\":{},\"modal_page\":{},\"audio_frames\":{sound_frames},\
         \"voc_playing\":{},\"quit\":{},\"exit_complete\":{},\"bios_ticks\":{},\
         \"child\":{},\"child_seed\":{},\"child_ticks\":{},\"child_result\":{},\
         \"flags\":{:?},\"inventory\":{:?},\"frames\":{:?},\"drawn\":{:?}}}",
        s.game_ticks,
        s.last_animation_tick,
        s.elapsed_time_units,
        s.location,
        s.intro_case,
        s.intro_deadline,
        s.fade,
        s.blocked,
        s.dialogue_id,
        s.dialogue_line,
        s.dialogue_lock,
        s.cursor,
        s.opening,
        s.name_bytes,
        s.actor_base,
        s.mouse[0],
        s.mouse[1],
        s.money,
        s.atm_phase,
        s.atm_submissions,
        s.scene_fire,
        s.walk_fire,
        s.arrive_fire,
        s.swap_fire,
        s.hotspot,
        s.inventory_open,
        or_null(s.modal_page.map(|page| page.to_string())),
        s.voc_playing,
        s.quit,
        s.exit_complete,
        s.bios_ticks,
        or_null(s.child.map(|kind| kind.to_string())),
        or_null(s.child_seed.map(|seed| seed.to_string())),
        or_null(s.child_ticks.map(|ticks| ticks.to_string())),
        or_null(s.child_result.map(|result| result.to_string())),
        s.flags.as_slice(),
        s.inventory.as_slice(),
        s.frames.as_slice(),
        s.drawn,
    )
}

/// The frame on screen, as an indexed PNG through the DAC it is shown with:
/// the index is kept, so two runs compare pixel for pixel and palette for
/// palette.
fn write_png(game: &Game, path: &Path) -> Result<(), String> {
    let frame = game.displayed_frame();
    let mut pixels = vec![0; WIDTH * HEIGHT];
    frame.copy_rows(&mut pixels);
    let palette = (0..=255)
        .flat_map(|index| rgb888(frame.palette, index))
        .collect();
    write_indexed_png(path, 320, 200, &pixels, palette, None)
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
#[path = "replay_tests.rs"]
mod tests;

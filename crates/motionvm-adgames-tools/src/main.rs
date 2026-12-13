//! `motionvm-adgames-tools` — run *Crazy Circus* headless through its front
//! door, the way the window drives it, with recorded input handed over at
//! the timer ticks it was recorded at.
//!
//! ```text
//! motionvm-adgames-tools replay <gamedata> --ticks N [--input FILE] [--out DIR] …
//! ```
//!
//! What a run leaves in `--out`: `trace.jsonl`, one line of the game's state
//! per tick at the first frame completed after it; the frames asked for, as
//! indexed PNGs, `t00042.png` for tick 42; and, under `saves/crazy/`, the
//! saves the run wrote.

mod replay;

use motionvm_adgames_engine::dos_clock::DosTime;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn main() {
    if let Err(e) = run() {
        eprintln!("motionvm-adgames-tools: {e}");
        std::process::exit(1);
    }
}

const USAGE: &str = "\
usage: motionvm-adgames-tools replay <gamedata> --ticks N [options]

  --input FILE        recorded input, one event a line: `T move X Y`,
                      `T click left|right`, `T key NAME`, `T keydown|keyup NAME`
  --out DIR           where the trace, frames and saves go (default ./out)
  --saves DIR         where saves are read and written: the game's own
                      directory under it, crazy/ (default OUT/saves)
  --frame T           also write the frame of tick T (repeatable)
  --every M           also write every M-th tick's frame
  --time HH:MM:SS     the civil time the game starts at (default midnight)
  --bios-ticks N      the BIOS tick count at startup, when it does not
                      follow the time
  --wahnsinn          skip the question from the manual
  --location N        start in room N, past the intro
  --quantum FRAMES    split each step's sound into pieces this long, which
                      changes nothing the game does";

/// What a `replay` was asked for.
#[derive(Debug)]
struct Replay {
    data: PathBuf,
    ticks: u32,
    input: Option<PathBuf>,
    out: PathBuf,
    saves: Option<PathBuf>,
    frames: BTreeSet<u32>,
    every: u32,
    time: DosTime,
    bios_ticks: Option<u32>,
    wahnsinn: bool,
    location: Option<u32>,
    quantum: Option<u32>,
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("replay") => replay::run(&parse(args)?),
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(USAGE.to_owned()),
    }
}

/// The `replay` arguments.
fn parse(mut args: impl Iterator<Item = String>) -> Result<Replay, String> {
    let data = PathBuf::from(args.next().ok_or("replay: which game directory?")?);
    let mut replay = Replay {
        data,
        ticks: 0,
        input: None,
        out: PathBuf::from("out"),
        saves: None,
        frames: BTreeSet::new(),
        every: 0,
        time: DosTime::MIDNIGHT,
        bios_ticks: None,
        wahnsinn: false,
        location: None,
        quantum: None,
    };
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        let number = |text: String| {
            text.parse::<u32>()
                .map_err(|_| format!("{flag} {text}: not a count"))
        };
        match flag.as_str() {
            "--ticks" => replay.ticks = number(value()?)?,
            "--input" => replay.input = Some(value()?.into()),
            "--out" => replay.out = value()?.into(),
            "--saves" => replay.saves = Some(value()?.into()),
            "--frame" => {
                replay.frames.insert(number(value()?)?);
            }
            "--every" => replay.every = number(value()?)?,
            "--time" => {
                replay.time = DosTime::parse(&value()?).map_err(|e| e.to_string())?;
            }
            "--bios-ticks" => replay.bios_ticks = Some(number(value()?)?),
            "--wahnsinn" => replay.wahnsinn = true,
            "--location" => replay.location = Some(number(value()?)?),
            "--quantum" => replay.quantum = Some(number(value()?)?),
            _ => return Err(format!("{flag}: no such option\n\n{USAGE}")),
        }
    }
    if replay.ticks == 0 {
        return Err("replay: --ticks is needed, and more than zero".to_owned());
    }
    Ok(replay)
}

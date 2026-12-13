[← Documentation index](README.md)

# motionvm-adgames-tools

*The command-line replayer, built from a checkout. It plays Crazy Circus without a window from recorded input and writes down what the game did, tick by tick; what the game's files are is documented under [formats](README.md#formats).*

`motionvm-adgames-tools` runs the game the way the window runs it — opened
from the CD's `CRAZY-CD` folder, started with a time of day and the
`WAHNSINN` switch, stepped through the same front door — and hands it input
from a file instead of a mouse and a keyboard. What comes out is the
material a run of the original is compared with: the game's state on every
timer tick, the pictures asked for, and the saves the run wrote.

The release archives carry only `motionvm`, so the tool is run from a
checkout:

```sh
cargo run --release -p motionvm-adgames-tools -- replay /path/to/CRAZY-CD --ticks 600
```

or `just tools-adgames replay /path/to/CRAZY-CD --ticks 600`.

## `replay <gamedata> --ticks N [options]`

Plays `N` timer ticks of the game, at the rate the program programs the
PIT to, and stops early when the game quits. The options:

| Option | What it does |
|---|---|
| `--input FILE` | The recorded input, below |
| `--out DIR` | Where the trace, the pictures and the saves go; `out` by default |
| `--saves DIR` | Where saves are read and written: the game's own directory under it, `crazy/`, as the window keeps it; `OUT/saves` by default |
| `--frame T` | Also write the picture of tick `T`; may be given more than once |
| `--every M` | Also write every `M`-th tick's picture |
| `--time HH:MM:SS` | The time of day the game starts at, which the program reads from DOS; midnight by default |
| `--bios-ticks N` | The BIOS tick count at start, for repeating a run of the original whose count is known; otherwise it follows the time |
| `--wahnsinn` | Starts the game past the question from the manual, as the original's `WAHNSINN` argument does |
| `--location N` | Starts in room `N` past the intro, entered while the game boots, where its own menu would select a room — a start the window does not offer ([departures](departures.md)) |
| `--quantum FRAMES` | Hands the sound over in pieces this long; it changes nothing the game does, which is what the option is for |

The picture of the last tick is always written.

### The input file

One event a line, `#` starting a comment, the tick first. Ticks count from
zero and never go back; events of one tick keep the order they are written
in, and each is handed to the game after the tick before it has been
captured — the moment the original's keyboard and mouse interrupts would
have delivered it.

| Line | Event |
|---|---|
| `T move X Y` | The pointer to `(X, Y)` on the 320×200 screen |
| `T click left`, `T click right` | The button pressed, and let go two ticks later |
| `T key NAME` | A key typed: `esc`, `enter`, `backspace`, `space`, `f1`, `f4`, `f5`, `alt-q`, or a letter or a digit |
| `T keydown NAME`, `T keyup NAME` | A key the child programs read held or let go: `esc`, `space`, `r`, `alt`, `x`, `control` |

Anything else is refused with its line number rather than read as
something near it.

### What a run leaves

- `trace.jsonl`: one line per tick, taken at the first frame completed
  after the tick — the game clock, the room and the intro case, the
  conversation and the cursor, the pointer, the money, the timers that fire,
  the child program and its result, the flag block, the inventory, the
  objects drawn, and the sound frames rendered since the line before.
- `t00042.png` and the like: the frame on screen at that tick as an indexed
  PNG through the DAC it is shown with, so two runs compare pixel for pixel
  and palette for palette.
- `saves/crazy/`: `CRAZY0.SAV` … `CRAZY9.SAV` and `SAVED.FIL`, as the
  program writes them ([saves](formats/saves.md)).

## See also

- [Verification](verification.md) — what the replays are compared with
- [Formats](README.md#formats) — what the game's files are

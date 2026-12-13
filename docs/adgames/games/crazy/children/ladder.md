[← Documentation index](../../../README.md)

# The ladder game

*Crazy Circus (1995) — `SUB1/VLADDER.EXE`, read from its disassembly and shipped tables ([conventions](../../../README.md#addresses)).*

`SUB1/VLADDER.EXE` gives the player a spare tile and five boards of
9 × 5 tiles. Inserting the spare shifts a row or column and puts the
expelled tile on the cursor. The game tests for a path after the shift.
It makes no audio calls.

## Program layout

The executable has 43 254 bytes and SHA-256
`f6578feb2a1ee167500ebf50db1274a3776569da0c1738e35db924c52a88194c`.
Its LE header is at file offset `0x2998`. Pages of 4 096 bytes start
at `0x4200`.

| VLADDER object | Preferred base | File start | Virtual size | Initialized pages |
|---|---|---|---|---:|
| Code | `0x10000` | `0x4200` | `0x5657` | 6 |
| Data and BSS | `0x20000` | `0xA200` | `0x147A0` | 1 |

The entry at object 1 offset `0x30D0` jumps over runtime text with
`EB 78` to `0x1314A`. Startup calls `__CMain` at `0x1335C`. Its call at
`0x144F2` reaches game entry `0x1194C`.

`VLADDER.MAP` (SHA-256
`29ae1884775d00448f284743785e7bdd566d435067fa8c2144e297333d472a25`)
supplies names and possible boundaries. Calls and returns in the
executable delimit the routines. The disassembly distinguishes 30 code
ranges and 20 initialized tables, keeping the scroll jump table and
embedded runtime text out of the instruction stream.

| Routine | Range, end exclusive | Work |
|---|---|---|
| `BACK_TRACK` | `0x10E20..0x10F32` | Recursive path search |
| `FadeIn_`, `FadeOut_` | `0x10F34..0x10F8C`, `0x10F8C..0x10FF1` | Four retraces per level |
| `DrawMouse_` | `0x1104C..0x110D1` | Spare tile cursor |
| `PaintFrame_` | `0x110D4..0x11452` | Board and scroll offsets |
| Four scroll routines | `0x11454..0x115A4` | Shift a row or column and exchange the spare |
| `SearchPath_` | `0x115A4..0x11741` | Mutual connection masks and search call |
| `InitLab_` | `0x11744..0x11838` | Initialize a level |
| `DrawSteps_` | `0x11838..0x11928` | Two decimal move digits |
| `main_` | `0x1194C..0x126CE` | Input, updates, drawing, waits and result |
| `DrawComponent` | `0x126F0..0x12736` | Transparent column-major drawing |
| Timer IRQ and setup | `0x12740..0x12781`, `0x127BC..0x1280E` | PIT counter and saved handler |
| Keyboard IRQ and setup | `0x12810..0x1285A`, `0x1287C..0x128B8` | Held and latched keys |
| `MouseState` | `0x128C2..0x128E8` | `INT 33h` function 3, CX divided by two |
| `rand` | `0x13094..0x130BE` | Unsigned linear congruential generator for blinking |

## Boards and tiles

| Data displacement | Contents |
|---|---|
| `0x10..0x5F` | Start and end coordinates |
| `0x60` | Initial spare tiles |
| `0x68` | Five signed step limits, all `-1` |
| `0x7C` | Five 9 × 5 boards in row order |
| `0x184..0x217` | Direction tables |
| `0x22F` | Rotation table |
| `0x240` | Five actor sequences of four frames each |

`VLADDER.BMS` holds 49 offsets into the column-major pixels of
`BITMAPS.RSC`. `VGA.PAL` supplies 768 DAC bytes. Bitmap 22 is the
background. Bitmaps 0–15 serve as both board tiles and spares.

Connection bits 1, 2, 4 and 8 mean up, left, down and right.
`SearchPath_` builds mutual edges in four passes. `BACK_TRACK` tries
right, down, left and up in that order, negates visited masks and keeps
the backtracking state. Only the level's destination counts as success.
A successful insertion advances the actor animation. Levels 0–3 show
the connected board before initializing the next one. Level 4 sets up
the final result.

## Input and movement

The keyboard interrupt stores set-1 makes in both the held and permanent
arrays. Breaks clear only the held array. The loop checks permanent
Escape and Alt+X before copying 127 held bytes, then reads Space and R
from the copy. A Space press released before the copy gives no rotation.
A release latch allows one rotation per held Space or right button.
Exactly mouse mask 1 inserts and exactly 2 rotates. A chord alone does
neither.

An insertion takes a fresh left press outside the initial, connected and
exiting states. The coordinate tests are signed and division truncates
toward zero. The left and right edges take rows 1 and 3. The top and
bottom take columns 1, 3, 5 and 7. Each insertion decrements the signed
limit and increments the move count with 32-bit wraparound. It shows
offsets of 4, 8 and 12 pixels in the chosen direction. On the following
iteration the scroll routine exchanges the expelled tile with the spare
and the game tests the new graph.

**A second click can redirect a shift.** At `0x11C03..0x11C30` a new
left press replaces the selected row or column before the edge test,
even during a scroll. For example, `(200,190)` gives row 13 during a
pending horizontal shift. The disassembly shows `ScrollLeft` at
`0x114AB..0x114DD` then reading and writing neighboring BSS beyond the
45-byte `achLab` board. motionvm stops the game there with an error
([departures](../../../departures.md#the-child-programs)).

## Drawing

`DrawComponent` skips index zero and advances 200 destination bytes per
column. Tiles go at `(171 + 12*x, 34 + 12*y)`. During a shift the scroll
direction determines the row or column traversal. The board precedes
the rotation check and the cursor follows it. After the tiles the order
is actor, markers, mouth, digits, smile, eyes and cursor.

The eyes start with seed 1. Each running iteration updates the seed to
`seed * 0x41C64E6D + 0x3039` modulo 2³² and takes
`(seed >> 16) & 0x7FFF`. Blocking fade and result waits make no draws
from the generator.

## Clock and results

`InitLab_` and bitmap loading precede timer installation, so the first
counter reads see zero in BSS. Keyboard installation, VGA setup and
palette loading follow it. PIT channel 0 uses mode `0x36` and divisor
`0x4000`. Each IRQ increments the child's wrapping dword counter,
including during waits. The child clock therefore runs faster than
18 Hz. Only every fourth IRQ calls the saved handler. On launch from
the adventure this is the parent's AIL interrupt routine, which keeps
its periods and accumulator. Measurements under DOSBox-X show the parent
clock slowing down while the child runs.

Fade-in uses levels 0 through 16 and fade-out 15 through 0. Each level
holds the indexed image still for four `WaitBlankingStart` calls and
scales each DAC component by `(component & 63) * level >> 4`. The first
fade resets only `old_time`. The hardware counter keeps running.

| Test | Elapsed child ticks |
|---|---|
| Allow initial input | `> 292` |
| Advance an animation frame | `>= 10` |
| Connected or final state | `> 360` |
| Finish the last blocking wait | `>= 216` |

The test for the next board reads the previous iteration's
`level_elapsed` before recomputing it. Only a fifth solved board followed
by the final wait and fade-out returns 0. Escape and Alt+X return 2
after fade-out. Startup has error returns 10, 11 and 12 for a missing
mouse or resource files. The adventure translates child results separately.

## Open questions

What the original does after a second click carries a shift off the board
is recorded in the
[open questions](../../../open-questions.md#the-child-programs).

## See also

- [Child program launcher](launcher.md) — clocks and result translation
- [Location 19](../locations/loc-19.md) — the office's ladder call

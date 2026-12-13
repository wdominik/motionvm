[← Documentation index](../../../README.md)

# The memory game

*Crazy Circus (1995) — `SUB3/MEMORY.EXE`, read from its disassembly and shipped tables ([conventions](../../../README.md#addresses)).*

`SUB3/MEMORY.EXE` shows nine objects and then closes the doors over
them. The player answers each question by picking a door. The first
argument determines whether pairs of objects can trade places.

At `0x124FA` a missing argument returns 3. At `0x12516..0x1251E` the
program keeps only AL from `atoi` on argument 1. Zero keeps the objects
still, as in [room 14](../locations/loc-14.md) with argument `0`. Any
nonzero byte enables transfers, as in [room 13](../locations/loc-13.md)
with argument `1`. The launcher translates results separately.

## Program layout

The executable has 44 972 bytes and SHA-256
`da807d0201c7072aee40f9c880c180d4317e81b216ff49747bf83aaa86291cf3`.
`MEMORY.MAP` (SHA-256
`810ace1f270d1a4be83ef9b1e0515a56000e3594ebdfdd59b628f638fbae9278`)
suggests routine and table boundaries. Calls, returns and operand uses
in the program distinguish 26 code ranges and nine initialized data
ranges, excluding padding and embedded runtime text from the code.

The LE header is at file offset `0x28B8`. Pages of 4 096 bytes start at
`0x4600`.

| MEMORY object | Preferred base | File start | Virtual size | Initialized pages |
|---|---|---|---|---:|
| 1 | `0x10000` | `0x4600` | `0x5777` | 6 |
| 2 | `0x20000` | `0xA600` | `0x148E0` | 1 |

The entry `0x136F8` jumps over runtime text to `0x13772`. Startup clears
BSS and calls `__CMain` at `0x13920`. Its call at `0x146DF` reaches
game entry `0x124B4`.

| Routine | Range, end exclusive | Work |
|---|---|---|
| `FadeIn_`, `FadeOut_` | `0x10E20..0x10E78`, `0x10E78..0x10ED2` | Scale the DAC and wait four retraces |
| `DrawMouse_` | `0x10F2C..0x10FA3` | Draw bitmap 107 at the logical mouse position |
| `Init_` | `0x10FA4..0x1108A` | Two passes of 30 swaps each |
| `Elim_` | `0x1108C..0x11109` | Remove ineligible transfers in place, keeping order |
| `Put_Bms_` | `0x1110C..0x124B4` | Counters, board and doors, questions, feedback and transfers |
| `main_` | `0x124B4..0x12D4E` | Arguments, loading, input, display and results |
| `DrawComponent` | `0x12D70..0x12DB6` | Transparent column-major drawing |
| Timer IRQ and setup | `0x12DC0..0x12E01`, `0x12E3C..0x12E8E` | Counter, divisor and saved handler |
| Keyboard IRQ and setup | `0x12E90..0x12EDA`, `0x12EFC..0x12F38` | Held and latched keys |
| `rand_`, `srand_` | `0x13462..0x13486`, `0x13486..0x13496` | Wrapping unsigned linear congruential generator |

## Objects and questions

| Data displacement | Contents |
|---|---|
| `0x10` | Nine initial door states |
| `0x34` | Fourteen transfers, each with source door, destination door, first animation record and record count |
| `0x114` | Nineteen animation records, each with x, y and four bitmap indices |
| `0x2DC` | Nine remaining question identities |
| `0x300` | Nine object records with x, y, identity and door number |
| `0x390` | Nine door positions for drawing |
| `0x3D8`, `0x40C`, `0x414` | Initial counters, flags, answer and transfer state |

`MEMORY.BMS` holds 108 offsets into the column-major images in
`BITMAPS.RSC`. `VGA.PAL` supplies 768 bytes.

| Bitmaps | Use |
|---|---|
| 0–8, 9–17 | Closed and open doors respectively |
| 18–27, 28–38 | Digits and character poses |
| 39–47, 48–56 | Objects and questions |
| 57/58, 59–105 | Answer feedback and transfer frames |
| 106, 107 | Full background and mouse cursor |

At `0x124C2` the program reads one byte at physical BIOS address `0x46C`
and calls `srand` before object initialization. Each draw updates
`state = state * 0x41C64E6D + 0x3039` modulo 2³² and returns
`(state >> 16) & 0x7FFF`. The first 30 pairs of draws swap only the x,
y and door fields between objects. The next 30 pairs swap only their
identities. Draw 121 modulo nine selects the first question.

## One iteration

The loop checks permanent Escape and Alt+X before copying 127 held-key
bytes. An Escape make during a blocking fade survives release until the
next check. There is no restart or Space action.

The program copies the background, samples the mouse and calls
`Put_Bms_` **before** accepting an answer. A click therefore changes
state after the board and question are drawn. The program draws the
cursor, displays the page at retrace and checks the fade and result
conditions. `Put_Bms_` reads the digits before updating the counters.

### Revealing and hiding the objects

Each signed elapsed count greater than 32 reveals one object and resets
the old time. With all nine visible, the memorization counter decreases
only when elapsed time exceeds `(counter + 1) * 72` and is less than
1080. Memorization ends above 1080. The doors close in index order,
one at a time when elapsed time exceeds 10. The character and question
transition distinguishes `< 1210`, `1210..1280` and `> 1280`.

Questions count down from eight with the same strict 72-tick test.
Only elapsed time **greater than 576** counts as a wrong answer. A
timeout sets the displayed time to zero, resets the question start and
chooses from the remaining pool without removing a question.

### Answering

An answer requires state zero, positive question time, active question
mode and no transfer in either direction. The button mask must be exactly
1 and the preceding mask byte zero. The tests at `0x12779..0x12B72` run
in this order, excluding all edges.

| Door | x, exclusive | y, exclusive |
|---:|---|---|
| 0 | 72–96 | 54–74 |
| 1 | 127–151 | 53–71 |
| 2 | 179–202 | 41–59 |
| 3 | 69–92 | 101–118 |
| 4 | 150–173 | 103–121 |
| 5 | 199–220 | 92–110 |
| 6 | 79–97 | 146–165 |
| 7 | 135–155 | 149–168 |
| 8 | 190–210 | 138–156 |

A click on a boundary or outside gives no answer. A door whose question
is already gone still counts. The program compares the door's current
object identity with the question identity. A match sets state 1, opens
the door, fills the question's place with the last active pool entry and
chooses another index if any remain. A miss sets state 2 and increments
the wrong count.

A click leaves the animation clock running. Success uses poses
`35,36,37,36,35` and failure `29,30,31,30,30` in successive 15-tick
ranges. At elapsed 75 the program restores question state, sets the
selected door to zero, time to eight and the counter to zero, and resets
the question start.

### Transfers

In the moving variant a correct response first compacts the fourteen
transfers in place, retaining in order only pairs with both doors closed.
A wrong response reuses the eligible list. A random eligible transfer
exchanges the two identities immediately and leaves coordinates and door
numbers alone.

Each record plays four frames forward and four backward, advancing once
per ten ticks. The iteration that advances the frame skips drawing the
transfer bitmap. The backward pass uses the previous record and a
reversed frame index. Both passes lock input. Clipping always takes its
bounds from the first transfer record, even when the destination comes
from a later one.

## Timing and results

The timer installer sets PIT mode `0x36` and divisor `0x4000`. Each IRQ
increments `D[13820]`, including during waits. Every fourth IRQ chains
to the saved handler. On the third-show route under DOSBox-X, argument 1
leaves the relocated parent AIL routine at `0x436DF` in the saved vector
after installation.

Fade-in displays levels 0 through 16 and fade-out 15 through 0. Each
level waits four retraces with the indexed image frozen, scaling DAC
components by `((source & 63) * level) >> 4`. After the initial fade,
`0x12C7D..0x12C89` sets the old reveal and memorization time to the
current counter.

After displaying the page, both end tests require selected door zero
and question counter zero. Neither tests response state.

| Condition | Raw result |
|---|---|
| No questions left | Wait at least 216 signed ticks, fade out and return **1** |
| Exactly three wrong answers | Wait at least 216 signed ticks, fade out and return **0** |
| Permanent Escape or Alt+X at loop entry | Fade out and return **2** |

The third-show route under DOSBox-X gives result 1 and enters chapter 4.

## Open questions

What is not yet known about the memory's animations is recorded in the
[open questions](../../../open-questions.md#the-child-programs).

## See also

- [Departures](../../../departures.md#the-child-programs) — a sprite or transfer record outside its tables stops the game
- [Location 14](../locations/loc-14.md) — the backstage passage and argument 0
- [Location 13](../locations/loc-13.md) — the circus ring and argument 1
- [Child program launcher](launcher.md) — the parent's clock and return path

[← Documentation index](../../../README.md)

# MPLAY and the construction games

*Crazy Circus (1995) — `SUB4/MPLAY.EXE` and its identical copies in `SUB5`, `SUB6` and `SUB8`, read from the disassembly and measured over the shipped files ([conventions](../../../README.md#addresses)).*

Popcorn, Strudel, Generator and Mini run on the same bytecode interpreter.
`MPLAY.EXE` reads the components and their programs from a TOK file at
`0x10E60`. It interprets statements at `0x13264` and conditions at `0x124BC`.

| Variant | Directory and basename | Components | Decoded instructions | Valid branch targets |
| --- | --- | ---: | ---: | ---: |
| Popcorn | SUB4 / POPCORN | 18 | 1 454 | 222 |
| Strudel | SUB5 / STRUDEL | 33 | 1 179 | 113 |
| Generator | SUB6 / GENERATO | 27 | 395 | 41 |
| Mini, Jenny | SUB8 / MINI | 23 | 1 573 | 65 |
| Mini, Frank | SUB8 / MINIF | 23 | 1 573 | 65 |

The counts cover each entire program as stored on disk. Every jump lands on an
instruction boundary. The counts say nothing about how many branches execute
during play. `MINI` and `MINIF` have identical TOK, LAY, TYP and CPN files.
Their BMS offsets select the artwork for Jenny or Frank.

## The executable

The copies in `SUB4`, `SUB5`, `SUB6` and `SUB8` match byte for byte. Each
occupies 56 634 bytes and has SHA-256
`c12c5a90e1f42c9561cc8a804c3f43f8483da1aa5a415bc5f25ee1794646eb71`. The LE
header is at file offset `0x28B8` and initialized pages begin at `0x5800`.
Object 1 has virtual size `0x7E4B` and eight pages. Object 2 has base `0x20000`,
virtual size `0x4BF50` and one initialized page. The two-byte jump at the entry,
object 1 + `0x5BBC`, reaches the C runtime. Its call at `0x16E2B` enters the
main routine at `0x14A30`.

All 1 412 LE fixups use source kind 7 and flags 0 or `0x10`. The tables for
conditions (`0x12440`), statements (`0x13210`) and speaker choices (`0x13250`)
hold object offsets with object-1 relocations.

## TOK programs

The reader at `0x10E60..0x10F8D` takes a signed 16-bit code length for each
component. Any negative length ends the records. Otherwise a 16-bit unsigned
entry program counter (PC), a 48-byte descriptor and the specified number of
code bytes follow. The reader writes the entry word into an initially zero
DWORD, so it zero-extends the PC. Every shipped entry is 1.

| Descriptor fields in order | Type |
| --- | --- |
| Cell height, cell width, bitmap index and reserved field | Four `i32` values |
| Wire connector offsets | Four pairs of `i16` values |
| Belt connector offsets | Four pairs of `i16` values |

After the terminating length the reader takes 116 bytes.

| Fields in order | Type |
| --- | --- |
| Maximum wires, maximum belts and background bitmap | Three `i32` values |
| Palette filename | 80 bytes |
| Work area left, top, right and bottom, then tray x and y | Six `i32` values |

The reader ignores trailing bytes.

## LAY files

The layout reader at `0x14478..0x14628` takes a `u16` wire count and 16 bytes
per wire, a `u16` belt count and 8 bytes per belt, then a `u16` component count.
This last count must be nonzero and match TOK. The following 640 occupancy bytes
run down each column of a 32-column, 20-row grid. One pair of `i32` coordinates
per component follows.

| Connection | Record contents |
| --- | --- |
| Wire | Two `i16` component IDs, two `i8` connector IDs, a fixed byte, four pairs of `i8` waypoint coordinates and padding |
| Belt | Crossed and fixed bytes, two `i16` component IDs and two `i8` connector IDs |

All loaded connections become fixed. A component becomes fixed if both
coordinates are nonnegative. Unplaced components start at `(-1,-1)`. For each
supply the remaining amount is the maximum minus the count with signed 32-bit
wraparound.

The program opens TOK, LAY, palette, BMS and RSC files. It has no reader for the
TYP and CPN annotations. The shipped main program and editor have no calls to
the compiled LAY writer `0x14368` or peg picker `0x11AE0`.

## Bitmaps

`0x14B33..0x14DBD` loads `GENERAL.BMS`, inserts a zero-size dummy and loads the
variant BMS. Each shipped `GENERAL.BMS` has 13 images, so variant bitmap 0 is
the dummy and bitmap 1 occupies global slot 14. `BITMAPS.RSC` stores the pixels
in [column-major order](../../../formats/graphics.md).

| Special record | Bitmap index | Component |
| ---: | ---: | --- |
| 1021 | −1 | Wire |
| 1022 | −2 | Peg, one cell square |
| 1023 | −3 | Belt |

## Executing a component

`0x1377C` visits components in ascending index order. A component executes or
draws only when its current x is in `[0,320)` and y in `[0,200)`. An active
component runs until it yields. Starting a later component lets it run on the
same pass. An earlier one waits for the next pass. Moving offscreen during
execution leaves the remaining statements in that run active. Each bitmap
statement checks visibility again.

PCs, positions, flags, counts and comparisons use signed DWORDs. Byte and word
operands keep their own widths. The interpreter consumes the opcode before
dispatch. An unknown nonzero opcode costs just its own byte and execution
continues.

| Opcode | Action |
| ---: | --- |
| 0 | Yield |
| 1 | Store a signed `i16` bitmap index. If positive and on screen, draw it immediately with transparency |
| 2 | Start another component only if its PC is negative |
| 3 | Set this component's PC to −1 and yield |
| 4 / 5 / 6 | Add to, subtract from or assign x with a signed `i16` operand |
| 7 / 8 / 9 | Add to, subtract from or assign y with a signed `i16` operand |
| 10 / 11 | Set the success or failure DWORD to 1 and continue running this component |
| 12 | Stop the speaker for 0. Choices 1–4 select 500, 1000, 1500 and 2000 Hz. Other values do nothing |
| 13 | Assign a signed `i16` PC and yield |
| 14 | Evaluate the condition and consume the target. A taken branch assigns the PC and yields. A false condition continues |
| 15 / 16 | Write two `i16` offsets to a selected wire or belt connector |

Several transparent draws in one iteration contribute pixels in order. Keeping
only the final bitmap changes the image. No shipped program uses opcode 12 or
16, though the interpreter handles both.

### Conditions

Connections are undirected. In each group of three, the first condition requires
an active PC at the other component, the second an inactive PC and the third
accepts either.

| Number | Test in operand order |
| --- | --- |
| 0–2 | Wire connection |
| 3–5 | Belt connection |
| 6–8 | Belt connection with crossed byte zero |
| 9–11 | Belt connection with crossed byte nonzero |
| 12 / 13 | Inactive / active |
| 14 | Compare another component with two immediate coordinates |
| 15–18 | Immediate x against own x with `==`, `!=`, `>`, `<` |
| 19–22 | Immediate y against own y with `==`, `!=`, `>`, `<` |
| 23–26 | Wrapping `other.x - self.x` against an immediate with `==`, `!=`, `<`, `>` |
| 27–30 | Wrapping `other.y - self.y` against an immediate with `==`, `!=`, `<`, `>` |

Unknown conditions consume only their byte and return false. Conditions 0–14
reject `other >= component_count` by signed comparison. The relative coordinate
tests have no such count check.

## Building the machine

A new left press selects or places a component, starts a connection or finishes
one. A new right press cancels the selection or unfinished connection and
returns supplies. Holding a button down never repeats placement. The toolbar
responds to presses for the previous tray page, simulation and the next page.
Control sets the current belt's crossed byte. Loaded connections and placed
components from the layout stay fixed.

Wire endpoints accept an inclusive ±1 box and belt endpoints an inclusive ±4
box. Starting a belt adds 5 to the mouse coordinates. Completing it or selecting
it again uses the raw coordinates. A completed connection is checked against its
previous destination, so it can loop back to its own origin.

Selecting an existing connection first validates the destination. Picking the
origin reverses all four wire waypoints, including unused −1 slots. For a
component, `0x13F63` takes the selection dimensions from the descriptor's raw
bitmap index. Drawing adds the GENERAL base to that index. Placement uses the
descriptor's rectangle of cells and the occupancy bytes independently of sprite
dimensions.

Line drawing at `0x10F90` rejects an endpoint outside the screen. It begins with
half the major-axis length as the error, advances before plotting and thus omits
the first pixel.

## Clocks and simulation

At `0x1519C` the child programs its own PIT divisor `0x4000`. Its interrupt
routine at `0x15120` increments a wrapping DWORD and chains the previous BIOS
handler every fourth interrupt, independently of the adventure clock. The
palette loads immediately. MPLAY has no fade-in or fade-out.

Starting a simulation at `0x13E58` builds a fixed toolbar and tray background
and saves descriptors and coordinates before continuing the mouse branch. The
simulation samples the IRQ tick before executing components and then waits for
signed `(start + 7) <= current`. A cached fresh left press can bypass this wait.
The wait never polls the mouse again. Keyboard interrupts for key presses
continue setting the latch bytes. The main routine then waits for the VGA
display update.

`0x136B4` restores the saved descriptors and coordinates, resets every PC to −1,
rearms the last driver and restores the toolbar images. It leaves the success
and failure flags alone.

## Stopping and returning

After the simulation frame appears, Escape or Alt+X waits for Escape, Alt and X
all to be up before restoring construction. The mouse stop check still follows
this keyboard reset. A fresh left press displays the stop button and polls until
all mouse buttons are up, then restores construction.

Failure also waits for the three keys to come up. It clears only failure and
restores construction. Success survives and takes priority at the next main-loop
head. Escape and Alt+X in the editor exit directly. The raw returns at `0x1507C`
are 11 for success, 12 for failure and 13 for cancellation.

## Speaker

The optional speaker helper divides `0x1234DC` by the frequency as unsigned
values, writes low and high bytes to PIT channel 2 and controls the gate bits at
port `0x61`. The shipped bytecode never calls it.

## Open questions

What is not yet known about the construction games' speaker is recorded in the
[open questions](../../../open-questions.md#the-child-programs).

## See also

- [File inventory](../files.md) — the four copies and the two Mini variants
- [Graphics](../../../formats/graphics.md) — BMS offsets and the pixel layout
- [Minigame launcher](launcher.md) — program arguments and return to the adventure
- [Documentation index](../../../README.md) — the adgames family

[← Documentation index](../../../README.md)

# Launching and returning from child programs

*Crazy Circus (1995) — `CRAZY.EXE` and its children `VLADDER.EXE`, `PUZZLE.EXE`, `MEMORY.EXE`, `MPLAY.EXE` and `MMIND.EXE`, read from their disassembly and measured under DOSBox-X. Addresses are preferred LE addresses in the named program ([conventions](../../../README.md#addresses)).*

The launcher at `0x1AF4C` in `CRAZY.EXE` chooses a program from a
nine-entry jump table. It returns the child's result to the calling room
only after it reloads that room and finishes its fades. Each caller
decides what counts as success. The office accepts 0 from the ladder,
the lockers accept 1 and the four `MPLAY.EXE` calls accept 11.

## Programs and results

| ID | Program | Argument | Caller and return path |
|---:|---|---|---|
| 0 | `SUB1/VLADDER.EXE` | — | Office frame `0x29388` starts chapter 5 on 0. Other results resume the remaining frame checks. |
| 1 | `SUB2/PUZZLE.EXE` | `1` | Entrance `0x1F244` and city `0x3616C` advance the puzzle quest on 1. Otherwise the failure sample plays and chapter progress stays the same. |
| 2 | `SUB3/MEMORY.EXE` | `0` | Backstage `0x250E0` discards the result. |
| 3 | `SUB3/MEMORY.EXE` | `1` | Arena `0x243B1` completes the show on 1. Otherwise it enters backstage before clearing the show lock. |
| 4 | `SUB4/MPLAY.EXE` | `popcorn.tok` | Popcorn `0x22E5E` enables popcorn on 11. Otherwise it shows the returned coin. |
| 5 | `SUB5/MPLAY.EXE` | `strudel.tok` | Kitchen `0x2A565` consumes the mixture on 11, opens page 1 and sets the delay when the page closes. |
| 6 | `SUB6/MPLAY.EXE` | `generato.tok` | Generator `0x212E9` consumes three parts on 11 and enters the arena. |
| 7 | `SUB7/MMIND.EXE` | — | Each of the six lockers in room 42 opens and runs its own effects only on 1. |
| 8 | `SUB8/MPLAY.EXE` | `minif.tok` or `mini.tok` | Tent `0x26B73` or `0x26C74` advances the quest on 11. The full actor-base dword selects the argument. |

`MPLAY.EXE` interprets the TOK files as bytecode. Its speaker statement
has opcode 12. None of the shipped TOK programs contains such a statement,
so none plays those tones.

## Leaving the room

Before launch preparation, `0x1AF5B` sets the attempt byte
`D[69118 + id] = 1`. At `0x1B0FC..0x1B136` the launcher stops and
releases the music. The call at `0x1B136` runs the ordinary fade-out
`0x11580`, 16 levels from 15 down to 0 with four separate retraces per
level. The parent's interrupt chain runs through all 64 retraces. The
launcher clears the palette source before the child starts.

The child takes over input, drawing and the palette. The calling room
waits while the parent and BIOS clocks continue through the child's
interrupt chain. While the child has its IRQ1 handler installed, it
consumes new key presses and releases, including Alt+X and the Control
modifier in `MPLAY.EXE`. Keys already in the parent's queue remain there.

## Mouse reset in the child

With valid launcher arguments, each child resets the mouse after the
parent fade and before opening its resources, installing its timer or
setting video mode 13h. Each reset clears `EAX` with `XOR EAX,EAX`,
executes `INT 33h`, stores the driver status and returns.

| Child | Call | `INT 33h` function 0 routine |
|---|---|---|
| `VLADDER.EXE` | `0x119AE` | `0x128B8` |
| `PUZZLE.EXE` | `0x113B4` | `0x11A08` |
| `MEMORY.EXE`, both arguments | `0x12523` | `0x12F38` |
| `MPLAY.EXE`, all four byte-identical copies | `0x14A80` | `0x15298` |
| `MMIND.EXE` | `0x115CD` | `0x11E98` |

`PUZZLE.EXE` first reads the optional [`OLD.PUZ`](puzzle-storage.md)
and chooses its initial board. A failed open takes the random branch.
Cancellation writes the 16 current bytes before the fade. Success leaves
`OLD.PUZ` untouched.

With the DOSBox-X mouse driver in inherited mode 13h, function 0 sets
the x range to `0..639` and y to `0..199`, clears the current buttons and
centers the driver at `(320,100)`. The games halve `CX` when polling, so
the logical position is `(160,100)`. The parent's separate previous-button
values survive. The reset lasts until another input event, even if a
subsequent resource open fails. Missing resources or a missing mouse
driver have DOS error messages and process return paths.

In `MPLAY.EXE`, Start and Stop draw using temporary coordinates written
at `0x14637..0x14662` and `0x149BD..0x149DB`. Neither routine moves
the driver with `INT 33h` function 4. The next poll replaces the cached
coordinates.

## Clocks during play

The PIT period determines how often IRQ0 runs. Ordinary interrupts
service AIL's `8333/54925` microsecond accumulator. Each child interrupt
increments a wrapping dword and every fourth interrupt calls the saved
parent AIL handler. Only a resulting legacy callback advances the parent
and BIOS counters. The BIOS count resets at midnight with a byte flag
for rollover.

The launcher contains no store that resets the main clock. `0x43D4F`
protects the read of `[0x36C98]` against interrupts and then restores
the flags.

### Ladder timing under DOSBox-X

The measurements use an office save in DOSBox-X with `core=normal` and
`cycles=fixed 20000`. The timing and mouse behavior here apply to
DOSBox-X revision `b6abbd5980a885f5f310a4088c59a8688d1b116c`.

When the preceding mode-3 output is in its low half-period, completing
the child's divisor high-byte write raises an IRQ0 request. The measured
delay from pending request to handler is about 14.4 µs. The first loop
sample occurs about 4.344 ms after the divisor write.

On exit the child restores divisor 65535. Before the parent restores
9943, an AIL service during DOS teardown takes the accumulator from
30745 to 39078. The parent clock continues across this interval.

## Returning to the caller

The loop at `0x1B163..0x1B173` closes file descriptors 0 through 255.
Three calls reopen `con`. These operations leave keyboard state intact.
Only a raw result of 0 changes the attempt byte to 2 at
`0x1B175..0x1B17B`. Room code can write its own status later. A
successful popcorn game ends with status 1.

The parent restores the display, timer, music and room in order.

1. At `0x1B1DC` the call to `0x1002E` reinitializes mode 13h, unchains
   VGA memory and clears video memory. At `0x1B1EB` the call to `0x4013C`
   writes 768 DAC bytes.
2. `0x1B1F0..0x1B217` restores PIT mode `0x36`, writes the saved value's
   low byte and then writes the **signed quotient by `0xFF`** (255) as
   the high byte. Pending interrupts run before music and room setup.
3. `0x1B219` starts the location music. At `0x1B224` the parent calls
   `0x40342` to poll the mouse with `INT 33h` function 3. Changing video
   mode in DOSBox-X resets the ranges but leaves the coordinates and
   buttons alone, so the parent reads the child's current mouse state.
4. `0x1B22B` reloads the current room. Once the load and fades return,
   the caller gets the raw result. A further room transition or modal
   page blocks separately. A delay following that call starts when the
   call returns.

## See also

- [Departures](../../../departures.md#the-child-programs) — a child that cannot start reports an error, and its end costs no time
- [Child programs](README.md) — the games selected by the launcher
- [PUZZLE storage](puzzle-storage.md) — the initial board and short reads
- [The office](../locations/loc-19.md) — how the frame uses the ladder result
- [Timers](../../../engine/timers.md) — the AIL interrupt chain

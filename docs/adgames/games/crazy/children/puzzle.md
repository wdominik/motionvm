[← Documentation index](../../../README.md)

# The sliding puzzle

*Crazy Circus (1995) — `SUB2/PUZZLE.EXE`, read from its disassembly and the shipped files ([conventions](../../../README.md#addresses)).*

The [launcher](launcher.md) starts `SUB2/PUZZLE.EXE`. The child moves a tile
five pixels per displayed frame and commits the swap only after drawing the last
position. Canceling on that frame can therefore save the board as it stood
before the move.

## Program and random seed

`PUZZLE.EXE` occupies 36 406 bytes and has SHA-256
`3d091fcda24f0e1ac3d5a79b9bb4947827c2f91efd872bf35f0cf4de7119158c`. The LE
header is at file offset `0x2998`. Objects 1 and 2 start at file offsets
`0x3800` and `0x8800`. The data object has base `0x20000`. The entry jumps from
object 1 offset `0x248C`. `PUZZLE.MAP` supplies candidate routine names. The
call at `0x13B16` enters `main_` at `0x112E8..0x11823`, with the end exclusive.

The immediate `0x46C` at operand `0x112F5` has no LE fixup. At
`0x112F4..0x11300` the program reads the low BIOS tick byte at linear address
`0x46C` to seed Watcom's generator. Operand `0x1153A` does have a fixup, to
object 2 offset `0x4C0` for `vga.pal`.

Watcom `rand_` at `0x1218E` updates the state with 32-bit wraparound and takes
15 bits from the result.

```text
state = state * 0x41C64E6D + 0x3039
result = (state >> 16) & 0x7FFF
```

## Starting and saving

Argument 1 opens `old.puz` and reads 16 bytes without checking the count. Unread
BSS bytes stay zero and extra bytes have no effect. The blank scan visits
columns first and rows second, keeping the last cell containing 15. If none
matches, the blank coordinates stay zero.

Argument 0 or a failed open with argument 1 takes one random draw modulo 5 and
copies one of five 16-byte tables at object 2 offset `0x10`. For other nonzero
arguments the path depends on the incoming EDI value.

`Save_` at `0x112AC..0x112E7` writes the current 16-byte board to `old.puz`.
Escape and Alt+X call it at `0x11809` before fading out. The solved path leaves
the file untouched.

| Return code | Reason |
| ---: | --- |
| 1 | Solved |
| 2 | Canceled |
| 3 | Missing argument |
| 10 | No mouse |
| 11 | Missing bitmap resource |
| 12 | Missing BMS file |

## One iteration

At `0x11543` the main loop checks IRQ-latched Escape or Alt+X before copying 127
held keyboard bytes into the latch. It copies the background, polls the mouse
through `INT 33h` and calls `Put_Bms_` before examining a new click. One move
can finish in the iteration that starts the next.

A click requires the **whole button DWORD** to equal 1, the previous button byte
to equal zero and the animation byte to equal zero. The mouse poll updates only
the low word of an initially zero DWORD. The previous state retains only its low
byte. Signed division truncates toward zero.

```text
column = (mouse_x - 38) / 40
row    = (mouse_y - 19) / 40
```

The program stores the coordinates and the deltas from blank to click before
checking bounds. It accepts columns and rows 0 through 3 and requires exactly
one step horizontally or vertically from the blank. Positions left of x = 38 or
above y = 19 can still map to column or row zero because of the division.

An accepted click resets both pixel offsets and sets the animation byte. Every
iteration then moves each offset by 5 in the direction of its delta, stopping at
−40 or 40. This update also runs after rejected clicks with animation off. The
click frame still shows the old position. The following frames show
displacements of 5, 10 and so on through 40.

### Drawing and committing

`Put_Bms_` at `0x11040..0x112AC` visits rows before columns and uses the board
bytes directly as sprite IDs. It draws the clicked tile at its offset position.
Only after drawing all tiles does it test whether an animated offset equals −40
or 40. It then swaps the board cells, moves the blank coordinates, clears the
animation byte and calls `Test_`. The earlier cancellation check therefore saves
the old board when an offset of 40 is pending.

`Test_` at `0x11000..0x1103D` sets solved exactly when all 16 bytes equal their
linear indices. The check runs only on a committed move. Loading an already
sorted board alone gives no win. Even when a move completes the puzzle, the loop
handles that iteration's click before checking solved. The winning branch draws
once more without restoring the background first.

## Sprites, clocks and fades

The BMS contains 18 sprites, comprising sixteen 40×40 tiles, a 22×22 cursor and
a 320×200 background. The board begins at `(38,19)`. Drawing uses column-major
order, pitch 200 and palette index zero for transparency. Both draw helpers cap
width and height at the right and bottom edges. The blitter occupies
`0x11844..0x1188A`.

The timer interrupt at `0x11890..0x118D1` increments a 32-bit tick count and
chains the previous `INT 8` every fourth interrupt. Setup writes PIT divisor
`0x4000` and restoration writes `0xFFFF`. Movement follows displayed VGA frames
independently of this count. The puzzle has no timeout.

The first displayed frame fades in through levels 0 to 16 inclusive. Each level
waits four VGA retraces and scales each DAC channel by
`((source & 63) * level) >> 4`. The program then clears the first-fade flag and
records the timer origin.

The solved board stays on screen until the signed wrapping tick difference
reaches 216. Fade-out runs from 15 down to 0 at four retraces per level.
Cancellation takes the same fade immediately after saving.

## See also

- [Puzzle storage](puzzle-storage.md) — the first board and short reads
- [Minigame launcher](launcher.md) — delivery of the raw result
- [Circus entrance](../locations/loc-04-08.md) — the chapter 2 crossing toward town
- [City street](../locations/loc-35.md) — the return crossing

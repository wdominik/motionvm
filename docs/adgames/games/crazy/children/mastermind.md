[← Documentation index](../../../README.md)

# Mastermind at the lockers

*Crazy Circus (1995) — `SUB7/MMIND.EXE`, read from its disassembly and measured over the shipped files ([conventions](../../../README.md#addresses)).*

The lockers in [room 42](../locations/loc-42.md) use `SUB7/MMIND.EXE`.
The child program chooses four distinct secret digits and gives the
player sixteen guesses. Guesses may repeat digits. The executable holds
the initial digit tables and implements the puzzle directly, without a
puzzle scripting language.

## Program image

`MMIND.EXE` is 36 002 bytes, SHA-256
`fc8619c1b6d13ecbabaa659bb8d5b9d93351a2fdf11cc7b1fa33d3c427582b41`.
The LE header is at file offset `0x28B8`. The initialized parts of
objects 1 and 2 start at file offsets `0x3800` and `0x8800`. The child's
data object has preferred base `0x20000`. The LE entry is object 1
offset `0x2608`. The jump at `0x12608` enters C runtime startup, where
the call at `0x135EF` reaches main at `0x115AC`.

## Choosing the digits

At `0x115B7` main reads one byte at address `0x46C` and calls `srand`
at `0x123E6`. The seed is **the low byte of the BIOS tick count**.
The immediate at `0x115B8` has no LE relocation. The same value
`0x46C` at `0x11754` has an object 2 relocation and names `vga.pal`.

Initialization at `0x110FC..0x1116E` starts with the pool
`[0,1,2,3,4,5,6,7,8,9]` and calls the Watcom generator four times.
Each call updates the state to `state * 0x41C64E6D + 0x3039` with
32-bit wraparound and returns `(state >> 16) & 0x7FFF`. Signed division
by the remaining pool size (10, 9, 8, 7) selects a digit. The last
remaining entry replaces the chosen one. For example, seed 118 gives
`[0,4,1,8]`. This is a calculation with a chosen input. The child IRQ
counter has no part in the seed.

The four current guess dwords start at zero. Each of sixteen rows has
four guess dwords and four feedback dwords, also initially zero.

## Mouse and keyboard

The mouse poll `0x11EA2` calls INT 33h function 3, shifts CX right once
and stores the low words of x, y and the buttons. A click requires the
**whole button word to equal 1** and the preceding low byte to be zero.
The program keeps that byte intact. Holding a button does not repeat the
action. Right-only and combined presses do nothing.

The click handler `0x11807` uses the hover flags from the **previous**
cursor update. It increments the selected digit dword, wrapping only at
exactly 10. Only after the click does `0x10F2C..0x110F9` test the
current position, in table order. Each replacement origin participates
in the remaining tests.

| Control | Strict x bounds | Strict y bounds | Cursor origin |
|---|---|---|---|
| Digit 0 | `33 < x < 67` | `65 < y < 94` | `(30,45)` |
| Digit 1 | `76 < x < 111` | `69 < y < 101` | `(74,50)` |
| Digit 2 | `120 < x < 152` | `64 < y < 94` | `(115,43)` |
| Digit 3 | `162 < x < 194` | `70 < y < 98` | `(158,50)` |
| Submit | `62 < x < 80` | `127 < y < 145` | `(48,108)` |

Sprite 55 is the ordinary cursor, 56 and 57 are digit-control states
and 58 is the submit cursor.

The keyboard handler `0x11DF0` keeps held and latched arrays. A make
sets both bytes and a break clears only the held byte. Main tests
latched Esc or Alt+X before copying the held snapshot. A press and
release between frames therefore survives the test. The fade and result
waits omit this cancellation check.

## Scoring a row

Evaluation `0x11170..0x1130E` collects distinct guessed values in
encounter order. For each value present in the secret, it checks the
guess at that value's secret position. A match earns bitmap 53, a
misplaced digit bitmap 54. It sorts exact hits first, then misplaced hits,
then zeros. Four exact hits solve the puzzle. A guess of four zeros can
score only once for a zero in the secret.

## Drawing and display

The 61 sprites comprise ten large digits, ten small digits, 33 mechanism
frames, two feedback marks, four cursors, the pressed submit control and
a 320×200 background. The image data use BMS offsets, a bitmap resource
and a palette. The buffers are column-major with pitch 200. The drawing
helper `0x11CCC` treats pixel zero as transparent.

| Element | Position |
|---|---|
| Large digits | (48, 45), (90, 45), (133, 45), (176, 45) |
| Previous guesses | From (227, 47), column stride 7 and row stride 8 |
| Feedback | From x = 262 |
| Mechanism | (123, 118) |

The program keeps a mutable background, a composition buffer and the
last displayed image separate. Submitting a guess copies it to the row,
scores it and repaints that row and the mechanism into the background.
On success it composes and displays the result before the delay. The
sixteenth wrong guess updates the background but takes the delay
**before the display update**. A timeout likewise leaves the last
displayed image intact.

## Clock and fades

The installer `0x11D9C` sets PIT divisor `0x4000`. IRQ0 at
`0x11D20..0x11D61` increments a wrapping dword independently of VGA
retraces. Every fourth interrupt calls the saved INT 8 handler. The
others send an EOI directly. Restoration sets divisor `0xFFFF`.

The first fade resets the timer origin on completion. The mechanism
routine `0x11310..0x115A9` interprets the wrapping 32-bit difference
`ticks - origin` as signed. It draws the current frame before advancing.
Only an elapsed count **greater than 254** advances the stage, once,
and resets the origin to the observed tick. A late frame never advances
several stages. Main tests for stage exactly 32 before handling another
click or displaying another image.

Fade-in `0x10E20` uploads levels 0 through 16 and fade-out `0x10E78`
uploads 15 through 0. Each level waits four VGA retraces before upload.
Each component is `((source & 63) * level) >> 4`. Success, timeout and
exhausted guesses wait for a signed wrapping elapsed count of at least
216 child IRQ ticks before fading out. Esc and Alt+X start the fade
immediately. The result follows the delay and fade.

| Result | Return site | Meaning |
|---|---|---|
| 1 | `0x11BC2` | Solved |
| 2 | `0x117FB` | Mechanism timeout |
| 3 | `0x11C08` | Sixteen wrong submissions |
| 4 | `0x11C9D` | Escape or Alt+X |
| 10 | `0x115E0` | Mouse unavailable |
| 11 | `0x1160C` | Bitmap resource unavailable |
| 12 | `0x1164A` | Bitmap offset file unavailable |

## Open questions

What is not yet known about the Mastermind is recorded in the
[open questions](../../../open-questions.md#the-child-programs).

## See also

- [Room 42](../locations/loc-42.md) — the locker interaction
- [Launching child programs](launcher.md) — how the parent handles a result
- [Executables](../../../formats/executables.md) — files named by the child

[← Documentation index](../README.md)

# The manual check

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../README.md#addresses)).*

After the intro, `0x1A118` runs the manual copy-protection check
(`Abfrage`). The violet box on `abfrage.pal` asks `welche farbe hat`,
naming one of the eight starting inventory items and a manual page.
The player clicks the stack of paper matching the item's printed color.

The command-line argument `WAHNSINN` sets `[0x3295C]` to 1: `main` checks
for an argument at `0x3FF32` and stores the 1 at `0x3FF4F`. In that case the
check skips the screen, calls `0x11FA0(0)` and returns 1.

## The stacks and the prompt

The call to `0x1273C` with `eax=0x4A254` selects `ZOFF19.XMI`
(`0x9A254`). The program sets `[0x32F8C]=2`, the use cursor, then calls
`0x11FA0(0x2E)` for location 46. The six slots at `0x550F0 + 46*72`
are enabled in the hotspot table.

| Position | Left | Center | Right |
|---|---|---|---|
| Top | 4, blue | 0, lilac | 1, orange |
| Bottom | 2, yellow | 3, green | 5, rose |

Code offset `0x1118` holds eight 80-byte item names from `franks nase`
through `jennys flicken`. The answer table at code offset `0x1398` holds
72 DWORDs (`0x48`), one expected slot for each item on each of nine pages.

The DOS time call at `0x46633` supplies both indices. The prompt is
`time[2] / 8` (0–7) and the page is `time[3] / 12` (0–8). Both are
`idiv` quotients. The store at `0x1A210` takes `eax`, leaving the
remainder in `edx`. The largest index `page*8 + prompt` is 71. The table
uses slots 0, 1, 2, 4 and 5, so green never answers a prompt.

Channel 1 shows the item name with `0x40EF0(1, 1, 0x56, 0x135)` and
seed `0x4650`. Channel 2 shows the page index plus one with format `"%d"`
and `0x40EF0(2, 0xAB, 0x65, 0xBD)`. Both use color `0xEE` through
`0x40F70(ch, 0xEE, 0x99, 0x80)`.

## One attempt

The inner loop composes the screen at `0x11DD0`, draws the cursor at
`0x11D04`, flips the page and checks hover at `0x1854C`. One left click ends
the round at `0x1A2D3`. A matching slot sets `[ebp-8]=1` and calls
`0x17ADC(4)` for `APPLAUS.VOC`. Any other hit calls `0x17ADC(5)` for
`STAN.VOC`. The outer loop increments `esi` and compares it with 1, so either
result ends the check.  Success clears the channels with seed `0x48`, clears
the current line (`0x128E4`) and calls `0x11FA0(0)` to enter location 0.
Failure returns 0. The boot code at `0x188BE` sets `[0x69724]=1` and the game
exits.

The check leaves the boot selection of Frank in place. The two bases
`[0x69102]` and `[0x69106]` remain 0 and `0x24`. The wagon handler writes
them at `0x1AA1E` and `0x1AA52`.

## See also

- [Departures](../departures.md#starting) — no start in a room; `--wahnsinn` is the program's own switch
- [Intro](../games/crazy/intro.md) — the sequence before the check
- [Location table](../games/crazy/locations/README.md) — locations 46 and 0
- [Opening](../games/crazy/opening.md) — the start of play

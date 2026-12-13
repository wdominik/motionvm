[← Documentation index](../../../README.md)

# Location graph and minigames

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Room handlers call `0x195F4(dest, side)` to walk to another room. The table
covers calls with an immediate destination from 0 through 47. Side 1 or 2
selects the companion pose at `[0x69102]+0x13` or `[0x69102]+0x14`. A handler
can also supply the destination in a register, often the slot number. Sparkasse
slots 6 and 10 use that form.

## Exits with an immediate destination

| From | To | Side |
| ---: | ---: | ---: |
| 0 | 41 | 2 |
| 1 | 0 | (register) |
| 1 | 3 | 1 |
| 4–8 | 9, 11, 12, 18, 35, 37, 39, 41 | mixed |
| 9 | 8, 10, 19, 20, 26, 41 | mixed |
| 10 | 9, 11, 14, 21, 24, 25 | mixed |
| 11 | 8, 10, 29, 30 | mixed |
| 12 | 8, 13 | mixed |
| 13 | 12, 14 | 1 |
| 14 | 10, 13, 15, 16 | mixed |
| 15 | 14 | 2 |
| 16 | 14, 17 | mixed |
| 17 | 16 | 2 |
| 18 | 8 | 1 |
| 19 | 9 | 1 |
| 20 | 9 | 2 |
| 21 | 10, 22, 23 | mixed |
| 22 | 21 | 2 |
| 23 | 21 | 1 |
| 24 | 10 | 2 |
| 25 | 10 | 2 |
| 26 | 9 | 1 |
| 29 | 11 | 1 |
| 30 | 11, 31 | mixed |
| 31 | 30, 32, 33, 34 | 1 |
| 32 | 31 | 2 |
| 33 | 31 | 1 |
| 34 | 31 | 2 |
| 35 | 0, 5, 36 | mixed |
| 36 | 35 | 1 |
| 37 | 0, 38 | 1 |
| 38 | 37 | 1 |
| 39 | 0, 7, 40 | 1 |
| 40 | 39 | 1 |
| 41 | 0, 42, 43 | mixed |
| 42 | 41 | 1 |
| 43 | 41 | 1 |

[Locations 4–8](loc-04-08.md) share handler `0x01ED0C` and the same exits.
Locations 27 and 28 show no immediate destination for `0x195F4`.

## Starting a minigame

`0x1AF4C(index)` sets `[0x69118+index]` to 1 before launching the program. It
changes directory to `subN` through `0x466F3` and starts the child through
`0x45901`. After the spawn it stops the music, clears the DAC, waits through
`0x45AEC(pid)` and reloads the palette at `0x4013C`. A zero wait result changes
the byte to 2. Some room handlers test this byte on return and others ignore it.

| Index | Directory | Command and arguments | Calling locations |
| ---: | --- | --- | --- |
| 0 | `sub1` | `vladder.exe` | 19 |
| 1 | `sub2` | `puzzle.exe` `"1"` | 4–8, 35 |
| 2 | `sub3` | `memory.exe` `"0"` | 14 |
| 3 | `sub3` | `memory.exe` `"1"` | 13 |
| 4 | `sub4` | `mplay.exe` `popcorn.tok` | 12 |
| 5 | `sub5` | `mplay.exe` `strudel.tok` | 20 |
| 6 | `sub6` | `mplay.exe` `generato.tok` | 11 (call at `0x21A2D`, with adjacent helper `0x2129C` in the same room) |
| 7 | `sub7` | `mmind.exe` | 42 |
| 8 | `sub8` | `mplay.exe` + `minif.tok` (Frank) or `mini.tok` (Jenny, `[0x69102]≠0`) | 17 |

## See also

- [Location table](README.md) — the rows behind the room numbers
- [Walking](../../../engine/walking.md) — movement between rooms
- [Minigame launcher](../children/launcher.md) — return values and parent state
- [Documentation index](../../../README.md) — the adgames family

[← Documentation index](../../../README.md)

# Location 9 — the circus wagons

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The wagon yard has its own entry, click and frame routines. Of the 48
entries in each of the click and frame tables at `0x3F968` and `0x3FCF4`,
only index 9 selects `0x3FADB` and `0x3FDF0`. These stubs call `0x1F704`
and `0x201A4`. The entrance shares a handler across five rooms. The two
tables at `0x1F6DC` and `0x1F6F0` contain chapter data.

| Routine | Range, end exclusive |
| --- | --- |
| Entry and clicks | `0x1F704..0x201A3` |
| Frame routine | `0x201A4..0x2055B` |
| Room dispatcher stubs | `0x3FADB..0x3FAE9`, `0x3FDF0..0x3FDF7` |
| Dialogue setup and dispatch | `0x14503..0x14538`, `0x14A20..0x14B31`, `0x1B9DC..0x1BA0C` |

The store at `0x1F80C` clears the kitchen door byte `D[68F0A]`.
Its operand and four other LE fixups locate the room data, Gerda's
dialogue and the dispatch stubs.

| Operand site | LE target | Address |
| --- | --- | --- |
| `0x1F80E` | Object 2 + `0x68F0A` | `0xB8F0A` |
| `0x1F864` | Object 2 + `0x69964` | `0xB9964` |
| `0x1B9E7` | Object 2 + `0x33404` | `0x83404` |
| `0x3F98C` | Object 1 + `0x2FADB` | `0x3FADB` |
| `0x3FD18` | Object 1 + `0x2FDF0` | `0x3FDF0` |

## Entry

Palette 10 is `loc06.pal`, the BMS background is 9 and the music is
`ZOFF15.XMI`. Walk selector 1 starts at `(141,89)`. Slots 0–15 use
polygons 52–67. Of these only slots 4–14 start enabled. Slot 17 is
disabled polygon 485.

Cursor −1 at `0x1F712` takes the entry path before the busy check.
It hides `0x11`, `0x35`, `0x12`, `0x36`, `0x50..0x5D` inclusive,
protagonist `+0x22`, `0x60` and `0x61`. The loop at `0x1F781` increments
before storing at the drawn base minus four, giving the range `0x50`
through `0x5D`. Entry disables slots 1–3 and clears all three door
bytes `D[68F0A..68F0C]`. It leaves slot 0 and pig object `0x5F`
out of this reset.

**Chapter 1.** If the kitchen stage `D[68F2F]` equals 2 it stays 2,
and an enabled item 38 sets `D[69786] = ticks + 20`. Any other
stage becomes 0. Only `D[68F70] < 10` shows `0x51` and enables
slot 3. A zero photograph byte `D[69129]` sets
`D[69782] = ticks + 50`.

**Chapter 2.** Only `4 < D[68F71] < 9` enables slot 2 and shows
Gerda's objects `0x54` and `0x56`.

**Chapter 5.** The default and current walk positions become `(161,89)`.
Entry shows Viktor's `0x57` and `0x58` exactly when `D[68F9B] == 0`.
If `D[68F99] == 0` it sets `D[697DE] = ticks + 40`.

Independently of chapter, `D[68F35] == 6` with `D[68F7C] == 0`
shows `0x5F` and enables slot 15. Entry finishes with room music
`0x17A60` and walk-in `0x19458`.

## Clicks and exits

At `0x1F9F6..0x1FA0C` the handler passes the four entries at `D[365D8]`
to `0x17BC8` (call at `0x1FA01`). The list covers protagonist `+0x22`
and `+0x1D` and absolute objects `0x5C` and `0x5B`. Only a drawn word
of 1 blocks the click. Movement timers block independently. After this
check `0x40F70` sets channel 0 colors to `(0xE0,0x99,0x80)`.

Walk is cursor 4, Talk 5, Use 6 and Look 7. Talk on slots 0 and 4–14
calls `0x193A8`. Use on slots 0, 2–5, 7, 9 and 11–14 calls `0x19400`.
Other unlisted combinations do nothing. Disabled slots stay disabled.

| Slot | Look | Other actions |
|---:|---|---|
| 0 | `SP180`, photograph | |
| 2 | `SP182`, Gerda | Talk starts scene 17 |
| 3 | `SP184`, Don Castillo | Talk plays `SP183`. Walk does nothing. |
| 4 | `SP185`, circus tent | |
| 5 | `SP186` | Walk through the open kitchen door to room 20, side 1 |
| 6 | `SP187` | Use toggles kitchen door byte `0x68F0A` and `0x50`. Walk through it to room 20, side 2. |
| 7 | `SP188`, fire engine | Walk calls **default Use** |
| 8 | `SP189` | Use toggles trapdoor byte `0x68F0B` and `0x60`. Walking through the open trapdoor starts a fall in chapter 1 and goes to room 26, side 2 otherwise. |
| 9 | `SP190`, detectives' office | |
| 10 | `SP191` | Use toggles office door byte `0x68F0C` and `0x61`. Walk through it to room 19, side 2. |
| 11 | `SP192` | |
| 12 | `SP193` | Walk in chapters 1–5 goes to `[1,35,37,39,41]` respectively, side 1 |
| 13 | `SP194` | Walk to room 10, side 1 |
| 14 | `SP196` | Walk in chapters 1–5 goes to `[4,5,6,7,8]` respectively, side 1 |
| 15 | `SP195` | Use collects the pig |

Each door plays sound 2 on closing and 3 on opening. A chapter outside
1–5 selects no chapter exit. The `cmp esi,esi` at `0x20102` imposes no
further condition.

The chapter 1 fall at `0x1FC8B..0x1FD2F` stays in the yard. It sets
the fall deadline to `ticks+30` and idle to `ticks+150`, hides the
actor, records protagonist `+1` as the current actor and places and
shows protagonist `+0x11` at frame zero.

Pig collection at `0x1FFF1..0x200D5` plays sound 1, marks the pig
collected, hides `0x5F`, disables slot 15, selects cursor 9 and
increments the shared count with byte wrapping. Cursor 9 falls below
the first item threshold of 10 and grants no item. Counts 1 and 2 play
`SP175` and `SP176` respectively. Count 3 sets pig stage 7, plays
`SP177`, polls the mouse and enters room 19 synchronously. Other
counts have no further action.

## Frame order

Each deadline must be nonzero and satisfy the signed comparison
`deadline < ticks`. The checks run in the following order.

| Deadline | Branch | Action |
|---|---|---|
| `D[697DE]` | `0x201D7` | Restore the default actor, mark Viktor greeted and start scene 18 |
| `D[6977E]` | `0x20249` | Set kitchen byte `0x68F0D` (flag `3D=1`), poll the mouse and enter room 20 |
| `D[69782]` | `0x2028C..0x202FB` | Mark the photograph taken, show protagonist `+0x1D`, arm `D[6979E]` for 50 ticks and idle for 150, then play camera sound 6 |
| `D[69786]` | `0x2032D..0x2037C` | Show protagonist `+0x22` and arm `D[6977E]` for 30 ticks |
| `D[6978E]` | `0x203AE` | Hide fall objects `0x5B` and `0x5C` and show the current actor |
| `D[6979E]` | `0x20415` | Hide the photograph pose, restore the default actor, show `0x5D` and arm `0x6978A` for 150 ticks |
| `D[6978A]` | `0x20491` | Hide the photograph `0x5D` |
| `D[6977A]` | `0x204DA` | Replace the sample with `ABSTURZ.VOC`, arm `0x6978E` for 50 ticks and show frame zero of `0x5C` for Frank or `0x5B` otherwise (`0x2051D..0x20556`) |

The room 20 call at `0x2025A` waits through both fades and returns to
`0x2025F` in the same frame at the same stage of display. The loader
clears `D[697DE]` at `0x11FC7`. It preserves `D[6979E]`, which
also times the rental clerk's greeting.

## Conversations

| Scene | Table | Prefix | Records | Setup |
| ---: | --- | --- | ---: | --- |
| 17 / `0x11` | `0x83404` | `ge` | 14 | `0x14A20` |
| 18 / `0x12` | `0x83490` | `ot` | 17 | `0x14AA4` |

The tables contain 10-byte records. The text addresses Viktor by name
and his voice prefix is `ot`. Continuations use VOC 99 and the usual
timing for a missing sample. Both setups use player talk and listen
offsets 8 and 1 in place of the usual 9 and 2, and NPC color `0xD0`.

| Speaker | Idle | Talking | Listening |
|---|---|---|---|
| Gerda | `(0x54,0x56)` | `(0x55,0x56)` | `(0x54,0x56)` |
| Viktor | `(0x58,0)` | `(0x59,0x5A)` | `(0x58,0)` |

The room uses the shared walk, audio, dialogue, object, hotspot,
room-entry and default-response routines. Rooms 10, 19, 20 and 26
have separate handlers. Neither yard routine calls the external
launcher `0x1AF4C`.

## See also

- [Circus entrance](loc-04-08.md) — the five chapter destinations
- [Detectives' office](loc-19.md) — the office door and the third pig
- [Kitchen](loc-20.md) — room 20
- [Car rental office](loc-03.md) — another use of the photograph timer

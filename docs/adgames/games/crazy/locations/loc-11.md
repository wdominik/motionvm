[← Documentation index](../../../README.md)

# Location 11 — the circus service yard and generator

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../../../README.md#addresses)).*

The yard connects the wagons, the circus entrance and the generator game.
Its palette is 12 (`loc08.pal`), its background BMS index 11 and its music
`ZOFF15.XMI`. The walk selector is 2 and the default position (127, 91).
Of the 18 hotspot records, slots 0–15 use polygons 81–96. Only slots 5–15
start enabled. The room has 110 object records.

Only index 11 in each of the two 48-entry dispatch tables selects the
yard's stubs. The generator helper lies next to room 10, but its only
direct caller is in room 11 at `0x21A2D`.

| Routine | Range, end exclusive | Dispatch stub |
|---|---|---|
| Entry and clicks | `0x213E4..0x21CB7` | `0x3FAF7..0x3FB05` |
| Frame | `0x21CB8..0x220FA` | `0x3FDFE..0x3FE05` |
| Generator | `0x2129C..0x213B9` | |

## Entry

Entry runs before the busy check. It resets the frame of `0x62` to zero,
shows it and hides `0x59..0x5D`, `0x58`, `0x55` and `0x56`. The first
loop increments before storing through the drawn base minus four. Entry
leaves `0x57` and the shared blink phase `D[6976D]` alone and makes
only the individual hotspot changes below.

The two tables just before the handler are chapter targets. The first
at `0x213BC` controls entry and the second at `0x213D0` controls the
exit through slot 15.

| Chapter | Entry | Exit | Entry action |
|---:|---|---|---|
| 1 | `0x21572` | `0x21C62` | Ordinary walk-in with no automatic conversation. |
| 2 | `0x21472` | `0x21C6E` | If `D[68F18] == 1`, show manure `0x61` and enable slot 4. Walk in. |
| 3 | `0x214AF` | `0x21C7A` | If `D[68F72] == 13`, show `0x5A` and enable slot 0. Walk in. |
| 4 | `0x214E3` | `0x21C86` | Test the damage state as below. |
| 5 | `0x21572` | `0x21C92` | Ordinary walk-in. |

In chapter 4 a zero damage state `D[68F19]` hides objects 0 through
`0x47`, `0x53` and `0x54`, shows `0x56` and sets
`D[697AA]=ticks+20` and the idle deadline `D[697B6]=ticks+300`.
Entry sets the damage state to 1 and skips the walk-in. With damage
already nonzero, entry shows `0x57/0x56` if the generator result
`D[6911E] != 2`, then walks in. Result 2 leaves a visible `0x57`
in place.

Outside chapters 1–5 entry skips the chapter table and walk-in. The common
tail sets `D[6978E]=ticks+50` and calls room music at `0x21584`.

## Clicks

At `0x2158F` the busy helper `0x17BC8` takes the single id `0x59` at
`D[365F8]` and count 1 at `D[365FC]`. It checks the walk deadlines
and the object's raw drawn word. Exactly 1 blocks a click regardless
of sprite type. A busy return precedes the channel 0 colors
`(0xE0,0x99,0x80)`.

Cursors 4–7 mean walk, talk, use and look. Talk uses the shared default.
The room uses text and VOC pairs for the line routine `0x128E4` throughout, with no direct
conversation setup. The table gives the exceptions to ordinary responses.

| Slot | Look | Other actions |
|---:|---|---|
| 0 | `SP221` | Cursor `0x21` throws the dart. |
| 1 | `SP222` | |
| 2 | `SP223` | Use sets `D[69130]=1`, plays `SP54`, sets chapter-3 state 15, picks up `0x27` at the current position with direction/side 1/1, sets `D[6978A]=ticks+40`, hides `0x5E` and disables slot 2. |
| 3 | `SP224` | Use sets `D[69134]=1`, plays `SP225` and sound 1, hides `0x60`, disables slot 3 and picks up `0x51` with direction/side 1/1. |
| 4 | `SP226` | Use plays `SP227`. Cursor `0x23` takes the manure. |
| 5 | `SP243` if the drawn word of `0x57` equals 1, otherwise `SP230` | |
| 6 | `SP244` under the same condition, otherwise `SP231` | |
| 7 | In chapter 4, `SP232` before result 2 or `SP245` after it. Elsewhere `SP233`. | Cursor `0x48` plays `SP234`. Use and cursors `0x0F`, `0x52` and `0x36` call the generator helper. |
| 8 | `SP235` | Use plays `SP246` if the drawn word of `0x57` equals 1, otherwise `SP236`. |
| 9 | `SP237` | Walk to room 29, side 1, unless pig stage `D[68F35] == 5` blocks it with `SP247`. |
| 10 | `SP239` | Walk to room 30, side 2. |
| 11 | `SP238` | |
| 12 | `SP240` | |
| 13 | `SP241` | |
| 14 | `SP242` | Walk to room 10, side 1. |
| 15 | `SP242` | Walk to room `chapter+3`, side 1, only for chapters 1–5. Other ordinary verbs share slot 14's branches. |

For the dart (`ein wurfpfeil`), Frank uses action object `0x5C`, the
other player `0x5D`. The choice at `D[365F4]` starts at zero in the
image and survives entry. The handler hides the current actor without
changing its id, shows the action actor, sets `D[69786]=ticks+15`,
removes item `0x21`, selects cursor 0 and rebuilds the inventory.

The scraper clears `D[68F18]`, hides `0x61`, disables slot 4 and plays
`SP229` and sound 1. The direct grant at `0x218CE..0x218EB` writes
`I[20]=1` only for a zero byte and selects cursor `0x20` either way.
The scraper remains in inventory and there is no pickup pose.

## Frame order

Ordinary deadlines must be nonzero and strictly earlier than the current
tick in a signed comparison. The three animation tests in rows 4–6 accept
equality and compare frame numbers as signed words.

| Order | Test | Behavior |
| --- | --- | --- |
| 1 | `0x21CBE`, `D[697AA]` | Show `0x52/0x60`, enable slot 3, stop the old sample and play `DAMAGE2.VOC` when sound is enabled |
| 2 | `0x21D68` | If the drawn word of `0x52` is 1 and its frame equals 20, show `0x51` and arm `D[697DE]=ticks+30`. Each match restarts the timer. Frame 21 leaves it alone |
| 3 | `0x21D9D`, `D[697DE]` | Hide `0x52/0x51`, set damage state 2, poll the mouse, enter room 19, then resume this same invocation at `0x21E08` |
| 4 | `0x21E08`, `D[69786]` | When due and the action actor reaches frame 7 or later, set chapter-3 state 14, show the unchanged current actor, hide the action actor and `0x5A`, disable slot 0, show `0x59/0x58`, play `BALLON.VOC`, clear this timer and arm `D[6977E]=ticks+10` |
| 5 | `0x21F02`, `D[6977E]` | When due and the frame of `0x59` is at least 7, play `ABSTURZ.VOC`, hide `0x59`, show `0x5B`, clear this timer and arm `D[69782]=ticks+10` |
| 6 | `0x21FAA`, `D[69782]` | When due and the frame of `0x5B` is at least 7, hide `0x58/0x5B`, show `0x5E`, set `D[68F17]=1`, clear this timer, enable slot 2 |
| 7 | `0x22033`, `D[6978A]` | Poll the mouse, enter room 20, then resume at `0x2206F` |
| 8 | `0x2206F`, `D[6978E]` | If the shared phase is exactly 1, hide `0x62`, clear phase, rearm +5. Otherwise reset its frame to zero, show it, set phase 1, rearm +50 |

The mouse call `0x40342` polls INT 33h. The blocking loader `0x11FA0`
handles the palette waits and resets the shared timers. After either
room change, the remaining tests run on the destination's room row and
timers. The routine neither restarts nor restores the old values.
`D[697AA]`, `D[697DE]` and `D[6976D]` are shared with other rooms.

## The generator

`0x2129C` tests the chapter first, then the two items in order. Outside
chapter 4 it plays `SP220`. A missing or disabled item `0x52` gives
`SP218`, then a missing or disabled `0x0F` gives `SP219`. Otherwise
`0x1AF4C(6)` uses the [launcher](../children/launcher.md) to run
[`mplay.exe`](../children/mplay.md) in `sub6` with `generato.tok`.

The caller tests the result after the launcher restores the parent. Only
the integer `0x0B` runs the success branch. It sets `D[6911E]=2`,
removes `0x0F`, `0x52` and `0x36` with a rebuild after each, hides
`0x55/0x56/0x57`, shows `0x53/0x54` and sets chapter-4 state
`D[68F73]=10`. It polls the mouse and enters room 13.

## Routes through the yard

Both directions below start enabled and have no chapter-1 condition.
Polygon 96 on slot 15 also leads back to the chapter's circus entrance.

| From | Slot | Polygon and vertices | Walk point | Destination |
|---|---:|---|---|---|
| Room 10 | 9 | 77, (153, 59), (188, 53), (188, 90), (148, 89) | (170, 72) | Room 11, side 1 |
| Room 11 | 14 | 95, (37, 85), (85, 102), (77, 125), (44, 126) | (60, 110) | Room 10, side 1 |

## See also

- [Child launcher](../children/launcher.md) — dispatch and return
- [Construction games](../children/mplay.md) — the generator's token file
- [Location 10](loc-10.md) — the route from the wagons

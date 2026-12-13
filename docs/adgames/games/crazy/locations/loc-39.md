[← Documentation index](../../../README.md)

# Location 39 — The harbor

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

In chapter 4 the city exit from room 7 leads to the harbor. From here
Frank or Jenny can board the ship, visit the bank or return to the circus.
Talking at slot 6 begins a three-stage newspaper sequence. It uses four
scene IDs and five dialogue tables, with a different last table for each
protagonist.

| Routine | Range or entry |
| --- | --- |
| Entry and clicks | `0x3707C..0x37390` |
| Frame | `0x37390..0x374E8` |
| Click and frame dispatch | `0x3FC7F` and `0x3FEE5` |
| Dialogue setup | `0x16831..0x16951`, including the count-4 branch |
| Dialogue dispatch | `0x1C42A..0x1C4AB`, including the choice of table for `0x83` |

The ranges end just before the second address. The last three bytes of
each room routine are padding. Palette 40 (`loc36.pal`) loads BMS 39.
The music is `ZOFF09.XMI`. The walk record at `0x82D56` has selector 2
and coordinates (132, 90). Flag offsets are relative to `D[68ED0]`.

## Entry and clicks

Entry clears bank-door flag `0x8B`, hides object `0x51`, requests room
music and calls the walk in. It leaves newspaper object `0x50` and the
sequence timers alone. The busy table at `0x86748` holds one entry, −1.
The shared movement deadlines can block a click before the handler sets
colors `(E0,99,80)`.

Look has a text and voice pair for every slot from 1 through 8 and no
branch for slot 0. Slot 6 uses the literal filename `742.VOC`. The file
exists without the `SP` prefix of the surrounding names. Slots 0–5, 7 and
8 use the default Talk response. Slots 0–4 and 6–8 use the default Use
response. Unlisted pairs are silent.

| Slot | Action | Result |
| --- | --- | --- |
| 3 | Walk | Enter ship room 40, side 1. |
| 5 | Use | Toggle flag `0x8B` and object `0x51`. A nonzero byte means open. Sound 2 closes the door and sound 3 opens it. |
| 5 | Walk | Enter bank room 0, side 1, if `0x8B` is nonzero. |
| 6 | Talk | Without item `0x41` start `0x80` and arm timer 1 for `ticks+20`. With the newspaper, play `SP741.VOC` without starting a scene or timer. There is no chapter test. |
| 8 | Walk | Return to circus room 7, side 1. |

## The newspaper

The frame routine tests the three deadlines in order. Each must be
nonzero and **strictly less** than the current tick as a signed DWORD.
It clears each deadline as it falls due. Additions wrap at 32 bits.

1. **Timer 1.** If helper byte `0x28` equals chapter byte `0x10`, start
   `0x81`, enable and select newspaper `0x41`, show `0x50` and arm timer 2
   for `ticks+20`. Otherwise start `0x82` without granting the newspaper.
2. **Timer 2.** Hide the current walker, copy the room's default actor
   into the current actor field and show it. Only then does scene `0x83`
   read the standing actor during setup. Arm timer 3 for `ticks+20`.
3. **Timer 3.** Hide `0x50`.

Starting a dialogue leaves the rest of the current frame to run. On later
passes the shared dispatcher runs the dialogue in place of the room frame.
Overdue stages wait until the dialogue returns.

## Dialogue

All four scenes use prefix `pa`, the current actor, player color `A7` and
NPC color `D0`. All NPC sprite IDs are zero, so the NPC has no animation.

| Scene | Table | Count | Player talk/listen offsets |
| --- | --- | ---: | --- |
| `0x80` | `0x85CB8` | 15 | 9/2 |
| `0x81` | `0x85D50` | 4 | 9/2 |
| `0x82` | `0x85D78` | 4 | 9/2 |
| `0x83`, Frank | `0x85DA0` | 8 | 7/0 |
| `0x83`, Jenny | `0x85DF0` | 8 | 7/0 |

Both variants of `0x83` use voice ID 131. For the listen pose the setup
loads the protagonist base into `ebx`. An offset of zero therefore selects
that base even when its value is nonzero.

## See also

- [Locations 4–8](loc-04-08.md) — the chapter 4 city exit from room 7
- [Location 40](loc-40.md) — the ship
- [Dialogue](../../../engine/dialogue.md) — scene setup and actor selection

[← Documentation index](../../../README.md)

# Location 18 — ticket office

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The [yard handler](loc-04-08.md) for rooms 4–8 leads to the ticket
office through slot 1, side 1, when the outside door flag is set. In
room 4 that slot is polygon 43 and contains (140, 100). The way back
depends on the chapter.

| Routine | Range, end exclusive |
|---|---|
| Entry and clicks | `0x27F54..0x28845`, final RET at `0x28844` |
| Frame | `0x28848..0x288E3`, final RET at `0x288E2` |
| Click dispatch | `0x3FB59..0x3FB67` |
| Frame dispatch | `0x3FE2F..0x3FE36` |
| Dialogue setup | `0x1514A..0x152A5` |
| Dialogue dispatch | `0x1BC16..0x1BC5B` |
| Automatic door helper | `0x1794C..0x179B8` |

The five dwords at `0x27F40..0x27F54` are the exit's chapter jump
table. `0x28346` falls inside the slot 7 branch. Padding occupies
`0x28845..0x28848` and `0x288E3`. The next five dwords at `0x288E4`
belong to room 19's chapter table.

All room changes use Walk at `0x195F4`. The room has no direct load,
fade, modal loop, minigame or chapter interlude. Its only scenes are
`0x2F` and `0x30`. The only other frame helper closes the door.

## Entry and exit

Palette ID 19 is `loc15.pal` and the background is BMS 18. Music pointer
`0x10E58` holds displacement `0x4852C` for `ZOFF34.XMI`. Walk selector 2
gives the default destination (115, 50). Slots 0–13 use polygons 170–183.
Object, scene, flag and item IDs here are hexadecimal. `F[x]` denotes
`D[68ED0+x]` and `I[x]` denotes `D[697EC+x]`.

At `0x27F68` entry sets timer 0 (`D[6977A]`) to ticks + 10, shows door
`50` and hides `5B` and `5D`. The door flag `57` (`D[68F27]`) keeps
its value until the automatic close. Enabled and drawn values persist
unless entry writes them.

With a nonzero companion stage `60` (`D[68F30]`), Frank as protagonist
shows `53` and enables slot 1. The other protagonist shows `52` and
enables slot 0. Neither branch clears the other's state.

In chapter 2 the route from backstage uses slot 4 to room 10, continues
through room 9 to room 5 and opens entrance slot 1. At
`0x28008..0x28042` the office tests for **both** `A1==3` (`D[68F71]`)
and `4C==1` (`D[68F1C]`). Only then does it show `5B`, advance `A1` to
4 and set timer 1 to ticks + 40 for scene `30`. In chapter 5 it hides
`53` and `52` and disables slots 1 and 0, overriding the companion
branch. Other chapters add no writes. Every path requests music before
walk-in.

The inside exit is slot 9, polygon 179, containing (310, 150). Use toggles
flag `57` and object `50`, with sound 3 on opening and 2 on closing.
Once the door closes automatically, Use opens it again. Walk requires a
nonzero flag. Chapters 1–5 lead to rooms 4–8 respectively (chapter + 3),
always side 1. In chapter 2 this returns to room 5. Invalid chapters
take no exit.

## Clicks

The busy table at `D[36634]` holds only sentinel `-1`, count 1. Only
the shared walk, arrival and reach deadlines block clicks. The handler
sets line colors `E0/99/80` after that check. Cursors 4–7 are Walk, Talk,
Use and Look. Default Talk calls `0x193A8` and default Use calls
`0x19400`. Unlisted pairs do nothing. The two SP375 strings have identical
text at different addresses.

| Slot | Look | Talk | Use and other actions |
|---:|---|---|---|
| 0 | SP375, `D[4D4E4]` | Scene `2F` | Default |
| 1 | SP375, `D[4D528]` | Scene `2F` | Default |
| 2 | SP376 | Default | Default |
| 3 | SP377 | Default | Default |
| 4 | SP378 | Default | Default |
| 5 | SP379 | Default | Default |
| 6 | SP380 | Default | SP381. Item `47` trades for `18`. |
| 7 | SP383 | Default | Take locket `46`. Walk gives default Use. |
| 8 | SP384 | Default | Take tickets `40` and play SP385. Walk gives default Use. |
| 9 | SP386 | Default | Toggle door. Walk takes the chapter exit. |
| 10 | SP387 | Default | Default |
| 11 | SP388 | Default | Default |
| 12 | SP389 | Default | Operate the safe. |
| 13 | SP392 | Default | Operate the filing cabinet. Walk gives default Use. |

### Pickups

The inventory descriptions identify `47` as the sugar hand and `18` as
the glue-covered brush. Item `47` on slot 6 plays SP382, requests sound
1, sets flag `56` (`D[68F26]`), selects cursor 0 and removes `47`.
It hides `58` and disables slot 6. Pickup `0x17C48` grants `18` with
direction 1, side 0 and the current walk coordinates.

Use on slot 7 plays sound 1 and grants the locket at the current walk
coordinates with direction 1, side 0. It hides `5F` and disables slot 7.
Use on slot 8 plays sound 1 and grants the tickets with **direction 2**,
side 0. It hides `51` and disables slot 8 before playing SP385.

### The safe and the filing cabinet

At `0x2864A` the safe closes only if the drawn word of `60` equals
**1**. It requests sound 2, hides `5F`, disables slot 7 and hides `60`.
Otherwise it tests `C6` (`D[68F96]`). Any value except 2 gives SP391.
At 2 it requests sound 3, plays SP390 and shows `60`. If item `46` is
absent it also shows `5F` and enables slot 7. If already present, the
item leaves the object and slot unchanged.

The cabinet opens if the drawn word of `59` equals **zero**. It requests
sound 3, shows `58` and enables slot 6 if flag `56` is zero, then shows
`59`. Any nonzero drawn word closes the cabinet with sound 2, hides `58`,
disables slot 6 and hides `59`.

## Frame deadlines

The frame makes two signed comparisons, in order. Both require nonzero
deadlines.

1. Timer 0 expires **at or before** the current tick (`JG` at `0x28861`).
   The frame calls `0x1794C` with object `50` and then clears flag `57`.
   The helper itself clears timer 0 first. It stops any current VOC even
   with sound disabled, loads and starts `DOOR2.VOC` if the mode is
   nonzero, then hides the door. It can interrupt an active sample.
2. Timer 1 expires **strictly before** the current tick (`JGE` at
   `0x28888`). The frame clears the timer, hides the current actor,
   selects and shows the default actor and starts scene `30`.

## Dialogue

Both scenes use the current room actor, player color `A7` and NPC color
`D0`. Setup gives the record counts directly.

| Scene | Table | Records | Player talk/listen | NPC idle → talk → listen | NPC prefix |
|---|---|---:|---|---|---|
| `2F`, protagonist base 0 | `0x83B78` | 5 | protagonist + 8 / + 1 | `53/0 → 55/57 → 53/0` | `je` |
| `2F`, other base | `0x83B78` | 5 | protagonist + 8 / + 1 | `52/0 → 54/56 → 52/0` | `fr` |
| `30` | `0x83BAC` | 9 | protagonist + 9 / + 2 | `5B/0 → 5C/5E → 5B/0` | `sa` |

Scene `2F` selects absolute NPC sprites and the matching prefix by
protagonist while sharing the text table. Both voice scene IDs equal the
scene IDs. Scene `30` includes voice 99 for text-only continuations.
Both scripts contain valid records. The speaker byte read from the
executable just past each table is zero. The archives contain all 40
referenced voice and sound resources, including the two protagonists,
standalone lines and the door. This count establishes file presence only.

## See also

- [Entrance yard](loc-04-08.md) — the outside door in each chapter
- [Shared routines](../../../engine/helper-scenes.md) — walk, reach and sound calls
- [Dialogue](../../../engine/dialogue.md) — speaker bytes and continuation lines

[← Documentation index](../../../README.md)

# Location 30 — spider and clock workshop

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

[Room 11](loc-11.md) leads here through slot 10, side 2. Either
protagonist can return through slot 8, polygon 323 at (55, 50), to side
1 of room 11. The two stairs lead to the [upper hall](loc-31.md),
side 2, once the spider takes the bait. Neither route tests the chapter.

| Routine | Range, end exclusive |
|---|---|
| Entry and clicks | `0x31EC8..0x329B5`, final RET `0x329B4` |
| Frame | `0x329B8..0x32C83`, final RET `0x32C82` |
| Click dispatch | `0x3FC01..0x3FC0F` |
| Frame dispatch | `0x3FE83..0x3FE8A` |
| Scene 65 setup | `0x1635F..0x163D3` |
| Scene 65 dispatch | `0x1C1BA..0x1C1D2` |

Alignment follows each final return. The five dwords at
`0x32C84..0x32C98` form room 31's chapter table. These two room 30
routines have no local jump tables, direct room loads, fades, modal
calls, interludes or calls to external programs.

## Room and entry

Palette ID 31 is `loc27.pal`, the background is BMS 30 and code pointer
`0x10E88` leads to `D[48598]` for `ZOFF28.XMI`. The walk record gives
selector 2 and destination (78, 78). Slots 0–9 use polygons 315–324.
The first matching points for stairs 6 and 9 are (280, 120) in polygon
321 and (280, 80) in polygon 324. Objects `50..5C` have types 519–531.

Object, flag, item and scene IDs are hexadecimal. `F[x]` denotes
`D[68ED0+x]` and `I[x]` denotes `D[697EC+x]`.

Only when flag `76` (`D[68F46]`) is zero does entry clear flag `77`
(`D[68F47]`), hide `54`, disable slot 0, reset frame `53` to zero,
hide `53`, show `52` and hide `57`. A nonzero `76` skips all these
writes. Entry leaves the ingredient count `75`, the visibility of
`51/55/56` and the room deadlines alone. Music precedes walk-in on
both paths.

## Clicks

The busy table at `D[366E8]` contains two absolute IDs, `[5C,51]`.
A drawn word of exactly 1 on either object blocks clicks, as do the
shared walk, arrival and reach deadlines. Object `5B` has no part in
the test. The handler then sets channel 0 colors `E0/99/80`. Cursors
4–7 are Walk, Talk, Use and Look. Unlisted pairs do nothing. Text and
voice names reside in the executable.

| Slot | Look | Talk | Other actions |
|---:|---|---|---|
| 0 | SP584 | SP583 | Use gives SP585. Offer `25` to distract the spider or `20/24/34` for the recipe. |
| 1 | SP589 | Default | Item `0E` gives SP604. Use operates the clock. |
| 2 | SP592 if `59` is drawn with value 1, otherwise SP593 | Default | Item `0E` places the container. |
| 3 | SP594 | Default | Use takes pill `31`. |
| 4 | SP601 | Default | Use takes gear `48`. |
| 5 | SP595 | Default | Use can wake the spider. |
| 6 | SP597 | Default | Default Use. Walk tests the stairs. |
| 7 | SP598 | Default | Default Use. |
| 8 | SP599 | Default | Default Use. Walk returns to room 11, side 1. |
| 9 | SP600 | Default | Default Use. Walk tests the stairs with a separate refusal string. |

### Waking and distracting the spider

Use on slot 5 and Walk on either stair first test whether `76` and `77`
are both zero. If so, the handler sets `77=1`, enables slot 0, hides
`52`, explicitly resets frame `53`, shows `51` and sets timer 1 to
ticks + 30.

Otherwise Use on slot 5 returns. Walk goes to room 31, side 2, for any
nonzero `76`. With `76` still zero it plays SP596, taking the text
from `D[4FFC8]` for slot 6 or `D[5005C]` for slot 9.

Offering sugar with a fly (item `25`) to slot 0 sets `76=1`, hides
`54/53`, shows `57/55`, selects cursor 0, removes `25` and requests
sound 15 (`GLUCGLUC.VOC`). This branch leaves the wake deadlines, flag
`77` and slot 0 intact. It has no additional inventory or chapter test.

### The mixture and the pill

The three ingredients are bat droppings (`20`), a wick (`24`) and a rose
(`34`). Each application to slot 0 at `0x32078..0x3218F` removes that
item, selects cursor 0, requests sound 12 (`PROPF.VOC`) and increments
byte `75` (`D[68F45]`). The counter wraps at eight bits. It has no
upper limit of 3 and the handler keeps no set of distinct ingredients.

| New count | Response |
|---|---|
| 1 | SP586. Items `20`, `24` and `34` use `D[4FD0C]`, `D[4FD8C]` and `D[4FDC4]` respectively for identical text. |
| 2 | SP587 |
| Any other value, including 0 after 255 | SP588 and timer 2 at ticks + 25 |

The first 25-tick delay replaces `55` with `56`. A second 25-tick delay
precedes the appearance of `50` and the enabling of slot 3.

Use on slot 3 at `0x32516..0x32590` requests sound 1, sets `F[A1]=8`, hides
`50` and disables slot 3. It grants `31` through `0x17C48` with direction
2, side 1 and (x + 50, y), then sets timer 4 to ticks + 55 for scene
`65`. The reach and still poses are protagonist + `0E` and + `19`.
This branch has no drawn-word or chapter test.

### The clock and gear

Offering `0E` to slot 2 selects cursor 0, removes `0E`, shows `59` and
requests sound 1. Slot 2 stays enabled and `59` need not be hidden first.

Use on slot 1 first tests the drawn word of `58` for **exactly 1**.
If so it plays SP580 with `D[4FE68]` and returns. Otherwise **any
nonzero** drawn word of `5B` gives SP605 and returns.

The action at `0x3222A..0x32278` hides the current actor, stores
**protagonist + 2** as current actor and shows **protagonist + 1**.
It sets idle to ticks + 50 and tests the drawn word of `59`.

- At exactly 1, the container is in place. Hide `5A/5C`, reset frame
  `5B`, show `5B`, disable slot 2 and hide `59`.
- Otherwise hide `5A/5B`, reset frame `5C` and show `5C`. Slot 2 and
  `59` keep their state.

Both paths replace the active sample with `CRASH4.VOC`, set timer 3 to
ticks + 20 and play SP590 with the container or SP591 without it. The
line call stops the crash even with speech disabled. The resulting audio
is the voice PCM or silence.

When timer 3 expires the routine shows the stored current actor and hides
protagonist + 1. If `5B` has drawn word 1 it enables slot 4 and returns.
Otherwise it hides `5C` and shows `5A`.

Use on slot 4 requests sound 0, plays SP602, shows `58`, disables slot 4,
hides `5B` and grants gear `48` with direction 1, side 1 at the current
walk coordinates. Reach and still use protagonist + `0C` and + `1A`.
Object `58` then triggers the first refusal on the clock.

## Frame order

Each deadline must be nonzero and satisfy the signed 32-bit test
`deadline < ticks`. The routine clears it before the action. Starting
a scene leaves later tests in the same frame active.

| Order | Timer | Operand | Action |
|---:|---:|---|---|
| 1 | 7 | `D[69796]` | Hide `53`, show `54/57` and play SP603. |
| 2 | 1 | `D[6977E]` | Set timer 7 to ticks + 35, hide `51`, show `53` and replace the sample with `MONSCRTH.VOC`. Disabled sound still stops the old sample. |
| 3 | 4 | `D[6978A]` | Start scene `65`. |
| 4 | 6 | `D[69792]` | Hide `56`, show `55/50` and enable slot 3. |
| 5 | 2 | `D[69782]` | Hide `55`, show `56`, request sound 1 and set timer 6 to ticks + 25. |
| 6 | 3 | `D[69786]` | Finish the clock action and restore the stored actor. |

If 7 and 1 expire together, 7 runs before 1 rearms it and shows `53`
again. If 6 and 2 expire together, `56` stays drawn and 6 is armed again.
The shared dialogue check controls subsequent room frames.

## Scene 65

Setup `0x1635F` uses the current actor, player talk offset 7, listen
offset **0**, player color `A7`, six zero NPC sprite IDs and NPC color
`D0`. For the player, zero selects the protagonist's base object. For
an NPC it is the sentinel.

Dispatch `0x1C1BA` uses prefix `fr`, voice ID `65` and table `0x850A8`.
All six rows are player lines. Row 0 requests voice 1 and the next five
use voice 99 for subtitle continuations. The following speaker byte is
0. The setup, resource selection, counts, colors, offsets and teardown
apply to both protagonists. The shipped resources include 31 referenced
VOC files, among them `FR101_1.VOC` and `JE101_1.VOC`.

## See also

- [Upper hall](loc-31.md) — the funnel and the route to ingredient `20`
- [Service yard](loc-11.md) — the return from slot 8
- [Text and speech](../../../engine/text-and-speech.md) — sample replacement and speech modes

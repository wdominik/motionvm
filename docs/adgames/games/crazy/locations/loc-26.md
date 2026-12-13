[← Documentation index](../../../README.md)

# Location 26 — The clowns' middle room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The clowns' middle room connects the trap door in room 9 to the two
ends of a pole. The player can climb to [room 27](loc-27.md) or slide
down to [room 28](loc-28.md). The end of the second show in room 13
also loads this room directly. On that path a dialogue and two timers
lead into [chapter 3](../chapter-interlude.md).

| Routine | Range, end exclusive |
| --- | --- |
| Entry and clicks | `0x2F368..0x2FDD2`, final return at `0x2FDD1` |
| Frame | `0x2FDD4..0x3006E`, final return at `0x3006D` |
| Click dispatch | `0x3FBC9..0x3FBD7` |
| Frame dispatch | `0x3FE67..0x3FE6E` |
| Scene dispatch | `0x1C12D..0x1C18D`, `0x1C54D..0x1C565` |

Neither room routine has a local jump table. The two-byte instructions
at `0x2FDD2` and `0x3006E` provide alignment. Room 27 starts at `0x30070`.
There is no explicit fade in room 26. The call to `0x40342` samples the
mouse without dispatching a click.

## The room and its doors

Palette 27 is `loc23.pal`, the background is BMS index 26 and music
pointer `0x10E78` leads to `ZOFF26.XMI` at `D[48580]`. The walk record
has selector 1 and destination (105, 63). Slots 0–10 use polygons 275–285.
Objects `50`–`66` use type records 453–475. Object, scene, item and flag
IDs below are hexadecimal. Flag `F[x]` is byte `D[68ED0+x]` and item
`I[x]` is byte `D[697EC+x]`.

Outside chapter 1, the open trap door at room 9 slot 8 leads here on
side 2. Chapter 1 takes room 9's falling sequence instead. The return
door is slot 10. Point (65, 90) reaches it. Above y = 80 the door polygon
overlaps slot 6. At (65, 70) both contain the point and the earlier slot
6 wins.

## Entry

At `0x2F37C` the program selects cursor 2. The item threshold of 10 keeps
this from granting item 2. Entry clears `F[6D]`, hides door `62`, enables
slot 4, hides objects `51` through `60` and disables slots 0 and 1. The
loop at `0x2F3F3` increments before the store and addresses the drawn
column from four bytes before its base. This gives the inclusive range
`51`–`60`. Entry itself leaves `50`, `61`, `63`–`66`, the other hotspots
and any existing room deadlines alone.

Music starts at `0x2F42A` and the walk in at `0x2F42F`. The chapter test
comes **after** both calls. Outside chapters 2–4 both clown slots remain
disabled and the handler returns. In chapters 2–4 it enables both slots.

Only in chapter 2 with `F[26] == 1` does `0x2F477..0x2F4A7` request sound
18, advance `F[26]` to 2 and arm timer 4 for `ticks+20`. It returns with
`51` still hidden. The other paths within chapters 2–4 keep `51` hidden
for `F[A1]` values 5–8 and show it for every other value.

## Clicks

The busy table at `D[36688]` contains six absolute object IDs in order,
`60`, `5D`, `5B`, `5C`, `5E` and `5F`. A drawn word of exactly 1 blocks
the click. Values 0, 2 and −1 pass. Shared walk, arrival and reach
deadlines can also block through `0x17BC8`. These checks precede the
channel 0 colors `E0/99/80`.

Cursors 4–7 are Walk, Talk, Use and Look. Slots 2–10 use the ordinary
Talk response. Unlisted pairs do nothing.

| Slot | Look | Other actions |
| ---: | --- | --- |
| 0, 1 | SP527 | Talk to a clown or offer the toaster or tooth. Walk and Use give the ordinary response. |
| 2 | SP536 | Use takes toy car `49`. |
| 3 | SP533 | Walk plays SP538 about the slippery pole. Use gives the ordinary response. |
| 4 | SP534 | Walk and Use slide down. |
| 5 | SP528 | Use slides down. Gloves `38` start the climb. |
| 6 | SP529 | Use gives the ordinary response. |
| 7 | SP530 | Use toggles drawer `64`. |
| 8 | SP531 | Use toggles drawer `65`. |
| 9 | SP532 | Use toggles drawer `66` and its car. |
| 10 | SP535 | Use toggles the door. Walk with nonzero `F[6D]` goes to room 9, side 1. |

Opening the door requests sound 3, shows `62` and sets `F[6D]` to 1.
Closing requests sound 2, clears the flag and hides `62`.

### The two clowns

Talk on either clown tests the following conditions in order.

1. If `F[26] == 2` and unsigned `F[A2] < 11`, write `F[26] = 3` and start
   scene `5F`.
2. If `F[A2] == 11`, write `F[A2] = 12`, request sound 0, remove gold
   tooth `17`, select cursor 0 and start scene `60`. This path leaves the
   clown animation and timer 3 alone.
3. Otherwise start scene `5D`.

The toaster (`22`) works only when `F[29]` is zero. This byte is the
shared `D[68EF9]`. The branch sets it to 1, starts scene `8D`, requests
sound 1, hides `51`, shows `52` and `5A` and arms timer 3 for `ticks+20`.
The toaster stays enabled and selected.

Using the tooth (`17`) directly on either clown always writes `F[A2] = 12`,
requests sound 0, removes `17` and selects cursor 0. Before scene `60`
starts, this path also hides `51`, shows `52` and `5A` and arms timer 3
for `ticks+20`.

### The drawers and toy car

A drawer closes only if its drawn word is exactly 1. Values 0, 2 and −1
take the opening branch. Closing `64` or `65` requests sound 2 and hides
the drawer. Closing `66` also hides car `63` and disables slot 2.

Opening `64` or `65` requests sound 3, hides `63`, disables slot 2, closes
the other two drawers and shows the chosen drawer. Opening `66` closes
`64` and `65` and shows `66`. If `F[CA]` is zero it also shows `63` and
enables slot 2. A nonzero byte leaves any existing car and hotspot state
intact.

Taking the car requests sound 0, plays SP537, disables slot 2, hides `63`,
grants item `49` at the current walk coordinates with direction 1 and side
0, and sets `F[CA] = 1`. The reach helper selects cursor 2 without granting
it, again because the threshold is 10. The description spells the brand
`carerra`.

## The pole and the frame routine

Slot 5, polygon 280, contains the pole at (209, 70). Sliding stops the
current sample even with sound disabled and requests `SLIDDOWN.VOC`.
It hides the current walker, shows `5D` for protagonist base 0 or `60`
otherwise, sets the idle deadline to `ticks+500` and arms timer 5 for
`ticks+18`.

Using rubber gloves `38` on the pole checks neither chapter nor item
enable byte. It hides the current actor, sets idle to `ticks+500` and
shows `5B` for base 0 or `5E` otherwise. The gloves stay in inventory.
Animation frames alone control the climb, with no room timer.

The frame routine takes the first object in this order whose drawn word
is 1. It tests a signed 16-bit frame and makes at most one pose change.
A frame below threshold skips the remaining pose checks and still
reaches the timers.

| Object | Minimum frame | Action |
| --- | ---: | --- |
| `5B` | 22 | Hide `5B` and show `5C`. |
| `5E` | 26 | Hide `5E` and show `5F`. |
| `5C` | 15 | Hide `5C`, poll the mouse and load room 27. |
| `5F` | 15 | Hide `5F`, poll the mouse and load room 27. |

The room 27 call at `0x2FE9B` returns to `0x2FEA0` before the timer tests.
Each test requires a nonzero signed 32-bit `deadline < ticks` and clears
the deadline before acting. The order is significant.

| Timer | Operand | Action |
| --- | --- | --- |
| 5 | `D[6978E]` | Hide `5D` and `60`, poll the mouse and load room 28. Resume at `0x2FF04`. |
| 2 | `D[69782]` | Set `F[263] = 1` (`D[69133]`), call `0x3E2C0` for chapter 3 and room 19, then return. |
| 3 | `D[69786]` | Show `51` and hide `53`, `52`, `56`, `5A`, `57` and `59` in order. |
| 4 | `D[6978A]` | Copy the room's default actor into the current actor field without explicitly hiding the previous actor. Hide `51`, show `52` and `5A`, start scene `5E` and arm timer 2 for `ticks+20`. |

Both room loads clear these deadlines before returning, so pending timers
from this room cannot fire in the destination.

## From the second show to chapter 3

Room 13 writes `F[26] = 1`. Room 26 immediately advances it to 2 on entry
and arms timer 4 for 20 ticks. The frame branch at `0x2FFE6..0x30069`
starts `5E` and arms timer 2 for another 20 ticks. The dialogue lock
suspends room frames, so the interlude waits for the conversation to end.

At `0x2FF04..0x2FF4C` the next due branch sets **`F[263] = 1`**. It
checks neither ordinary evidence board success byte `269` nor a count of
combined cards. The interlude plays the chapter card and loads room 19
before returning. On chapter 3 entry room 19 changes `F[A2]` from 0 to 1
and schedules scene `36`.

## Dialogue and missing voices

All five setups use the current actor, player talk and listen offsets 8/1,
player color `A7` and NPC color `D0`. None overrides the actor or requests
that the walker stay visible. NPC IDs are absolute. The last column gives
the speaker byte one row past the count. Those bytes vary and do not mark
the end of a scene.

| Scene | Table | Count | NPC idle → talk → listen | Setup | Next byte |
| --- | --- | ---: | --- | --- | ---: |
| `5D` | `0x84E00` | 11 | `0/0` → `0/0` → `0/0` | `0x161A8..0x16225` | 0 |
| `5E` | `0x84F30` | 8 | `5A/56` → `58/5A` → `5A/56` | Shared `0x1413F`, count `0x156C1` | 1 |
| `5F` | `0x84F80` | 4 | `5A/56` → `58/5A` → `5A/56` | Shared `0x1413F`, count `0x14658` | 1 |
| `60` | `0x84FA8` | 3 | `5A/56` → `57/5A` → `5A/56` | `0x16225..0x162B6` | 0 |
| `8D` | `0x84E70` | 19 | `5A/56` → `58/5A` → `5A/56` | `0x16BFF..0x16C89` | 0 |

All five use prefix `cl` from `D[4A384]` with the scene ID unchanged.
Player voices use `fr` or `je`. Voice 99 continues a subtitle. Of the
other voice requests, 67 payloads are present and decode in the shipped
archives. Three names are absent from DIALOG, SPEECH and FILES.

- In `5D` five alternating NPC rows specify voice 0 and text `...`.
  There is no `cl93_0.voc`.
- In `5E` the sixth row requests player voice 4, but `fr94_4.voc` and
  `je94_4.voc` are absent. The following NPC row also uses 4 and its
  `cl94_4.voc` exists.

## See also

- [Chapter transition](../chapter-interlude.md) — the interlude, card and destination
- [Location 27](loc-27.md) — the upper room at the top of the pole
- [Location 28](loc-28.md) — the clowns' lower room
- [Location 19](loc-19.md) — the start of chapter 3

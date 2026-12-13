[← Documentation index](../../../README.md)

# Location 31 — upper hall

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Walk on slot 6 or 9 in [room 30](loc-30.md) reaches side 2 of the hall
once flag `0x76` is nonzero. The spider wakes on Use at slot 5 or a Walk
attempt on either stair. After its +30 and +35 phases, offering item
`25` on slot 0 consumes the item and sets `F[76]=1` at
`0x32002..0x32078`. Walk on hall slot 0 returns to room 30, side 1.
The three doors lead to rooms 34, 32 and 33.

Flag and item IDs are hexadecimal. Flags start at `D[68ED0]`, with
`F[x]` denoting `D[68ED0+x]` and `I[x]` denoting `D[697EC+x]`.

| Routine | Range, end exclusive | Meaning |
|---|---|---|
| Handler | `0x32C98..0x33358` | Entry and seven hotspot branches |
| Frame | `0x33358..0x334C0` | Funnel recovery and two action timers |
| Dispatch | `0x3FC0F..0x3FC1D`, `0x3FE8A..0x3FE91` | Click and frame index 31 |
| Dialogue setup | `0x163D3..0x16464` | Scene `0x66` sprites and three records |
| Dialogue dispatch | `0x1C1D2..0x1C1EA` | Script table and prefix |

The 20 bytes at `0x32C84..0x32C98` between the preceding frame routine
and this handler hold five dword targets. Chapters 1–5 map to `0x331EC`,
`0x331EC`, `0x3321C`, `0x33202` and `0x3321C`, respectively. Only the
chapter 4 target checks `0xA3`.

## Entry and clicks

Palette ID 32 is `loc28.pal`, the background is BMS 31 and the music is
`ZOFF28.XMI`. The walk record at `0x82C86` has selector word 2 and
coordinates (83, 71). Protagonist initialization selects base + 2 as
its default actor.

Entry clears door bytes `0x78`, `0x7A` and `0x79` and hides their objects
`0x5B`, `0x50` and `0x5C` in that order. It calls room music, then
walk-in. Entry leaves the plant, funnel, inventory and action deadlines
alone. The room loader has its own timer reset.

The busy list at `0x866F4` holds `[0x51, 0x52, 0x53, 0x54]` followed by
count 4. All four IDs are absolute. Each object blocks clicks only if
its drawn word equals 1. The shared arrival, walk and swap timers also
block clicks. The handler sets colors `(E0, 99, 80)` after these tests.

The seven hotspots use polygon IDs 325–331. The table gives points
selected by the first matching polygon. Look reads CP437 text from
the executable.

| Slot | Point | Look |
|---:|---|---|
| 0, exit | (25, 60) | SP606 |
| 1, plant | (270, 60) | SP607 if `0x56` has drawn word 1, otherwise SP608 |
| 2 | | SP612 |
| 3 | | SP613 |
| 4, Vanessa | (120, 65) | SP615 |
| 5, Viktor | (45, 130) | SP616 |
| 6, Vladimir | (205, 75) | SP617 |

Talk on slots 0–6 and Use on slots 0–3 take the default handlers.
Unlisted cursor and slot combinations do nothing.

## The plant at slot 1

Item `0x36` installs the funnel. This branch has no further chapter,
item-enable or plant-state test. The handler hides the walker, restores
the row's default actor as current actor and shows absolute `0x53` for
Frank or `0x54` for Jenny. It hides `0x55`, shows `0x56`, sets idle to
ticks + 150 and sets timer 2 (`D[69782]`) to ticks + 6. It removes
`0x36`, selects cursor 0, plays SP611 and then plays sound 13.

After the busy pose clears, oil `0x2D` on the same slot takes
`0x32E05..0x32F4B`. Only a drawn word of **1** on `0x56` allows pouring.
Any other value gives SP610 and leaves the item intact.

1. Set idle to ticks + 300 and set the service yard's manure flag
   `0x48` to 1 (`F[48]=1`).
2. Hide the walker, restore the default actor as current and show
   absolute `0x51` for Frank or `0x52` for Jenny.
3. Hide `0x56`, show `0x58`, set timer 3 (`D[69786]`) to ticks + 16
   and play SP609.
4. Remove `0x2D`, select cursor 0 and stop the active sample. If the
   full sound mode dword `D[68ED2]` is nonzero, play `GLUCGLUC.VOC`.
   The sample can replace the voice of SP609.

Both actions use fixed sprite positions and bypass the generic pickup
helper and its swap timer.

## Doors

| Slot | Walk | Use |
|---:|---|---|
| 0 | Room 30, side 1 | Default Use |
| 4, Vanessa | Nonzero flag `0x78` permits room 34, side 1 | An open door always closes. A closed door refuses with SP614 only in chapter 3 when flag `0xA2 < 12`. Otherwise it opens |
| 5, Viktor | Chapter byte less than 3 plays sound 15 and starts scene `0x66`, regardless of door state. Otherwise nonzero flag `0x7A` permits room 32, side 1 | Chapters 1/2 play sound 15 and scene `0x66`. Chapters 3/5 toggle. Chapter 4 refuses with SP618 while flag `0xA3 < 6`, otherwise toggles. Other chapter values do nothing |
| 6, Vladimir | Nonzero flag `0x79` permits room 33, side 1 | Toggle without a chapter gate |

Closing plays sound 2 and opening plays sound 3. The door objects in
slot order are `0x5B`, `0x50` and `0x5C`. Walk on a closed door does
nothing except for Viktor's early dialogue. In chapter 4 his test comes
before the toggle, so `0xA3 < 6` also prevents closing an open door.
Chapter byte zero starts his dialogue on Walk and does nothing on Use.

The Walk side determines the destination companion pose, base + `0x13`.
For the outgoing animation `0x195F4` compares mouse x with
`current_x + 50`.

## Frame order and the return to the yard

1. At `0x33358..0x333E6`, if `0x58` has drawn word 1 and signed frame
   at least 28, hide it, show `0x55`, return funnel `0x36` and select
   cursor 2. At `0x333A3..0x333AC` the grant writes 1 only if `I[36]`
   is zero. Nonzero values survive. Cursor 2 falls below the item
   threshold and grants no item 2.
2. If timer 2 is nonzero and strictly less than the signed current tick,
   clear it, hide `0x53` and `0x54` and show the row's current actor.
3. Under the same test for timer 3, clear it, hide `0x51` and `0x52`,
   play sound 19 and show the current actor.

The frame has no blocking transition. During dialogue `0x18590` runs
the conversation in place of the room frame, so overdue actions wait.
The room calls no minigame or chapter interlude.

The return to the [service yard](loc-11.md) goes through room 30.
Chapter 2 entry exposes manure at yard slot 4. Applying scraper `23`
there (`0x2186F` onward) grants `20` and clears `F[48]`. The scraper
stays in inventory.

## Scene 66

Scene `0x66` (102 decimal) has three records at `0x850E4` and NPC
prefix `v`. It uses the current actor, player talk/listen offsets 9/2,
player color `A7`, zero for all NPC sprite fields and NPC color `D0`.
All five distinct voice resources for the two protagonists and the NPC
are present and parse successfully.

## See also

- [Room 30](loc-30.md) — the spider and the two stairs
- [Service yard](loc-11.md) — collecting item `20`
- [Walking](../../../engine/walking.md) — departure and destination poses

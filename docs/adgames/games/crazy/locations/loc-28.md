[← Documentation index](../../../README.md)

# Location 28 — the clowns' lower room

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` and measured over the shipped files ([conventions](../../../README.md#addresses)).*

The slide in room 26 leads down to room 28. To return, the player
either climbs the pole with rubber gloves or jumps on a frog. Both
routes depend on animation frames. Neither tests the chapter.

| Routine | Dispatch range | Range, end exclusive | Last `RET` |
|---|---|---|---|
| Entry and clicks | `0x3FBE5..0x3FBF3` | `0x30700..0x30D4B` | `0x30D4A` |
| Frame | `0x3FE75..0x3FE7C` | `0x30D4C..0x30EED` | `0x30EEC` |

The byte at `0x30D4B` is a NOP for alignment. Alignment at `0x30EED` precedes
room 29 at `0x30EF0`. Neither routine has a local jump table, dialogue scene,
room-frame deadline, chapter branch, child program or modal screen. The room
uses the shared music, line (`0x128E4`), reach, inventory, sample, sprite and
room-load routines. Its 20 referenced VOC files include `BOING3.VOC` and four
distinct sound-effect names.

## Entry and clicks

Palette 29 (`loc25.pal`) selects BMS background 28. The pointer at
`0x10E80` selects `ZOFF26.XMI`. The walk selector is 1 and the destination
(188, 81). Slots 0–7 use polygons 294–301.

Item, object and flag ids here are hexadecimal. `F[x]` is byte
`D[68ED0+x]` and `I[x]` is byte `D[697EC+x]`. Entry at `0x30710`
compares flag `D6` (`D[68FA6]`) with zero. No conditional branch uses
the result. Address arithmetic overwrites the processor flags and entry
enables slot 7 unconditionally. Music and walk-in follow. The cursor,
lever flag, objects, other hotspots and room timers keep their values.

The busy table at `D[366AC]` contains six absolute objects `51..56`,
with count 6 at `D[366C4]`. Only those objects, each with a drawn word
of exactly 1, and active walk, arrival or reach timers block clicks.
The channel 0 colors `E0/99/80` follow this test.

Cursors 4, 5, 6 and 7 mean walk, talk, use and look. Talk uses the
ordinary response on slots 0–3 and 5. Talk on 4, 6 and 7 and all other
unlisted combinations do nothing.

| Slot | Look | Other actions |
|---:|---|---|
| 0 | `SP560` | Use takes the sugar cube with a plastic fly, item `25`. |
| 1 | `SP549` | Use plays `SP550` about the slippery pole. Gloves `38` start the climb. |
| 2 | `SP551` | Use toggles the cabinet if `F[70]==1`, otherwise plays `SP562`. |
| 3 | `SP552` | Use toggles lever `59` and flag `70`. |
| 4 | `SP559`, text shared with `D[4F350]` | Walk plays the trampoline explanation `SP902`. Use takes the default. |
| 5 | `SP553` | Use takes the default. |
| 6 | `SP554` | Use takes the frog, item `4C`, when the drawn word of `57` equals 1. |
| 7 | `SP557` if the drawn word of `58` equals 1, otherwise `SP558` | With that word at 1, Use takes the frog and Walk starts the bounce. Item `4C` always places it. |

## Getting the sugar

The route to the spider distraction starts in room 9. Open slot 8 and
walk to room 26, then use slide slot 4 or 5. In room 28 use lever slot
3 until `F[70]==1`, open the cabinet at slot 2 and take the sugar at
slot 0. Gloves on slot 1 give a route back with the sugar.

The lever always requests sound 19 (`FXHUB.VOC`). It tests the drawn
word of `59`. Zero shows `59` and sets flag `70` to 1. Any nonzero
value, including 2 or −1, clears the flag and hides `59`.

The cabinet requires flag `70` to equal 1. With any other value it plays
`SP562` and stays as it is. If the drawn word of `5B` is 1, sound 2
accompanies closing. The handler hides `5B`, disables slot 0 and hides
sugar object `5A`. Otherwise it requests sound 3 and shows `5B`. Only
when item `25` is absent does it also enable slot 0 and show `5A`.
An owned item leaves the content and hotspot states untouched.

Pickup requests sound 0, plays `SP561`, disables slot 0 and hides `5A`.
The grant at `0x30D32` uses `0x17C48` with item `25`, direction 1,
side 0 and `(x-15,y-20)` relative to the current walk coordinates.
It sets no separate quest flag.

## The two routes back

### Kermit

The inventory names frog `4C` Kermit. Use on shelf slot 6 requires
the drawn word of `57` to be 1. It requests sound 1, hides `57`, grants
`4C` through `0x17C48` with direction 1, side 0 and `(x-60,y-15)`,
then plays `SP555`. Slot 6 stays enabled.

Applying `4C` to slot 7 at (200, 135) in polygon 301 requests sound 1,
shows `58`, selects cursor 0, removes `4C` and refreshes the inventory.
The old drawn word of `58` has no bearing on placement. There is no
extra pose or timer.

When `58` is drawn with value 1, Use hides it and grants `4C` through
`0x17C48` with direction 1, side 1 and `(x,y)`, then plays `SP556`.
There is no preceding sound request and slot 7 stays enabled.

Walk on the placed frog sets the idle deadline to `ticks+500`, hides
the current actor and replaces the current sample with `BOING3.VOC`.
The inline routine stops the previous VOC even with sound disabled.
It shows `55` for protagonist base 0 or `56` otherwise. The frog stays
in place and the bounce sets no frame deadline.

### Rubber gloves

Gloves `38` on slot 1 at (210, 70) in pole polygon 295 hide the actor,
set idle to `ticks+500` and show `51` for protagonist base 0 or `53`
otherwise. The gloves stay in inventory. The cursor and room timers
remain unchanged.

## Frame order

`0x30D4C` first checks the shared flag `CC` (`D[68F9C]`). If nonzero,
it hides helper objects `48..4E` and clears the flag.

The first object in this order with drawn word 1 decides the frame.
If its signed 16-bit frame number is below the threshold, the routine
returns immediately. Otherwise it takes the listed action and returns.

| Priority | Object | Frame | Action |
|---:|---|---:|---|
| 1 | `55` | ≥16 | Hide `55`, poll the mouse and load room 26. |
| 2 | `56` | ≥16 | Hide `56`, poll the mouse and load room 26. |
| 3 | `51` | ≥16 | Hide `51` and show `52`. |
| 4 | `53` | ≥14 | Hide `53` and show `54`. |
| 5 | `52` | ≥17 | Hide `52`, poll the mouse and load room 26. |
| 6 | `54` | ≥19 | Hide `54`, poll the mouse and load room 26. |

The climb's second stage waits for a later invocation. The room calls
`0x13320` without first resetting frame counters. The four returns use
three direct loader calls at `0x30E0D`, `0x30EAD` and `0x30EE3`. The
preceding `0x40342` only samples the mouse. Each load returns without
further changes to game state.

## See also

- [Location 26](loc-26.md) — the slide and both returns
- [Location 9](loc-09.md) — the entrance through slot 8
- [Scene helpers](../../../engine/helper-scenes.md) — reach and pickup

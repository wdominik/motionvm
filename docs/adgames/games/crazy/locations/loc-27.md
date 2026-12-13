[← Documentation index](../../../README.md)

# Location 27 — the upper room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The player reaches the upper room from room 26, races the car to
reveal the toaster and returns by the slide. Only index 27 selects
click stub `0x3FBD7` and frame stub `0x3FE6E`. Entry and clicks occupy
`0x30070..0x305B4` and the frame routine `0x305B4..0x30700`, ends
exclusive. Neither contains a jump table or calls a fade directly.
The room uses no dialogue scene or child program.

## Access and entry

Item and flag IDs are hexadecimal. `F[x]` is byte `D[68ED0+x]` and
`I[x]` is byte `D[697EC+x]`. In room 26, Use on drawer slot 9 gives
access to car `49` at slot 2. Taking it at `0x2FDBB` sets `F[CA]=1`.
Using gloves `38` on slot 5 leads up to room 27.

The room uses palette 28, `loc24.pal`, BMS background 27 and music
`ZOFF26.XMI`. The walk row has selector 1 and coordinates `(88,58)`.
Boot assigns the standing protagonist `+1`. Slots 0–7 use polygons
286–293. Slot 1 covers the screen but starts disabled. Slot 17 is
disabled polygon 485.

Entry at `0x30080..0x300CF` selects cursor 2 without granting an item,
hides `0x52`, calls music and then walk-in. The general frame and timer
reset belongs to the loader. Entry itself leaves race byte `D[68F3F]`,
the frame word of `0x52` and the shared inspection deadline alone.
It neither hides `0x53` and `0x54` nor disables slot 3.

## Clicks

The busy list at `0x866A4` has one entry, `0x20`. The helper adds the
protagonist base to entries below `0x49`, so a drawn word of exactly 1
on protagonist `+0x20` blocks input. The shared arrival, walk and swap
deadlines also block clicks. The handler sets colors `(E0,99,80)` only
after these checks. Chapter, show lock and the slide objects impose no
other restriction.

Walk is cursor 4, Talk 5, Use 6 and Look 7. Every slot in the table
except 3 has default Talk. Slots 0, 1, 4, 5 and 7 have default Use.
Unlisted combinations do nothing.

| Slot | Look text / voice | Other actions |
|---|---|---|
| 0, race track | `D[4F400]` / `D[4F3F4]` | Item `0x49` starts the race |
| 1 | `D[4F4D8]` / `D[4F468]` | Look shares the toaster inspection voice |
| 2, slide | `D[4F374]` / `D[4F618]` | Walk or Use starts the slide |
| 3, toaster | `D[4F448]` / `D[4F43C]` | Use inspects and takes the toaster |
| 4 | `D[4F5C0]` / `D[4F5B4]` | Item `0x4C` plays `D[4F5F8]` / `D[4F5EC]` and leaves item and cursor in place |
| 5 | `D[4F548]` / `D[4F53C]` | |
| 6 | `D[4F56C]` / `D[4F560]` | Use starts the slide |
| 7 | `D[4F5A0]` / `D[4F594]` | |

## Race and toaster

At `0x30138` the handler plays `D[4F420]` with voice `D[4F414]`,
removes `0x49`, clears the cursor and rebuilds the cursor list. It sets
room timer 1 to `ticks+5` and idle to `ticks+150`, selects cursor 2,
shows `0x52` and sets flag `0x6F` (`D[68F3F]`) to 1. Cursor 2 falls below
the item threshold. Showing a hidden object resets the animation.
A nonzero drawn word preserves its frame.

The test at `0x305BA` needs a nonzero timer 1 with signed dword
`deadline <= ticks`. The `JG` admits equality. The race flag must also
be nonzero and the signed frame word of `0x52` at least 17, so `0xFFFF`
fails. If either condition fails the deadline remains armed. When all
tests pass, the routine clears timer 1, plays sound `0x0F`, shows
`0x54`, enables slot 3 and then shows `0x53`.

Use on slot 3 at `0x301DE` plays sound 1, sets `D[697CE]=ticks+72` and
idle to `ticks+150`, hides `0x53`, disables slot 3 and hides the walker.
It places and shows protagonist `+0x20` at the current walk coordinates,
shows `0x50` and plays `D[4F474]` with voice `D[4F468]`. The grant and
selection of `0x22` at `0x302AD..0x302C8` are immediate. The handler
then hides `0x54`. It uses no reach or swap helper and leaves the walk
actor ID intact.

After the 72-tick deadline passes, the routine clears it, hides `0x50`
and `+0x20` and shows the current walk actor. The player keeps the item
and cursor and can return by slot 2. Rooms 3 and 24 share this same
inspection deadline.

## The slide and the order of the frame

Walk or Use on slot 2 and Use on slot 6 replace the sample with
`SLIDDOWN.VOC`. Sample mode `D[68ED2]` controls playback independently
of speech mode. The slide hides the actor, shows `0x55` for Frank or
`0x56` for Jenny, sets idle to `ticks+500` and room timer 5 to
`ticks+18`. It leaves the walk actor ID alone and sets no walk
destination.

When the deadline is strictly past, the frame routine clears timer 5,
hides `0x55` and `0x56` and calls `0x40342` to sample the mouse without
dispatching a click. The only blocking call, `0x11FA0(26)` at `0x3068C`,
returns at `0x30691` after both room-entry ramps.

The inspection check comes **after** this return. The loader resets
the room timers but keeps `D[697CE]`. An overdue inspection therefore
acts on room 26's object row and current actor. The race and slide
checks do not repeat and there is no further `0x18590` frame step.
The inspection pose usually blocks overlapping clicks, but the order
still matters when the deadlines overlap.

## See also

- [Location 26](loc-26.md) — the drawer, car and climb
- [Car rental office](loc-03.md) — the shared inspection timer
- [Don Castillo's room](loc-24.md) — the same timer for the newspaper
- [Fades](../../../engine/fades.md) — return from a blocking room load

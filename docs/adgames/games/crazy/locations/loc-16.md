[← Documentation index](../../../README.md)

# Location 16 — the dressing room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The dressing room connects backstage to the prop room. The chapter
determines which pickups and conversations are available and whether
the first visit ends with an automatic return backstage.

| Routine | Dispatch stub | Range, end exclusive | Last `RET` |
|---|---|---|---|
| Entry and clicks | `0x3FB3D..0x3FB4B` | `0x25A9C..0x264C0` | `0x264BF` |
| Frame | `0x3FE21..0x3FE28` | `0x264C0..0x267DC` | `0x267DB` |

Only index 16 selects these stubs. The four dwords at
`0x25A8C..0x25A9C` form the chapter jump table. The code at `0x263B5`
belongs to the slot 12 branch. The next room begins at `0x267DC`.
Neither routine calls a child program or chapter interlude. Both calls
to `0x40342` poll the mouse. Direct room changes use `0x11FA0`.

## Resources and doors

The room uses palette 17, `loc13.pal`, and BMS background 16. The
music pointer at `0x10E50` selects `ZOFF17.XMI` through displacement
`0x48514`. Walk selector 1 has default destination `(158,80)`. Objects
`0x50..0x5F` have types 251–266. Slots 0–12 use polygons 140–152.
Slots 2, 3, 9 and 12 start disabled, as does slot 17 with polygon 485.

Backstage, opening the door at slot 3 and walking through it leads
from room 14 to room 16, side 1. In the dressing room, Use toggles
the door flag and object with sound 3 on opening and 2 on closing.
Walk requires the corresponding flag to be nonzero.

| Slot | Polygon and point | Door object | Flag | Destination |
|---:|---|---|---|---|
| 4 | 144, `(290,150)` | `0x51` | `0x50` | Backstage, room 14, side 1 |
| 6 | 146, `(170,60)` | `0x5F` | `0x51` | Prop room, room 17, side 2 |

The walk helper sets the room change for `ticks+35`. The side selects
the companion's arrival pose and has no bearing on the walking
sprite's facing.

## Entry

Item, flag, object and scene IDs below are hexadecimal. `F[x]` is byte
`D[68ED0+x]` and `I[x]` is byte `D[697EC+x]`. Entry clears `F[50]`
and `F[51]` and hides doors `51` and `5F`. Other objects and slots keep
their state unless the chapter branch writes them. Every branch calls
music before walk-in.

**Chapter 1, `0x25B0A`.** If item `12` is absent, show photograph `50`.
When `F[60]==0`, show sweeper `52`, enable slot 0 and set room timer 3
to `ticks+50`. Otherwise hide `52` and disable slot 0. With popcorn
`29` enabled and `F[D4]==0`, the first helper visit sets `F[D8]=1`.
A later visit schedules scene `96` after 50 ticks.

**Chapter 2, `0x25BE7`.** If unsigned `F[A1]>=5` and `F[52]==0`, enable
slot 2 and show castor oil `5A`. If either test fails, the object and
slot keep their previous state.

**Chapter 3, `0x25C3F`.** When `F[25]!=2` and glove `1F` is absent,
show `5B` and enable slot 3. Unsigned `F[80]>=2` shows mask `5C` and
enables slot 12. On this path any value except 4 schedules scene `9A`
after 60 ticks.

**Chapter 4, `0x25CFF`.** Hide `5C` and disable slot 12. All other
chapter values leave the remaining state alone.

A scheduled helper stores the scene ID in dword `D[68F84]`, room
marker 16 in `D[68F88]` and the deadline in `D[697E6]`.

## Clicks

The busy table at `D[36624]` contains only `-1`, count 1. Only the
shared walk, arrival and reach deadlines reject clicks. Rejection
precedes the channel 0 colors `E0/99/80`. Walk is cursor 4, Talk 5,
Use 6 and Look 7. Default Talk calls `0x193A8` and default Use calls
`0x19400`. Unlisted combinations do nothing.

| Slot | Look | Talk | Use | Walk or item |
|---:|---|---|---|---|
| 0 | `SP318` | `SP317` | Default | Walk calls default Use |
| 1 | `SP319` | Default | Take Don Castillo's photograph `12` | Walk calls default Use |
| 2 | `SP320` | Default | Take castor oil `2D`, `SP321` | |
| 3 | `SP322` | Default | Take glove `1F`, `SP323` | |
| 4 | `SP324` | Default | Toggle backstage door | Walk through open door |
| 5 | `SP325` | Default | Toggle lamp `5E` | |
| 6 | `SP326` | Default | Toggle prop-room door | Walk through open door |
| 7 | `SP327` | Default | Default | |
| 8 | `SP328` | Default | Default | |
| 9 | `SP329` | Default | Start the radio animation | Walk calls default Use |
| 10 | `SP330` | Default | Default | |
| 11 | `SP335` | Default | Default | |
| 12 | `SP332` if `F[80]==4`, else `SP333` | `SP331` | `SP334` | Shoe polish `16` prepares the mask |

### Pickups

The photograph plays sound 1 and disables slot 1. The handler calls
`0x17C48` with item `12`, direction 1, side 0 and position
`(current_x-50,current_y)`, then hides `50`.

The castor oil sets the evidence board byte `F[262]`, plays `SP321`
and sound 1, sets the taken byte `F[52]`, hides `5A` and disables
slot 2. At `0x25F34` the same helper grants `2D` at
`(current_x-50,current_y-10)`. The glove plays sound 1 before `SP323`,
hides `5B` and disables slot 3, then grants `1F` at the same offset.

The offsets wrap as dwords at `0x25E55`, `0x25F27..0x25F31` and
`0x25FE1..0x25FEB`. The reach helper narrows the supplied coordinates
to signed pose words and leaves the walk coordinates alone. It grants
the item and selects cursor 2 without enabling its byte.

### Lamp, radio and mask

A drawn word of exactly 1 on lamp `5E` hides `5E` and radio `5D` and
disables slot 9. Otherwise Use shows `5E`. If `F[D4]==0` it also shows
`5D` and enables slot 9. A nonzero byte leaves the latter two states
alone. The lamp requests no sound effect.

Using the radio hides the actor, resets and shows `58` for Frank or
`59` for Jenny, sets idle to `ticks+150` and room timer 1 to `ticks+40`.
The frame routine reads the radio stage `F[65]` when that timer expires.

Shoe polish on slot 12 selects cursor 6, requests sound 0 and sets
`F[80]=4`. The player keeps item `16`. Only `F[47]==5` polls the mouse
and enters room 13 before returning. Cursor 6 falls below the inventory
threshold of 10, so selecting it leaves its item byte alone.

## Frame order

Each deadline must be nonzero and satisfy signed `deadline < ticks`.
The routine clears a due deadline before acting on it.

| Order | Test | Action |
|---:|---|---|
| 1 | `F[CC]!=0` | Hide `48..4E` and clear `F[CC]` |
| 2 | `D[697E6]` | Call scheduled helper `0x170E8`. It can set `F[CC]` again for cleanup on the next frame. |
| 3 | `D[69786]`, timer 3 | Set timer 2 to `ticks+20` and start scene `2D` |
| 4 | `D[69782]`, timer 2 | Poll the mouse, load room 14 and resume at `0x265CE` |
| 5 | `D[6977E]`, timer 1 | Complete radio pickup, start scene `89` and set timer 4 to `ticks+20` |
| 6 | `D[6978A]`, timer 4 | Hide `56` and `57` and select cursor 2 through the normal threshold check |

On a fresh chapter 1 visit, the dialogue lock at `0x18688..0x18696`
keeps the room frame from running during scene `2D`. Even if timer 2
expires, the return backstage must wait for the lock to clear. The
two delays therefore do not guarantee a return 71 ticks after entry.
After the blocking load, the checks for timers 1 and 4 use the new
room and the deadlines left by the loader.

Radio completion restores and shows the default actor, sets `F[D4]=1`,
hides `58` and `59` and requests sound 1. A zero `F[65]` grants radio
`2A` and sets `F[65]=1`. **Any nonzero value** removes `2A`, selects
cursor 0 during removal, grants the pair of radios `4E` and sets
`F[65]=2`. At `0x2667E..0x2668E` and `0x266A9..0x266B9` the grant
writes 1 only into a zero inventory byte.

Both paths disable slot 9, hide `5D`, show `56` for Frank or `57` for
Jenny, then select cursor 2, start scene `89` and arm timer 4. Ordinary
selection leaves cursor 2's enable byte alone.

## Dialogue

All four scenes use the current room's walk actor with no companion
override. Player color is `A7`.

| Scene | Table | Lines | NPC prefix / voice scene | Player talk / listen | NPC idle → talk → listen | NPC color |
|---|---|---:|---|---|---|---|
| `2D` | `0x83AB8` | 4 | `al / 2D` | `+8 / +1` | `52/0 → 53/55 → 52/0` | `D0` |
| `89` | `0x86000` | 6 | `pa / 89` | `+8 / +1` | All zero | `D0` |
| `96` | `0x8635C` | 3 | `ot / 97` | `+9 / +2` | `49/0 → 4C/0 → 49/0` | `D7` |
| `9A` | `0x86400` | 5 | `ot / 9B` | `+9 / +2` | `49/0 → 4C/0 → 49/0` | `D7` |

For scene `96` the setup table entry `0x13D58` selects `0x14C69`,
which gives exactly three lines. The following records lie outside
the scene, but the [listening pose](../../../engine/dialogue.md)
still uses the next speaker byte, 1. For `9A`, `0x13D68` selects
`0x1558A` and `0x1C65E` passes `EBX=9B`. Voice filenames use decimal
scene and line numbers.

## See also

- [Backstage](loc-14.md) — entry through slot 3 and the automatic return
- [Prop room](loc-17.md) — the second door
- [Dialogue](../../../engine/dialogue.md) — listening poses at the script boundary
- [Helper scenes](../../../engine/helper-scenes.md) — scheduled conversations

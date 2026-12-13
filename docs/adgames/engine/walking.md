[← Documentation index](../README.md)

# Walking

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../README.md#addresses)).*

A walk changes the facing sprite and starts a timer. For a walk to
another room, the timer changes the location. There is no path search
or interpolation across the 320×200 floor.

## The walk record

Each location has a record at `location * 0x1A + 0x82962`. Its selector
byte lies two bytes before that address.

| Offset | Type | Field |
|---:|---|---|
| `−2` | `u8` | Idle table selector, read at `0x199C0` from `loc*0x1A + 0x82960` |
| `+0` | `i32` | Default actor object for room entry |
| `+4` | `i32` | Destination x |
| `+8` | `i32` | Destination y |
| `+0xC` | `i32` | Current actor object (`3296E`) |
| `+0x10` | `i32` | Current x (`32972`) |
| `+0x14` | `i32` | Current y (`32976`) |

Location 1 has destination (119, 73). All 49 records in the shipped table
have default actor 0. After the manual check and opening scene, `0x19238`
fills every record with the player's standing pose, `[0x69102] + 2` for
selector 2 and `[0x69102] + 1` otherwise. From then on the protagonist
appears on each walk-in. Before that fill, during the intro and manual
check, walk-ins draw nothing.

## Entering a room

`0x19458` hides the current actor, places the default actor at the
destination and copies the destination into the current coordinates.
A pending companion pose at `[0x69776]` takes precedence. When it takes
that pose, `0x194A4` clears the room-change deadline `D[697C2]` and
then `D[69776]`.

With `eax=x` and `edx=y`, `0x19B1C` calls `0x17B60` to put nine parts
of the player at the same point. Their offsets from `[0x69102]`, in
order, are `+0xB`, `+2`, `+6`, `+0x17`, `+0x18`, `+1`, `+5`, `+0x15`
and `+0x16`. Entry calls `0x19B1C` after the coordinate copy, shows the
actor with `0x13320` and sets `[0x697B6] = ticks + 0x96` at
`0x19526..0x19530`.

## Leaving a room

`0x195F4` takes the destination location index in `eax` and the side in
`edx`. The Sparkasse street calls it with `(0, slot)`, `(3, 1)` and
`(2, 2)`.

1. If `current_x + 0x32 < mouse_x`, with mouse x at `[0x369A0]`, the
   facing object is `[0x69102]+0x12`. Otherwise it is `[0x69102]+0x11`.
   `0x17B60` and `0x13320` place and show it at the current coordinates.
2. With sound enabled, `[0x69102]` chooses `FRANK.VOC` or `JENNY.VOC`.
   A busy sample handle (`0x43F96 == 2`) suppresses playback.
3. Side 2 puts `[0x69102]+0x14` in `[0x69776]` for the next room.
   Side 1 puts `[0x69102]+0x13` there.
4. The destination goes into `[0x69772]`. The room-change deadline at
   `[0x697C2]` is `ticks + 0x23` (35 interrupt ticks), and the walk
   cycle at `[0x697B6]` starts with `ticks + 0x82`.

## Moving within a room

`0x1953C` takes x in `eax` and y in `edx`. It writes the coordinates to
the walk table, compares the new x with the current x for facing and sets
the busy deadline `[0x697BE] = ticks + 0x1E`.

The [scene helper](helper-scenes.md) at `0x17C48` places objects
`[0x69102]+0xC…0xF` and offsets `+0x19/+0x1A` at `(ecx, stack_y)`.
It sets `[0x697AE] = ticks + 10`.

## The frame pass

`0x18590` calls `0x19760` to service the walk timers. The game counter
`[0x69964]` advances on AIL's [chained legacy timer](timers.md). With
the shipped divisor of 9943, six or seven hardware interrupts make one
game tick. Rendering waits independently for retrace. At 18.2 Hz the exit
delay of `0x23` ticks is about 1.9 seconds and the idle step of `0x96`
ticks about 8.2 seconds.

| Deadline | Action on expiry |
|---|---|
| `[0x697C2]` | Clear the deadline at `0x197AE`, hide the actor, refresh the mouse at `0x40342`, enter the destination with `0x11FA0([0x69772])`, then play `BREMS.VOC` subject to `[0x68ED2]` and the busy check. |
| `[0x697BE]` | Place `[0x69102]+0x13` at the current coordinates, hide the actor, call `0x19B1C` and show the arrival pose `+0x13`. |
| `[0x697AE]` | Switch to the companion at `[0x68EEE]` from `0x17C48` and set `[0x697B6] = ticks + 0x1E`. |
| `[0x697B6]` | Add `0x96` to the current tick for the next deadline, hide the actor and show `[0x69102] + table[[0x6976C]]`. Step 2 plays `UPDOWN2.VOC`. |

## Idle poses and saved state

The idle index `[0x6976C]` runs from 0 through 4. Selector 2 chooses
table A. All other values choose table B. The entries are object offsets
in the shared range 0–79 where object ids equal type ids. Types 12–15 and
25–26, among others, have 30-frame lists.

| Table | Code offset | Five DWORDs |
|---|---|---|
| A | `0x10D8` (address `0x110D8`) | 6, 6, 24, 6, 23 |
| B | `0x10EC` | 5, 5, 22, 6, 21 |

The idle deadline starts at `ticks + 150` and expires on a signed
comparison that includes equality. The program hides the current actor
at `0x1999F..0x199B6`, selects the table at `0x199C0..0x199D4`, shows
the new actor at `0x19A5E..0x19A6F` and writes it into the walk record
at `0x19A74..0x19A81`. The show routine `0x13320` writes the drawn word
at `0x13453`. Ordinary idle steps thus change both the object records
and the walk records in a save.

Location 0 also cycles the scenery. The timer `[0x697B2]` has no zero
check. It restarts at `ticks + 0x50`, hides `0x56..0x5B` and shows
`0x50 + table6[[0x6976F]]`. The six entries at code offset `0x1100`
are 9, 7, 10, 7, 11, 7.

## See also

- [Scene helpers](helper-scenes.md) — player and companion placement
- [Timers](timers.md) — AIL interrupts and the game counter
- [Save format](../formats/saves.md) — object and walk records

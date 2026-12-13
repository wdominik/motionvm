[← Documentation index](../../../README.md)

# Location 3 — the car rental office

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The clerk leaves after the second conversation. Only then can the
player open the car door to reach the earring or inspect the rental
information. The room uses `loc04.pal` and `ZOFF03.XMI`.

| Range, end exclusive | Routine |
|---|---|
| `0x1E1EC..0x1E85C` | Entry and clicks |
| `0x1E85C..0x1ECF6` | Room frame |
| `0x148F8..0x14995` | Setup for scenes `0x0D` and `0x0E` |
| `0x1B97C..0x1B9AC` | Dialogue tables and voice prefix |
| `0x1953C..0x195F3` | Movement within the room |
| `0x17C48..0x17D83` | Pickup pose and inventory cursor |

## Entry and state

| Byte | Meaning |
|---|---|
| `0x68F03` | Street door open |
| `0x68F04` | Clerk departure animation active |
| `0x68F05` | Departure requested after scene `0x0E` |
| `0x68F06` | Scene `0x0D` selected |
| `0x68F07` | Clerk gone |
| `0x68F08` | Earring taken |
| `0x68EFC` | Cross-room condition for the second conversation, exactly 1 |
| `0x69126` | First greeting underway or complete |

When `0x69126` is zero, entry schedules the greeting for `ticks+50`.
It schedules the street door to close at `ticks+10`, shows `0x58`,
disables slot 1, hides departure object `0x55`, starts the music and
calls `0x19458` for the walk-in. Showing the door leaves the open byte
alone.

## Clicks

Entry cursor −1 bypasses the busy check. At `0x1E27C` the handler
passes `D[365C4]=[0x20,0x1E]` with count `D[365CC]=2` to `0x17BC8`.
The list is at `0x865C4`, file offset `0x945C4`. Pending movement,
arrival and pickup poses block interaction first. Then the helper tests
the inspection and greeting poses relative to the protagonist. A drawn
word of exactly 1 blocks a click.

After this check and before comparing slots, `0x1E289..0x1E298` sets
channel 0 colors to `(0xE0,0x99,0x80)`. Even an unknown hotspot gets
these colors without changing the text countdown. Each room frame also
sets them. Talk (5) on slots 2–8 and 10 calls the default Talk routine.
Unlisted actions do nothing. The Look column pairs each voice with its
text displacement.

| Slot | Look (7) | Use (6) | Other action |
|---|---|---|---|
| 2, license plate | `SP153.VOC` / `0x4ABBC` | Default | |
| 3, earring | `SP154.VOC` / `0x4ABF0` only before pickup | Take it, or default if taken | |
| 4, closed car door | `SP156.VOC` / `0x4AC94` | Open after the clerk leaves, otherwise `SP167.VOC` / `0x4AC58` | |
| 10, open car door | `SP157.VOC` / `0x4ACEC` | Close after the clerk leaves, otherwise `SP167.VOC` / `0x4ACB0` | |
| 5, street door | `SP158.VOC` / `0x4AD14` | Toggle the flag and `0x58`, sound 3 to open and 2 to close | Walk (4) with the flag set hides `0x57` and goes to room 1, side 1 |
| 6, car | `SP159.VOC` / `0x4AD3C` | `SP160.VOC` / `0x4AD70` after the clerk leaves, otherwise `SP161.VOC` / `0x4ADA0` | |
| 7, rental information | Inspect after the clerk leaves, otherwise `SP163.VOC` / `0x4ADF8` | Same as Look | |
| 8 | `SP164.VOC` / `0x4AE1C` | Default | |
| 9, clerk | `SP165.VOC` / `0x4AE44` | Default | Talk selects the scene |

Opening the car door shows `0x59`, disables slot 4 and enables slot 10.
If the earring is still there it also shows `0x51` and enables slot 3.
Closing reverses these actions. Once the earring is taken, neither
action changes slot 3 or `0x51`.

Pickup at `0x1E326..0x1E390` plays sound 1 and `SP155.VOC` with text
`0x4AC28`, hides `0x51` and calls `0x17C48` with item `0x27`, direction
1, side 0 and position `(current_x - 60, current_y - 10)`. It then sets
the taken byte, leaving slot 3 enabled. The helper enables the item,
then enables and selects cursor 2. It restores the still pose after
10 ticks.

## The clerk's conversations

Talk selects `0x0D` and sets `0x68F06` unless `0x68EFC` equals 1 and
`0x68F06` is already nonzero. With both conditions met, Talk selects
`0x0E` and sets the departure request immediately.

The setup at `0x148F8` uses `0x54` for the clerk at rest and listening, `0x56`
and `0x52` for talking and color `0xB7`. The player's talk and listen objects
are `[0x69102] + 9` and `[0x69102] + 2`, counted from the player object base.
The voice prefix is `re` at displacement `0x4A36C`. Both player voice variants
are present for the player lines in the shipped archives.

| Scene | Table of 10-byte records | Lines | Voice scene |
|---|---|---:|---:|
| `0x0D` | `0x83338` | 4 | 13 |
| `0x0E` | `0x83360` | 5 | 14 |

The main loop skips the room frame on every dialogue tick, including
the last. On the next room frame the request hides blink object `0x53`
and calls `0x1953C(160,100)`. It then clears the request and schedules
departure for `ticks+25`. The movement routine compares destination x
with current x for facing, places the movement sprite at the old point,
writes the destination and sets arrival to `ticks+30` and idle to
`ticks+150`.

Once the departure deadline passes, the room disables slot 9, hides
`0x56`, `0x54`, `0x52` and `0x53` and shows `0x55`. From frame 17 on,
**every update** plays sound 3 and shows `0x58`. At frame 21 or above
the same update also hides `0x55` and `0x53`, marks the clerk gone,
clears the animation flag and schedules door closure at `ticks+10`.
Closure plays sound 2 and hides `0x58`.

Both frame comparisons (`0x1EA55` and `0x1EA5D`, then `0x1EA73` and
`0x1EA7B`) use signed words. Negative frames do neither action.

## Deadlines and poses

| Deadline | Action | Delay in ticks |
|---|---|---:|
| `0x6977A` | Close the door after entry | 10 |
| `0x69782` | Start the first greeting | 50 |
| `0x6979E` | Restore the actor after the greeting | 40 |
| `0x6978E` | Hide `0x57` | 150 |
| `0x697DA` | Blink | 80 / 4 |
| `0x697CA` | Start the departure | 25 |
| `0x697C6` | Close the door after departure | 10 |
| `0x697CE` | End inspection | 72 |

A deadline must be nonzero and satisfy `deadline < ticks`, except for
the blink, which also fires at equality. An unarmed blink timer or
a value of exactly 1 in any of the clerk-gone, animation or request
bytes rearms it for 80 ticks and clears the shared blink phase at
`[0x6976D]`. Otherwise it alternates showing `0x53` for 4 ticks and
hiding it for 80.

The greeting plays `SP166.VOC` with text `0x4AE74`. It hides the actor,
saves `[0x69102] + 2` for restoration, places and shows the pose
`[0x69102] + 0x1E`, sets the 40-tick timer and sets `0x69126`.
At `0x1EC06` the program clears the frame word before showing the
greeting pose, even if the pose is already drawn.
Restoration shows the saved actor and `0x57` and starts the latter's
150 ticks. Later entries skip the greeting.

Inspection hides `0x50` and the current actor, saves the default actor
and places and shows `[0x69102] + 0x20`. It plays `SP162.VOC` with
text `0x4ADC0` and sets inspection for 72 ticks and idle for 150.
Expiry hides the inspection pose and shows `0x50` and the saved actor.

The loader clears `0x697DA` and the contiguous room timers. It leaves
`0x6979E`, `0x697C6`, `0x697CA` and `0x697CE` intact. These addresses
are shared across rooms.

## See also

- [Sparkasse street](loc-01-sparkasse.md) — the street door's destination
- [Walking](../../../engine/walking.md) — movement and arrival
- [Item use](../../../engine/item-use.md) — shared setup for the two scenes

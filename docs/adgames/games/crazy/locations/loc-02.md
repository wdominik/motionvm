[← Documentation index](../../../README.md)

# Location 2 — the shop

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The shop handler at `0x1DB14` starts the shopkeeper's scenes and sets
the deadlines for the door, the flash and the shopkeeper waking up. The
frame routine at `0x1E09C` tests them in the same pass as the blink timer.

## Entry and clicks

Entry at `0x1DB28..0x1DC06` sets the door deadline to `ticks + 10`,
shows `0x52/0x50` and hides `0x54/0x53/0x55/0x56`. At stage 3 it shows
shopkeeper `0x56` without hiding `0x59`. All other stages show `0x59`.
Entry shows `0x51` for an untaken bill. If the player already has the
bill, entry leaves `0x51` unchanged. A zero sweets flag enables slot 7.
The door flag carries over. Music precedes walk-in.

A click first calls `0x17BC8` with count 1 and the sole entry `-1`.
Only the three shared movement and pickup deadlines can block the click.
There is no test of a drawn object. After the check passes,
`0x1DC29..0x1DC38` sets channel 0 to `(0xE0, 0x99, 0x80)`.

The handler toggles the door, handles the return to the street and gives
Look and default replies. It compares the shopkeeper's stage as an
unsigned value.

| Range | Action |
|---|---|
| `0x1DDB1..0x1DE68` | Only stage 3 allows the bill pickup. Play sound 0 and the line, hide `0x51`, show `0x57`, disable slots 2 and 3, set the flash for `ticks + 100`, call pickup `(0x53, 2, 0, current_x, current_y)`, then set bill flag `0x30` to 1. |
| `0x1DE9C..0x1DF31` | Talk at stage 0 sets stage 1 and starts scene 9. Stage 1 advances to 2 and starts scene 10 only if flag `0x65` is nonzero and `0xDC` equals 1. Stage 2 advances to 3, starts scene 11 and immediately sets the wake deadline to `ticks + 20`. Other stages give the fallback reply. |
| `0x1DF70..0x1DF9B` | Payment with cursor `0x40` clears its inventory byte without another ownership check, selects cursor 0, rebuilds the inventory list, starts scene 12 and sets sweets flag `0x32` to 1. |
| `0x1E015..0x1E07C` | Any nonzero sweets flag permits pickup. Play sound 1, hide `0x5A`, disable slot 7 and call pickup `(0x1E, 1, 1, current_x, current_y)`. The flag stays set. |

Scene setup `0x13E78` returns immediately, so the wake deadline runs
during scene 11. Both pickups use `0x17C48` for the actor's reach pose
and coordinates. The helper grants an item only when its byte is zero,
keeps any nonzero value and selects cursor 2.

## Frame order

1. **Door.** An inclusive signed dword comparison calls `0x1794C` at or
   after the deadline. The helper clears the deadline, plays the door
   sample and hides the door. The room then clears the door flag.
2. **Blink.** The shared deadline also uses an inclusive signed test.
   Below stage 2 the object alternates between 4 ticks visible and 80
   hidden. From stage 2 on, resetting the blink state leaves the object's
   visibility alone.
3. **Flash.** Once the tick passes the deadline, hide `0x57`.
4. **Wake.** Once the tick passes the deadline, replace `0x59` with `0x56`.

## See also

- [Inventory](../../../engine/inventory.md) — enabled items and cursors
- [Item use](../../../engine/item-use.md) — shared pickup behavior
- [Dialogue](../../../engine/dialogue.md) — scene setup and playback

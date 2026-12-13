[← Documentation index](../../../README.md)

# Location 42 — The locker room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The six lockers at slots 5–10 all call the [MMIND launcher](../children/launcher.md).
The entry and click handler occupies `0x38070..0x38889`. The frame
dispatcher runs the room's frame code inline at `0x3FEF3`. A second copy
occupies `0x3888C..0x388E0`. Both ranges exclude the end address.

## Entry and clicks

Entry hides `0x59`, disables slot 2, hides `0x56`, disables slot 1 and
then hides exactly `0x5D` through `0x62`. It starts the music and calls
the walk in. Other pickup objects, flags and timers survive. The busy
table at `0x86760` has one entry, −1. The handler leaves channel colors
alone.

All slots from 0 through 13 have Look lines. Talk gives the default
response on slots 1–13, as does Use on slots 0–2 and 11–13. Unlisted
pairs are silent. Neither pickup has an extra chapter, ownership or
visibility test in the handler.

| Slot | Action | Result in order |
| --- | --- | --- |
| 0 | Talk | Show `0x53`, hide `0x51`, start scene `0x84` and arm timer 1 for `ticks+30`. |
| 1 | Look | Display the line without a voice, then call `0x127D0` with `JE140C_1.VOC`. |
| 2 | Look | Display the line without a voice, then call `0x127D0` with `FR140C_1.VOC`. |
| 3 | Use | Play sound 1 and the line, hide `0x5C`, disable slot 3, hide `0x5F` and pick up `0x3D` with direction 1, side 0. |
| 4 | Use | Set flag `0xD5` to 1, play sound 1 and the line, hide `0x5B`, disable slot 4, hide `0x60` and pick up `0x39` with direction 1, side 1. |
| 5–10 | Use | Test the corresponding locker. |
| 11 | Walk | Enter room 41, side 1. |

## Opening a locker

Slots 5–10 have flag bytes `0xA5` through `0xAA` and objects `0x5D`
through `0x62` in order. Only slot 5 tests the drawn word first. If it
equals 1 the handler hides the object and returns.

For all six lockers a flag of exactly 1 shows the object and returns
without changing hotspots or repeating a reward. Every other flag value
calls `0x1AF4C(7)`. Only **`eax == 1`** earns a reward. The handler
performs the following actions, then writes 1 to the locker flag. Other
results return without a reward.

| Slot | Actions on success |
| --- | --- |
| 5, 6, 10 | Show the locker object, play sound 5 and the line. |
| 7 | Show `0x5F`, enable slot 3, show pickup `0x5C`, play sound 1 and the line. |
| 8 | Show pickup `0x5B`, enable slot 4, show `0x60`, play sound 1 and the line. |
| 9 | Show `0x61`. For base 0 show `0x59` and enable slot 2, otherwise show `0x56` and enable slot 1. Show `0x61` twice more, play sound 0, set story byte `0xA4` to 7 and start `0x85`. |

Slot 9 really makes all three calls to show `0x61`. The two protagonists
also take different voice and sprite assignments in the ensuing scene.

## Dialogue and frame

Both scenes use the current actor, player color `A7`, NPC color `D0` and
the scene ID as the voice scene ID. The player values are offsets from the
protagonist base. The NPC pairs are absolute hexadecimal sprite IDs.

| Scene | Table | Count | Prefix | Player talk/listen | NPC idle → talk → listen |
| --- | --- | ---: | --- | --- | --- |
| `0x84` | `0x85E40` | 11 | `wa` | 9/2 | `51/0` → `52/0` → `53/0` |
| `0x85`, base 0 | `0x85EB0` | 9 | `je` | 8/1 | `59/0` → `58/0` → `59/0` |
| `0x85`, other base | `0x85EB0` | 9 | `fr` | 8/1 | `56/0` → `55/0` → `56/0` |

Dialogue suspends subsequent room frames until it returns. The frame
routine clears timer 1 only when it is nonzero and the signed comparison
`deadline < ticks` holds. It then hides `0x53` and shows `0x51`.

## See also

- [Minigame launcher](../children/launcher.md) — the call and its return value
- [MMIND](../children/mastermind.md) — the game behind the six lockers
- [Location 41](loc-41.md) — the destination of the walk through slot 11

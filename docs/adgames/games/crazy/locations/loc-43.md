[← Documentation index](../../../README.md)

# Location 43 — the photo shop

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The shopkeeper's conversation byte `0x91` and story byte `0xA4`
govern the photograph. The handler at `0x388E0..0x38D12` and frame
routine at `0x38D14..0x38F37` use dispatch branches `0x3FCB7` and
`0x3FF17` respectively. The ranges exclude their end addresses.

## Entry and clicks

Entry sets room timer 0 to `ticks+10`, shows door `0x57`, hides photo
`0x51`, starts music and calls walk-in. It leaves the door flag `0x90`,
conversation and story bytes alone.

The busy table at `0x86768` contains `[0x1E,0x52]`, count 2. Only
`0x1E` takes the protagonist base. A drawn word of exactly 1 on either
object or any shared movement timer blocks input before the handler
sets colors `(E0,99,80)`.

All slots 0–6 have Look lines. Talk gives the shared default except
at slot 1 and Use gives the shared default except at slot 5. Unlisted
combinations do nothing.

| Slot and action | Condition | Result |
|---|---|---|
| 1, Talk | `0x91 == 0` | Set the conversation byte to 1 and start scene `0x86` |
| 1, Talk | `0x91 == 1` | With item `0x3B`, raise `0xA4` to at least 3 and set the conversation byte to 2. Start `0x86` either way. |
| 1, Talk | `0x91 >= 2` | Play the refusal |
| 1, cursor `0x26` | Unsigned `0x91 >= 1` | Select cursor 0, remove `0x26`, raise `0xA4` to at least 4, set the conversation byte to 2, play sound 0 and start `0x88` |
| 5, Walk | Door byte nonzero | Walk to room 41, side 1 |
| 5, Use | Door byte nonzero | Play sound 2, clear the byte and hide `0x57` |
| 5, Use | Door byte zero | Play sound 3, show `0x57` and set the byte to 1 |
| 6, cursor `0x3B` | `0xA4 == 4` | Start the photograph. Any other story value plays the refusal. |

The photograph branch tests the cursor without a further ownership
check. It removes item `0x3B`, selects cursor 0, shows `0x52`, sets
channel 1 and plays `SP798.VOC` through `0x12840`. It sets story to 5
and conversation to 3, arms room timer 2 for 70 ticks, sets flags
`0x255` and `0x41` and arms idle for 500 ticks.

Channel 1 takes text `D[523D8]`, colors `(A7,99,80)`, centered style,
x 0, y `0xAA`, wrap `0x13F` and seed and countdown 100. Direct channel
setup bypasses the usual subtitle test for a single line. The voice
still depends on speech mode.

## Frame order

Additions wrap at 32 bits and comparisons use signed dwords. The door
closes at equality. All other deadlines must be nonzero and strictly
earlier than the current tick.

1. When nonzero timer 0 satisfies `deadline <= ticks`, clear it, play
   the raw sample `DOOR2.VOC`, hide `0x57` and clear the door byte.
2. On timer 2, clear it, hide the current actor and restore the walk
   record's default actor ID. Reset the frame of protagonist `+0x1E`,
   place and show it at the walk coordinates, play sound 6 and set
   `D[6979E] = ticks + 40`.
3. When `D[6979E]` expires, clear it, set `0x25F = 1`, hide `0x52`
   and the photograph pose, show the actor and `0x51` and set timer 1
   to `ticks+150`.
4. `0x38E6F` tests **the same field** again. The branch repeats the
   pose restoration and plays sound 1, but the earlier check leaves
   the deadline zero.
5. On timer 1, clear it and hide `0x51`.

The rental office also uses `D[6979E]` for its greeting.

## Dialogue

Setup occupies `0x16AB0..0x16B82`. The separate count branch is at
`0x14BB5..0x14BCC`. Dispatch uses the following records.

| Scene | Table | Lines | NPC prefix | Voice scene |
|---|---|---:|---|---|
| `0x86` | `0x85F0C` | 9 | `hi` | `0x86` |
| `0x88` | `0x85FB8` | 7 | `hi` | `0x88` |

Both use the current actor, player talk and listen offsets 8 and 1
from the protagonist base and player and NPC colors `A7` and `D0`.
The absolute NPC pair is `(0x54,0x56)` when idle or listening and
`(0x53,0x56)` when talking.

## See also

- [Location 41](loc-41.md) — the shop door's destination
- [Car rental office](loc-03.md) — the shared deadline
- [Text and speech](../../../engine/text-and-speech.md) — subtitle and voice controls

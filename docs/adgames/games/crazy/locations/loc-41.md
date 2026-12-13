[← Documentation index](../../../README.md)

# Location 41 — city street

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Click dispatch at `0x3FC9B` selects the street handler
`0x37C84..0x3803D`, end exclusive. The frame table selects a direct
return at `0x3FF2A`. The adjacent routine `0x38040` has no part in the
room update. The street has no dialogue setup or minigame launcher.

## Entry and doors

Entry clears the two door bytes and hides the two door objects. It calls
music and then walk-in, with no further local timer or story writes.

| Slot | Flag | Byte | Object |
|---:|---|---|---|
| 1 | `0x8E` | `D[68F5E]` | `0x50` |
| 3 | `0x8F` | `D[68F5F]` | `0x51` |

The busy table at `0x86758` contains `[-1]` and count 1. The shared
movement timers block clicks before the handler sets colors `(E0,99,80)`.

All slots 0–8 have Look text and use default Talk. Only the doors have
their own Use action. Any nonzero flag closes the door with sound 2,
clears the flag and hides the object. A zero flag opens it with sound 3,
shows the object and sets the flag to 1.

## Walking

| Walk slot | Condition | Destination |
|---|---|---|
| 1 | Door flag `0x8E != 0` | Room 0, side 1 |
| 3 | Door flag `0x8F != 0` | Room 43, side 1 |
| 5 | Unsigned story byte `0xA4 >= 5` | Room 42, side 1 |
| 8 | None | Room 8, side 1 |

Below the threshold, slot 5 plays the refusal at `D[51E18]` with
voice `D[51E0C]`. Walk on a closed door and all unhandled cursor and
slot combinations do nothing.

## See also

- [Location graph](graph.md) — connections between rooms
- [Room 42](loc-42.md) — the destination gated by story byte `0xA4`
- [Room 43](loc-43.md) — the door at slot 3

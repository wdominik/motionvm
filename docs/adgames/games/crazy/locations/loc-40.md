[← Documentation index](../../../README.md)

# Location 40 — machinery room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The three buttons advance an unsigned byte at `D[68F5D]` (flag
`0x8D`). **Use slots 2, 4 and 3 in that order** to reach state 3.
Values 3 through 255 survive every button press.

The click dispatcher selects `0x3FC8D` for the handler at
`0x374E8..0x37B67`. The frame dispatcher selects `0x3FEEC` for
`0x37B68..0x37C82`. Both ranges exclude the end address.

## Entry and buttons

Entry calls room music followed by walk-in. The puzzle byte, objects,
inventory and local timers keep their state. The busy table at `0x86750`
contains `-1` and count 1. Only the shared walk, arrival and swap timers
block clicks. The handler then sets channel 0 colors `(E0,99,80)`.

Each button first plays its own sample, shows its sprite and sets
`D[69782] = ticks + 6`. The last column applies only below state 3.

| Slot | Sample | Sprite | State change |
|---:|---|---|---|
| 2 | `HUPE3.VOC` | `0x50` | 0 becomes 1, otherwise reset to 0. |
| 4 | `GYRO2.VOC` | `0x52` | 1 becomes 2, otherwise reset to 0. |
| 3 | `HUPE2.VOC` | `0x51` | 2 becomes 3 and sets `D[6977E] = ticks + 10`, otherwise reset to 0. |

## Other clicks

Slots 0–8 have Look lines. Talk on slots 0 and 1 plays `CARFX.VOC`
directly. Other supported Talk actions use the shared default.

| Slot | Condition | Action |
|---|---|---|
| 0, 1 | Use below state 3 | Play `SIRENEN.VOC`, then a refusal line that can replace the sample. |
| 0 | Use at state 3 or above with item `0x52` absent | Hide `0x55`, play `PROPF.VOC`, disable slot 0 and pick up `0x52` with direction 2, side 0 at the current position. |
| 1 | Use at state 3 or above | Play the other refusal line. |
| 5 | Look | Test the drawn word of `0x57` for exactly 1 and distinguish item `0x2F`. |
| 5 | Use | Close with sound 9 or open with `BUZSCREM.VOC`. |
| 5 | Cursor `0x2F` and drawn word 1 | Play `PLOPCRAS.VOC`, remove the item, select cursor 0 and play the line. |
| 6, 7, 8 | Use | Default Use. |
| 7 | Walk | Enter room 39, side 1. |

Other cursor and slot combinations leave the puzzle alone. There are no
dialogue scenes or external minigames here.

## Frame

Both additions wrap at 32 bits. The frame tests for a nonzero deadline
strictly less than the signed current tick. Equality waits. It first
consumes timer 1 (`D[6977E]`), plays `POLTER.VOC`, hides `0x53/0x54`
and shows `0x55/0x56`. It then tests and consumes timer 2 (`D[69782]`)
and hides `0x50..0x52`.

## See also

- [Room 39](loc-39.md) — the destination of slot 7
- [Text and speech](../../../engine/text-and-speech.md) — how a line replaces a sample
- [Inventory](../../../engine/inventory.md) — item and cursor state

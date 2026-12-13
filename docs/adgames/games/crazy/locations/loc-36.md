[← Documentation index](../../../README.md)

# Location 36 — Chinese shop

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

In [room 35](loc-35.md), Use on slot 3 opens the shop door and Walk
enters the shop. The return is through slot 5 to room 35, side 1.
The transaction depends on two separate bytes, the stage that selects
the conversation and the value tested after it ends.

| Routine | Address or range, end exclusive |
|---|---|
| Handler | `0x363D8..0x36638`, final byte is padding |
| Frame | `0x36638..0x366BC`, final three bytes are padding |
| Dispatch | Click `0x3FC55`, frame `0x3FED0` |
| Dialogue setup | `0x1671D..0x1679B` and the scene count branches |
| Dialogue dispatch | `0x1C2F2..0x1C352` |

## Entry and clicks

Palette 37 is `loc33.pal`, the background is BMS 36 and the music is
`ZOFF06.XMI`. The walk record at `0x82D08` has selector 2 and default
coordinates (163, 50). Flag offsets are relative to `D[68ED0]`.
`F[x]` is byte `D[68ED0+x]` and `I[x]` is byte `D[697EC+x]`, with
hexadecimal flag and item IDs.

Entry sets timer 0 to ticks + 10, shows door `0x54`, calls room music
and then calls walk-in. Door byte `0x86`, story progress and the
transaction timer retain their values.

The busy table at `0x86730` holds `[-1]` and count 1. Only the shared
walk, arrival and swap deadlines block clicks. The handler sets colors
`(E0,99,80)` after that check. All six slots 0–5 have Look text and
voice pointers. Slots 1–5 use default Talk and slots 0–4 use default
Use. Unhandled pairs do nothing.

Use on slot 5 closes an open door for any nonzero `0x86`. It plays
sound 2 before clearing the byte and hiding `0x54`. Opening plays sound
3 before showing `0x54` and setting the byte to 1. Walk requires a
nonzero byte.

## The transaction

Talk on slot 0 at `0x36447..0x3647F` compares chapter 2 progress byte
`0xA1` as an unsigned value.

| Stage | Action |
|---|---|
| Below 6 | Start scene `0x72` without changing the stage. |
| 6 | Start scene `0x73` and set timer 1 to ticks + 30. |
| Above 6 | Play the line at `D[51148]` with `SP699.VOC`. |

Dialogue takes the place of the room frame. Timer 1 can act only after
scene `0x73` returns. The frame checks the two nonzero deadlines in
order, both signed.

1. Timer 0 closes the door **at or before** the current tick. The helper
   clears the timer, replaces the active sample with `DOOR2.VOC` and
   hides `0x54`. The caller clears `0x86`.
2. Timer 1 expires **strictly before** the current tick. At
   `0x3668F..0x366B7` the frame consumes the timer and tests
   helper byte `0x28`. Only **`F[28]==2`** sets `0xA1=7`, subtracts
   50 from the pending cash dword `D[69114]` and starts scene `0x75`.
   All other values start `0x74`, leaving stage 6 and the cash intact.

The charge has no funds check. Subtraction from `D[69114]` wraps at 32
bits even for a negative balance or signed underflow. The test uses
the helper byte itself, independent of the chapter number. This branch
grants no recipe and leaves the cash item enabled. It calls no child
program.

## Dialogue

All four scenes use the current actor, protagonist talk/listen offsets
8/1, player color `A7` and prefix `ch`. The NPC uses `50/53` at rest
and while listening, `51/53` while talking and color `D0`. Sprite IDs
are hexadecimal. The count jump table at `0x13E40` gives the number of
ten-byte records.

| Scene | Table | Count |
|---|---|---:|
| `0x72` | `0x857BC` | 15 |
| `0x73` | `0x85854` | 14 |
| `0x74` | `0x858E0` | 1 |
| `0x75` | `0x858EC` | 15 |

For both protagonists every required voice other than 99 has a
parseable VOC payload in the shipped files.

## See also

- [City](loc-35.md) — the shop entrance
- [Foreign currency](../foreign-currency.md) — the cash item and pending amount
- [Dialogue](../../../engine/dialogue.md) — when room frames resume

[← Documentation index](../../../README.md)

# Location 38 — the inventor's workshop

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The inventor's room uses palette 39 (`loc35.pal`), BMS 38 and music
`ZOFF16.XMI`. The selector-1 walk record at `0x82D3C` gives `(176,52)`.
Flags count from `D[68ED0]`.

| Routine | Dispatch | Range, end exclusive, including padding |
|---|---|---|
| Entry and clicks | `0x3FC71` | `0x36B2C..0x36F94` |
| Frame | `0x3FEDE` | `0x36F94..0x3707C` |

The five dwords at `0x36B18`, just past room 37's frame routine, are
code-object-relative targets for the conversation switch.

## Entry and clicks

Entry sets `rt[0] = ticks + 10`, shows door `0x58`, calls music and
starts walk-in. It leaves door byte `0x89`, conversation byte `0x8A`
and other timers alone. The busy table at `0x86740` has count 1 and
only the sentinel `-1`. Clicks must pass the shared walk, arrival and
swap deadlines before the handler sets colors `(E0,99,80)`.

Use on slot 5 toggles `0x89` and `0x58`, with sound 2 to close and 3 to
open. Walk there requires a nonzero door byte and returns to room 37,
side 1. Slots 0 and 2–7 have Look actions. Slot 1 has no actions. Talk
on 2–7 and Use on 2, 3, 4, 6 and 7 give the defaults. On slot 0, Use and
items `0x13`, `0x12` and `0x3A` give instructions or refusals without
making a transaction. Other unhandled pairs do nothing.

## Talking to the inventor

Only Talk on slot 0 dispatches on the unsigned byte `0x8A`.

| State | Action |
|---|---|
| 0 | Start `0x7A`, set state 1 and set `rt[1] = ticks + 20`. |
| 1 | If signed cash `D[69114] >= 75`, subtract 75, grant and select `0x4F`, start `0x7C` and set state 2. Otherwise play `SP718.VOC` with `D[51550]`. |
| 2 | Start `0x7D` and set state 3. |
| 3 | If item byte `0x13` equals 1, start `0x7E`, set state 4 and write chapter 3 progress `0xA2 = 5`. Otherwise play `SP719.VOC` if `0x12` equals 1, `SP720.VOC` otherwise. |
| 4 | If item byte `0x3A` equals 1, select cursor 0, remove `0x3A`, write `0xA2 = 7`, start `0x7F`, set state 5, then grant and select `0x14`. Otherwise play `SP721.VOC`. |
| Other | Play `SP722.VOC` without changing state. |

The signed photo `0x13` takes priority over the unsigned photo `0x12`.
Both tests require exactly 1 and neither consumes a photo. The grants at
`0x36BF8..0x36C08`, `0x36CF5..0x36D05` and `0x37024..0x37034` write 1
only if the byte is zero. They preserve any nonzero value and select the
item in either case.

## The door and the delayed purchase

Timer additions wrap at 32 bits. The dialogue caller defers room frames
until the scene returns. The frame tests the timers in order, using
signed comparisons and skipping zeros.

1. At `rt[0] <= ticks` the entry-door helper clears the timer, replaces
   the current sample with `DOOR2.VOC`, hides `0x58` and clears `0x89`.
2. At `rt[1] < ticks` the frame clears the timer. If helper byte `0x28`
   differs from chapter byte `0x10`, it starts `0x7B` and sets state 1.
   Otherwise it checks for at least 75 in signed cash. Insufficient
   funds give `SP718.VOC` with a different text pointer, `D[518A4]`.
   Success subtracts 75, starts `0x7C`, grants and selects `0x4F`, plays
   sound 1 and sets state 2.

The direct purchase in state 1 grants the item before the scene and has
no sound call. The delayed purchase starts the scene first. Neither path
launches a child program.

## Dialogue

Setup at `0x1679B..0x16831` uses six count routines through `0x13E60`.
Dispatch runs at `0x1C3B2..0x1C42A` with a separate branch for `0x7D`
at `0x1B426`. Every scene uses the current actor, player offsets `8/1`,
player color `A7`, prefix `er` and inventor color `D0`. The inventor
idles on `52/0`, talks on `53/54` and **listens on `51/0`**.

| Scene | Table | Records |
|---|---|---:|
| `0x7A` | `0x85A44` | 27 |
| `0x7B` | `0x85B54` | 4 |
| `0x7C` | `0x85B7C` | 4 |
| `0x7D` | `0x85BA4` | 11 |
| `0x7E` | `0x85C14` | 7 |
| `0x7F` | `0x85C5C` | 9 |

The 10-byte records include trailing speaker bytes. In the shipped
files all non-99 voices for both actors have valid VOC payloads.

## See also

- [Location 37](loc-37.md) — the street outside
- [Dialogue](../../../engine/dialogue.md) — actor poses and scene playback
- [Flags](../flags.md) — chapter progress and inventory state

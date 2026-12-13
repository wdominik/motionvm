[← Documentation index](../../../README.md)

# Location 37 — the chapter 3 street and the key maker

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

In chapter 3 the city exit from room 6 leads here. The street uses
palette 38 (`loc34.pal`), background BMS 37 and music `ZOFF07.XMI`.
The selector-2 walk record at `0x82D22` starts at `(87,76)`. Flag offsets
on this page count from `D[68ED0]`.

| Routine | Dispatch | Range, end exclusive |
|---|---|---|
| Entry and clicks | `0x3FC63` | `0x366BC..0x36A4C` |
| Frame | `0x3FED7` | `0x36A4C..0x36B18` |

The frame returns at `0x36B15`. Two padding bytes separate it from
[room 38](loc-38.md)'s Talk jump table at `0x36B18..0x36B2C`.

## Entry and clicks

Entry clears bank door byte `0x88`, hides `0x54`, calls music and starts
walk-in. The key maker's progress and deadlines carry over. The busy
table at `0x86738` has count 1 and just the sentinel `-1`. The shared
movement deadlines guard clicks before the handler sets colors
`(E0,99,80)`.

**Talk on slot 0** tests progress byte `0x87`. At 0 the handler starts
`0x76` and sets progress to 1. At 1 with impression `0x37` enabled it
starts `0x77`, sets progress to 2 and sets `rt[1] = ticks + 20`. At 1
without the impression it uses `D[5126C]`. All other values give
`D[512A8]`. Both fixed replies use `SP706.VOC`.

| Slot | Cursor | Result |
|---:|---|---|
| 0 | Item `0x37` | Give the instruction at `D[5132C]` with `SP716.VOC`. The transaction requires Talk. |
| 2 | Use | Close the bank door if `0x88` is nonzero, otherwise open it. Toggle the byte and `0x54`, with sounds 2 and 3 for closing and opening. |
| 2 | Walk | With `0x88` nonzero, walk to bank room 0, side 1. |
| 3 | Walk | Play `SP709.VOC` and stay in place. |
| 3 | Talk | No action. The handler skips default Talk. |
| 5 | Walk or Use | Walk to the inventor's workshop in room 38, side 1, without a door test. |
| 6 | Walk | Walk to circus room 6, side 1. |
| 7 | Use | Give the doorway instruction `SP717.VOC`. |

All slots 0–7 have Look pointer pairs. Talk takes the default on slots
1, 2, 4, 5, 6 and 7, Use on 0, 1, 3, 4 and 6. Other pairs are silent.

## Paying for the key

The frame tests for a nonzero `rt[1]` with signed `deadline < ticks` and
clears it before any of the following branches.

1. If helper byte `0x28` differs from chapter byte `0x10`, start `0x79`.
2. Otherwise test the signed cash dword at `D[69114]`. A value below
   25 gives `D[51524]` with `SP718.VOC`.
3. With enough money, subtract 25, start `0x78`, remove impression `0x37`,
   select cursor 0, grant key `0x1B`, select it and play sound 1.

The grant at `0x36ACF..0x36ADF` writes 1 only when the key's inventory
byte `I[1B]` is zero. Any nonzero byte survives and the cursor still
becomes `1B`. The frame does not check ownership of the impression or
progress again. Progress `0x87` stays put even on refusal. There is no
pickup animation or child program call.

## Dialogue

Setup runs at `0x1401F..0x140C7`, with the count routines selected by
`0x13E50`. Dispatch runs at `0x1C352..0x1C3B2`. All four scenes use
prefix `sc`, the current actor, player offsets `8/1` and color `A7`.
The key maker uses `50/0` when idle or listening, `51/53` when talking
and color `D0`.

| Scene | Table | Records |
|---|---|---:|
| `0x76` | `0x85984` | 7 |
| `0x77` | `0x859CC` | 2 |
| `0x78` | `0x859E0` | 8 |
| `0x79` | `0x85A30` | 2 |

The trailing speaker byte after `0x79` is 1. In the shipped files all
non-99 voices for both protagonists have valid VOC payloads.

## See also

- [Location 38](loc-38.md) — the inventor and the next Talk table
- [Location 6](loc-04-08.md) — travel between the circus and the city
- [Inventory](../../../engine/inventory.md) — item bytes and cursors

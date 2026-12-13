[← Documentation index](../../../README.md)

# Location 10 — rear circus wagons and mailbox

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Room 9 leads here through slot 13. Only index 10 in the two 48-entry
dispatch tables selects the wagon handlers. The chapter table immediately
before the click handler holds five dwords of data at `0x2055C..0x20570`.

| Table | Dispatch stub | Routine (end exclusive) |
|---|---|---|
| Clicks `0x3F968` | `0x3FAE9..0x3FAF7` | Entry and clicks `0x20570..0x210BB` |
| Frames `0x3FCF4` | `0x3FDF7..0x3FDFE` | Deadlines `0x210BC..0x2129B` |

The adjacent routine `0x2129C..0x213B9` launches child program 6. Its only
direct caller is `0x21A2D` in `0x21A15..0x21A38`, part of
[room 11](loc-11.md). Neither room 10 routine calls it or the launcher
`0x1AF4C`. Disassembling straight through the data after `0x213BC`
also gives spurious instructions.

## Entry

Palette record 11 names `loc07.pal`. The background is BMS 10 and the
music is `ZOFF15.XMI`. The walk record starts with selector 1 at (126, 95).
Slots 0–12 use polygons 68–80, with slots 0, 1 and 8 disabled. Slots
13–16 have polygon −1. Slot 17 is disabled polygon 485. Objects
`0x50..0x5D` have types 144–157 and start hidden.

Entry (`cursor == -1`) precedes the busy check. It enables slots 10 and 9,
hides `0x50` and `0x58` and disables slot 0. It hides the doors `0x56`
and `0x57` and clears `D[68F0E]` and `D[68F0F]`. If the pig stage
`D[68F35] == 6` and `D[68F7D] == 0`, it shows `0x5C` and enables
slot 8. There is no unconditional reset of that object and slot on the
other path.

| Chapter | Target | Action |
|---:|---|---|
| 1 | `0x206B9` | Show `0x51`. Play SP217 only if item `0x2A` has `D[69816] == 1`. |
| 2 | `0x206EF` | If `0 < D[68F71] < 3`, show Alfred (`0x58`) and enable slot 0. If `D[68F11] == 0`, initialize the mailbox. |
| 3 | `0x2072E` | Clear only `D[68F12]`. |
| 4 | `0x2079C` | No further local action. |
| 5 | `0x20745` | Only if `D[68F11] == 0` and `D[68F74] == 5`, clear `D[68F10]`, set `D[68F16] = 1`, clear `D[68F14]` and initialize the mailbox. |

Mailbox initialization sets `D[68F15]` and `D[68F11]` to 1, shows
`0x54` and hides `0x51`. This leaves **both** `D[68F15]` and
`D[68F16]` set in chapter 5. Invalid chapters skip the table. Walk-in
`0x19458` and room music `0x17A60` follow in that order.

## Clicks

The busy test `0x17BC8` comes before the channel 0 color call
`0x40F70(0,0xE0,0x99,0x80)`. Cursors 4–7 are Walk, Talk, Use and Look.
Slot 0 also accepts item `0x2E`. Unlisted pairs do nothing.

| Slot | Walk | Talk | Use | Look |
|---:|---|---|---|---|
| 0 | No action | Start scene 19 and set `D[68F71] = 2` when stage < 3. Otherwise SP197 | Default use. Item cursor `0x2E` has the separate branch below | SP198 |
| 1 | No action | Default talk | Collect letter only if `D[68F10] == 0`. Otherwise default use | SP199 before collection, SP200 afterward |
| 2 | No action | Default talk | First matching mailbox transition | First matching mailbox line |
| 3 | No action | Default talk | Default use | SP207 |
| 4 | Room 21, side 1, only if right door is open | Default talk | Toggle right door | SP208 |
| 5 | No action | Default talk | Default use | SP209 |
| 6 | Room 25, side 2, only if left door is open | Default talk | Toggle left door | SP210 |
| 7 | SP211 in chapter 1. Otherwise room 24, side 1 | Default talk | Default use | SP212 |
| 8 | No action | No action | Collect pig | SP195 |
| 9 | Room 11, side 1 | Default talk | Default use | SP214 |
| 10 | Room 9, side 1 | Default talk | Default use | SP213 |
| 11 | Room 14, side 1 | Default talk | Default use | SP215 |
| 12 | No action | Default talk | Default use | SP216 |

The right door uses `D[68F0E]` and `0x56`, the left `D[68F0F]` and
`0x57`. Closing plays sound 2, hides the object and leaves the byte at 0.
Opening plays sound 3, shows the object and leaves the byte at 1. Rooms
9, 11, 14, 21, 24 and 25 each have their own handler.

### Alfred and the hat

Here `F[x]` is byte `D[68ED0+x]` and `I[x]` is byte `D[697EC+x]`, with
hexadecimal IDs. Entry at `0x206EF..0x2070E` enables Alfred only for
`0 < F[A1] < 3`. Below stage 3, Talk at `0x207E5..0x20805` starts
scene `0x13` and then sets `F[A1]=2`. Only the hat advances him to 3.

The route back from Serge uses Walk on slot 0, then opens the door at
sitting-room slot 11 and walks through it. Selecting the hat in inventory
and using it on Alfred takes `0x2083D..0x2089C`. The branch at
`0x2083D..0x20895` sets `D[6977E] = ticks + 50` and
`D[68F71] = 3`, refreshes idle to ticks + 150, hides `0x58`, shows
`0x59` and plays sound 1. The hat stays in inventory until the first
frame deadline passes.

### The letter

Use on slot 1 at `0x208FA` plays sound 1, sets `D[68F10] = 1`, clears
`D[68F16]` and sets `D[68F14] = 1`. The pickup call `0x17C48` takes
item `0x3C`, direction 2, side 0 and the current walk coordinates. The
handler hides `0x55`, disables slot 1 and shows `0x51`.

Chapter 5 plays SP201 for Frank or SP202 for the other protagonist at
once. Other chapters set `D[6978A] = ticks + 150` and show `0x50`.
They place the player object (protagonist base + `0x20`) at the current
walk position and start scene 142. The protagonist determines the text
and subtitle continuations.

### The mailbox

Look on slot 2 takes the first match. A nonzero `D[68F12]` or
`D[68F13]` gives SP203, then `D[68F14]` gives SP204, then
`D[68F16]` or `D[68F15]` gives SP205. With all five zero it plays
SP206. Use tests the same bytes in a different order and takes only the
first matching row. The table gives byte offsets.

| First nonzero byte | Sound | Hide → show | State writes | Additional action |
|---|---:|---|---|---|
| `0x68F12` | 2 | `0x51` → `0x52` | `0x68F12 = 0`, `0x68F13 = 1` | None |
| `0x68F13` | 3 | `0x52` → `0x51` | `0x68F12 = 1`, `0x68F13 = 0` | None |
| `0x68F14` | 2 | `0x53` → `0x52` | `0x68F13 = 1`, `0x68F14 = 0` | None |
| `0x68F15` | 3 | `0x54` → `0x55` | `0x68F16 = 1`, `0x68F15 = 0` | Enable slot 1 |
| `0x68F16` | 2 | `0x55` → `0x54` | `0x68F15 = 1`, `0x68F16 = 0` | Leave slot 1 enabled if already enabled |

Chapter 1 starts with all five bytes clear (`0x18B18..0x18B3A`).
Use does nothing in this state even though `0x51` is visible.

### The pig

Use on slot 8 plays sound 1, sets `D[68F7D] = 1`, hides `0x5C`,
disables slot 8, increments the shared byte `D[68F67]` with wraparound
and selects cursor 9. The first item ID is 10, so this grants no item.
Counts 1 and 2 play SP175 and SP176. Count 3 sets the pig stage to 7,
plays SP177, polls the mouse and enters room 19 synchronously. That call
ends the branch. Other counts have no further effect.

## Frame deadlines

The frame tests four shared deadlines in order. Each must be nonzero and
strictly less than the signed game tick. The routine clears each due
deadline before acting on it.

| Order | Deadline | Body | Action |
|---:|---|---|---|
| 1 | `D[6977E]` | `0x210F2..0x2119E` | Hide the walk actor. Select and show actor base + 1, show `0x58` and hide `0x59`. Remove item `0x2E`, rebuild inventory, select cursor 6, start scene 20 and set `D[69782] = ticks + 20`. |
| 2 | `D[69782]` | `0x211CB..0x21203` | Hide `0x58`, zero the frame of `0x59`, show it and set `D[69786] = ticks + 20`. |
| 3 | `D[69786]` | `0x21230..0x21252` | Hide `0x59` and show `0x58`. |
| 4 | `D[6978A]` | `0x2127F..0x21297` | Hide `0x50`. |

The hat check and action at `0x210C1..0x2119E` clear `I[2E]`
(`D[6981A]`) and briefly select cursor 0 before rebuilding the list.
Cursor 6 fails the item test against 10 but still becomes the cursor.
Starting scene `0x14` leaves the remaining checks in this frame active.
The conversation blocks subsequent world frames until it ends.

## Conversations

The scripts use ten-byte records and CP437 text.

| Scene | Prefix | Table | Records | Setup |
|---:|---|---|---:|---|
| 19 / `0x13` | `al` | `0x83548` | 7 | `0x14B31` |
| 20 / `0x14` | `al` | `0x83590` | 16 | `0x14B31` |
| 142 / `0x8E`, Frank | `fr` | `0x8603C` | 6 | `0x16C89` |
| 142 / `0x8E`, other protagonist | `fr` | `0x86078` | 6 | `0x16C89` |

Scenes 19 and 20 use player offsets 8/1 for talking and listening, NPC
idle/listening pair `(0x58,0)` and talking pair `(0x5A,0x5B)`. The NPC
color is `0xD0` and the player's is `0xA7`. Setup chooses 7 records for
`0x13` alone and 16 otherwise in this branch.

Scene 142 uses player offsets `0x20`/2, zero for all NPC IDs and NPC color
`0xD0`. The test `D[69102] == 0` at `0x1C565` selects the table while
the prefix and voice scene number stay the same. Jenny's table supplies
six ten-byte records even though more text follows. All three scenes use
the shared runner and teardown `0x16DD0`. The D key cycles speech mode,
which controls whether the line routine starts a caption countdown.

## See also

- [Room 11](loc-11.md) — the caller of the adjacent minigame routine
- [Dialogue](../../../engine/dialogue.md) — scene playback and teardown
- [Inventory](../../../engine/inventory.md) — cursor selection and item pickup

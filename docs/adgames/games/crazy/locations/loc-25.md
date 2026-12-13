[← Documentation index](../../../README.md)

# Location 25 — Bluff's wagon

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../../../README.md#addresses)).*

The left door in room 10 leads into Bluff's wagon. The exit leads back
to room 10. Neither the handler nor the frame routine loads a room
directly or launches a child program.

Only index 25 in each of the two 48-entry dispatch tables selects these
stubs. The four DWORDs at `0x2E614..0x2E624` are the chapter table
immediately before the handler. They point to `0x2E798`, `0x2E7D5`,
`0x2E815` and `0x2E862` in order. The room makes no call to `0x2E607`.

| Routine | Range, end exclusive |
| --- | --- |
| Entry and clicks | `0x2E624..0x2F0D4`, last return at `0x2F0D0`, then alignment |
| Frame routine | `0x2F0D4..0x2F368`, last return at `0x2F366`, then alignment |
| Dispatcher stubs | `0x3FBBB..0x3FBC9`, `0x3FE60..0x3FE67` |
| Automatic door helper | `0x1794C..0x179B8` |
| Busy helper | `0x17BC8..0x17C45`, room table at `0x8667C` |
| Dialogue setup | `0x160F6..0x161A8` |
| Shared line counts | `0x158A3`, `0x156C1`, `0x15795` |
| Dialogue dispatch | `0x1C0B5..0x1C12D` |

## Entry

Palette 26 (`loc22.pal`) selects BMS background 25. The music is
`ZOFF24.XMI` and the default and current walk positions are (144, 53).
Slots 0–11 use polygons 263–274. Only 3–11 start enabled. Slot 17 has
disabled polygon 485. Objects `0x50..0x5E` have types 438–452. The
initially drawn objects `0x51`, `0x5A` and `0x5C` all disappear before
the chapter test.

Entry bypasses the busy check and sets `D[6977A] = ticks+10`. It
shows door `0x5D` and curtain `0x5E`, hides `0x54` and `0x53` and
disables slot 2. Next it hides `0x51`, `0x5A`, `0x56` and `0x58`,
zeros the frame of `0x58` and disables slot 3. It hides `0x5C` and
disables slot 4 before the chapter branch.

| Chapter | Entry branch |
| ---: | --- |
| 1 | Arm `D[69782]=ticks+65`, enable slot 3, show `0x58` |
| 2 | When `D[68F71] > 4`, enable slot 3 and show `0x5A` |
| 3 | Unless `D[68F6C] == 5`, set `D[69782]=ticks+65`, enable slot 3, show `0x58` |
| 4 | Only when `D[68F73] >= 4` and item bytes `D[69805] == 1` and `D[6982D] == 1`, set `D[69782]=ticks+65`, enable slot 3, show `0x58`. Additionally, when that stage is below 5, show potion `0x5C` and enable slot 4 |
| Other | No extra chapter action |

Chapter 4 tests inventory ids `0x19` and `0x41` relative to
`D[697EC]`. Both bytes must equal 1. Entry leaves the door byte
`D[68F3A]`, object `0x52`, slot 1 and persistent shared timer
`D[6979E]` alone.

After the chapter branch, `0x17A60` starts the music and `0x19458`
handles the walk-in. In any chapter, puzzle stage `D[68F71] == 5`
then sets `D[69786] = ticks+40`.

## Clicks

The busy test at `0x2E92C` precedes the channel 0 colors
`(0xE0,0x99,0x80)`. The table at `0x8667C` contains `0x55,0x1D` and
the count at `0x86684` is 2. `0x17BC8` adds the protagonist base only
to entries below `0x49`, making the second object protagonist `+0x1D`.
A raw drawn word of 1 blocks a click even for an invalid sprite type.
A value of 2 does not. Any nonzero arrival, room-walk or pose-swap
deadline also blocks input.

The ordinary cursors are walk 4, talk 5, use 6 and look 7. Unlisted
combinations return without action.

| Slot | Walk | Talk | Use | Look |
| ---: | --- | --- | --- | --- |
| 0 | No action | Default talk | Default use | `SP509` |
| 1 | No action | Default talk | Take pendulum | `SP524` |
| 2 | No action | Default talk | Toggle bag | `SP510` |
| 3 | Default **use** | Chapter-specific Bluff dialogue | Default use. Item `0x10` has its own branch | `SP514` |
| 4 | No action | Default talk | Take potion | `SP522` |
| 5 | No action | Default talk | Default use | `SP516` |
| 6 | No action | Default talk | Default use | `SP517` |
| 7 | No action | Default talk | Default use | `SP518` |
| 8 | No action | Default talk | Default use | `SP519` |
| 9 | Room 10, side 2, only while door byte is nonzero | Default talk | Toggle door byte/object | `SP521` |
| 10 | No action | Default talk | Default use | `SP520` |
| 11 | Default **use** | Default talk | Curtain/bag interlock | `SP511` |

### Curtain, bag and door

Use on slot 11 always plays `SP513` in chapter 1. In other chapters the
handler tests the drawn words in order.

1. If `0x5E` is drawn with value 1, show `0x54`, hide `0x5E` and enable
   bag slot 2.
2. Otherwise, if `0x53` is drawn with value 1, play `SP512` and leave
   the state alone.
3. Otherwise hide `0x54`, show `0x5E` and disable slot 2.

The bag at slot 2 opens when the drawn word of `0x53` is zero. It shows
`0x53` and, if pendulum inventory byte `D[69808]` is zero, also shows
`0x52` and enables slot 1. Closing hides both and disables slot 1.
Neither curtain nor bag requests a door sound.

Use on slot 9 closes the door with sound 2 or opens it with sound 3.
It hides or shows `0x5D` and writes `D[68F3A]`. Opening the door by
hand leaves the automatic close timer alone.

### Bluff and the two pickups

Talk to Bluff always hides `0x56` and shows `0x58` before selecting
the conversation.

| Condition | Scene |
| --- | --- |
| Chapter 2 | `0x5A` |
| Chapter 3 | `0x5B` |
| Other chapter, `D[68F97] == 0` | Set that byte to 1 and start `0x58` |
| Other chapter, byte nonzero | Scene `0x59` |

Offering item `0x10` outside chapter 4 plays `SP526` and leaves the item
in inventory. In chapter 4 the handler clears the 65-tick timer, plays
`SP515` and sound 1, selects cursor 0, clears `D[697FC]` and rebuilds
the cursor list. It hides `0x56/0x58`, shows `0x55` and sets
`D[6977E]=ticks+30`.

Both pickups rely only on the hotspot and busy checks. The coordinates
below are relative to the current walk position.

- The potion sets `D[68F73]=5`, plays sound 1 and `SP523`, hides
  `0x5C` and disables slot 4. `0x17C48` takes cursor `0x3E`, direction
  1, side 0 and `(x-30,y-15)`.
- The pendulum plays sound 0 and `SP525`, disables slot 1 and hides
  `0x52`. `0x17C48` takes cursor `0x1C`, direction 1, side 1 and
  `(x,y)`. The handler then sets the separate quest byte `D[68F3B]=1`.
  The inventory byte `D[69808]` determines the bag contents on
  subsequent openings.

## Frame order

The door accepts equality. The other five checks require the deadline
to precede the current tick. The table gives the order of the tests.

| Operand | Boundary | Action |
| --- | --- | --- |
| `D[6977A]` | Nonzero and signed `deadline <= ticks` | Call `0x1794C(0x5D)`, clear door byte `D[68F3A]` |
| `D[6977E]` | Nonzero and signed `<` | Clear deadline, hide current actor, place/show protagonist `+0x1D` at current coordinates, set `D[69127]=1`, arm `D[6978A]` +40 |
| `D[6978A]` | Nonzero and signed `<` | Clear deadline, arm persistent `D[6979E]` +100 and `D[69782]` +65, hide protagonist `+0x1D`, show current actor, `0x50`, and `0x5A`, hide `0x55`, start scene `0x5C` |
| `D[6979E]` | Nonzero and signed `<` | Clear deadline and hide `0x50` |
| `D[69782]` | Nonzero and signed `<` | Clear and rearm +65. If the raw drawn word of `0x58` equals 1, hide it, explicitly zero frame `0x56`, and show `0x56`. Otherwise hide `0x56`, explicitly zero frame `0x58`, and show `0x58` |
| `D[69786]` | Nonzero and signed `<` | Clear deadline, hide `0x56`, show `0x58`, and start scene `0x5A` |

The door helper `0x1794C` clears `D[6977A]` itself at `0x17953`.
It always stops the current sample, loads and plays `DOOR2.VOC` when
sound DWORD `D[68ED2]` is nonzero and hides the supplied object.
There is no fade or retrace wait.

The temporary pose leaves the walk record's actor id intact, so the
next timer can show that actor again. The alternation between `0x56`
and `0x58` explicitly zeros the selected frame even when its object
is already drawn.

## Conversations

All five scenes use prefix `bl` and color `0xD0` for Bluff. His idle,
talk and listen pairs are `(0x58,0)`, `(0x5B,0x59)` and `(0x5A,0)`.
They use absolute ids. The protagonist talks on offset 8 and listens on
offset 1. Each scene has one text table.

| Scene | Text table | Lines | Count address |
| --- | --- | ---: | --- |
| `0x58` | `0x84BEC` | 6 | `0x158A3` |
| `0x59` | `0x84C28` | 19 | `0x16191` |
| `0x5A` | `0x84CE8` | 6 | `0x158A3` |
| `0x5B` | `0x84D24` | 8 | `0x156C1` |
| `0x5C` | `0x84D74` | 14 | `0x15795` |

The tables hold 53 ten-byte records. The jump table at `0x13E08` gives
the counts independently of the spacing between tables.

## A round trip in chapter 1

No inventory item is required. In room 10, Use on slot 6 opens the left
door. Walk at (40, 95) in polygon 74 goes to room 25, side 2. Entry
shows Bluff and starts the 65-tick alternation. The ten-tick door timer
starts before the fades and fires on the first room frame afterward.
The initial door image and the door byte can therefore differ.

The first Talk on slot 3 at (115, 115) in polygon 266 starts `0x58`.
Later talks start `0x59`. Looking and trying the curtain leave access
unchanged. Use on exit slot 9 at (145, 55) in polygon 272 reopens the
door. Walk returns to room 10, side 2.

## See also

- [Location 10](loc-10.md) — the left wagon door
- [Location 32](loc-32.md) — the pendulum and Viktor's machinery
- [Location 34](loc-34.md) — the potion in Vanessa's room
- [Inventory](../../../engine/inventory.md) — item bytes and cursor selection

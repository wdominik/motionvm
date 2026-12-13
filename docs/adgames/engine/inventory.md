[← Documentation index](../README.md)

# Inventory and item cursors

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

F4 and a click on the player open the same inventory panel at `0x12E64`.
The caller stays in the inventory loop until the panel closes. This
stops world updates without setting the conversation lock.

| Routine | Work |
|---|---|
| `0x123B8`, `0x12410`, `0x12508` | Build the enabled list, draw the icons and test hits in order |
| `0x12E64..0x132A9` | Load the panel, handle presses and releases, restore the cursor |
| `0x19270..0x193A5` | Page through the list, select, deselect and examine items |

## Opening the panel

F4 at `0x17FBA` checks the conversation lock `[0x68EE1]`, clears the
current line with the empty string at data displacement `0x4995C` and
calls `0x12E64`.

Before dispatching a room hotspot, `0x3FA37..0x3FA72` tests the player
through `0x183EC` and `0x18450`. The rectangle includes both edges. It
extends from the current walk position by `0x23..0x42` in x and
`0x1D..0x3C` in y. Initialization at `0x18907..0x18925` supplies the
offsets. The current actor must be at offset `1`, `2`, `5`, `6`, `8`,
`9` or `0x13..0x18` from the protagonist base. The drawn bit plays no
part in this test.

All three mode bytes `D[68FA0..68FA2]` must be clear. The loading
gate `D[68FA2]` stays set until the last entry fade returns. With the
gates clear a click on the player takes priority over an overlapping room
hotspot for any cursor.

Main initialization at `0x3FFE4` writes 10 to `[0x69710]`. The list
therefore scans enabled cursor IDs **10 through 98** in ascending order.
The description table covers only **11 through 83**.

## Drawing and timing

At `0x12FA3` the call to `0x11DD0` draws the world and existing text
channels without the mouse cursor. Then `0x13028..0x13084` draws
`INVENT.BTN` at `(12,10)`, skipping zero pixels. The file has a four-byte
little-endian dimension header and 187 × 148 pixels in row order. The
program copies the result to the frozen image at `[0x69720]`.

Each frame restores that image, then draws the item icons, current text
channels, any pressed button and finally the cursor. At
`0x12464..0x124CA` the program clips icons to 24 × 24 pixels and keeps
each source image's column stride. Cursor-table BMS IDs are one-based
at run time. The four pressed buttons use `INVENT.BMS` and `BITMAPS.RSC`
and the positions at `0x82FE2`.

The loop calls `0x41070` for elapsed game ticks, so the text countdowns
continue. IRQ time and audio advance independently. World animation,
walk timers and location updates stop. Their deadlines stay in place
and may already be due when the panel closes.

## Press and release

A left press records the hit under the pointer. The button stays lit
until release, which acts on the recorded hit even if the pointer moves.
Selecting an item leaves the inventory open. Right-click cancels a
pending press and changes cursor 2 to 7. Every other cursor, including
a held item, becomes 2.

| Hit | Inclusive bounds | Action |
|---|---|---|
| `0x68` | x 39–57, y 79–101 | Scroll up four items if the offset is at least four |
| `0x69` | x 39–57, y 101–123 | Scroll down four items if `offset < count - 4` |
| `0x6A` | x 39–57, y 123–145 | Close |
| `0x6B` | x 171–189, y 123–141 | Call the F5 menu at `0x12A14` |
| Item | Four columns and four rows from `(65,42)`, pitch 25 | Return the enabled item ID for that cell |

The left buttons take hits in table order, so y = 101 goes to **up**
and y = 123 to **down**. Item rectangles measure 24 × 24 pixels, leaving
one-pixel gaps. Empty cells give no item hit. Each scroll moves one row.
The last page can hold fewer than sixteen items.

For an item hit, `0x192F6..0x19343` applies the first matching rule.

1. Cursor 2 selects the item as the new cursor.
2. A click on the item already held selects cursor 2.
3. Cursor 7 examines the item.
4. Other item combinations have no effect here.

## Cursor restoration and keys

On entry the inventory saves a cursor below 10 and selects cursor 2.
An item cursor stays selected. On close, cursor 2 restores the saved
cursor or becomes 0 if there is none. Other cursors survive closing,
including cursor 7 and a selected item.

Escape closes the panel. F4 has no close action inside the loop. Enter
removes the held cursor only if debug flag `[0x68EDF]` is set and the
cursor exceeds 8. It then selects cursor 0 and rebuilds the list from
offset zero.

## Item descriptions

The 73 pointers at `0x10F14` lie in the code object and contain data
object displacements. The EC card (cursor 43) points to `0x98BB0`,
“damit bist du immer flüssig!”, with `sp58.voc` (`43 + 15`). The shared
dialogue reader uses CP437. IDs outside 11–83 give `SP21.VOC` and the
string at `0x9A1E0`.

Before playback `0x19345..0x19356` sets channel 0's color to `0xE0` and
its outline parameters to `0x99` and `0x80`.

## See also

- [Pixel overlay](pixel-overlay.md) — cursor sprites and room hit tests
- [Save menu](save-menu.md) — the panel at `0x12A14`
- [Item use](item-use.md) — item cursors in the rooms

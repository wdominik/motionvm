[← Documentation index](../README.md)

# Drawing the scene and testing clicks

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

The game composes a 320 × 200 picture in the back buffer at `0x591D0`.
The pixels run **down columns**, with a pitch of 200 bytes. Pixel
`(x,y)` lies at offset `x * 200 + y`. The program copies a full
background, draws objects from ID 109 down to 0 and puts the mouse
cursor on top.

The sprite copy at `0x4015B` takes the width in columns in `ecx`, then
source height and destination height on the stack. Palette index 0 is
transparent. After each column the copy adds `200 - dest_height` to
`edi`. The page flip uses `0x10D99` and `0x10DB7`. The VGA DAC routine
`0x4013C` writes port `3C8` and issues 768 `outsb` from `0x68BD0`.

## Background

On entry `0x11FA0` calls `0x11920`. The palette record at
`location * 16 + 0x50010` holds a `uint16` palette ID and a 14-byte
`locNN.pal` name. The pixel pointer is `0x692D0[palette_id]`. The
loader `0x11608` puts `CIRCUS.BMS[i]` at run-time index `i + 1`, so the
full-screen BMS index is **`palette_id - 1`**.

The program copies `0xFA00` bytes into `[0x69728]`. Each frame `0x11DD0`
copies those bytes into `0x591D0`. Location 1, the Sparkasse, takes
palette 2 (`loc02.pal`) and BMS 1. In `CIRCUS.BMS` the first 49 images,
0–48, are 320 × 200 location and cutscene backgrounds. Further full-screen
images occur at 2596–2603, 2716, 2720, 2726, 2734, 2735 and 2739.

## Sprite types

The type table occupies `0x55EB8..0x7D29C`. The next table starts
exactly `(0x7D29C - 0x55EB8) / 180 = 893` records from the start. The
save block size `0x273E4` agrees with that count. Each 180-byte type
has 30 slots, at `type * 180 + slot * 6` from the table base.

| Offset | Type | Field |
|---:|---|---|
| 0 | `i16` | `CIRCUS.BMS` index, 0 to skip |
| 2 | `i16` | x, with −1 ending the list for `0x17B60` |
| 4 | `i16` | y |

At load time `0x11608` reads each image's dimensions from its header.
The `CIRCUS.BMS` offsets locate the images in `BITMAPS.RSC`. The loader
writes the width and height as two `u16` values per image at `0x55150`,
stride 4.

Bank objects `0x59..0x5B` use the last three types, 890–892. Type 890
starts on BMS 2761, selects 2762 at slot 5, reaches 2748 at slot 18 and
holds at the `(0,0,0)` marker in slot 19. The clerk cycle at `0x11100`
holds `[9,7,10,7,11,7]`. The fixup at `0x19AA9` identifies `0x1100` as
a code displacement. Reading it as data would give `0x51100`.

## Location objects and drawing order

Each location has 110 four-byte records at `0x7D29C`, stride `0x1B8`.
The offset is `location * 0x1B8 + object_id * 4`.

| Offset | Type | Field |
|---:|---|---|
| 0 | `i16` | Type index into `0x55EB8`, −1 for unused |
| 2 | `i16` | Drawn when 1. `0x13320` sets it and `0x13464` or entry clears it. |

In every location the shared walk and interface objects 0–79 start with
`type = id`. Scenery starts at ID 80 (`0x50`). The game starts with
`[0x69102] = 0` and `[0x69106] = 0x24`. Busy tests add `[0x69102]` to
local IDs below `0x49`.

`0x17B60(id, x, y)` writes the point to every slot of the object's type
up to the first `x == -1`. Every frame `0x11DD0` visits IDs `0x6D` down
to 0. For a nonnegative type with drawn field 1, it reads the frame at
`[id*2 + 0x6962C]`, capped at 29, and draws the slot's BMS image at its
coordinates, skipping color 0.

**Only BMS index 0 skips the slot.** Even a full-screen image can sit
away from the origin. Type 818 frame 29 places BMS 2596 at `(80,17)`.
The intro composition routine `0x3C1CC` uses the clipping copy at
`0x4015C` with limits `0x140` and `0xC8`.

On even ticks `0x18590` checks the next slot. A zero BMS index with
`x < 0` or `y < 0` wraps to frame 0. A zero index with both coordinates
nonnegative holds the current frame. Otherwise the frame advances up to
29.

## Cursor

The table at `0x826D4` has 107 six-byte entries. Three signed 16-bit
fields at offsets 0, 2 and 4 give the `CIRCUS.BMS` index, hotspot x and
hotspot y. The mouse position is `[0x369A0]`, `[0x369A4]`. Button bits
0 and 1 at `[0x369A8]` mean left and cycle. At `0x11D04` the program
subtracts the hotspot from the mouse point and clips the image to
x = 0–319 and y = 0–199.

Right-click at `0x03FF2C` sets `[0x32F8C] = ([0x32F8C] + 1) % 8`,
equivalently `(cursor + 1) & 7`. In most locations `0x18590` calls
`0x1854C` every frame. A hit from `0x122BC` adds 4 to cursors 0–3.
A miss subtracts 4 from cursors 4–7.

| Cursor | Hover | BMS | Size | Hotspot | Sparkasse action |
| ---: | ---: | ---: | --- | --- | --- |
| 0 | 4 | 2779 / 2783 | 22×22 | (11,11) | walk |
| 1 | 5 | 2780 / 2784 | 22×22 | (7,20) | talk (`0x193A8` default) |
| 2 | 6 | 2781 / 2785 | 22×22 | (10,10) | use / open / pick |
| 3 | 7 | 2782 / 2786 | 22×22 | (11,11) | look |

## From a click to a slot

Left-click at `0x03FF2C` calls `0x122BC` and passes the result to
`0x3FA28`. The dispatch stub passes `eax = [0x32F8C]` and `edx = slot`
to the room. The handler keeps the cursor in `esi` and the slot in
`edi`. **The slot identifies the hotspot. Cursors 0–7 give the verb.**

The slot table at `0x550F0` has 18 four-byte entries per location. The
row displacement is `0x50F0 + room*72`. At `slot * 4` in the row, the
first `i16` is a polygon ID 0–498 or −1. The `i16` at +2 enables the
slot when nonzero. `0x122BC` tries enabled slots from 0 through 17,
calls `0x12140(polygon_id)` and returns the first hit or −1.

### Polygon intersections

The table at `0x50322` has 499 records of 40 bytes, 497 nonempty.
The displacement `0x322 + id*40` includes empty records, so skipping
one would shift later IDs. Offset 0 is the signed 16-bit vertex count
`n`, 3–9 for a nonempty polygon. Signed 16-bit coordinates follow at
offsets 2, 4, 6 and onward, in order `x0, y0, x1, y1, …`.

The even-odd test at `0x12140` uses the current mouse coordinates.

1. For each edge from `i` to `(i+1) mod n`, order its endpoints by y.
   Keep the edge only for `y_lo ≤ mouse_y < y_hi`. This excludes every
   horizontal edge.
2. Compute `x_int = x_lo + (x_hi − x_lo) * (mouse_y − y_lo) / (y_hi − y_lo)`
   with signed 32-bit `idiv`.
3. Sort the intersections by x and take consecutive pairs. A pair hits
   for `x_a ≤ mouse_x ≤ x_b`, including both ends.

### Office and yard

| Record | Address | Contents |
|---|---|---|
| Empty polygon 100 | `0x512C2` | Vertex count 0 |
| Office door polygon 191 | `0x520FA` | `(123,25), (129,19), (171,29), (167,79), (134,85)` |
| Office board polygon 192 | `0x52122` | `(64,38), (114,22), (119,78), (68,78)` |
| Room 19 hotspots | `0x55648` | Enabled slots 7 and 8 use polygons 191 and 192 respectively |

At y = 55 signed division gives x = 128 and 169 for the door, 65 and
116 for the board. Thus `(150,55)` hits only slot 7 and `(90,55)` only
slot 8. At `0x2910C..0x291C7` Use (6) toggles the door and Walk (4)
goes to room 9, side 1, when the door byte is nonzero. Using the board
at `0x291FB` gives `SP407` while the pig count is below five.

In the yard, `(246,70)` hits slot 10, polygon 62. The branch at
`0x1FE0A..0x1FE2F` calls the walk service for room 19, side 2. The
point `(22,115)` at the kitchen door hits yard slot 6, polygon 58.
The routine at `0x118D8` frees cached bitmap pointers and leaves the
geometry alone.

## Walk-in position

The walk record starts at `location * 0x1A + 0x82962`.

| Offset | Type | Field |
|---|---|---|
| `+4`, `+8` | `i32` each | x and y |
| `+0xC` | `i32` | Current actor object, written by `0x17C48` |
| `+0x10`, `+0x14` | `i32` each | Second copies of x and y |

Location 1 starts at `(119,73)`. The call `0x17C48(eax, edx, ebx)`
takes x in `ecx` and y on the stack. It places facing objects
`[0x69102]+0xC…0xF` and companion `+0x19/+0x1A` at that point and sets
`[0x697AE] = ticks + 10` without changing location.

With `[0x69102] == 0`, object ID equals type. Player walk types 12–15
and 25–26 have 30-frame lists in roughly the 95–188 range of
`CIRCUS.BMS`. Jenny's path sets `[0x69102] = 0x24`.

## F5 save and load menu

At `0x12A14` the program draws the 130 × 159 row-major `MENU.BTN` into
the column-major buffer at `(160,20)` (`0xA0`, `0x14`). The nine images
in `MENU.BMS` supply 24 × 24 icons. Their positions are at `0x82FBE`.
The hit test `0x12618` uses screen coordinates.

| Area | Geometry | Return |
|---|---|---|
| Five save-name rows | x `185…246`, y `54+10*i … 62+10*i` | `0x6C+i` |
| Three side buttons | x `252…266`, y `54+17*i … 70+17*i` | Words 104, 103, 105 at `0x82FB8` |
| 2 × 3 icon grid | 29 × 29 cells from `(185,108)` | Words 99, 100, 102, 107, 101, 106 at `0x82FAC` |

F4 at `0x17FBA` opens the [inventory](inventory.md) at `0x12E64` with
the 187 × 148 `INVENT.BTN` panel.

## The Sparkasse in location 1

Slots 0–13 start enabled. Slot 14, polygon 487, starts disabled. Entry
toggles the word at `+0x38+0x50F2`. The table gives the first and last
vertices and the actions for Look (7) and Use (6).

| Slot | Polygon | Vertices | Look | Use or other action |
|---:|---:|---|---|---|
| 0 | 9 | (267,132)–(304,177), rectangle | — | No Use action. Talk (5) addresses the traffic warden, object `0x55`, type 91 at (267,132). |
| 1 | 10 | (16,45)…(25,70) | Sparkasse | Failed use |
| 2 | 11 | (32,72)–(43,127), door | — | Toggle `0x50`, type 86 at (31,69) |
| 3 | 12 | (173,3)…(145,93) | Car rental | Failed use |
| 4 | 13 | (177,61)–(159,101), door | — | Toggle `0x51`, type 87 at (178,58). Walk if open. |
| 5 | 14 | (277,0)…(248,140) | Corner shop | Failed use |
| 6 | 15 | (269,90)–(261,147), door | — | Toggle `0x5A`, type 96 at (264,84). Walk if open. |
| 7 | 16 | (53,134)…(24,158) | Mark or “plätscher” | Pick up `0x53`, type 89 at (72,162) |
| 8 | 17 | (141,147)…(126,158) | No stopping | “laß mal stecken” |
| 9 | 18 | (172,154)–(194,174) | Headache or a question about ownership | Borrow the bike through `0x17C48` at (148,90) |
| 10 | 19 | (235,4)…(252,80) | Circus in the distance | Failed use |
| 11 | 20 | (16,1)…(18,41) | Düsseldorf and its cartwheelers | Failed use |
| 12 | 21 | (161,158)…(146,182) | Motorcycle | Warning against use |
| 13 | 22 | (71,160)–(80,166) | Default by fallthrough | — |

Entry calls `0x17B60` for offsets `+2`, `+6` and `+0xB` from
`[0x69106]`, placing objects 38, 42 and 47 at `(53,64)`. Scenery IDs
82, 83, 85 and 89 start with drawn field 1 and types 88, 89, 91 and
95 respectively.

## See also

- [Graphics](../formats/graphics.md) — BMS tables and bitmap pixels
- [Location 1](../games/crazy/locations/loc-01-sparkasse.md) — Sparkasse actions
- [Location 19](../games/crazy/locations/loc-19.md) — office doors and evidence board
- [Save menu](save-menu.md) — save and load actions

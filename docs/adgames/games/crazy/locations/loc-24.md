[← Documentation index](../../../README.md)

# Location 24 — Don Castillo's room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Walk on slot 7 in room 10 leads here on side 1 outside chapter 1.
In chapter 1 it plays `SP211`. The entrance polygon 75 contains
`(80,20)`. Walk on slot 4 in Don Castillo's room returns to room 10,
side 2, with no door condition. Polygon 250 contains `(220,170)`.

| Routine | Range, end exclusive |
|---|---|
| Entry and clicks | `0x2D47C..0x2E1A0`, last `RET` at `0x2E19F` |
| Room frame | `0x2E1A0..0x2E613`, last `RET` at `0x2E612` |
| Click dispatch | `0x3FBAD..0x3FBBB` |
| Frame dispatch | `0x3FE59..0x3FE60` |
| Scene setup | `0x16065..0x160F6` |
| Scene dispatch | `0x1C09D..0x1C0B5` |

Only index 24 selects these stubs. Neither room routine has an indirect
jump. The `NOP` at `0x2E613` lies outside the frame routine and the four
dwords at `0x2E614..0x2E624` form the next handler's table.

The only change of room is the walk call `0x195F4(10,2)`. The room
uses the shared timers and scene `0x57`. It calls no external game,
chapter interlude, board or other modal loop, fade or direct loader.

## Entry

Palette 25 is `loc21.pal` and the BMS background is 24. The pointer
bytes `68 85 04 00` at `0x10E70` select `ZOFF25.XMI` at `D[48568]`.
Walk selector 2 leads to `(140,73)`. Objects `0x50..0x69` have types
412–437. Initially `0x53`, `0x54`, `0x57`, `0x62`, `0x65` and `0x68`
are drawn. Slots 0–16 use polygons 246–262. Slots 4–13 and 16 start
enabled, slots 0–3, 14 and 15 disabled. Slot 17 is disabled polygon 485.

At `0x2D490..0x2D4AD` EAX starts at `0x5A` and increments before
each store at the drawn base minus four. This hides exactly objects
`0x5A..0x5E`. Entry then hides `0x68`.

| Chapter | Additional actions |
|---|---|
| 2 | Show `0x68`, enable slot 1, request sound 20 and set `D[697DE]=ticks+200` |
| 3 | Show `0x69` and `0x5B` and enable slot 1 |
| Other | Disable slot 1 and show `0x69` |

Each path calls music `0x17A60` before walk-in `0x19458`. Other objects,
slot enables and flags persist. In particular, chapter 2 leaves a drawn
`0x69` visible. Entry also preserves `D[697CE]` and `D[6979E]`.

## Clicks

The busy list `D[3666C]` holds `[0x20,0x1E,0x1D]`, count 3. `0x17BC8`
adds the protagonist base to each entry. A drawn word of exactly 1
on any of these poses or a nonzero walk, arrival or reach deadline
rejects the click before the channel colors `E0/99/80` are set.

Scene, object, flag and item IDs are hexadecimal. Delays are decimal.
`F[x]` is byte `D[68ED0+x]` and `I[x]` is byte `D[697EC+x]`. Flags
`0x67`, `0x68`, `0x69` and `0xA2` are `D[68F37]`, `D[68F38]`, `D[68F39]` and
`D[68F72]` respectively.

Default Talk calls `0x193A8` and default Use calls `0x19400`. Every
slot in the table except slot 1 has default Talk. Unlisted combinations
do nothing.

| Slot | Look | Use | Other actions |
|---:|---|---|---|
| 1 | `SP481` | Default | Walk gives the default response. Talk and item `12` control the photograph and autograph. |
| 2 | `SP497` | Take the newspaper if `F[67]==0`, otherwise default | |
| 3 | `SP499` before pickup, `SP500` after | Take the scissors if `F[69]==0`, otherwise default | |
| 4 | `SP496` | Default | Walk to room 10, side 2 |
| 5 | `SP482` | Default | |
| 6 | `SP483` | Default | |
| 7 | `SP484` | Start the fish animation | Walk calls default Use |
| 8 | `SP485` | Default | |
| 9 | `SP486` | `SP487` | Crowbar `3D` opens the chest |
| 10 | `SP488` | Default | |
| 11 | `SP490` | Operate the second drawer | |
| 12 | `SP489` | Operate the first drawer | |
| 13 | `SP491` | `SP492` | Walk starts the kick |
| 14 | `SP502` | Take the heart drawings | |
| 15 | `SP493` | Default | |
| 16 | `SP494` | Default | Fish `4B` feeds the pelican |

### Drawers

Both branches, `0x2DB31` and `0x2DBDD`, test **object `0x66`**.
Slot 12 closes `0x66` with sound 2 or opens it with sound 3 while
hiding `0x67`. At slot 11, if `0x66` is drawn exactly 1, the program
plays sound 2 and hides `0x67`, leaving `0x66` drawn. Otherwise it plays
sound 3, hides `0x66` and shows `0x67`. Repeated Use on slot 11 can
therefore leave the visible drawer open.

### Fish, kick and scissors

Use on slot 7 sets idle to `ticks+200` and timer 1 to `ticks+40`, sets
`F[68]=1`, hides the actor, disables slots 7 and 6, hides `0x65`,
replaces the sample with `FISHWALL.VOC` and shows `0x63` for Frank or
`0x64` for Jenny.

Walk on slot 13 at `0x2DC43..0x2DD1A` first replaces the sample with
`DAMAGE2.VOC`. The kick sets the same two deadlines, hides `0x62` and
the actor, disables slot 13 and shows `0x60` or `0x61`. It leaves
`F[68]` unchanged. Timer 1 tests that byte at `0x2E29C` when it runs.

| Slot | Record address | Bytes | Polygon | Point |
|---|---|---|---:|---|
| 13, kick | `0x557E4` | `03 01 01 00` | 259 | `(85,134)` |
| 3, scissors | `0x557BC` | `F9 00 00 00` | 249 | `(156,142)` |

The kick starts enabled. The scissors' enable word starts at zero
and room entry preserves it. In chapter 2 the route from slot 7 in
room 10 reaches the kick. Once the 40-tick deadline passes, `F[68]!=1`
(including the usual zero) takes `0x2E30B..0x2E32E`, which shows `0x56`
and enables slot 3. Only then can the player take the scissors there.

With `F[69]==0`, Use plays sound 0 and `SP501`, disables slot 3 and
hides `0x56`. The call at `0x2E0E6` grants item `2F` through `0x17C48`
with direction 1, side 1 and the current walk coordinates. The handler
then sets `F[69]=1`. Walk on slot 4 leaves the room. Strudel requires
`I[2F]==1` exactly.

### Pelican and newspaper

Feeding the pelican plays `SP495`, sets `F[68]=3`, requests sound 15,
hides `0x57`, shows `0x58` and `0x5F`, enables slot 2 and removes the
fish while selecting cursor 0. Speech comes first, so the sample can
already be busy when the sound effect is requested.

Newspaper pickup plays sound 0 and `SP498`, hides `0x5F` and `0x58`,
disables slot 2 and sets `D[697CE]=ticks+72` and idle to `ticks+150`.
It hides the actor, places and shows protagonist `+0x20` at the current
walk coordinates, shows `0x52` and `0x57` and sets `F[67]`.

### Chest and drawings

The crowbar sets idle to `ticks+400`, hides the actor and restores
the default actor ID without showing it. The program places and shows
protagonist `+0x23` at `(84,53)` and sets timer 5 to `ticks+45`.
The player keeps the crowbar.

Taking the heart drawings plays sound 0 and `SP503`, shows `0x55`,
disables slot 14 and grants `3F` through the same direction 1, side 1
pickup helper as the scissors. There is no separate taken flag.

## Photograph and autograph

Talk on slot 1 requests sound 20 in chapter 2. In chapter 3 it takes
a photograph at `F[A2]==5` and plays `SP507` otherwise. Other chapters
have no Talk action here. Item `12` requests an autograph at `F[A2]==3`
and plays `SP508` otherwise, regardless of chapter.

The photograph branch at `0x2D61F` sets `F[A2]=6`, displays `D[4E9C0]`
with an empty voice argument and calls `0x127D0` explicitly with
`FR140B_1.VOC` or `JE140B_1.VOC`. It hides the actor, restores the
default ID without showing it and resets protagonist `+0x1D` to frame 0.
It places and shows the pose at the current coordinates, then sets
`D[6979E]=ticks+40` and idle to `ticks+400`.

The autograph branch at `0x2D723` removes `12`, selects cursor 0, sets
`F[A2]=4`, displays `D[4EA50]` and calls `0x127D0` with `FR140B_2.VOC`
or `JE140B_2.VOC`. It hides the actor, sets and shows protagonist `+1`
and arms idle for 200 ticks and timer 2 for 25.

Both calls stop the previous sample. With speech enabled, a successful
load sets `D[68EDA]=1`. A missing file clears the status, sets the line
deadline to `ticks+25` and writes **literal 25** to the mouth deadline.
With speech disabled, the sample stops but those fields survive. The
dialogue runner uses the same helper.

## Frame order

All eight deadlines must be nonzero and satisfy signed `deadline < ticks`.
Each clears before its effects. Later checks see all earlier changes
because no branch returns early.

| Order | Deadline | Action |
|---:|---|---|
| 1 | `D[697CE]` | Hide `+0x20`, show the actor, hide `0x52`, grant and select newspaper `32`, then select cursor 2 |
| 2 | `D[6977E]`, timer 1 | If `F[68]==1`, set it to 2, hide `0x63/0x64`, grant and select fish `4B` and show the actor. Otherwise show `0x56`, enable slot 3, show `0x62`, hide `0x60/0x61` and show the actor. |
| 3 | `D[69782]`, timer 2 | Hide `0x5B`, show `0x5D` and set timer 3 for 70 ticks |
| 4 | `D[69786]`, timer 3 | Hide `0x5D`, show `0x5B`, request sound 1, grant and select signed photograph `13` and set timer 4 for 5 ticks |
| 5 | `D[6978A]`, timer 4 | Start scene `57` |
| 6 | `D[6979E]` | Play `SP504`, hide `+0x1D`, show the actor, grant and select replacement autograph card `3A` and request sound 1 |
| 7 | `D[6978E]`, timer 5 | Show the actor, enable slot 14, disable slot 9, hide `+0x23` and show `0x59` |
| 8 | `D[697DE]` | Request sound 20 and rearm at `ticks+200` |

The rental office uses `D[697CE]` for inspection and `D[6979E]` for
the greeting. `D[697DE]` also times Viktor's greeting in the wagon yard.
Cursor 2 in the first branch falls below the ordinary threshold of 10,
so selection leaves its byte alone. The scissors and drawings use the
pickup helper's own cursor 2 handling.

The grants of `32`, `4B`, `13` and `3A` at `0x2E228`, `0x2E2E1`,
`0x2E43C` and `0x2E512` respectively write 1 only into a zero inventory
byte. Any nonzero value survives and cursor selection still follows.

## Scene 57

The eight 10-byte records at `0x84B9C` use prefix `ca` at `D[4A360]`
and voice ID `57`. The current walker supplies the actor, with player
talk and listen offsets `+8` and `+1`, no override and no keep-walker
flag. The absolute NPC pairs are idle `(5B,0)`, talking `(5C,5E)` and
listening **`(5A,5E)`**, with color `D0`. The [dialogue
boundary](../../../engine/dialogue.md) uses the adjacent speaker byte
`01` at `0x84BF0`. Voice 99 continues a subtitle.

All eight string pointers resolve. The shipped files contain all 43
distinct VOCs required for both protagonists, standalone responses,
scene `57` and the fish and kick samples. All have valid Creative
Voice headers.

## See also

- [Location 10](loc-10.md) — access through slot 7
- [Dialogue](../../../engine/dialogue.md) — listening poses at the script boundary
- [Inventory](../../../engine/inventory.md) — cursor selection and item grants

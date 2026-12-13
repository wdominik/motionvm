[← Documentation index](../../../README.md)

# Location 33 — Vladimir's room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

When flag `0x79` is nonzero, Walk at Vladimir's door in room 31
(slot 6) leads here on side 1. Slot 4 is the return to room 31,
side 1. Flag offsets are relative to `D[68ED0]`.

| Routine | Range, end exclusive | Purpose |
|---|---|---|
| Handler | `0x3407C..0x34988` | Entry and clicks |
| Room frame | `0x34988..0x34A8C` | Door closure and three more timers. The final three bytes are padding. |
| Dispatch | `0x3FC2B..0x3FC39`, `0x3FEC2..0x3FEC9` | Index 33 in both tables |
| Dialogue setup | `0x164EC..0x16611`, three count branches | Two NPC sprite configurations |
| Dialogue dispatch | Six branches | Tables, prefixes and an alternate voice ID |
| Door helper | `0x1794C..0x179B8` | Clear the timer, play a sample and hide the door |

The room uses palette 34, `loc30.pal`, BMS background 33 and music
`ZOFF29.XMI`. Walk record `0x82CBA` has selector 1 and coordinates
`(138,44)`. The hotspots use polygons 346–358 and the disabled player
polygon 485.

## Entry

Entry enables slot 7 if the enable byte `D[6980D]` for item `0x21`
is zero. A nonzero byte leaves that slot unchanged. It sets room
timer 0 to `ticks+10` and shows door `0x5F` without setting door flag
`0x7D`.

The handler hides `0x62`, shows `0x61`, hides `0x51..0x5A` and hides
`0x57` a second time. The loop increments before storing at the drawn
base minus four. Reading the increment alone would give the incorrect
range `0x52..0x5B`.

| Chapter | Additional actions |
|---|---|
| 2 | Show `0x51` and enable slot 1 |
| 3 | As in chapter 2, then also show `0x57` and `0x5A` and enable slot 3 |
| 4 and 5 | Disable slot 3, show `0x55`, disable slot 1, enable slot 2 and disable slot 11 |
| Other | None |

Both paths out of entry call **walk-in before room music**. Hotspot,
door, book and scene state outside the explicit writes persists.

## Clicks

The busy table at `0x86710` holds only the sentinel `-1`, count 1.
Only the shared arrival, walk and swap deadlines block clicks. The
handler sets colors `(E0,99,80)` after that check. Chapter and story
flags are bytes. Sprite drawn fields are signed words.

Talk and Use take the shared defaults except where specified. Look
uses the slot's text and voice pointers. Slots 0, 1, 6, 8, 9, 11 and
12 have only these ordinary responses. Unsupported pairs do nothing.

### Slots 2 and 3

Talk at slot 2 starts scene `0x6A` in chapter 4. Other chapters play
the refusal at `D[50768]`. Look tests whether flag `0x265` is zero
and the enable byte of item `0x47` is exactly 1. If so, it plays
`D[507A0]` and sets `0x265 = 1`. The general line `D[507F8]` then
plays in the same call, replacing the extra text and voice.

- Only chapter 5 accepts item `0x44` on slot 2. The handler sets
  `0xCB = 1`, selects cursor 0, removes the item and starts `0x6B`.
- With `0xCB != 0`, item `0x3F` on slot 2 selects cursor 2, starts
  `0x6C` and sets timer 4 to `ticks+10`. The player keeps the item.
  With the flag clear the handler plays `D[5082C]`.

Walk at slot 3 calls default Use. Talk plays `D[50850]` if story
byte `0xA2` is below 9. At 9 or above, helper flag `0x25 == 2` selects
scene `0xEA` and every other value selects `0x69`. Both paths set
timer 2 to `ticks+20`.

### Door and pickups

Use on slot 4 toggles flag `0x7D` and door `0x5F`, playing sound 2
to close and 3 to open. Walk does nothing with the flag clear. With
a nonzero flag it hides `0x50` and walks to room 31, side 1.

Use on slot 10 plays `D[50978]`, sets `0x7E = 1`, plays sound 1,
hides `0x61`, resets the frame of `0x62` and shows `0x62`. It has no
item or chapter condition.

Use on slots 5 and 7 requires the drawn word of `0x51` to be
**exactly 1**. Other nonzero values fail. Both pickups use direction 1
and side 0.

- At slot 5 in chapter 2 with `0x7E == 0`, the handler plays sound 19,
  hides `0x51`, writes **absolute deadline 1** to timer 1 and starts
  scene `0x68`. The deadline is independent of the current tick.
- Otherwise slot 5 plays sound 0 and the corresponding line, hides
  `0x5D`, disables slot 5 and takes item `0x2C`. The pickup position
  is `(current_x - 80,current_y)` with `0x7E == 0` and the current
  coordinates with nonzero `0x7E`.
- Slot 7 plays sound 1 and its line, hides `0x60`, disables slot 7
  and takes item `0x21` at `(current_x - 100,current_y)`.

## Frame order

During dialogue `0x18590` runs the dialogue routine and skips the room
frame. The room tests nonzero deadlines as signed dwords. Timer 0
fires at equality. Timers 1, 2 and 4 require `deadline < ticks`.

1. Timer 0 calls `0x1794C(0x5F)` at `deadline <= ticks`. The helper
   clears the timer, stops a live sample, plays `DOOR2.VOC` when the
   full sound-mode dword is nonzero and hides the door. The caller
   clears flag `0x7D`.
2. Timer 1 clears, hides `0x50` and schedules a walk to room 31,
   side 1. The frame continues through the remaining checks.
3. Timer 2 clears and hides `0x50`.
4. Timer 4 clears, plays sound 0 and increments flag `0x9F` with byte
   wrapping.

All exits use walking. Neither routine makes a blocking room load,
launches a minigame or calls a chapter interlude.

## Dialogue

All six setups use the current actor, player talk and listen offsets
9 and 2, player color `A7` and NPC color `D0`. NPC IDs in the last
two columns are hexadecimal.

| Scene | Table | Count | Prefix | Voice scene | NPC idle/listen | NPC talk |
| --- | --- | ---: | --- | ---: | --- | --- |
| `0x68` | `0x85160` | 11 | `vl` | 104 | `55/0` | `54/56` |
| `0x69` | `0x851D0` | 34 | `ot` | 105 | `5A/0` | `5B/5C` |
| `0xEA` | `0x85324` | 27 | `ot` | **105** | `5A/0` | `5B/5C` |
| `0x6A` | `0x85434` | 6 | `vl` | 106 | `55/0` | `54/56` |
| `0x6B` | `0x85470` | 8 | `vl` | 107 | `55/0` | `54/56` |
| `0x6C` | `0x854C0` | 11 | `vl` | 108 | `55/0` | `54/56` |

The five dwords at `0x13E1C` point to the count branches for scenes
`0x68..0x6C`. Scene `0x69` has its own setup branch. At line index 12
it sets `0x25B = 1` and shows `0x50`. Scene `0xEA` shares voice number
105 but has neither effect.

The shipped archives contain all 91 distinct expected VOC files for
both protagonists, the NPC lines and the alternate scene. This count
establishes file presence only.

## See also

- [Location 31](loc-31.md) — Vladimir's door
- [Item use](../../../engine/item-use.md) — scene selection and line counts
- [Walking](../../../engine/walking.md) — exits and arrival

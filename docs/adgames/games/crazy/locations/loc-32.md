[← Documentation index](../../../README.md)

# Location 32 — Viktor's workshop

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` and measured over the shipped files ([conventions](../../../README.md#addresses)).*

The right and left levers operate the same machinery, but only the
left lever also writes a hotspot in room 36. The room has no local jump
tables, modal loop, fade, direct room load or external program call.

## Dispatch and room data

The click table at `0x3F968` holds object-1 offset `0x2FC1D` at
`0x3F9E8`. The frame table at `0x3FCF4` holds `0x2FE91` at `0x3FD74`.
The latter selects the inline door test. An equivalent standalone
routine lies just before room 33 at `0x3407C`.

| Routine | Range, end exclusive |
|---|---|
| Click dispatch | `0x3FC1D..0x3FC2B` |
| Entry and clicks | `0x334C0..0x3404E`, last `RET` at `0x3404D` |
| Inline frame | `0x3FE91..0x3FEC2` with shared return `0x3FF2A..0x3FF2C` |
| Standalone frame | `0x34050..0x3407C` |
| Scene `67` setup | `0x16464..0x164EC` |
| Scene `67` dispatch | `0x1C1EA..0x1C202` |

Palette 33 (`loc29.pal`) selects BMS background 32. The music pointer
at `0x10E90` names `ZOFF29.XMI`. The walk selector is 2 and the
destination (136, 67). Slots 0–13 use polygons 332–345. Slots 1, 2 and 3
start with enabled word 0.

Object, flag, item and scene ids here are hexadecimal. Objects `50..61`
have sprite types 545–562. Only `61` starts drawn.

## Entry and the door

Room 31 slot 5 leads here on side 1 subject to its chapter and door
tests. Entry sets room timer 0 to `ticks+10`, shows door `60` and enables
slot 13. At `0x3350F..0x3352C` the loop increments before storing through
the object table base minus four. It hides exactly `5C..5E`, leaving
`5F` alone.

In chapter 3 with flag `A2` exactly 10, entry shows `52`, enables slot 3
and sets flag `8A` to 99. In chapter 4 it shows `5C`, enables slot 0 and
disables slot 9. Other paths omit these writes. All paths request room
music and walk-in. Door flag `7C` and machinery stage `7B` survive entry.

The inline frame test ignores a zero timer and waits while signed
`deadline > ticks`. Equality closes the door. `0x1794C` takes object
`60`, clears timer 0, stops the current sample even when muted, plays
`DOOR2.VOC` if sound is enabled and hides `60`. The frame then clears
flag `7C`.

Use on slot 13 toggles `7C` and `60`, requesting sound 2 when closing
and 3 when opening. Walk with a nonzero flag returns to room 31 on side
2. Point (188, 65) lies inside polygon 345. Look takes the text at
`D[4A434]` and `SP638.VOC`.

## Clicks

The busy table at `D[36708]` has count 1 and only the sentinel −1.
Only the shared deadlines block input. The test precedes the channel 0
colors `E0/99/80`. Cursors 4–7 mean walk, talk, use and look. Talk
always takes the ordinary response. Unlisted pairs do nothing.

| Slot | Look | Other actions |
|---:|---|---|
| 0 | `SP620` | Use takes the default. Item `1C` sets stage `7B` to 1 unless already 15, hides `5C` and starts scene `67`. The item stays in inventory. |
| 1 | `SP621` | Use takes the default. |
| 2 | `SP622` | Use requests sound 1, plays `SP619`, hides `51`, disables slot 2 and grants cable `11` with direction 2, side 1 at the current walk position. |
| 3 | `SP639` | Use sets flag `A2` to 11, requests sound 1, plays `SP640`, hides `52`, disables slot 3 and grants tooth `17` with direction 2, side 0. |
| 4 | `SP623` | Use takes the default. Item `48` installs object `50` and enables slot 1. |
| 5 | `SP624` | Use takes the default. |
| 6 | `SP625` | Use takes the default. |
| 7 | `SP626` | Use takes the default. |
| 8 | `SP636` | Outside chapter 4, Use plays `SP641`. In chapter 4 it requests sound 1, plays `SP637`, hides `61`, disables slot 8 and grants container `0E` with direction 1, side 0. |
| 9 | `SP627` | Use takes the default. |
| 10 | `SP631` | Use plays `SP632`. Walk operates the footswitch. Cable `11` installs object `51` and enables slot 2. |
| 11 | `SP633` | Use operates right lever `53`. |
| 12 | `SP635` | Use operates left lever `54`. |
| 13 | `SP638` | Use toggles the door. Walk leaves through the open door. |

Both installations show the object and enable its slot, select cursor 0,
remove the offered item, increment byte `7B` unless it equals 15 and
request sound 1. The increment wraps at eight bits. Neither branch
clamps the result, checks for a duplicate installation or requires
another inventory test after matching the cursor.

Walk on the footswitch requires both `51` and `50` to have drawn words
of exactly 1. Failure plays `SP630`. Success plays `SP629`, hides `50`,
sets stage `7B` to 15 and requests sound 19 (`FXHUB.VOC`). This starts
no walk and changes no hotspots.

## Lever order

If a lever's own drawn word is exactly 1, the handler replaces the
current sample with the one at `D[505A0]`, hides the lever and returns.
Otherwise it shows the lever before testing stage `7B`.

- At stage 10, both `51` and `50` must have drawn words of exactly 1.
  Failure plays `SP628` and leaves the lever visible.
- Success at stage 10 plays `SP629`, then replaces that speech with
  `MELOD.VOC`, hides `50` and sets stage `7B` to 15. The order of the
  writes differs slightly between levers. The left lever also clears
  the hotspot below.
- At every other stage the handler forces `UOHVOX.VOC` and sets the
  stage to 10 unless it already equals 15. Stage 15 therefore keeps its
  value but still plays the sound when the lever appears.

### The left lever writes into room 36

At `0x33D79..0x33DA4` the left lever takes the current hotspot row
offset `location*72`, adds `0x140` and writes a zero word through
`D[50F2]`. For room 32 the addresses coincide exactly.

```text
0x550F0 + 32*72 + 0x140 + 2
  = 0x55B32
  = 0x550F0 + 36*72 + 8*4 + 2
```

What looks like local slot 80 clears **room 36 slot 8's enabled word**.
That record initially holds `ffff0000` (polygon −1, enabled 0). The
write still takes effect if the record changes. The right lever has no
corresponding write.

### The closing sound

The filename bytes at `D[505A0]` are `4D 49 49 99 99 50 2E 56 4F 43`,
or `MIIÖÖP.VOC` in CP437. The record at offset `0xAE0` in `FILES.NDX`
has the same name with the ASCII letters in lowercase. The two bytes
`99 99` remain intact.

## Scene `67`

Setup at `0x16464` uses the current actor, player talk/listen offsets
`0A/3` and color `A7`. The other character uses idle `5C/0`, talk
`5D/5F`, listen `5E/0` and color `D0`. The count at `0x164AC` is 9.
The dispatcher at `0x1C1EA` selects table `0x85104`, voice id `67`
and prefix `ot` from `D[4A378]`.

The nine records alternate speakers, beginning and ending with the
player. Each has a voice, numbered 1 through 9. The speaker byte just
past the table is 0. All four `OT103_*` files and five files each for
`FR103_*` and `JE103_*` are present. Those 14 voices and 27 directly
referenced speech and effect samples account for 41 VOC files.

## See also

- [Location 31](loc-31.md) — the approach through slot 5
- [Location 36](loc-36.md) — the hotspot affected by the left lever
- [Resource archives](../../../formats/archives.md) — filenames in `FILES.NDX`
- [Listening poses](../../../engine/dialogue.md) — the speaker byte after a scene

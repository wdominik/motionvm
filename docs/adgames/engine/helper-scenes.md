[← Documentation index](../README.md)

# Shared routines for scenes and locations

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly. Routine addresses are preferred LE addresses in the code object ([conventions](../README.md#addresses)).*

Narration and examine lines go through `0x128E4` on subtitle channel 0.
A conversation with several speakers goes through `0x19BD4`, channel 1
and `0x127D0`.

The tables describe routines by how their callers use them. Arguments
follow Watcom register order. Sizes, where given, are in bytes.

## Lines, sound and drawing

| Address | Size | Arguments | Role |
|---|---:|---|---|
| `0x128E4` | 104 | `(text, voc_name)` | Sets channel 0 if `[0x68ED6] < 2`, then calls `0x12840(voc_name)` if the name is nonempty. |
| `0x12840` | | `(voc_name)` | Stops the preceding sample. If speech mode is nonzero, `0x41F90` loads the sample and `0x42270` starts it. |
| `0x12888` | | `(name)` | Takes the same steps for a sound effect, subject to `[0x68ED2]` and `0x41E4C`. |
| `0x19BD4` | 1 348 | | Builds the dialogue voice name with `fr%d_%d.voc` or `je%d_%d.voc`. |
| `0x17A60` | 124 | `()` | Plays the `ZOFF*.XMI` track for `[0x6971C]`. |
| `0x17ADC` | 132 | `(eax=sfx_index)` | If `[0x68ED2]` is set, plays one of the 21 VOC names in the code table at `0xEC0`. |
| `0x405C0` | | `(slot, filename)` | Loads a `.FNT` file at `0x69E18+slot*8534`. |
| `0x40A10` | | `(x, y, str, color)` plus stack | Draws a C string with `0x407EC` and advances x by the font widths at `[0x72374]`. |
| `0x407EC` | | `(x, y, ch, color)` | Draws one outlined glyph into the column-major buffer at `0x591D0`. |

`0x40E7C`, `0x40EF0`, `0x40F40`, `0x40F70` and `0x40FBC` operate on
subtitle channel fields at `0x69978` with stride `0x128`. The routines
at `0x4413A`, `0x4441F`, `0x444B5`, `0x4467F` and `0x44803` allocate
and blit column-major bitmaps.

## Default lines

`0x46633(dst)` writes the DOS time into four bytes. The two
[default response routines](default-responses.md) divide the centisecond
field by 10 to choose a line. Each routine takes no arguments and occupies
88 bytes. Each of its two tables in the code object contains 10 pointers
to strings in object 2.

| Action | Routine | Tables | Voices |
|---|---|---|---|
| Talk to scenery | `0x193A8` | `0x1038` and `0x1060` | `SP1.VOC`–`SP10.VOC` |
| Use an object without success | `0x19400` | `0x1088` and `0x10B0` | `SP11.VOC`–`SP20.VOC` |

## Startup, keys and saved games

| Address | Arguments | Role |
|---|---|---|
| `0x18818` | | Starts the game with fonts, `SOUND.INI`, the intro and cursor selection. |
| `0x17D9C` | `(key)` | Dispatches an ASCII code or a negated scan code. |
| `0x17164` | `(page)` | Shows the F1 help overlay. |
| `0x174DC` | | Mutes music on `s`. |
| `0x1762C` | | Toggles speech on `d`. |
| `0x17730` | | Cycles text speed on `t`. |
| `0x13998` | `(slot)` | Accepts a 10-character save name on the F5 row. |
| `0x134C8` | `(path)` | Loads `crazyN.sav` with `fread` calls for the [save blocks](../formats/saves.md). |
| `0x13748` | `(path)` | Saves the same blocks with `fwrite` at `0x463B9`. |

## Hotspots and objects

| Address | Size | Arguments | Role |
|---|---:|---|---|
| `0x12140` | 380 | `(polygon_id)` | Tests the mouse against polygon `0…498` at `0x50322` by the even-odd rule. Returns 1 or 0. |
| `0x122BC` | 80 | `()` | Scans the location's 18 slots at `0x550F0` and returns the hotspot slot or `-1`. |
| `0x3FA28` | | `(cursor, hotspot_slot)` | Dispatches to the location. |
| `0x13320` | 324 | `(object_id)` | Loads and shows the object's sprite and sets its drawn flag. |
| `0x13464` | 100 | `(object_id)` | Clears the drawn flag by writing zero to the word at `…+0x2D29E`. |
| `0x13480` | | `(eax)` | Sets the cursor `[0x32F8C]=eax` and may call `0x123B8` if `eax ≥ [0x69710]`. |
| `0x17B60` | 104 | `(object_id, x, y)` | Places the object at `(x,y)` in the 30 type slots of 6 bytes each, stopping at x = −1. |
| `0x17BC8` | 124 | `(int32 *ids, count)` | Returns 1 if any listed object is drawn or busy, or the walk flags indicate a busy walker. Adds `[0x69102]` to local IDs below `0x49`. |

## Facing and walking

`0x17C48` (340 bytes) places the player's facing sprites at `(x,y)` in
the current location. It takes `eax`, `edx` and `ebx`, with x in `ecx` and
y on the stack, and returns with `ret 4`. The choice of objects depends
on `edx` and `ebx`. The offsets from `[0x69102]` are `+0xC…0xF`, `+0x19`
and `+0x1A`. The routine sets the walk deadline `[0x697AE]=ticks+10`.
At the Sparkasse the mark has x `0x43` or `0x64` and y `0x4D`. The bike
has coordinates `(0x94,0x5A)`.

`0x19458()` (228 bytes) walks the player in using the destination at
`location*0x1A + 0x82962`, with x at `+4` and y at `+8`.
`0x195F4(dest_location, side)` (364 bytes) starts a timed walk and uses
`FRANK.VOC`. `0x19760` handles walk timers, cycles the frames and changes
rooms through `0x11FA0(dest)`.

## See also

- [Saved games](../formats/saves.md) — the blocks read and written for each slot
- [Default responses](default-responses.md) — how the DOS clock selects a line
- [Dialogue](dialogue.md) — the path for scenes with several speakers
- [Walking](walking.md) — walk timers and room changes

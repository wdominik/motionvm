[← Documentation index](../../../README.md)

# Spoken lines by location

*Crazy Circus (1995) — `CRAZY.EXE`, read from the disassembly ([conventions](../../../README.md#addresses)).*

The 48 rows in the location dispatch account for **701 calls** to the
line player at `0x128E4` when each row counts its own handler. Locations
4–8 share `0x01ED0C`, so its 11 calls count once for each location.
A call can also serve more than one interaction.

At each call `eax` points to the text and `edx` to the VOC name. The last
`cmp edi` and `cmp esi` in instruction order suggest a slot and a cursor.
Some arguments cannot be resolved locally. The enclosing branches decide
which flag tests, calls to `0x17C48`, walks, toggles and fallthroughs lead
to the line.

Location 44 has only a stub. Locations 45 and 46 speak through other
helpers. The counts below are per handler.

| Location | Handler | Calls | Notes |
| ---: | --- | ---: | --- |
| 0 | `0x01C6D0` | 7 | [Inside the Sparkasse](loc-00.md) |
| 1 | `0x01D018` | 26 | [Sparkasse street](loc-01-sparkasse.md) |
| 2 | `0x01DB14` | 13 | |
| 3 | `0x01E1EC` | 14 | |
| 4–8 | `0x01ED0C` | 11 | same function, `loc05.pal` |
| 9 | `0x01F704` | 18 | |
| 10 | `0x020570` | 23 | |
| 11 | `0x0213E4` | 21 | |
| 12 | `0x022110` | 29 | |
| 13 | `0x0234E4` | 15 | |
| 14 | `0x0248F8` | 9 | |
| 15 | `0x0250EC` | 16 | |
| 16 | `0x025A9C` | 18 | |
| 17 | `0x0267DC` | 34 | |
| 18 | `0x027F54` | 17 | |
| 19 | `0x0288F8` | 15 | |
| 20 | `0x029A80` | 15 | |
| 21 | `0x02AB48` | 15 | |
| 22 | `0x02B6F8` | 18 | |
| 23 | `0x02C524` | 21 | |
| 24 | `0x02D47C` | 26 | |
| 25 | `0x02E624` | 16 | |
| 26 | `0x02F368` | 11 | |
| 27 | `0x030070` | 10 | |
| 28 | `0x030700` | 11 | |
| 29 | `0x030EF0` | 19 | |
| 30 | `0x031EC8` | 25 | |
| 31 | `0x032C98` | 12 | |
| 32 | `0x0334C0` | 23 | |
| 33 | `0x03407C` | 20 | |
| 34 | `0x034A8C` | 27 | |
| 35 | `0x035F88` | 8 | |
| 36 | `0x0363D8` | 6 | |
| 37 | `0x0366BC` | 13 | |
| 38 | `0x036B2C` | 17 | |
| 39 | `0x03707C` | 8 | |
| 40 | `0x0374E8` | 9 | |
| 41 | `0x037C84` | 9 | |
| 42 | `0x038070` | 21 | |
| 43 | `0x0388E0` | 8 | |
| 44 | stub `0x3FCEF` | 0 | |
| 45 | `0x038F38` | 0 | ATM, keys 0–9 → `0x38F38(6, digit)` when `[0x6971C]==0x2D` |
| 46 | `0x039924` | 0 | cursor selection (`abfrage.pal`), entered from `0x1A118` as id `0x2E` |
| 47 | `0x039F40` | 3 | `loc45.pal` |

A walk out of the room starts at `0x195F4(dest, side)`. After the deadline
`ticks+0x23`, `0x19760` calls `0x11FA0(dest)` to change rooms. The
[location graph](graph.md) also covers sprites, sounds, items, minigames
and flag changes.

## Open questions

What is not yet known about the spoken lines is recorded in the
[open questions](../../../open-questions.md#the-program).

## See also

- [Location graph](graph.md) — room transitions and minigames
- [Sparkasse street](loc-01-sparkasse.md) — the branches behind location 1's calls
- [Pixel overlay](../../../engine/pixel-overlay.md) — each location's hotspots
- [Text and speech](../../../engine/text-and-speech.md) — subtitles and VOC playback

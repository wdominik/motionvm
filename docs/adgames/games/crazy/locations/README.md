[← Documentation index](../../../README.md)

# The location table

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../../../README.md#addresses)).*

The location index at `[0x6971C]` selects a palette and a handler. The
palette table at `0x50010` has 16-byte records, each with a 16-bit unsigned
id followed by a name. The jump table at code offset `0x2F968` holds 48
object-1 offsets. The music table at code offset `0xE10` has only 44 names,
one for each index from 0 through 43.

## Locations 0–47

The five consecutive rows for locations 4–8 share a handler and the palette
`loc05.pal`. Location 44 falls through to the default stub at `0x3FCEF`.
Its first 16 bytes contain no `call`.

| Index | Palette id | Palette | Music | Handler |
| ---: | ---: | --- | --- | --- |
| [0](loc-00.md) | 1 | `loc01.pal` | `ZOFF02.XMI` | `0x01C6D0` |
| [1](loc-01-sparkasse.md) | 2 | `loc02.pal` | `ZOFF01.XMI` | `0x01D018` |
| [2](loc-02.md) | 3 | `loc03.pal` | `ZOFF04.XMI` | `0x01DB14` |
| [3](loc-03.md) | 4 | `loc04.pal` | `ZOFF03.XMI` | `0x01E1EC` |
| [4](loc-04-08.md) | 5 | `loc05.pal` | `ZOFF15.XMI` | `0x01ED0C` |
| [5](loc-04-08.md) | 6 | `loc05.pal` | `ZOFF15.XMI` | `0x01ED0C` |
| [6](loc-04-08.md) | 7 | `loc05.pal` | `ZOFF15.XMI` | `0x01ED0C` |
| [7](loc-04-08.md) | 8 | `loc05.pal` | `ZOFF15.XMI` | `0x01ED0C` |
| [8](loc-04-08.md) | 9 | `loc05.pal` | `ZOFF15.XMI` | `0x01ED0C` |
| [9](loc-09.md) | 10 | `loc06.pal` | `ZOFF15.XMI` | `0x01F704` |
| [10](loc-10.md) | 11 | `loc07.pal` | `ZOFF15.XMI` | `0x020570` |
| [11](loc-11.md) | 12 | `loc08.pal` | `ZOFF15.XMI` | `0x0213E4` |
| [12](loc-12.md) | 13 | `loc09.pal` | `ZOFF18.XMI` | `0x022110` |
| [13](loc-13.md) | 14 | `loc10.pal` | `ZOFF12.XMI` | `0x0234E4` |
| [14](loc-14.md) | 15 | `loc11.pal` | `ZOFF12.XMI` | `0x0248F8` |
| [15](loc-15.md) | 16 | `loc12.pal` | `ZOFF14.XMI` | `0x0250EC` |
| [16](loc-16.md) | 17 | `loc13.pal` | `ZOFF17.XMI` | `0x025A9C` |
| [17](loc-17.md) | 18 | `loc14.pal` | `ZOFF16.XMI` | `0x0267DC` |
| [18](loc-18.md) | 19 | `loc15.pal` | `ZOFF34.XMI` | `0x027F54` |
| [19](loc-19.md) | 20 | `loc16.pal` | `ZOFF20.XMI` | `0x0288F8` |
| [20](loc-20.md) | 21 | `loc17.pal` | `ZOFF32.XMI` | `0x029A80` |
| [21](loc-21.md) | 22 | `loc18.pal` | `ZOFF22.XMI` | `0x02AB48` |
| [22](loc-22.md) | 23 | `loc19.pal` | `ZOFF22.XMI` | `0x02B6F8` |
| [23](loc-23.md) | 24 | `loc20.pal` | `ZOFF23.XMI` | `0x02C524` |
| [24](loc-24.md) | 25 | `loc21.pal` | `ZOFF25.XMI` | `0x02D47C` |
| [25](loc-25.md) | 26 | `loc22.pal` | `ZOFF24.XMI` | `0x02E624` |
| [26](loc-26.md) | 27 | `loc23.pal` | `ZOFF26.XMI` | `0x02F368` |
| [27](loc-27.md) | 28 | `loc24.pal` | `ZOFF26.XMI` | `0x030070` |
| [28](loc-28.md) | 29 | `loc25.pal` | `ZOFF26.XMI` | `0x030700` |
| [29](loc-29.md) | 30 | `loc26.pal` | `ZOFF27.XMI` | `0x030EF0` |
| [30](loc-30.md) | 31 | `loc27.pal` | `ZOFF28.XMI` | `0x031EC8` |
| [31](loc-31.md) | 32 | `loc28.pal` | `ZOFF28.XMI` | `0x032C98` |
| [32](loc-32.md) | 33 | `loc29.pal` | `ZOFF29.XMI` | `0x0334C0` |
| [33](loc-33.md) | 34 | `loc30.pal` | `ZOFF29.XMI` | `0x03407C` |
| [34](loc-34.md) | 35 | `loc31.pal` | `ZOFF29.XMI` | `0x034A8C` |
| [35](loc-35.md) | 36 | `loc32.pal` | `ZOFF05.XMI` | `0x035F88` |
| [36](loc-36.md) | 37 | `loc33.pal` | `ZOFF06.XMI` | `0x0363D8` |
| [37](loc-37.md) | 38 | `loc34.pal` | `ZOFF07.XMI` | `0x0366BC` |
| [38](loc-38.md) | 39 | `loc35.pal` | `ZOFF16.XMI` | `0x036B2C` |
| [39](loc-39.md) | 40 | `loc36.pal` | `ZOFF09.XMI` | `0x03707C` |
| [40](loc-40.md) | 41 | `loc37.pal` | `ZOFF09.XMI` | `0x0374E8` |
| [41](loc-41.md) | 42 | `loc38.pal` | `ZOFF10.XMI` | `0x037C84` |
| [42](loc-42.md) | 43 | `loc39.pal` | `ZOFF35.XMI` | `0x038070` |
| [43](loc-43.md) | 44 | `loc40.pal` | `ZOFF03.XMI` | `0x0388E0` |
| 44 | 45 | `loc10.pal` | — | stub `0x3FCEF` (no immediate `call`) |
| [45](../atm.md) | 46 | `loc01.pal` | — | `0x038F38` |
| [46](../../../engine/manual-check.md) | 47 | `abfrage.pal` | — | `0x039924` |
| [47](../evidence-board.md) | 48 | `loc45.pal` | — | `0x039F40` |

## Backgrounds

The loader stores entry `i` of `CIRCUS.BMS` at runtime index `i + 1`. The
draw routine uses the palette id, so the 320×200 background in the file
has index **palette id − 1**. For example, palette 2 (`loc02.pal`) uses
bitmap 1.

Palette 49 (`umzug.pal`) belongs to the cutscene for the move to the next
city. It falls outside the switch for locations 0–47, as do the extra
full-screen frames at 2596–2603 and beyond.

## See also

- [Location graph](graph.md) — routes between rooms
- [Pixel overlay](../../../engine/pixel-overlay.md) — polygons and sprites
- [Manual check](../../../engine/manual-check.md) — the six stacks in location 46

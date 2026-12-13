[← Documentation index](../README.md)

# Graphics

*Crazy Circus (1995) — `CRAZY.EXE` and minigame graphics, measured over the shipped files ([conventions](../README.md#addresses)).*

The main game and every minigame store pictures in `BITMAPS.RSC`. The two
standalone files `MENU.BTN` and `INVENT.BTN` have the same header but a
different pixel order.

## Pixel records

```text
offset 0  uint16 le   width
offset 2  uint16 le   height
offset 4  uint8[width*height]  palette indices
```

Each record occupies exactly `4 + width * height` bytes, without a size prefix
or compression. The 2877 records indexed by `CIRCUS.BMS` have 743 distinct width
and height pairs. The smallest is 4×2 and the largest is 320×200, a size shared
by 63 images. The first 320×200 picture shows the inside of a circus wagon.

In `BITMAPS.RSC` the pixels run **down each column** before the next column
begins. The same order holds for the 320×200 minigame backgrounds. Reading these
as rows produces horizontal stripes and a sheared image.

| File | Index of pixel `(x, y)` in the data after the header |
| --- | --- |
| `BITMAPS.RSC` | `x * height + y` |
| `MENU.BTN`, `INVENT.BTN` | `y * width + x` |

## Bitmap indexes

A `.BMS` file is an array of little-endian `uint32` file offsets into the
corresponding `.RSC`. There is no header or count field. The file size divided
by 4 gives the entry count.

| BMS | Entries | RSC |
| --- | ---: | --- |
| `CIRCUS.BMS` | 2877 | root `BITMAPS.RSC` |
| `MENU.BMS` | 9 | same |
| `INVENT.BMS` | 4 | same |
| minigame `*.BMS` | 13–108 | that folder's `BITMAPS.RSC` |

The `CIRCUS.BMS` offsets increase strictly. For each pair of successive
records the first header predicts the next offset. There are zero mismatches
across the 2877 records.

```text
offset[i+1] = offset[i] + 4 + width[i] * height[i]
```

`POPCORN.BMS`, `STRUDEL.BMS`, `GENERATO.BMS` and `MINI.BMS` index the sprites in
sprite order, so their offsets into the local archive are unsorted.

The first three `MENU.BMS` pictures measure 15×17, 15×15 and 15×17. The last six
are 24×24. All four `INVENT.BMS` pictures are 19×19.

## Standalone images and bitmap names

Each standalone image fills its file. The 130×159 pixels of `MENU.BTN` and its
four-byte header occupy 20 674 bytes. The 187×148 pixels of `INVENT.BTN` and its
header occupy 27 680 bytes.

In the minigames, `.btn` is a filename suffix in `BITMAPS.MAP`. The pixels
reside in `BITMAPS.RSC`. Each map alternates a name and a decimal file offset on
CRLF-terminated lines.

```text
t_nix.btn
0
conex_01.btn
148
```

The offsets in `SUB1/BITMAPS.MAP` match the entries in `SUB1/VLADDER.BMS`
and `SUB1/BITMAPS.BMS`. Both `SUB1/BITMAPS.LST` and `SUB1/BITMAPS.BM`
contain just the names.

## Palettes

A palette holds 256 RGB triples in 768 bytes. Every sampled palette has a
minimum component of 0 and a maximum of 63, the six-bit VGA DAC range.
Converting a component to eight bits takes `(c * 255) / 63` with 16-bit
arithmetic. An eight-bit multiply overflows and leaves only 0 or 4.

The minigames supply raw palettes such as `VGA.PAL` and `POPCORN.PAL`. In
`FILES.RSC` the same payload follows the archive size prefix.
`CRAZY.EXE` names `loc01.pal` through `loc40.pal`, `loc45.pal`, `abfrage.pal`
and `umzug.pal`. The archive also contains `titelpal.pal`, `bombe.pal`,
`maskx.pal`, `vladder.pal`, `vga.pal`, `spar.pal` and an empty `pal01.pal`. Even
with the wrong palette the title lettering remains legible, though the colors
change.

## Screen buffer

The minigame linker maps give `_achScreenBuf` a size of `0xFA00` (320×200). They
name `_Init256N` for initialization and `_SetActivePage` and `_SetVisualPage`
for page flips.

## See also

- [Resource archives](archives.md) — the size prefix in `FILES.RSC`
- [File inventory](../games/crazy/files.md) — image and palette files by folder
- [Documentation index](../README.md) — the adgames family

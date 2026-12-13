[← Documentation index](../README.md)

# Bitmap fonts

*Crazy Circus (1995) — `CRAZY.EXE` fonts, measured over the shipped files ([conventions](../README.md#addresses)).*

`CRAZY.EXE` loads four files named `crazy1.fnt` through `crazy4.fnt`. The first
three are identical. The `file` utility misidentifies all four as Targa images.

| File | Bytes | Height | Field A | Last-row index | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `CRAZY1.FNT` | 4 304 | 11 | 3 | 10 | |
| `CRAZY2.FNT` | 4 304 | 11 | 3 | 10 | Byte-identical to `CRAZY1.FNT` |
| `CRAZY3.FNT` | 4 304 | 11 | 3 | 10 | Byte-identical to `CRAZY1.FNT` |
| `CRAZY4.FNT` | 4 214 | 9 | 3 | 8 | |

## File layout

| Offset | Type | Contents |
| ---: | --- | --- |
| 0 | Little-endian `uint16` | Height in pixels, 11 or 9 |
| 2 | Little-endian `uint16` | Field A, 3 in all four files |
| 4 | Little-endian `uint16` | Last row index, height − 1 in all four files |
| 6 | `uint8[256]` | Width in pixels for each character from 0 to 255 |
| 262 | `uint8[]` | Glyph bitmaps in character order |

## Reading a column

Each glyph occupies `width[ch]` columns of `ceil(height / 8)` bytes each. Both
heights give two bytes per column. Summing the column lengths for characters 0
through 255 accounts for the entire bitmap payload in all four files.

Bit 0 of the first byte is the top pixel. Successive bits run down the column,
so bit 0 of the second byte is row 8. Characters 0 through 32 have width entries
and blank bitmaps. The first nonzero glyph, character 33 (`!`), gives a vertical
stroke above a dot. Character 65 (`A`) measures 8×11 in the taller
font.

## See also

- [File inventory](../games/crazy/files.md) — the four font files on the CD
- [Text and speech](../engine/text-and-speech.md) — how the game displays lines
- [Saving and loading](../engine/saving.md) — font names and glyph reloads
- [Documentation index](../README.md) — the adgames family

[← Documentation index](../../README.md)

# File inventory

*Crazy Circus (1995) — `CRAZY.EXE` and its CD, measured over the shipped files ([conventions](../../README.md#addresses)).*

The CD's `CRAZY-CD` folder holds the main program and its resources. Each of the
eight `SUB` folders has its own program and bitmap files. The tables give file
sizes in bytes.

## Main game

| File | Bytes | Role |
| --- | ---: | --- |
| `CRAZY.EXE` | 729 397 | Main game, an MZ stub and a 386 LE image. See [Executables](../../formats/executables.md). |
| `DOS4G.EXE` | 251 956 | DOS/4G extender. Named by the MZ stub (`dos4g.exe`). |
| `STUB.EXE` | 10 215 | 16-bit MZ stub that locates `DOS4G.EXE` / `dos4g.exe`. |
| `SETUP.EXE` | 21 408 | 16-bit MZ installer (Borland runtime + BGI). Writes `SOUND.INI`. |
| `CRAZY.INI` | 120 | DOS/4G kernel/VM settings. |
| `SOUND.INI` | 132 | MIDI/Digi driver numbers and speech/sound toggles. |
| `READ.ME` | 4 619 | German DOS-text manual (start, save/load, keys, sound cards). |
| `BITMAPS.RSC` | 20 480 763 | Packed 8-bit images for the main game. Indexed by `CIRCUS.BMS`, `MENU.BMS`, `INVENT.BMS`. |
| `CIRCUS.BMS` | 11 508 | 2877 × `uint32` offsets into `BITMAPS.RSC`. |
| `MENU.BMS` | 36 | 9 offsets into `BITMAPS.RSC` (menu chrome). |
| `MENU.BTN` | 20 674 | One packed image 130×159. |
| `INVENT.BMS` | 16 | 4 offsets into `BITMAPS.RSC` (inventory chrome). |
| `INVENT.BTN` | 27 680 | One packed image 187×148. |
| `CRAZY1.FNT` | 4 304 | Bitmap font, height 11. Byte-identical to `CRAZY2.FNT` and `CRAZY3.FNT`. |
| `CRAZY2.FNT` | 4 304 | Same bytes as `CRAZY1.FNT`. |
| `CRAZY3.FNT` | 4 304 | Same bytes as `CRAZY1.FNT`. |
| `CRAZY4.FNT` | 4 214 | Bitmap font, height 9. |
| `FILES.NDX` | 3 960 | 165 catalog records. |
| `FILES.TOC` | 1 028 | 257 hash buckets. |
| `FILES.RSC` | 1 740 058 | Palettes, VOC SFX, XMI, audio driver DLLs. |
| `DIALOG.NDX` | 39 432 | 1643 catalog records. |
| `DIALOG.TOC` | 1 028 | 257 hash buckets. |
| `DIALOG.RSC` | 121 453 616 | Spoken dialogue VOC files. |
| `SPEECH.NDX` | 19 920 | 830 catalog records. |
| `SPEECH.TOC` | 1 028 | 257 hash buckets. |
| `SPEECH.RSC` | 37 690 098 | Narration/UI VOC files (`sp*.voc` and a few other names). |

## `SUB1/` — `vladder.exe`

| File | Bytes | Role |
| --- | ---: | --- |
| `VLADDER.EXE` | 43 254 | Minigame LE EXE. |
| `VLADDER.MAP` | 14 290 | Watcom 10.0 linker map. |
| `VLADDER.BMS` | 196 | 49 offsets into `BITMAPS.RSC`. Identical to `BITMAPS.BMS`. |
| `BITMAPS.BMS` | 196 | Same bytes as `VLADDER.BMS`. |
| `BITMAPS.RSC` | 200 205 | Packed images. |
| `BITMAPS.MAP` | 877 | Text names and offsets. The offsets match `VLADDER.BMS`. |
| `BITMAPS.LST` | 554 | Name list (same names as `BITMAPS.BM`). |
| `BITMAPS.BM` | 554 | Same text as `BITMAPS.LST`. |
| `VGA.PAL` | 768 | 256 × RGB, components 0..63. |

## `SUB2/` — `puzzle.exe`

| File | Bytes | Role |
| --- | ---: | --- |
| `PUZZLE.EXE` | 36 406 | Minigame LE EXE. |
| `PUZZLE.MAP` | 13 938 | Watcom 10.0 linker map. |
| `PUZZLE.BMS` | 72 | 18 offsets into `BITMAPS.RSC`. |
| `BITMAPS.RSC` | 90 156 | Packed images. |
| `BITMAPS.LST` / `BITMAPS.BM` | 217 | Name list `puz_01.btn` … `puzzle.btn`. |
| `VGA.PAL` | 768 | VGA palette. |
| `OLD.PUZ` | 16 | A permutation of `0..15`. Named by `PUZZLE.EXE` (`old.puz`). |

## `SUB3/` — `memory.exe`

| File | Bytes | Role |
| --- | ---: | --- |
| `MEMORY.EXE` | 44 972 | Minigame LE EXE. |
| `MEMORY.MAP` | 13 398 | Watcom 9.5 linker map. |
| `MEMORY.BMS` | 432 | 108 offsets into `BITMAPS.RSC`. |
| `BITMAPS.RSC` | 172 607 | Packed images. |
| `VGA.PAL` | 768 | VGA palette. |

## `SUB4/` — `mplay.exe` with `popcorn.tok`

| File | Bytes | Role |
| --- | ---: | --- |
| `MPLAY.EXE` | 56 634 | Shared minigame player (byte-identical copy in SUB5, SUB6, SUB8). |
| `GENERAL.BMS` | 52 | 13 offsets. `MPLAY.EXE` contains `GENERAL.BMS` / `Speedloader file not found`. |
| `POPCORN.BMS` | 196 | 49 offsets into `BITMAPS.RSC`. |
| `BITMAPS.RSC` | 103 279 | Packed images. |
| `BITMAPS.MAP` | 1 103 | Text names and offsets. |
| `POPCORN.TOK` | 5 885 | Token file named by `CRAZY.EXE` and required by `MPLAY.EXE`. |
| `POPCORN.LAY` | 806 | Binary layout. |
| `POPCORN.TYP` | 128 | Newline-separated type names. |
| `POPCORN.CPN` | 120 | Newline-separated component names. |
| `POPCORN.PAL` | 768 | VGA palette. |
| `STATUS.ME` | 6 255 | Multi-Edit 7.0 editor state (source paths). See [Source artifacts](source-artifacts.md). |

## `SUB5/` — `mplay.exe` with `strudel.tok`

`MPLAY.EXE` is byte-identical to `SUB4/MPLAY.EXE`.

| File | Bytes |
| --- | ---: |
| `MPLAY.EXE` | 56 634 |
| `GENERAL.BMS` | 52 |
| `STRUDEL.BMS` | 304 |
| `BITMAPS.RSC` | 148 697 |
| `BITMAPS.MAP` | 1 896 |
| `STRUDEL.TOK` | 4 615 |
| `STRUDEL.LAY` | 942 |
| `STRUDEL.TYP` | 251 |
| `STRUDEL.CPN` | 246 |
| `STRUDEL.PAL` | 768 |

## `SUB6/` — `mplay.exe` with `generato.tok`

`MPLAY.EXE` is byte-identical to `SUB4/MPLAY.EXE`.

| File | Bytes |
| --- | ---: |
| `MPLAY.EXE` | 56 634 |
| `GENERAL.BMS` | 52 |
| `GENERATO.BMS` | 232 |
| `BITMAPS.RSC` | 152 440 |
| `BITMAPS.MAP` | 1 400 |
| `GENERATO.TOK` | 2 364 |
| `GENERATO.LAY` | 862 |
| `GENERATO.TYP` | 145 |
| `GENERATO.CPN` | 152 |
| `GENERATO.PAL` | 768 |

## `SUB7/` — `mmind.exe`

| File | Bytes | Role |
| --- | ---: | --- |
| `MMIND.EXE` | 36 002 | Minigame LE EXE. |
| `MMIND.BMS` | 244 | 61 offsets. Identical to `BITMAPS.BMS`. |
| `BITMAPS.BMS` | 244 | Same bytes as `MMIND.BMS`. |
| `BITMAPS.RSC` | 127 593 | Packed images (includes one 320×200). |
| `VGA.PAL` | 768 | VGA palette. |

## `SUB8/` — `mplay.exe` with `mini.tok` or `minif.tok`

`MPLAY.EXE` is byte-identical to `SUB4/MPLAY.EXE`. The folder contains two token
sets.

| File | Bytes |
| --- | ---: |
| `MPLAY.EXE` | 56 634 |
| `GENERAL.BMS` | 52 |
| `BITMAPS.RSC` | 99 461 |
| `BITMAPS.MAP` | 1 100 |
| `MINI.BMS` / `MINIF.BMS` | 156 each |
| `MINI.TOK` / `MINIF.TOK` | 5 235 each (equal) |
| `MINI.LAY` / `MINIF.LAY` | 830 each (equal) |
| `MINI.TYP` / `MINIF.TYP` | 118 each (equal) |
| `MINI.CPN` / `MINIF.CPN` | 140 each (equal) |
| `MINI.PAL` | 768 |

The `.TOK`, `.LAY`, `.TYP` and `.CPN` files match byte for byte between the two
sets. The `.BMS` tables differ in six offsets. They select `jenk_*` and `frak_*`
names, respectively, in `BITMAPS.MAP` (see [Minigames](children/README.md)).

## Extension map

| Extension | Use on the CD |
| --- | --- |
| `.EXE` | MZ executable (16-bit or MZ+LE 32-bit). |
| `.INI` | Text configuration. |
| `.RSC` | Concatenated records (images without size prefix, or NDX archives with a `uint32` size prefix). |
| `.NDX` | Filename catalog with 24-byte records. |
| `.TOC` | 257 × `uint32` hash buckets into an NDX. |
| `.BMS` | `uint32` offset table into a bitmap `.RSC`. |
| `.BTN` | One packed image per file in the main game. In minigames the suffix names images inside an RSC. |
| `.FNT` | Bitmap font. |
| `.PAL` | 256 × RGB, 6-bit VGA components, 768 bytes. In `FILES.RSC` the same payload sits behind a size prefix. |
| `.MAP` | Either a Watcom linker map, or a text table of names and offsets for minigame bitmaps. |
| `.LST` / `.BM` | Minigame bitmap name lists. |
| `.TOK` | Binary token file for `MPLAY.EXE`. |
| `.LAY` | Binary layout for `MPLAY.EXE`. |
| `.TYP` / `.CPN` | Newline-separated name lists for `MPLAY.EXE`. |
| `.PUZ` | 16-byte SUB2 state. |
| `.ME` | `READ.ME` (manual) or `STATUS.ME` (editor state). |

## See also

- [Executables](../../formats/executables.md) — program headers and DOS/4G startup
- [Source artifacts](source-artifacts.md) — linker maps and editor state on the CD
- [Minigames](children/README.md) — the programs in `SUB1` through `SUB8`
- [Graphics](../../formats/graphics.md) — bitmap records, indexes and palettes
- [Resource archives](../../formats/archives.md) — catalogs and hash buckets

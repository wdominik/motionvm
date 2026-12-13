[← Documentation index](../../../README.md)

# Minigames in `SUB1` through `SUB8`

*Crazy Circus (1995), measured over the shipped files for `CRAZY.EXE`, `VLADDER.EXE`, `PUZZLE.EXE`, `MEMORY.EXE`, `MPLAY.EXE` and `MMIND.EXE` ([conventions](../../../README.md#addresses)).*

Each of the eight directories holds a self-contained program and a local
`BITMAPS.RSC`. The strings in `CRAZY.EXE` pair each directory with an
executable and, in four cases, token names for `MPLAY.EXE`.

| Directory | Program | Token name in `CRAZY.EXE` |
| --- | --- | --- |
| `sub1` | `vladder.exe` | |
| `sub2` | `puzzle.exe` | |
| `sub3` | `memory.exe` | |
| `sub4` | `mplay.exe` | `popcorn.tok` |
| `sub5` | `mplay.exe` | `%d.strudel.tok` (`STRUDEL.TOK` on disk) |
| `sub6` | `mplay.exe` | `generato.tok` |
| `sub7` | `mmind.exe` | |
| `sub8` | `mplay.exe` | `minif.tok`, `mini.tok` |

The linker maps for `SUB1` through `SUB3` name the same video and input
modules. The assembly modules are `screen`, `palette`, `draw` and `mouse`.
The maps also list `ints.c`.
Each executable names `bitmaps.rsc`, a local `.bms` file and `vga.pal`.
There is no linker map for `SUB7` or `MPLAY.EXE`.

## The ladder game in `SUB1`

The map for `VLADDER.EXE` names Watcom 10.0 and the module
`D:\PROJEKTE\ZIRKUS\SOURCE\SUB1\vladder.c`. Its symbols include
`SearchPath_`, `BACK_TRACK`, `InitLab_`, `DrawSteps_`, `PaintFrame_`,
`ScrollRight_`, `Left_`, `Up_`, `Down_`, `_achLab` and `_iLevel`.

`VLADDER.BMS` and `BITMAPS.BMS` are identical. Their 49 image offsets
match `BITMAPS.MAP`. The map names the 12×12 tiles `t_nix`, `conex_01`,
`t_kurv*`, `t_grad*`, `t_t*` and `t_kreuz`, along with `augen`, `mund`,
`smile`, `no_0` through `no_9` and `act01` through `act16`.

## The puzzle in `SUB2`

`PUZZLE.EXE` uses Watcom 10.0. Its module name is
`D:\PROJEKTE\ZIRKUS\SOURCE\SUB2\puzzle.c`. `BITMAPS.LST` names
`puz_00.btn` through `puz_15.btn`, `operate.btn` and `puzzle.btn`.

The executable names `old.puz`. The 16 bytes of `OLD.PUZ` form a
permutation of 0 through 15.

```text
01 00 0d 07 05 0f 09 02 0c 0b 0e 03 06 04 08 0a
```

## The memory game in `SUB3`

The map for `MEMORY.EXE` names Watcom 9.5 and `memory.c`. Its symbols
include `_aiDoors`, `_aiDoorsState`, `Elim_`, `Put_Bms_` and `_bHard`.
`MEMORY.BMS` holds 108 images.

## The four copies of `MPLAY.EXE`

The copies in `SUB4`, `SUB5`, `SUB6` and `SUB8` match byte for byte.
Each is 56 634 bytes with MD5 `67ab6e19d9c1ca9bee2772407b4d278c`.
The program names `bitmaps.rsc`, `GENERAL.BMS`, `.BMS` and `mou.LAY`.
Its errors identify a missing token file (`No token file specified.`),
`BITMAPS.RSC` (`resource file not found!`) or `GENERAL.BMS`
(`Speedloader file not found`).

Each directory has a puzzle-specific `.BMS` file and `GENERAL.BMS`.
The latter has 13 offsets, including numbered buttons, `digits`, `cursor`,
`belt`, `peg` and `string` in `BITMAPS.MAP`.

### Puzzle files

| File | Layout |
|---|---|
| `*.TOK` | All five binary files start with `06 00 01 00 01 00 00 00 01 00 00 00`. Near the end each names a palette, `popcorn.pal`, `strudel.pal`, `generato.pal` or `mini.pal`. |
| `*.LAY` | Binary, with `0xFFFF` cells. The byte count is even but never a multiple of 4. |
| `*.TYP` | ASCII object types, one name per line with CRLF endings. |
| `*.CPN` | ASCII components, one name per line with CRLF endings. The names include `d1` through `d9`. |

The two versions in `SUB8` share one set of object types. The popcorn
puzzle has 18 component names including `action`, `a1` through `a5`,
`cupfall` and `cupfill`.

| Puzzle | Types | Examples from the type file |
|---|---:|---|
| Popcorn (`SUB4`) | 12 | `hamstercage`, `munzecoin`, `fliessbandband`, `ready` |
| Strudel (`SUB5`) | 25 | `pastille`, `hamstercage`, `halbzahnrad`, `dummy` |
| Generator (`SUB6`) | 18 | `lupe`, `wasserrad`, `spule1`, `spule2`, `dummy` |
| Mini (`SUB8`) | 14 | `jenny`, `toasterhebel`, `wippe`, `dummy` |

### The two versions in `SUB8`

`MINI` and `MINIF` have identical `.TOK`, `.LAY`, `.TYP` and `.CPN`
files. Only six offsets differ between `MINI.BMS` and `MINIF.BMS`.
They are exactly the `jenk_ll*`, `jenk_lr*`, `frak_ll*` and `frak_lr*`
entries in `BITMAPS.MAP`. `CRAZY.EXE` names both token files.

## `MMIND.EXE` in `SUB7`

`MMIND.EXE` names `bitmaps.rsc`, `mmind.bms` and `vga.pal`. The identical
`MMIND.BMS` and `BITMAPS.BMS` cover 61 images. In order they include ten
8×13 images, twelve 6×7, many 37×35, two more 6×7, a 22×22 image, three
81×75, a 19×19 image and one 320×200 image.

## See also

- [Launcher](launcher.md) — how the parent starts a child and takes its result
- [Ladder](ladder.md) — `VLADDER.EXE` and its tiles
- [Puzzle](puzzle.md) — `PUZZLE.EXE` and the tile order
- [Memory](memory.md) — `MEMORY.EXE` and the doors
- [Construction games](mplay.md) — how `MPLAY.EXE` reads the puzzle files
- [Mastermind](mastermind.md) — `MMIND.EXE` and its board

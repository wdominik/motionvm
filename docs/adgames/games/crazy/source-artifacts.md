[← Documentation index](../../README.md)

# Source names in the shipped files

*Crazy Circus (1995) — `CRAZY.EXE` and its child programs, measured over the shipped files ([conventions](../../README.md#addresses)).*

The CD contains no C source, headers or assembly source. Three Watcom
linker maps and a Multi-Edit desktop file give the names of modules and
the project directory, `D:\PROJEKTE\ZIRKUS\SOURCE\`.

## Watcom linker maps

| File | Linker | `Executable Image` | Game module path |
| --- | --- | --- | --- |
| `SUB1/VLADDER.MAP` | Watcom 10.0 | `vladder.exe` | `D:\PROJEKTE\ZIRKUS\SOURCE\SUB1\vladder.c` |
| `SUB2/PUZZLE.MAP` | Watcom 10.0 | `puzzle.exe` | `D:\PROJEKTE\ZIRKUS\SOURCE\SUB2\puzzle.c` |
| `SUB3/MEMORY.MAP` | Watcom 9.5 | `memory.exe` | `memory.c` (no directory on the module line) |

All three maps say `creating a Rational Systems executable`. They name
the shared objects `screen.obj`, `palette.obj`, `draw.obj` and `mouse.obj`,
each with a source name of the same stem and the extension `.ASM`.
The fifth shared object is `ints.obj(ints.c)`. The puzzle map gives the
full path `D:\PROJEKTE\ZIRKUS\SOURCE\SUB2\ints.c`. The C library is
`C:\WATCOM\lib386\dos\clib3r.lib`.

The exports include `_Init256N`, `_DisplayBuffer`, `_SetActivePage`,
`_SetVisualPage`, `SetPalette_`, `DrawComponent`, `Put_Bms_`, `SetTimerInt_`,
`SetKbdInt_`, `MouseAvail` and `MouseState`. There is no map for
`CRAZY.EXE`, `MPLAY.EXE` or `MMIND.EXE`.

## The editor desktop

`SUB4/STATUS.ME` identifies the editor as `@MULTI-EDIT VERSION 7.0` and gives
`D:\PROJEKTE\ZIRKUS\SOURCE\SUB4\` as the working directory. Its entries
identify the main program, `SCRIPT.H` and the individual `LOCxx.H`
headers. Each `L=` value is the cursor line in an open file. The
desktop saves no file contents.

| Path in `STATUS.ME` | Cursor line (`L=`) |
| --- | ---: |
| `D:\PROJEKTE\ZIRKUS\SOURCE\CIRCUS.C` | 1530 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\CDATA\DATA.H` | 6585 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\SCRIPT.H` | 565 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\GLO_DEFS.H` | 101 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\LOC_ALL.H` | 1 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\LOC06.H` | 369 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\LOC08.H` | 197 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\LOC13.H` | 94 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\LOC27.H` | 125 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\LOC28.H` | 139 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\SOUND\README.TXT` | 25 |
| `D:\PROJEKTE\ZIRKUS\SOURCE\DUMMY.TXT` | 25 |

The editor's recent-file list also names `LOC09.H`, `LOC30.H`, `CIRCUS.ERR`, and
`SOURCE\SAVE\CIRCUS.C`.

## See also

- [File inventory](files.md) — files on the CD
- [Child programs](children/README.md) — the programs named in the maps
- [Executables](../../formats/executables.md) — program images

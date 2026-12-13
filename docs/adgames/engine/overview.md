[← Documentation index](../README.md)

# Engine overview

*Crazy Circus (1995) — `CRAZY.EXE` and the minigames, measured over the shipped files ([conventions](../README.md#addresses)).*

The main game and its minigames run under DOS/4G. They are custom C
programs with some assembly language routines, linked with Watcom. The
shipped files name no third-party adventure engine. Two other ad games
titles share the combination of Watcom, DOS/4G, NDX and BMS
([related games](../siblings.md)).

## Compilers and linkers

| File | Identification |
|---|---|
| `CRAZY.EXE` | `WATCOM C/C++32 Run-Time system`, WATCOM International Corp., 1988–1994, and `RATIONAL DOS/4G` |
| `MPLAY.EXE` | The same runtime, copyright through 1993 |
| `SUB1/VLADDER.MAP`, `SUB2/PUZZLE.MAP` | `WATCOM Linker Version 10.0`, `Created on: 94/12/17`, `creating a Rational Systems executable` |
| `SUB3/MEMORY.MAP` | `WATCOM Linker Version 9.5`, `Created on: 94/12/12` |
| MZ stub of `CRAZY.EXE` and `STUB.EXE` | `MS Run-Time Library`, Microsoft Corp., 1990, and `Stub failed to find DOS/4G extender.` |
| `SETUP.EXE` alone | `Portions Copyright (c) 1983,92 Borland` and `BGI Error:` |

The minigame maps and `SUB4/STATUS.ME` give source paths under
`D:\PROJEKTE\ZIRKUS\SOURCE\`. The CD contains no `.c` or `.h` files. The
adventure keeps its text and filenames in `CRAZY.EXE`. There is no separate
interpreter bytecode, `.SCR` file or similar resource for the adventure
[logic](logic.md).

## Loading the program

`CRAZY.EXE` and each minigame start with an MZ stub. `STUB.EXE` is the
standalone copy. At `e_lfanew` the signature `LE` identifies a Linear
Executable. In `CRAZY.EXE` the header gives these values.

| Field | Value |
|---|---|
| CPU type | 2 (386) |
| Page size | 4 096 bytes |
| Objects | 2, with flags `0x2045` for object 1 and `0x2043` for object 2 |
| Data pages | File offset `0x24000` |

The stub loads the 32-bit extender `DOS4G.EXE` (`dos4g.exe`,
`DOS4GPATH`). `CRAZY.INI` configures the extender.

```ini
[dos4g-kernel]
NullPtrCheck=TRUE
StartupBanner=FALSE

[dos4g-vm]
On=TRUE
SwapFileName=C:\
DeleteSwapFile=TRUE
```

## Video and mouse

The screen is VGA mode 13h, 320×200 with 256 colors and a 6-bit DAC. The
minigame maps put `_achScreenBuf` in BSS with size `0xFA00`, exactly
64 000 bytes. `BITMAPS.RSC` contains 63 packed images of 320×200 pixels.
Palettes hold 256 triples of bytes with components in `0..63`. No other
video mode string appears in the executables.

| Object in the minigame maps | Exports |
|---|---|
| `screen.obj(screen.ASM)` | `_Init256N`, `_Plot256N`, `_DisplayBuffer`, `_SetActivePage`, `_SetVisualPage`, `_SetTextMode`, `_WaitBlankingStart` |
| `palette.obj(palette.ASM)` | `SetPalette_` |
| `draw.obj(draw.ASM)` | `DrawComponent` |
| `mouse.obj(mouse.ASM)` | `MouseAvail`, `MouseState`, `MoveMouse` |

`CRAZY.EXE` includes the error message “Sorry, no mouse driver seems to be
available.”

## Audio

`CRAZY.EXE` lists 15 driver names in 12-byte entries from `a32adlib.dll`
to `a32tandy.dll`. `READ.ME` numbers them 0–14 in the same order.
`SOUND.INI` stores `Driver=` under both `[Midi]` and `[Digi]`.

`FILES.RSC` holds the drivers and the music. The `.xmi` files are IFF
`FORM`/`XDIR` data. Effects and speech use Creative Voice File (`.voc`).

## Shared minigame code

`VLADDER.MAP`, `PUZZLE.MAP` and `MEMORY.MAP` each list one game-specific
`.c` file alongside `screen.ASM`, `palette.ASM`, `draw.ASM`, `mouse.ASM`
and `ints.c`. All three programs have a `Put_Bms_` routine and load
`bitmaps.rsc`, a local `.bms` file and `vga.pal`.

`SUB4`, `SUB5`, `SUB6` and `SUB8` contain identical copies of `MPLAY.EXE`
(MD5 `67ab6e19d9c1ca9bee2772407b4d278c`).

## See also

- [Executables](../formats/executables.md) — the stub, extender, setup program and children
- [Source artifacts](../games/crazy/source-artifacts.md) — paths and symbols in the shipped files
- [Graphics](../formats/graphics.md) — packed images and palettes
- [Audio](../formats/audio.md) — drivers, music and samples

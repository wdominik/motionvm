[← Documentation index](../README.md)

# Executables

*Crazy Circus (1995) — `CRAZY.EXE`, the DOS utilities and the minigames, measured over the shipped files ([conventions](../README.md#addresses)).*

`CRAZY.EXE` is a 729 397-byte MZ program with a 386 Linear Executable
(LE) image and the Watcom C/C++32 runtime string for 1988–1994. Its two
objects have initialized data at file offsets `0x24000` and `0x5E000`,
respectively. The fixup at `0x138AE` identifies the save operand
`D[69978]` at `0x138AD` as a reference to `0xB9978`
([save layout](saves.md)).

## Names in the main program

The following paths, names and format strings are NUL-terminated in
`CRAZY.EXE`. Text uses CP437. Archive lookup can preserve the raw name
bytes.

| Name | Use |
|---|---|
| `circus.bms`, `bitmaps.rsc` | Main image table and archive |
| `menu.bms`, `menu.btn`, `invent.bms`, `invent.btn` | Menu and inventory controls |
| `crazy1.fnt` … `crazy4.fnt` | Fonts |
| `files.toc`, `files.ndx`, `files.rsc` | Mixed resources |
| `speech.toc`, `speech.ndx`, `speech.rsc` | Speech |
| `dialog.toc`, `dialog.ndx`, `dialog.rsc` | Dialogue |
| `c:\crazy-cd\sound.ini`, `C:\CRAZY-CD\SOUND.INI` | Sound configuration |
| `C:\CRAZY-CD\SAVED.FIL` | Save index, absent from the shipped files |
| `crazy0.sav` … `crazy9.sav` | Save slots |
| `loc01.pal` … `loc40.pal`, `loc45.pal`, `abfrage.pal`, `umzug.pal` | Palettes |
| `fr%d_%d.voc`, `je%d_%d.voc`, `%s%d_%d.voc`, `sp%d.voc` | VOC lookup |
| `sub1`, `vladder.exe` | Launch SUB1 |
| `sub2`, `puzzle.exe` | Launch SUB2 |
| `sub3`, `memory.exe` | Launch SUB3 |
| `sub4`, `popcorn.tok`, `mplay.exe` | Launch SUB4 |
| `sub5`, `%d.strudel.tok` | Launch SUB5, with `strudel.tok` on disk |
| `sub6`, `generato.tok` | Launch SUB6 |
| `sub7`, `mmind.exe` | Launch SUB7 |
| `sub8`, `minif.tok`, `mini.tok` | Launch SUB8 |

The INI section and key names include `[Midi]`, `[Digi]`, `Sound` and
`Speech`. A contiguous table of 15 names, 12 bytes each, lists the
[audio DLLs](audio.md) in driver ID order.

## Stub and extender

`STUB.EXE` is a 16-bit MZ program of 10 215 bytes. It shares the Microsoft
C runtime string (1990) and the strings `DOS4GPATH`, `dos4g.exe`,
`Stub failed to find DOS/4G extender.` and `Failed to load DOS extender:`
with the stub at the start of `CRAZY.EXE`. The stub loads `DOS4G.EXE`
(251 956 bytes). `CRAZY.INI` configures the extender.

## Setup

`SETUP.EXE` (21 408 bytes) is a 16-bit MZ program with the Borland runtime
and BGI graphics. It has no Watcom or LE signature. The window title is
“Crazy CircusCD-Rom Setup (C) 1995 ad games”. Setup asks for the sound
card, port, IRQ and DMA channel and writes `c:\crazy-cd\sound.ini`. The
sections are `[Midi]`, `[Digi]` and `[Noise]`, with values 0 or 2 for
`Speech=` and `Sound=`.

## Minigames

The five minigame programs are Watcom MZ+LE executables with DOS/4G
stubs (`dos4g.exe` or `dos4gw.exe`). All five share the main program's
code base but place their data object at `0x20000`. Their maps name
`Put_Bms_` as the loader for `.BMS` data.

| Path | Bytes | Names and messages in the executable |
|---|---:|---|
| `SUB1/VLADDER.EXE` | 43 254 | `bitmaps.rsc`, `vladder.bms`, `vga.pal` |
| `SUB2/PUZZLE.EXE` | 36 406 | `bitmaps.rsc`, `puzzle.bms`, `vga.pal`, `old.puz` |
| `SUB3/MEMORY.EXE` | 44 972 | `bitmaps.rsc`, `memory.bms`, `vga.pal` |
| `SUB4/MPLAY.EXE`, also in `SUB5`, `SUB6` and `SUB8` | 56 634 | `bitmaps.rsc`, `GENERAL.BMS`, `.BMS`, `mou.LAY`, `Error: No token file specified.` |
| `SUB7/MMIND.EXE` | 36 002 | `bitmaps.rsc`, `mmind.bms`, `vga.pal` |

All four copies of `MPLAY.EXE` are byte-identical (MD5
`67ab6e19d9c1ca9bee2772407b4d278c`).

`file(1)` identifies the main program and the minigames as
`MS-DOS executable, LE executable`. It identifies the `a32*.dll` files
inside `FILES.RSC` as `MS-DOS executable, LX for OS/2 (DLL) i80386`,
32-bit linear DLLs.

## See also

- [Engine overview](../engine/overview.md) — LE header fields and extender settings
- [Save files](saves.md) — the state stored by the main program
- [Audio](audio.md) — driver selection and formats
- [Child programs](../games/crazy/children/README.md) — the minigames in the SUB directories

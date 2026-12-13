[← Documentation index](../README.md)

# Game logic and resource names

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and measured over the shipped files ([conventions](../README.md#addresses)).*

`CRAZY.EXE` handles clicks, puzzles, hotspots and dialogue sequencing
in compiled 32-bit Watcom code in object 1. Object 2 and the program's
constant strings hold the dialogue and examine text, filename formats,
location palettes and inventory slot names. The Watcom calling convention
passes arguments in `eax`, `edx`, `ebx` and `ecx`. Map symbols have a
trailing `_`.

The shipped files contain no separate adventure script, `.SCR` file,
opcode stream, VM image or apparent bytecode. The only apparent leads
in a search of the filenames and program strings for `script`, `opcode`
and `bytecode` are the DOS stub's “Command line too long.” and an editor
path ending in `SCRIPT.H`.

`SUB4/STATUS.ME` records the editor cursor at line 565 of `SCRIPT.H` and
line 6585 of `CDATA\DATA.H`. It also names `CIRCUS.C` and `LOCxx.H`.
These are source filenames.

## Names in the executable

The filename formats in `CRAZY.EXE` are NUL-terminated.

| Format or name | Use |
|---|---|
| `fr%d_%d.voc` | `fr{id}_{n}.voc` in `DIALOG` |
| `je%d_%d.voc` | `je{id}_{n}.voc` in `DIALOG` |
| `%s%d_%d.voc` | Other prefixes in `DIALOG` |
| `sp%d.voc` | `sp{n}.voc` in `SPEECH` |
| `loc##.pal` table | Palettes in `FILES.RSC` |
| `ZOFF##.XMI` | Music in `FILES.RSC` |
| `subN` and EXE or TOK names | Child program launch |

The palette table starts at file offset `0x5E000`, the beginning of
object 2. Each 16-byte record holds a `uint16` location ID and a
`char name[14]`. IDs 1–49 run from `loc01.pal` to `umzug.pal`. Several
consecutive IDs share `loc05.pal`.

About 3179 NUL-terminated German dialogue and examine strings in CP437
occupy file offsets `611776`–`728947` (about 117 KB), immediately before
the DOS/4G loader strings beginning with `GETERRSTR`. The name table at
file offset `151832` has 10 slots of 80 bytes each. The first four name
Frank's nose, tooth, backpack and yo-yo. The next four name Jenny's curl,
blouse, handkerchief and patch. The remaining slots are empty.

## Child programs

The minigames are separate LE programs with their own assets. `SUB4`,
`SUB5`, `SUB6` and `SUB8` share `MPLAY.EXE`, which reads `.TOK`, `.LAY`,
`.TYP`, `.CPN` and `.BMS` files.

## See also

- [Resource archives](../formats/archives.md) — name hashes and payloads
- [Graphics](../formats/graphics.md) — bitmaps and palettes
- [Fonts](../formats/fonts.md) — the game's character sets
- [Audio](../formats/audio.md) — voices and music
- [MPLAY](../games/crazy/children/mplay.md) — the shared player
- [Tools](../tools.md) — examining the program and its resources

[← Documentation index](../README.md)

# Configuration and saves

*Crazy Circus (1995) — `CRAZY.EXE` and `SETUP.EXE`, measured over the shipped files ([conventions](../README.md#addresses)).*

`CRAZY.INI` configures DOS/4G. The game gets its sound settings from
`SOUND.INI`, which `SETUP.EXE` writes. The keyboard shortcuts and the
instructions for saving a game appear in `READ.ME`.

## DOS/4G and sound

The two sections of `CRAZY.INI` set the kernel and virtual memory options.

```ini
[dos4g-kernel]
NullPtrCheck=TRUE
StartupBanner=FALSE

[dos4g-vm]
On=TRUE
SwapFileName=C:\
DeleteSwapFile=TRUE
```

The game reads `c:\crazy-cd\sound.ini`. In the setup strings the `[Noise]`
keys `Speech=` and `Sound=` each take `0` or `2`. The [audio
formats](audio.md) give the keys and driver IDs.

## Keyboard

`READ.ME` describes mouse control and lists these keys.

| Key | Action |
|---|---|
| F1 | Show the help page |
| F4 | Open the inventory |
| F5 | Open the save and load menu |
| `s` | Toggle music and sound effects |
| `d` | Toggle speech |
| `t` | Cycle through the text speeds |
| Alt+Q | Exit to DOS |
| Esc | Skip the intro and some sequences |

The help string in `CRAZY.EXE` includes `f1 - hilfeseite` and the entries
for F4, F5, `s`, `t`, Alt+Q and Esc. Four messages report the selected
text speed, `langsam`, `mittel`, `schnell` or `mega-super-schnell!`.

## Saved games

`CRAZY.EXE` names ten slots, `crazy0.sav` through `crazy9.sav`, and
`C:\CRAZY-CD\SAVED.FIL`. None of these files ships with the game.
`READ.ME` allows a 10-character name. The player clicks a line, then
the icon with an arrow into the box to save or out of the box to load.

`SUB2/PUZZLE.EXE` names `old.puz`. The copy on the CD, `SUB2/OLD.PUZ`,
contains 16 bytes.

## Memory settings

For a screen that stays black, `READ.ME` recommends `HIMEM.SYS`,
`DOS=HIGH` and a mouse driver, with no CD-ROM driver in `CONFIG.SYS`
or `AUTOEXEC.BAT`.

## See also

- [Audio](audio.md) — sound settings and driver IDs
- [Save files](saves.md) — the data in a slot
- [Save menu](../engine/save-menu.md) — selecting and naming a slot
- [Puzzle storage](../games/crazy/children/puzzle-storage.md) — `OLD.PUZ`

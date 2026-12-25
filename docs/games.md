[← Documentation index](README.md)

# The games and how far each plays

*Every title known to be built on one of the three families, the ones motionvm does not play included, with where each stands and how far it plays. A title is on this page when its own files show it belongs to the family; a catalog entry alone does not put it here.*

## What the columns say

**Status** is where a title stands in motionvm.

| Status | Meaning |
|---|---|
| Integrated | motionvm recognizes the game's directory and plays it |
| In progress | Work on it has begun in the tree; it does not play yet |
| Not started | Its files show it belongs to the family; nothing in motionvm plays it |

No title is in progress at present.

**Playable** is how much of a game a player can count on, and what that
rests on.

| Playable | Meaning |
|---|---|
| To its end | The game is played from its first scene to its end in one run, and that run is part of the checks (`just playthrough`) |
| To its end, by stretches | The game has been played from its opening to its credits in stretches, each started from a save the original wrote, and each held against a recording of the original |
| Playable | The game boots, every location it has can be entered and is drawn, its music plays, and it saves and loads through its own pages. Its logic is the original's: on MOTION the game's own compiled scripts, run as they are; on PARSEC a rebuild held to the original's code. No run to its end is part of the checks yet |
| — | It does not play in motionvm |

**Compared** says what of the game has been held against the original's
own output — a recording, a register stream, a trace of its routines. Each
family's verification page has the detail:
[MOTION's](motion/verification.md), [PARSEC's](parsec/verification.md)
and [adgames's](adgames/verification.md).

## MOTION

The authoring system DigiTales (Stefan Hoffmann) built, in two
generations: a 16-bit player under DOS and a 32-bit engine under DOS/4GW
([MOTION](motion/README.md)).

### 32-bit

| Game | Year | Build | Status | Playable | Compared |
|---|---|---|---|---|---|
| [*Checker 2000*](motion/games/checker/README.md) | 1996 | `ENGINE.EXE` V0.04.15/R78 | Integrated | Playable | Two boards and two pages of the information book, pixel for pixel; the timing of its first three speech files |
| [*Im Netzwerk gefangen – Dunkle Schatten 2*](motion/games/ds2/README.md) | 1996 | `ENGINE.EXE` V0.06.06/R109 | Integrated | Playable | The title screen, pixel for pixel; a song's whole register stream; twenty-five cases of the script machine |

### 16-bit

| Game | Year | Build | Status | Playable | Compared |
|---|---|---|---|---|---|
| [*Victor Loomes – Das Spiel*](motion/games/vloomes/README.md) | 1993 | `LL.EXE`, the earlier framing of the container | Integrated | Playable | The whole intro, picture for picture, and its jingle |
| [*Compaq*](motion/games/others.md) | 1994 | `COMPAQ.EXE`, the earlier framing of the container | Not started | — | — |
| [*Falsches Spiel mit Eddie M.*](motion/games/eddiem/README.md) | 1994 | `STERN.EXE` | Integrated | Playable | The intro's tune and the opening scene's sound effect |
| [*Hilfe für Amajambere*](motion/games/hfa/README.md) | 1995 | `BMZ.EXE` | Integrated | Playable | The opening menu, the six story pages and the airport's frames, pixel for pixel; the opening music |
| [*Jeff Jet - Abenteuer InfoHighway*](motion/games/jeffjet/README.md) | 1995 | `HPPLAY.EXE` | Integrated | Playable | Nothing yet |
| [*Die Enviro-Kids greifen ein*](motion/games/enviro/README.md) | 1996 | `ENVIRO.EXE` | Integrated | Playable | The intro's title scene, a page of the help viewer, the box fades; the music's whole register stream |

- *Compaq*, under the name of the directory it is installed into, is a
  shell game for Compaq, known from catalogs as *Das grosse
  Compaq-Hütchenspiel*; its container names *PASS VISION* as the producer.
  The readers open the container and measure it, but its player is none of
  the five 16-bit builds whose kernel tables have been read, and it ships
  no music ([the other MOTION game](motion/games/others.md)).
- *Victor Loomes* was also released for the Amiga, as its credits imply
  and the published record confirms; motionvm plays the DOS release.

## PARSEC

The library Norbert Schmidt wrote, with Jochen Heß's share in the PSM
sound system; every program on it carries the line *A PARSEC Production*
([PARSEC](parsec/README.md)). An adventure is two programs, `XP00.EXE`
and `XP01.EXE`; *Backstage*, a game of levels, is `XP00.EXE` alone. The
first-generation titles are from 1993, the second from 1994.

| Game | Year | Build | Status | Playable | Compared |
|---|---|---|---|---|---|
| *Backstage* | 1993 | `XP00.EXE` alone, first generation | Not started | — | — |
| [*Das Telekommando kehrt zurück*](parsec/games/telekom2/README.md) | 1993 | `XP00.EXE` and `XP01.EXE`, first generation | Integrated | Playable | Its rooms' logic, routine by routine; its title program, its first room, its 66 dialogues and its two ends, picture for picture; the original's saved game, read and written back |
| [*Bi-Fi 2 - Action in Hollywood*](parsec/games/bifi2/README.md) | 1994 | `XP00.EXE` and `XP01.EXE`, second generation | Integrated | To its end | Its title program, first rooms and ending against recordings, the ending as far as its panel and keys |
| [*Captain Zins*](parsec/games/capzins/README.md) | 1994 | `XP00.EXE` and `XP01.EXE`, second generation | Integrated | To its end | Its location logic, routine by routine; its title program and first scenes against recordings |
| [*Dunkle Schatten*](parsec/games/ds1/README.md) | 1994 | `XP00.EXE` and `XP01.EXE`, second generation | Integrated | Playable | Its location logic, routine by routine; pictures of the maze, the forest and the kitchen; the title program's song, write for write; the original's saved game, read and written back |

- *Das Telekommando kehrt zurück*, for Deutsche Telekom, is the oldest
  adventure on the library. Each of its rooms is a file of its own, where
  the 1994 titles keep all rooms in one.
  Every one of them is entered and drawn as part of the checks; the way from
  the first to the end has not been played through in one run yet.
- *Backstage* is one program over thirteen levels, a climbing game rather
  than a room adventure. Its files do not name a client.
- Captain Zins and Bi-Fi 2 are each played from their first scene to
  their end through the window's own inputs (`just playthrough`). Dunkle
  Schatten's location logic is held against the original's routines, case
  by case, but no run to its end is part of the checks.

## adgames

The toolchain ad games GmbH, Düsseldorf, built its games with: compiled
Watcom C under DOS/4G, with the same archives and picture tables in each
title ([adgames](adgames/README.md)). Each game is a program of its own.

| Game | Year | Build | Status | Playable | Compared |
|---|---|---|---|---|---|
| [*Crazy Circus*](adgames/games/crazy/README.md) | 1995 | `CRAZY.EXE` and five child programs | Integrated | To its end, by stretches | Its story, stretch by stretch, saves byte for byte and pictures pixel for pixel; the intro's music against a register capture |
| *Das Haus der Rätsel* | — | `HAUS.EXE` | Not started | — | — |
| *VW Sharan: Pack 'n Puzzle* | — | `SHARAN.EXE` | Not started | — | — |

- Crazy Circus's stretches play Frank's story; Jenny's has not been
  recorded.
- The other two share Crazy Circus's toolchain and file formats, and each
  has its own game logic ([related games](adgames/siblings.md)). Their
  files are not dated here.

## Related, but on none of these engines

Titles that share a library, a sound system or the people with the
families, and whose own programs are checked and found to be something
else.

| Title | What it shares, and what it is |
|---|---|
| *Das Telekommando* (1992) | The client and the name of its 1993 sequel; its own files are none of PARSEC's |
| *Freak Out* (1992), *Cannonade* (1993) | The PARSEC house: both are puzzle games for Data Becker, by the published record, whose programs carry PARSEC's packer mark and closing lines and which ship a PSM sound setup of their own. Their data files are packed in a format of their own, and they have no `XP` programs |
| *Skyworker* (1994) | PARSEC's resource containers, its readme viewer and its sound setup; its game program is a different one |
| *Tom Long – The Time Adventure* (1994), *Tim und Nina* | Promotion Software, the studio of Victor Loomes and Jeff Jet; both run on that studio's own engine |
| *2 Fast 4 You – Das superheisse Bi-Fi Race* (1995) | The client and the studio of Bi-Fi 2; the game is a 32-bit DOS/4GW program with no PARSEC mark |
| *Mad TV 2* (1996) | The graphics library both MOTION 32-bit builds link and their HMI sound drivers; no MOTION engine |
| *WISSOL Circus Trophy* (1996) | PARSEC's readme viewer, sound setup and PSM files; the game is a 32-bit DJGPP program |

## See also

- [Documentation index](README.md)
- [MOTION](motion/README.md), [PARSEC](parsec/README.md),
  [adgames](adgames/README.md) — the families' documentation
- [Adding a game](../CONTRIBUTING.md#adding-a-game) — how a further title
  joins a family

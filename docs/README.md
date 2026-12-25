# Technical Documentation

The reverse-engineering record, one tree per engine family. Each family's
index fixes that family's vocabulary and conventions once, and every page
below it names the game or the generation it speaks for.

| Family | Tree | What it covers |
|---|---|---|
| MOTION (DigiTales, 1996) | [motion/](motion/README.md) | Both generations of the engine, the two 32-bit and five 16-bit builds, the games it plays today, their formats, and the family's ledgers — departures, open questions, verification, savegames, the inspection CLI |
| PARSEC (Norbert Schmidt, 1994) | [parsec/](parsec/README.md) | Dunkle Schatten's programs and the engine they are built on, its formats, the game, Captain Zins and Bi-Fi 2 on other builds of the same library, the 1993 title Das Telekommando kehrt zurück on the library's older generation, and the family's ledgers — departures, open questions, verification, the inspection CLI |
| adgames (ad games, 1995) | [adgames/](adgames/README.md) | Crazy Circus's program `CRAZY.EXE` and the child programs it launches, their formats, the PC hardware time the game runs on, the game's rooms and story, and the family's ledgers — departures, open questions, verification, the replay CLI |

Beside the families stand the components — a piece the games ship that is
no family's engine, rebuilt once and used by every family whose games play
through it. A component whose files are read has a tree of its own; the
OPL3 is the chip those files write to, emulated rather than read out of
anything the games ship, and has none:

| Component | Tree | What it covers |
|---|---|---|
| PSM 2 | [psm/](psm/README.md) | The PSM 2 music format, the Ad Lib driver `MUSADL.DRV` in the two builds that are read, and the sample path of the `DMA*.DRV` digital drivers |

Everything here describes the *original* engines and their shipped files,
without reference to the code in this repository; `ARCHITECTURE.md` at the
root is where the code describes itself. Two pages stand outside the trees:
[The games and how far each plays](games.md), every title known to be built
on one of the families, the ones motionvm does not play yet included; and
[Writing an engine family](writing-a-family.md), the contract read from the
engine's side, for whoever brings a further family.

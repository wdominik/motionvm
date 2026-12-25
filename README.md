# motionvm

Play German MS-DOS point-and-click adventures of the mid-nineties natively on
today's Windows, macOS and Linux. No DOSBox, no emulator: motionvm is a
from-scratch Rust reimplementation of the adventure engines those games were
built with — **MOTION**, **PARSEC** and **adgames**. You bring the files of
your own copy of a game; motionvm finds them and plays it — picture, music,
savegames and all. The aim is the original, not a remaster: motionvm follows
the engine's own code closely enough that a game looks, sounds and plays the
way it did then — only the machine under it is new.

> *motionvm spielt deutsche DOS-Adventures der neunziger Jahre nativ auf
> heutigen Rechnern — ohne DOSBox, ohne Emulator, und so originalgetreu wie
> möglich: Die Spiele sollen aussehen, klingen und sich spielen wie damals,
> nur eben auf einem heutigen System. Benötigt werden nur die Dateien einer
> eigenen Spielkopie; die Spiele selbst sind hier nicht enthalten.*

## The games it plays

Across three engine families — MOTION, in both of its generations,
PARSEC, and adgames:

| Game | Year | Commissioned by | Made by | Engine |
|---|---|---|---|---|
| *Victor Loomes – Das Spiel* | 1993 | LBS (Landesbausparkasse) | Promotion Software GmbH, Reutlingen | **MOTION 16-bit** — `LL.EXE` |
| *Das Telekommando kehrt zurück* | 1993 | Telekom | The Art Department and freelance development, by the pictures of its title program | **PARSEC** — `XP00.EXE` and `XP01.EXE` |
| *Bi-Fi 2 - Action in Hollywood* | 1994 | the files name only the brand of the title, Bi-Fi | The Art Department and freelance development, by the logos of its title program | **PARSEC** — `XP00.EXE` and `XP01.EXE` |
| *Captain Zins* | 1994 | Dresdner Bank | The Art Department and freelance development, by the logos of its title program | **PARSEC** — `XP00.EXE` and `XP01.EXE` |
| *Dunkle Schatten* | 1994 | Bundesministerium des Innern | The Art Department WA GmbH, Bochum, with freelance development | **PARSEC** — `XP00.EXE` and `XP01.EXE` |
| *Falsches Spiel mit Eddie M.* | 1994 | Gruner + Jahr, for the magazine *Stern* | via productions ag, by the published record | **MOTION 16-bit** — `STERN.EXE` |
| *Crazy Circus* | 1995 | Deutscher Sparkassenverlag, for the Sparkassen | ad games GmbH, Düsseldorf | **adgames** — `CRAZY.EXE` and the five child programs it launches |
| *Hilfe für Amajambere* | 1995 | Bundesministerium für wirtschaftliche Zusammenarbeit und Entwicklung | ART DEPARTMENT WA GmbH, Bochum | **MOTION 16-bit** — `BMZ.EXE` |
| *Jeff Jet - Abenteuer InfoHighway* | 1995 | Hewlett Packard GmbH | Promotion Software GmbH, Tübingen | **MOTION 16-bit** — `HPPLAY.EXE` |
| *Checker 2000* | 1996 | The AOK — the regional health insurers of the new federal states | Promotion Software GmbH, Tübingen (attributed; the files name no studio) | **MOTION 32-bit** — `ENGINE.EXE` V0.04.15/R78 |
| *Die Enviro-Kids greifen ein* | 1996 | Ministerium für Umwelt, Raumordnung und Landwirtschaft NRW | Art Department Werbeagentur GmbH | **MOTION 16-bit** — `ENVIRO.EXE` |
| *Im Netzwerk gefangen – Dunkle Schatten 2* | 1996 | Bundesministerium des Innern | DigiTales GmbH, Hamburg, produced by Art Department WA GmbH, Bochum | **MOTION 32-bit** — `ENGINE.EXE` V0.06.06/R109 |

All of them are commissioned work — advergames, edutainment and campaign
titles — which is why each has a client as well as a studio; each entry
names them as the game's own files do, or, where the files name nobody, as
the published record does and says so. The MOTION games were given away
rather than sold. They are German-language throughout, and motionvm plays
them as they are: it changes nothing about the content.

The families made more games than these. [The games and how far each
plays](docs/games.md) lists every title known to be built on one of them,
with whether motionvm plays it yet and how far.

Every one of them boots, enters each location it has and draws it, plays its
music, and saves and loads through the game's own pages. Captain Zins, the
second PARSEC title, plays from its title program to its end, its location
logic held routine by routine against the original's, and its title program
and its end against recordings of it. Bi-Fi 2, the third, plays the same way,
from its title program through the studio's floors to the credits at its end,
on an older build of the same library. Das Telekommando kehrt zurück, the
oldest of the PARSEC titles, runs on the library's generation before theirs:
its rooms' logic, its title program, its dialogues and its ends are held
against the original's own programs, while no run through the whole game is
part of the checks yet. Crazy Circus plays from its intro
through its five chapters to its credits, the eight minigames it launches
included, its story held stretch by stretch against recordings of the original
running under DOSBox. What is particular to each one is on its own pages in
its family's documentation —
[MOTION's](docs/motion/README.md#documentation-map),
[PARSEC's](docs/parsec/README.md#documentation-map) and
[adgames's](docs/adgames/README.md#documentation-map).  MOTION was written by
DigiTales (Stefan Hoffmann) — Dunkle Schatten 2's own credits say so, naming
the *"Motion"-Präsentations-System von S. Hoffmann* and *DigiTales GmbH,
Hamburg* — and Victor Loomes, three years earlier, is the one that gives it a
version: *Erstellt unter · Motion 1.0*. The engine made more games than these
seven — [the list of games](docs/games.md#motion) names the one more that is
known — and the list above is a record of what has been done, not a limit of
what is underneath it.

PARSEC is Norbert Schmidt's: Dunkle Schatten's credits name him for the
programming, and, with Jochen Heß, for the *PSM 2.00 Soundsystem* its music
plays through — the same music system the MOTION 16-bit games ship — and
every program the game installs carries the line *A PARSEC Production*.
Where MOTION runs a game as data on one engine, each PARSEC game is a
compiled program of its own, and motionvm reads that program to play it.

adgames is ad games': the credits in `CRAZY.EXE` name *ad games gmbh* and the
commission, *im auftrag des deutschen sparkassenverlages*. It is a 32-bit
DOS/4G program in compiled Watcom C, like PARSEC's a program rather than data,
and it hands its puzzles to five small programs of its own — a ladder, a
sliding puzzle, a memory game, a Mastermind, and one runtime under four
construction games — which motionvm reads and plays as well.

## Getting started

### A ready-made build

Every release on the [Releases page](https://github.com/wdominik/motionvm/releases)
carries three archives:

| File | What it is |
|---|---|
| `motionvm-x.y.z-windows-x86_64.zip` | One `motionvm.exe`, for Windows 10 and later. The C runtime is linked in and everything else it uses ships with Windows, so there is nothing to install beside it. SmartScreen says "Windows protected your PC" the first time — **More info → Run anyway** |
| `motionvm-x.y.z-linux-x86_64.tar.gz` | One `motionvm`, for 64-bit x86 Linux with glibc 2.35 or newer — Ubuntu 22.04, Debian 12, Fedora 36 and later. It plays through ALSA's `libasound.so.2`, which desktop distributions install, on the system's default sound device; it opens a window under Wayland or X11, whichever the session has. The folder dialog wants the `xdg-desktop-portal` service that GNOME and KDE carry, or `zenity`; without either, give the directory on the command line |
| `motionvm-x.y.z-macos-universal.zip` | `motionvm.app`, one binary for Apple Silicon and Intel. macOS refuses the first start of an app it has not seen before — **System Settings → Privacy & Security → Open Anyway** lets it through, once; `xattr -dr com.apple.quarantine motionvm.app` does the same from a terminal |

Unpack it and start it. The platform's own folder dialog asks for your copy of
the game, and a directory that holds no game motionvm plays is refused in a
message box and asked for again — so the binary can simply be double-clicked.
`LICENSE`, `NOTICE` and this README are in each archive.

### From source

This is how every other platform gets a build — Linux on ARM among them.

```sh
cargo build --release
./target/release/motionvm /path/to/gamedata
```

Requires a Rust toolchain of 1.97.0 or newer — the floor `rust-version` in
`Cargo.toml` names, and one CI compiles the workspace on. That is recent
enough that a Rust which came with your distribution may well be too old;
`rustup` is the reliable way to have one. Nothing else is needed: no C compiler, and no system libraries
beyond what a window and an audio device take. On Linux that means the ALSA,
udev, xkbcommon and Wayland development headers, which
`.github/workflows/ci.yml` names by Debian package. The folder dialog adds nothing to build against: it
goes through the XDG desktop portal, which at run time wants the
`xdg-desktop-portal` service that GNOME and KDE carry, or `zenity` as the
fallback — and without either, the directory goes on the command line.

### Options

```
motionvm [GAMEDIR] [options]

  --loc N       start in location N instead of where the game would begin
  --entry E     with --loc: arrive through the game's own arrival point E
  --no-music    play without the music
  --no-effects  play without the sound effects and the voices
  --no-sound    do not open an audio device: neither is heard
  -h, --help    the full text, with the game list built from the roster
```

A game can offer options of its own, and `motionvm GAMEDIR --help` lists
those of the game in that directory. Crazy Circus has one: `--wahnsinn`
passes the question from the manual after the intro, as the original's own
`WAHNSINN` argument does. A flag the game does not offer is refused by
name before the game starts.

`--loc N` skips the intro for Dunkle Schatten 2 and lands right after it for
the 16-bit games, whose boot word enters a first location itself. Two of them
take it one click later: Hilfe für Amajambere opens on its menu and Victor
Loomes on a full-screen competition slide, and both have to be clicked away
first. Checker 2000 refuses it and says why: its story is a task list that
enters each location when the step naming it comes round, so there is no
location to ask for.

Crazy Circus refuses `--loc`: its program decides where it begins while it
boots, the intro or the room its own menu selects, and a room asked for
afterwards would be one it never entered.

`--entry E` names the way into that location, for a game whose locations
have several. The MOTION games have none: a location is asked for by its
number alone, and each of them refuses `--entry` and says so.

The PARSEC games take both. In the three of 1994 they mean two things.
`--loc N` alone shows location N's room as its loader sets it up — picture, objects,
animations — without entering it: the original only ever enters a location
through one of its arrival points, and without one no handler runs and the
player's figure is not in the room. `--loc N --entry E` enters it the way the
game does, through arrival point E; `127` is the one a fresh game starts on. A
row of the location table that is not a place walks on to the next one, as the
game's own path does — in Dunkle Schatten `--loc 20` arrives in the Schuppen,
location 21. Das Telekommando kehrt zurück always enters: its locations are
the rooms 0 to 16 and 19 to 30 and the scenes 32 and 33, and `--loc N` alone
arrives through a door the game itself has there.

## What a game needs

**No game data is included, and none can be.** The resources are copyrighted
material that has to come from your own copy of the game. Point motionvm at the
directory the original was installed into and it finds what it needs.

Nothing else in an installation is ever opened, so a copy can be this small:

| Game | Files it needs | For sound | Together |
|---|---|---|---:|
| Dunkle Schatten 2 | `001.RSC`, `002.RSC`, `003.RSC`, `ENGINE.EXE`, `000.FRT` | `HMIMDRV.386`, `MELODIC.BNK`, `DRUM.BNK` | 19 MB |
| Checker 2000 | `001.RSC`–`004.RSC`, `ENGINE.RSC`, `ENGINE.EXE`, `000.FRT` | `HMIMDRV.386`, `MELODIC.BNK`, `DRUM.BNK`; `SMPPATH` and `WAVS/` for the speech | 33 MB |
| Die Enviro-Kids greifen ein | `DATA.-1-`, `ENVIRO.EXE` | `MUSADL.DRV` | 7.8 MB |
| Jeff Jet | `DATA.-1-`, `DATA.-2-`, `HPPLAY.EXE` | `MUSADL.DRV` | 2.7 MB |
| Hilfe für Amajambere | `DATA.-1-`, `DATA.-2-`, `BMZ.EXE` | `MUSADL.DRV` | 5.5 MB |
| Victor Loomes | `DATA.-1-`, `LL.EXE` | `MUSADL.DRV` | 1.1 MB |
| Falsches Spiel mit Eddie M. | `DATA.-1-`, `DATA.-2-`, `DATA.-3-`, `STERN.EXE` | `MUSADL.DRV` | 2.8 MB |
| Dunkle Schatten | `XP00.EXE`, `XP01.EXE`; in `RESOURCE/`: `DSROOM.DAT`, `INTROS.DAT`, `EXTROS.DAT`, `DIALOG.DAT`, `PANELS.DAT`, `CMBMOU.DAT`, `PLAY00.DAT` | `RESOURCE/PSMP2L.DAT`, `RESOURCE/PSMDRV.DAT` | 1.4 MB |
| Das Telekommando kehrt zurück | `XP00.EXE`, `XP01.EXE`; in `RESOURCE/`: `ROOM00.DAT`–`ROOM16.DAT`, `ROOM19.DAT`–`ROOM30.DAT`, `FIGUR0.DAT`–`FIGUR3.DAT`, `DIALOG.DAT`, `PANELS.DAT`, `CMBMOU.DAT`, `TMENUE.DAT`, `TKANIM.DAT`, `TSTORY.DAT`, `CHOOSE.DAT`, `CREDIT.DAT`, `ADANIM.DAT`, `FDANIM.DAT`, `GMOVER.DAT`, `PMUSIC.DAT`, `PSAMPL.DAT`, `PSMDRV.DAT` | — the sound's three files, `PMUSIC.DAT`, `PSAMPL.DAT` and `PSMDRV.DAT`, are needed to start | 1.0 MB |
| Captain Zins | `XP00.EXE`, `XP01.EXE`; in `RESOURCE/`: `CZROOM.DAT`, `INTROS.DAT`, `EXTROS.DAT`, `DIALOG.DAT`, `PANEL0.DAT`, `PANEL1.DAT`, `CMBMOU.DAT`, `PLAY00.DAT`, `PLAY01.DAT` | `RESOURCE/PSMP2L.DAT`, `RESOURCE/PSMDRV.DAT` | 1.5 MB |
| Bi-Fi 2 | `XP00.EXE`, `XP01.EXE`; in `RESOURCE/`: `BFROOM.DAT`, `INTROS.DAT`, `DIALOG.DAT`, `PANELS.DAT`, `CMBMOU.DAT`, `PLAYER.DAT` | `RESOURCE/PSMP2L.DAT`, `RESOURCE/PSMDRV.DAT` | 1.3 MB |
| Crazy Circus | The installed `CRAZY-CD` folder: `CRAZY.EXE`, `FILES.*`, `DIALOG.*`, `SPEECH.*`, `BITMAPS.RSC`, `CIRCUS.BMS`, `INVENT.BMS`, `MENU.BMS`, `CRAZY1.FNT`–`CRAZY4.FNT`, and `SUB1/`–`SUB8/` | — the music, the sounds and the voices are in the archives beside | 184 MB |

The MOTION lines of that were established by taking the file away and seeing
what happened, not by reading the loader; the PARSEC and Crazy Circus lines
are the files their programs open. Leave out a file from the middle column and
motionvm stops at start-up and says which one; leave out one from the third
and it prints `sound is off: …` and plays on in silence. There are four
exceptions. Checker 2000's `ENGINE.RSC`: the game opens without it, because
every text it draws names a font of its own, but the system palette the
engine's arrow pointer takes its two colors from is in it, and without that
both colors resolve to index 0 and the arrow is not seen. A PARSEC game's
`EXTROS.DAT`, which is read only once the game's main loop has ended: without
it the game plays as it does with it, and the program ends at once where it
would show what follows the loop. Das Telekommando kehrt zurück's files past
its first room: a room keeps a file of its own, and so do the title program's
screens and the newspaper page at the end, and a missing one ends the program
where it is asked for. And Crazy Circus's `INVENT.BMS`, `MENU.BMS`
and `SUB1/`–`SUB8/`, which are read when the inventory or the save menu first
opens and when the game launches a child program: without them the game
starts, and stops there.

```sh
mkdir vloomes-min
cp DATA.-1- LL.EXE MUSADL.DRV  vloomes-min/
```

Two of those columns are worth a sentence. **The engine binary is never run —
it is read:** the game's kernel table is lifted out of the image, and the
game's own bytecode means nothing without the table from its own build, which
is why each game needs the binary that shipped with it. **A second `DATA.-2-`
is not optional** where one ships, nor a third: it is where the artwork lives —
in Hilfe für Amajambere the second volume holds every sprite, palette and font
the game ever draws, and Falsches Spiel mit Eddie M. spreads its sprites over
two more volumes.
motionvm looks for `NNN.RSC` and `DATA.-n-` by pattern and merges what it
finds, so the count is the game's to decide. The PARSEC games' two programs
are read the same way and never run: each game's location table, its texts
and its handlers' tables come out of its unpacked `XP01.EXE`, its title
program's out of `XP00.EXE`, and the sound driver out of `PSMDRV.DAT`.
Crazy Circus's program is read the same way: its texts, its conversations
and its rooms' tables come out of `CRAZY.EXE`, and each child program's
tables out of its own executable under `SUB1/`–`SUB8/`.

What each of the other files in an installation is — the launchers, the sound
setup, the readmes, the loose copies of things the containers already hold — is
written down file by file on that game's **Other shipped files** page, linked
from its family's documentation index —
[MOTION's](docs/motion/README.md#documentation-map),
[PARSEC's](docs/parsec/README.md#documentation-map) or
[adgames's](docs/adgames/README.md#documentation-map).

### The game directory is only ever read

motionvm never writes into it, and cannot be made to: the one place a writable
path enters the engine *refuses* any directory inside the game data — after
resolving both sides, so a relative path or a `..` cannot walk around it. A
read-only copy, a mounted image or a directory on a CD-ROM all work.

## Controls

The game is played with the mouse; the keys are the original's, delivered into
the engine's key variable exactly as the DOS engine's BIOS reads did — a
character where the key has one and a scan code where it has none, which is
what lets Dunkle Schatten 2's mailbox be worked with the cursor keys the way
its manual describes.

| Input | What it does |
|---|---|
| Left click | Walk, use, or pick the thing under the pointer |
| Right click | Open the verb menu on it; in Crazy Circus, turn the pointer to the next verb |
| Escape | Dunkle Schatten 2's in-game menu — save, load, options, quit. In Checker 2000 it leaves a scene for the board. In the 16-bit games it skips the intro. In the PARSEC games it opens the game options — in Dunkle Schatten music, mouse, text and walk speed, save, load, quit — and in their title menus it quits, in Dunkle Schatten's as *Spiel sofort beenden*. In Crazy Circus it cuts the intro and some other sequences short |
| F1, F4, F5, S, D, T, Alt+Q | Crazy Circus's own keys: help, the inventory, the save menu, music and effects on and off, the voices on and off, the text speed, and quitting |
| Letters, digits, Return, Backspace | Checker 2000's registration board: the name and the postcode |
| Cursor keys | Move through Dunkle Schatten 2's in-game mailbox; Return or Space takes what is highlighted |
| Return, Space, Backspace, letters | Passed through to the game, which uses them on its own pages |
| Cursor keys, Home, End, Page Up/Down, Space, Return, keypad + and − | In the PARSEC games, title menus included, the pointer library's own keys: the eight directions move the pointer, Space and Return are its two buttons, keypad − and + its slowest and fastest speed. The game never sees them as keystrokes, as in the original |
| F12 | Freeze the picture **and** write it out as an indexed PNG, to `shot.png` in the data directory beside `saves/`; the path is printed |
| Alt+Enter | Borderless fullscreen, on and off (Option+Return on macOS) |
| Close the window | Quit |

Each game's own menu is reached the way that game reaches it. Dunkle Schatten 2
puts it on Escape, and so do the PARSEC games — Dunkle Schatten as well on a
click on its small monitor symbol. Crazy Circus puts saving and loading on
F5 and the inventory on F4. Die Enviro-Kids greifen ein, Jeff Jet, Hilfe für
Amajambere and Falsches Spiel mit Eddie M. put it on the icon at the right end
of the bar. Victor Loomes hides
a panel along the top edge of the screen and fades it in when the pointer
reaches the top: its right end saves above the middle and loads below, and its
left end opens the game's own menu.

Escape opens the menu rather than quitting, because that is what the original
does. There is deliberately no quit key beyond the window: the game has its own
quit, and adding a second one would put a way out of the game that the game does
not know about.

F12 does two things on one key, which is a debugging convenience rather than a
design: a still picture is the one you can compare against a reference
screenshot, so freezing and capturing belong together.

## Savegames, and where things are written

Savegames and screenshots go under the platform's own data directory — never
into the game's directory, and never into whatever directory the program was
started from:

| Platform | Directory |
|---|---|
| macOS | `~/Library/Application Support/motionvm` |
| Windows | `%APPDATA%\motionvm` |
| anything else | `$XDG_DATA_HOME/motionvm`, or `~/.local/share/motionvm` |

Underneath it, one directory per game: `saves/ds2/`, `saves/checker/`,
`saves/enviro/`, `saves/jeffjet/`, `saves/hfa/`, `saves/vloomes/`,
`saves/eddiem/`, `saves/ds1/`, `saves/capzins/`, `saves/bifi2/`,
`saves/telekom2/` and
`saves/crazy/`. Each game looks for its own at start-up;
the directory is created then if it is not there and its path is printed,
so a fresh install needs no setup and a savegame is an ordinary file to copy
or back up.

**The PARSEC games keep the original's files.** Each has one saved game and
no slots, and writes them as its own program does — `SAVEGAME.SAV` and the
settings in `SAVEGAME.CFG`, or `TK2.SAV` alone in Das Telekommando kehrt
zurück — with the program's layout, magic and check values. A saved game of
Dunkle Schatten moves between motionvm and the original in both directions;
Captain Zins's and Bi-Fi 2's files are written to their programs' layouts, and
have not yet been carried over to the original. A `TK2.SAV` the original wrote
loads here; one written here is not made for the original, because the file
holds memory addresses of the program that wrote it. The original writes it as
the program is left, motionvm as soon as the game is saved. **Crazy Circus
keeps the original's files too**: its ten
slots `CRAZY0.SAV` … `CRAZY9.SAV` and their names in `SAVED.FIL`, laid out
as its program writes them. A slot the original saved loads in motionvm;
the other direction has not yet been carried over to the original. What
follows here is the MOTION games' own format.

The MOTION games name their slots alike. Each file is written whole or not
at all — to a temporary name, flushed, then renamed — and the three files of a
slot are saved as one: the old ones stay aside until the last is written, and
the next run puts them back if a save stopped partway. A crash partway through
a save costs the new save and not the old slot. Each file carries a checksum,
so a file damaged afterwards is refused as damaged rather than half-read. A slot that has ended up in the wrong game's
directory is refused as that other game's, by name.

A savegame is a snapshot of the engine's own state, so it carries a version
number, and a release that changes what is in it raises that number. A slot of
any other version is refused by name — *`701.FRZ`: savegame version 0, this
build writes 1* — rather than half-read, and nothing deletes it. Until the
first stable release no converter ships: a release that raises the number says
so in its notes, and the slots from before it stay on disk and stop loading.
Within a version, saves carry across updates and between machines. What is in
the files is [documented](docs/motion/savegames.md).

The window shows the picture the way the game's own monitor did, and only ever
scaled by whole numbers — one per axis. Dunkle Schatten 2's 640×480 is
square-pixel 4:3 and opens at twice its size. The 320×200 of the 16-bit games,
of the PARSEC games and of Crazy Circus filled
a 4:3 screen with pixels 6/5 as tall as wide, so each of their pixels becomes a
block as close to that shape as whole numbers come — exact at 5×6 and its
multiples — and the window opens on the largest exact step the screen has room
for. Drag it bigger and the picture steps up to the next whole pair that fits,
with black around it. Alt+Enter takes the whole screen the same way, as a
borderless window rather than a change of display mode.

## If something does not work

| What happens | What it is |
|---|---|
| `… is not a game motionvm can open`, then what each game needs | The directory holds no game, or one that is not among the games it plays. Started without a path, motionvm says so in a message box and asks again |
| A named file is missing at start-up | The copy is incomplete — the table above says which files that game needs |
| `sound is off: …` | A sound file is missing, or no audio device could be opened. The game plays on in silence |
| `the game stopped: …`, in a message box | The engine reached something it does not implement or a savegame it cannot load; the message names it. Every such line also goes to stderr, and `MOTIONVM_LOG=1` appends it, with everything else the run reports, to `motionvm.log` beside `saves/` — which is where a report from a Windows build, whose release binary has no console, is found |
| No folder dialog appears on Linux | Neither `xdg-desktop-portal` nor `zenity` is there. Pass the game directory on the command line instead |
| Windows or macOS refuses to start it | The build is not code-signed — see [A ready-made build](#a-ready-made-build) |

**Where it has actually been played: macOS.** CI builds, lints and tests
motionvm on Linux and Windows too, but without the game data — so those two are
known to compile and known to pass the data-free tests, and are otherwise
untried. The game directory is read case-insensitively, which is the one
portability trap that mattered: a copied install is often lower-cased, and on a
case-sensitive filesystem an exact-case lookup would find nothing.

## Questions that come up

**Is this an emulator?** No. Nothing emulates a CPU or DOS here: motionvm is a
native program that reads the game's own data files — bytecode, sprites, music
— and runs them itself, the way the original engine did. DOSBox is not involved
and not needed.

**Where do I get the games?** From your own copy — an original CD-ROM or
installation. They were given away free of charge at the time, as commissioned
promotional games, and copies circulate on the internet — but free distribution
then is not a license now: the copyright stands with its holders, and this
repository neither hosts nor links to any game files. Without them, motionvm
starts, says exactly what is missing, and stops.

**Will it play another MOTION game?** Not today. The readers are the engine's
rather than a game's, so `motionvm-motion-tools` already reads games motionvm does not
play; playing one needs its bootstrap, its script variables and its location
scheme read first. Until they are, motionvm refuses the directory by name at
start-up rather than opening it under the name of a game it already knows.

**How faithful is it?** Deliberately close, and honestly measured: single
frames of Dunkle Schatten 2 and Die Enviro-Kids greifen ein, two boards and
two information pages of Checker 2000 and the whole eight-picture intro of
Victor Loomes match recordings of the original pixel for pixel, and four of
the games' music has been held against register captures of the original's
sound hardware. Dunkle Schatten's location logic is held routine by routine
against the original's own, traced on the same inputs; its maze matches a
recording frame for frame, and its title song a register capture write for
write. Captain Zins's location logic is held the same way; its title program's
animation and intro match a recording pixel for pixel, and so do 909 frames of
its closing parade. Bi-Fi 2's title program, its options and their
confirmations match a recording pixel for pixel. Das Telekommando kehrt
zurück's logic is held routine by routine as well, and its title program, its
66 dialogues, its options, its saved game and its two ends against what the
original's programs draw and write when they are run on the same input. Crazy
Circus is held against
the original along a chain of its own saves through all five chapters to the
credits: each stretch starts from the save the original wrote at the end of
the one before and plays the same input. The saves motionvm writes on the way
match the original's byte for byte, but for a few bytes of countdowns and
poses in some stretches; most pictures at the checkpoints match pixel for
pixel, some only a tick or more apart, where the original under the emulator
draws late, and some not yet. Its intro's music matches a register capture
write for write. Those recordings cannot ship, so what the test suite keeps
instead is a digest of every scene it composes and every tune it plays — a
change that moves a pixel or a register write is a failing test on any machine
that has the game.
[`docs/motion/verification.md`](docs/motion/verification.md),
[`docs/parsec/verification.md`](docs/parsec/verification.md) and
[`docs/adgames/verification.md`](docs/adgames/verification.md) say what that
covers and what it does not;
[`docs/motion/departures.md`](docs/motion/departures.md),
[`docs/parsec/departures.md`](docs/parsec/departures.md) and
[`docs/adgames/departures.md`](docs/adgames/departures.md) list every place
motionvm knowingly does something else.

One of those a player may notice: every MOTION game plays its Ad Lib
rendition of its music, whatever its sound setup said. The 16-bit games
shipped a `SOUND.EXE` that could pick a sampled renderer instead, and they
are not played through it — so a player who remembers the Sound Blaster mix
of a 16-bit tune hears the FM one. The 32-bit engine's digital layer is
another matter: it plays Checker 2000's speech and effects over the music as
the original's mixer does, read out of it; Dunkle Schatten 2 ships no WAV
file, so its scripts' speech path is never reached. The PARSEC games play
music and sound effects: their songs on the OPL with their digital voices,
and their effects, through each game's own `MUSADL.DRV` and `DMABLAST.DRV`.
Crazy Circus plays its music through the Sound Blaster FM driver its setup
names, and its sounds and spoken lines beside it, mixed in software at
22 050 Hz where the original's card mixed them
([departures](docs/adgames/departures.md#sound)).

## How it works

A game made with MOTION is *data*: compiled Forth script modules plus sprites,
palettes, fonts, texts and music inside resource containers. motionvm reads
that data and runs it — the same bytecode, through the same frame cycle, onto
the same picture, with the same music, and with no emulator underneath.

A PARSEC game is a *program*: compiled C, with its rooms, walk graphs,
animations, dialogue and songs in resource files beside it. Its location
handlers, its puzzles and its verbs are code in the game's own executable,
so motionvm carries that code re-expressed handler by handler, each with
the addresses it was read from, over a library rebuilt from the same
executable — and reads the tables and texts out of the program image itself
rather than copying them. The games built on the same library share it.

Crazy Circus is a program too, and a larger one: a 32-bit Watcom C program
whose rooms are each a function of its own, and which runs on the
PC's timer, its VGA's beam and its sound driver's interrupt as much as on
its code. motionvm carries the handlers the same way, and under them the
hardware clock the program waits on, so that what the game does on a tick
is what the original did on that tick.

It is one Rust workspace, deliberately small at the edges: six dependencies to
run at all — a window, a presenter, an audio device, a folder dialog, an OPL3
core and the local time zone — and no graphics API anywhere. The readers, the
virtual machines, the renderers, the audio and the runtimes are split across
twenty-three crates — two layers, two shared components and a test rig over
all of them — a neutral one holding the window and the contract it drives any
game through, and the three engine families behind that contract, MOTION,
PARSEC and adgames — which [`ARCHITECTURE.md`](ARCHITECTURE.md) lays out,
along with how each family, MOTION's two engine generations, the five builds
of the older one, the two of the newer and the games on top of them are kept
apart. The two MOTION generations share the Forth dialect, the compiler's
output conventions and most of the kernel's vocabulary; they do not share the
machine — cell width, kernel ordinals, address model, container, asset
encodings and music format all differ. What MOTION and PARSEC share is the
PSM 2 music system and the OPL3 it ends at, each rebuilt once; adgames's own
FM driver ends at the same OPL3.

MOTION itself was two halves: the runtime that plays a game, and the authoring
side that makes one — an IDE, a Forth compiler and a debugger, in the same
binary. **Only the runtime is reimplemented here.** Reading a compiled module
is in scope, and the disassembler in `motionvm-motion-tools` does it; writing one is
not.

## Further reading

| Where | What is in it |
|---|---|
| [`docs/README.md`](docs/README.md) | The map of the technical documentation — one tree per engine family; MOTION's covers every file format, both virtual machines, the engine's subsystems, and a page per game and per script module; PARSEC's covers Dunkle Schatten's programs, its formats and the engine's subsystems, and Captain Zins and Bi-Fi 2 on the same library; adgames's covers Crazy Circus's program, its child programs, its formats and its rooms |
| [`docs/games.md`](docs/games.md) | Every title known to be built on one of the three families, with where each stands in motionvm and how far it plays |
| [`docs/motion/tools.md`](docs/motion/tools.md) | `motionvm-motion-tools`, which reads a game's containers and writes out what it finds as ordinary files |
| [`docs/parsec/tools.md`](docs/parsec/tools.md) | `motionvm-parsec-tools`, the same for the PARSEC games' `RESOURCE/` files |
| [`docs/motion/verification.md`](docs/motion/verification.md) | What is checked against the original engine's own output, and what is only checked against the games' files |
| [`docs/motion/verification-method.md`](docs/motion/verification-method.md) | How such a check is made: the emulator's settings, and the two commands that compare a frame and a register stream against a capture |
| [`docs/motion/departures.md`](docs/motion/departures.md) | Every place motionvm knowingly does something else, and why |
| [`docs/parsec/verification.md`](docs/parsec/verification.md), [`docs/parsec/departures.md`](docs/parsec/departures.md) | The same two records for the PARSEC games |
| [`docs/adgames/tools.md`](docs/adgames/tools.md) | `motionvm-adgames-tools`, which replays recorded input through Crazy Circus without a window and writes down what the game did |
| [`docs/adgames/verification.md`](docs/adgames/verification.md), [`docs/adgames/departures.md`](docs/adgames/departures.md) | The same two records for Crazy Circus |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | How the code is laid out: the two layers, the four levels of variance, and the seams between them |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | How to work in it: the conventions, the quality gate, adding a game, an engine build, or an engine family |
| [`docs/writing-a-family.md`](docs/writing-a-family.md) | The contract read from the engine's side: what the window asks of a game, in the order it asks, and what each answer has to hold |

## How motionvm is made

motionvm is developed with the support of AI assistants. They help with
reading the original programs, with writing and reviewing code, tests and
documentation, and with running builds and comparisons. The work is guided
and supervised by people: they set the direction, make the decisions,
decide which changes are accepted, and are responsible for the result.
Every change goes through the same automated checks — the tests against
the games' files and against recordings of the original, the lints, the
formatting.

## Licensing

**MIT** — see [LICENSE](LICENSE).

One dependency has a license of its own: **`nuked-opl3` is
`LGPL-2.1-or-later`**, as every derivative of Nuked-OPL3 is. Linked statically
into a binary, that means anyone handed the binary must be able to relink it —
the object files or the sources have to be on offer. Distributed as source, as
this is, that condition is already met; ship a pre-built binary and it becomes
yours to meet. Every release therefore carries the source archive of its tag
alongside the three archives, which is that means. [NOTICE](NOTICE) says so in full,
and [`docs/motion/motion32/engine/audio.md`](docs/motion/motion32/engine/audio.md) says why
that core was chosen anyway.

**The games' own files are not covered by any of this.** They are not part of
the project and are not redistributable; motionvm reads an installation you
already have.

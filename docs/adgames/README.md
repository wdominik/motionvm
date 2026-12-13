[← Documentation index](../README.md)

# adgames — Technical Documentation

Reverse-engineering documentation for the programs ad games GmbH, Düsseldorf,
wrote for [*Crazy Circus*](games/crazy/README.md) (1995), an adventure
commissioned by the Deutscher Sparkassenverlag for the Sparkassen:
`CRAZY.EXE`, the game, and the five child programs it launches for its
minigames. The game's own lines say so — *copyright 1995 by ad games*, *im
auftrag des deutschen sparkassenverlages* — and its page carries who made it
and how each entry is evidenced.

The game is installed into `CRAZY-CD`, and its key is `crazy`: what is
kept for the game is filed under it — `MOTIONVM_GAMEDATA_CRAZY`,
`saves/crazy/`, `docs/adgames/games/crazy/` — while prose calls the game by
its title. Two other ad games titles share its toolchain and file
formats; they are on [their own page](siblings.md) and are not played.

## The engine

There is no engine apart from the game. Crazy Circus is **compiled C**,
Watcom C/C++ 32-bit under the DOS/4G extender: each room is a handler and a
frame routine in `CRAZY.EXE`, called through one dispatch, over a set of
routines that walk the figures, speak the lines, draw the picture and play
the sound. What comes out of files is the material: pictures, fonts,
songs, sounds and spoken lines, in three archives and a picture container.
The rooms' tables — hotspots, sprite types, objects, walks — and the texts
are data in the program itself. So the program is read as a program, and
what it does is what its code says.

| | Crazy Circus |
|---|---|
| Programs | `CRAZY.EXE`, 32-bit MZ and LE under DOS/4G, Watcom C/C++32; five child programs in `SUB1/`–`SUB8/` of the same kind, `MPLAY.EXE` among them running four construction games from token files |
| Containers | `FILES`, `DIALOG` and `SPEECH`: each a payload `.RSC` with a name index `.NDX` and a hash table `.TOC`; `BITMAPS.RSC` with `.BMS` offset tables |
| Rooms | 48 rows of the location table, 0–47, each a handler and a frame routine in `CRAZY.EXE` |
| Video | 320×200×256, composed in a back buffer of columns and flipped on the VGA's retrace |
| Sound | The Miles drivers of the Audio Interface Library (AIL): XMI songs on the OPL through the Sound Blaster FM driver with its timbre bank, VOC sounds and spoken lines through the digital driver; `SOUND.INI` names both |
| Time | The library's 120 Hz timer on the PIT, the game's own tick counter, and the VGA's retrace |

## Addresses

- **Preferred LE addresses.** An address such as `0x3FA28` is a preferred
  load address of `CRAZY.EXE`'s Linear Executable image, not an address
  DOS/4G gives it at run time. Object 1, the code, is preferred at
  `0x10000` and its initialized bytes start at file offset `0x24000`;
  object 2, the data, at `0x50000` and file offset `0x5E000`.
- **`D[x]`** is an operand as the code carries it before relocation: a
  displacement into object 2, whose preferred address is `x + 0x50000`.
  The save operand `D[69978]` at `0x138AD` is `0xB9978`; its fixup at
  `0x138AE` is what names object 2 — the size of a number alone does not.
  A raw jump target in object 1 adds `0x10000`. A bracketed address such
  as `[0x6971C]` is the same operand as `D[6971C]`, written the way the
  instruction reads it; where the preferred address matters, it follows
  in parentheses (`0xB971C`).
- **Code offsets** are offsets into object 1 as the program's own tables
  address it: the table at code offset `0x1038` is preferred at `0x11038`.
- **`F[x]` and `I[x]`** are the byte `x` of the flag table at `D[68ED0]`
  and of the inventory at `D[697EC]`.
- **The child programs** are images of their own, with code preferred at
  `0x10000` and data at `0x20000`; an address in one is marked as that
  program's.
- **File offsets** are labeled as such.
- **The program** these addresses are read from is the shipped
  `CRAZY.EXE`, 729 397 bytes, SHA-256
  `9341f4748ed467a95500ffb95f5beea1d6890fd11699e72d97a75e0c6b66b31d`.

## Global conventions

- All multi-byte values are **little-endian**.
- Text is encoded in **code page 437**; umlauts and `ß` are shown as
  Unicode. An archive's lookup can keep a name's raw bytes.
- A **location** is a row of the location table, 0–47, and its number is
  the index at `[0x6971C]`; *room* means the same.
- A **tick** is one count of the game's own counter at `[0x69964]`, which
  the timer interrupt advances.
- A count ("all 35 songs", "the 48 rows") is a count over the shipped
  files.

## Documentation map

### Formats

| Page | Covers |
|---|---|
| [Executables](formats/executables.md) | `CRAZY.EXE` and the child programs: the LE objects, the names and format strings they carry, the DOS utilities beside them |
| [Archives](formats/archives.md) | `NDX`, `TOC` and `RSC`: the 24-byte name records, the hash buckets, the size-prefixed payloads |
| [Graphics](formats/graphics.md) | `BITMAPS.RSC` and the `.BMS` tables, the picture header and its column order, palettes |
| [Fonts](formats/fonts.md) | `CRAZY1.FNT`–`CRAZY4.FNT`: the header and the glyph columns |
| [Audio](formats/audio.md) | `SOUND.INI`, the XMI songs, the timbre bank, VOC sounds and lines, the drivers in `FILES.RSC` |
| [Configuration and saves](formats/configuration-and-saves.md) | `SOUND.INI`, `CRAZY.INI`, the keys `READ.ME` names, the save files on disk |
| [Save files](formats/saves.md) | The 189 699-byte slot, block by block, the 110-byte `SAVED.FIL`, the state a save shares with the running game |

### The engine

| Page | Covers |
|---|---|
| [Overview](engine/overview.md) | The programs, the subsystems, how a room comes up and how a click travels |
| [The program's architecture](engine/architecture.md) | The dispatch at `0x3FA28`, the shared variables, from a polygon to a handler, the cursors |
| [Game logic and resource names](engine/logic.md) | Where the logic lives, how rooms name their resources, the cursor names |
| [Hardware, input and game time](engine/hardware-time.md) | The main loop, the timer interrupt, the mouse and the keyboard, the deadlines rooms set |
| [The interrupt clock](engine/timers.md) | The library's timer on the PIT: its period, its divisor, its callbacks |
| [Fades and main loop order](engine/fades.md) | Palette fades and what runs between their steps |
| [Drawing the scene and testing clicks](engine/pixel-overlay.md) | The back buffer, the sprite order, the hotspot polygons |
| [Walking](engine/walking.md) | Walk records, facing sprites and the walk timer |
| [Text and speech](engine/text-and-speech.md) | The line routine, the subtitle channels, the voices and the text speed |
| [Dialogue](engine/dialogue.md) | The conversation tables and the listening poses |
| [Shared scene routines](engine/helper-scenes.md) | Narration, examine lines and the routines rooms share |
| [Default responses](engine/default-responses.md) | The ten lines of a talk or a use that nothing answers |
| [Inventory](engine/inventory.md) | The panel, the item cursors, the item list |
| [Item use](engine/item-use.md) | `0x13E78`: an item on a hotspot, and the dialogues it sets up |
| [Music](engine/music.md) | The XMI player and the FM driver: the song per room, the intro's songs |
| [F1 help and informational pages](engine/modal-pages.md) | The pages that take over the screen until they are closed |
| [The manual check](engine/manual-check.md) | The question from the manual after the intro, and `WAHNSINN` |
| [The save menu](engine/save-menu.md) | F5: the slots, the labels, the editor |
| [Saving and loading](engine/saving.md) | What a save copies out of the running game and back |
| [Quitting](engine/quitting.md) | Alt+Q and the menu's quit: the dialogue and the credits |

### Crazy Circus

| Page | Covers |
|---|---|
| [The game](games/crazy/README.md) | What it is, who made it, the CD release |
| [Story and controls](games/crazy/story.md) | The chapters, the travel, the minigames, the end |
| [Files](games/crazy/files.md) | Every file of the `CRAZY-CD` folder |
| [Flags](games/crazy/flags.md) | The flag table: what each byte records and who writes it |
| [Source names](games/crazy/source-artifacts.md) | The names the compiler left in the shipped files |
| [The intro](games/crazy/intro.md) | Boot and the intro's cases, its songs and its lines |
| [The opening](games/crazy/opening.md) | Opening an account at the Sparkasse |
| [Chapter cards](games/crazy/chapter-card.md) | The animated card between chapters |
| [The moving circus](games/crazy/chapter-interlude.md) | The interlude that takes the circus to the next town |
| [The ending](games/crazy/ending.md) | The loops that close the story |
| [The evidence board](games/crazy/evidence-board.md) | Location 47 and the first case |
| [The final evidence board](games/crazy/final-evidence-board.md) | The last visit to room 47 |
| [The ATM](games/crazy/atm.md) | Location 45: the card, the PIN, the money |
| [Foreign currency](games/crazy/foreign-currency.md) | The byte the ATM and a room's entry share |

### The locations

| Page | Covers |
|---|---|
| [The location table](games/crazy/locations/README.md) | The 48 rows: palette, handler, frame routine, music, and a page per room |
| [Location graph](games/crazy/locations/graph.md) | Which room leads to which, and where the minigames are launched |
| [Spoken lines by location](games/crazy/locations/lines.md) | The calls to the line routine, room by room |

### The child programs

| Page | Covers |
|---|---|
| [The minigames](games/crazy/children/README.md) | `SUB1`–`SUB8`: what each folder holds and runs |
| [Launching and returning](games/crazy/children/launcher.md) | `0x1AF4C`: the nine launches, their arguments, the results the rooms accept |
| [The ladder](games/crazy/children/ladder.md) | `VLADDER.EXE` |
| [The sliding puzzle](games/crazy/children/puzzle.md) | `PUZZLE.EXE` |
| [The puzzle's first board](games/crazy/children/puzzle-storage.md) | `OLD.PUZ`: the shipped board and the one the puzzle saves |
| [The memory game](games/crazy/children/memory.md) | `MEMORY.EXE` |
| [Mastermind](games/crazy/children/mastermind.md) | `MMIND.EXE` at the lockers |
| [The construction games](games/crazy/children/mplay.md) | `MPLAY.EXE` and its token programs: popcorn, Strudel, generator, mini |

### Reference

| Page | Covers |
|---|---|
| [Related games](siblings.md) | The other ad games titles that share its toolchain and file formats |
| [Open questions](open-questions.md) | What is not yet known about the original |
| [Departures](departures.md) | Every place motionvm knowingly does something else, and why |
| [Verification](verification.md) | What is held against the original's own output, and what only against the game's files |
| [motionvm-adgames-tools](tools.md) | The replay: recorded input through the game without a window |

## The shipped files

| File(s) | Format |
|---|---|
| `CRAZY.EXE` | [The game](formats/executables.md) |
| `FILES.NDX`, `FILES.TOC`, `FILES.RSC` | [Archives](formats/archives.md) — songs, sounds, palettes, the drivers |
| `DIALOG.*`, `SPEECH.*` | [Archives](formats/archives.md) — the spoken lines |
| `BITMAPS.RSC`, `CIRCUS.BMS`, `INVENT.BMS`, `MENU.BMS` | [Graphics](formats/graphics.md) |
| `CRAZY1.FNT`–`CRAZY4.FNT` | [Fonts](formats/fonts.md) |
| `SOUND.INI`, `CRAZY.INI` | [Configuration](formats/configuration-and-saves.md) |
| `SUB1/`–`SUB8/` | [The child programs](games/crazy/children/README.md) and their own pictures and tables |
| `DOS4G.EXE`, `STUB.EXE`, `SETUP.EXE`, `READ.ME`, `INVENT.BTN`, `MENU.BTN` | [Files](games/crazy/files.md) |

## See also

- [Verification](verification.md) — what all of this is held against
- [Departures](departures.md) — where motionvm does something else on purpose
- [Writing an engine family](../writing-a-family.md) — the contract this family's front door keeps

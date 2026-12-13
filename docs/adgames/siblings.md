[← Documentation index](README.md)

# Related games and their engines

*Crazy Circus (1995) — `CRAZY.EXE` and the related titles below, measured over their shipped files ([conventions](README.md#addresses)).*

Two other ad games titles share the [Crazy Circus](games/crazy/README.md)
combination of Watcom C/C++32, DOS/4G, archive lookup, bitmap tables and
Miles drivers. Every one of their NDX records follows the same hash and
bucket rules. Their game logic differs. None of the executables examined
names a commercial adventure engine such as SCI, SCUMM or Visionaire.

| Group | Games | Shared features |
|---|---|---|
| A | *Crazy Circus*, *Das Haus der Rätsel*, *VW Sharan: Pack 'n Puzzle* | Watcom, DOS/4G, LE, NDX/TOC/RSC and BMS |
| B | *Kalli & Co.*, *Surfen mit der jungen Fa*, *Die Welt* | Borland arcade programs, PIC/PAL/SPR/INF resources |
| C | *Vision*, *Vision²* | `ROCKDATA.PC` and the same `FXDRIVER.EXE` |

## Watcom and DOS/4G

[Crazy Circus](engine/overview.md) and each of its minigames contain an
LE image after an MZ stub. All three group A games use the same
251 956-byte Rational DOS/4G extender. Their main executables carry the
Watcom C/C++32 runtime string.

The [archive](formats/archives.md) lookup hashes each name with
`(h<<1)+byte` and uses `hash%257` for the bucket. A `FILES.NDX` record
is 24 bytes. `FILES.TOC` holds 257 `uint32` entries in 1 028 bytes,
with `0xFFFFFFFF` for an empty slot. Each `FILES.RSC` payload starts
with a `uint32` length followed by that many bytes.

A [BMS table](formats/graphics.md) holds `uint32` offsets into
`BITMAPS.RSC`. Each image starts with `uint16 w,h` and has `w*h`
pixels. In offset order, `offset[i+1] == offset[i]+4+w*h`. Standalone
`.BTN` files have the same dimensions and pixels and occupy `4+w*h`
bytes. Crazy Circus stores the pixels in column-major order.

The 15 [Miles driver](formats/audio.md) names from `a32adlib.dll` to
`a32tandy.dll` occur in `CRAZY.EXE` and `FILES.NDX`. The `[Midi]` and
`[Digi]` sections of `SOUND.INI` give driver, port, IRQ and DMA settings.

| File or property | Crazy Circus | Das Haus der Rätsel | VW Sharan |
|---|---|---|---|
| `DOS4G.EXE` MD5 `b9da49e43c14a57ef4ef64b581be8a6c` | yes | yes | yes |
| Main executable, MZ + LE | `CRAZY.EXE` (729 397 bytes, `e_lfanew` 9800) | `HAUS.EXE` (204 207 bytes, `e_lfanew` 9800) | `SHARAN.EXE` (167 314 bytes, `e_lfanew` 10424) |
| Watcom C/C++32 string | 1988–1994 | 1988–1995 | 1988–1993 |
| `STUB.EXE` | 10 215 bytes, MD5 `872ea756…` | 7 761 bytes, different MD5 | not shipped as a loose file |
| `FILES.NDX` + `FILES.TOC` + `FILES.RSC` | 165 records / 1 028 bytes / length prefixes | 54 records / 1 028 bytes / length prefixes | 16 records / 1 028 bytes / length prefixes |
| NDX hash and bucket matches | 165/165 | 54/54 | 16/16 |
| TOC slots used (`!= 0xFFFFFFFF`) | 95 of 257 | 45 of 257 | 16 of 257 |
| `BITMAPS.BMS` + `BITMAPS.RSC` | yes (also `CIRCUS.BMS`) | yes, 273 images | yes, 470 images |
| BMS offset increment `4+w*h` | yes (`CIRCUS.BMS`) | 273/273, 0 mismatches | 470/470, 0 mismatches |
| Same 15 `a32*.dll` names in EXE | yes | yes, identical list | yes, identical list in EXE (NDX stores 4 of them) |
| `SOUND.INI` driver sections | `[Midi]` `[Digi]` `[Noise]` | `[midi]` `[digi]` | `[digi]` only in this copy |
| `locNN.pal` | 48 in `FILES.NDX` | none | none |
| Standalone `.BTN` = `uint16 w,h` + pixels, file size `4+w*h` | `MENU.BTN`, `INVENT.BTN` | several `RESOURCE\*.BTN` including 320×200 | `CURSOR.BTN`, `CURSOR2.BTN` |
| `.FNT` | `CRAZY1.FNT`…`CRAZY4.FNT` | `RESOURCE\6X8.FNT` | `RESOURCE\SHARAN.FNT` |
| Palettes 768 bytes, components 0–63 | yes | `VGA.PAL` 768 bytes, max 63 | `VGA.PAL` 768 bytes, max 63 |

`HAUS.EXE` names `bitmaps.bms`, `bitmaps.rsc`, `files.ndx`, `sound.ini`,
`STUB.EXE` and `RATIONAL DOS/4G`. `SHARAN.EXE` names `bitmaps.bms`,
`bitmaps.rsc`, `files.ndx`, `files.toc`, `files.rsc` and `sound.ini`.
It also contains “ad games”, “BBDO INTERACTIVE”, “Kaistrasse 3”,
“40221 Düsseldorf” and “Volkswagen AG”.

### Game-specific files and logic

The common file formats establish shared resource handling. The games
have distinct rooms and scripts.

- Crazy Circus has 48 location handlers, `locNN.pal` palettes, 2 877
  images in `CIRCUS.BMS`, voice archives `DIALOG.NDX` and `SPEECH.NDX`,
  two protagonists, the Alibi board and minigame executables in `SUB*`.
  Its project path is `D:\PROJEKTE\ZIRKUS\`.
- *Das Haus der Rätsel* is the other adventure-like game in this group.
  Its third-person puzzle house has 273 BMS images, `RESOURCE\*.ANX`
  animations, `LBS1.LEV`, saves `lbs0.sav` through `lbs9.sav` and the
  LBS logo `LBS.BTN`. The strings name Jonas, Elsa and the game.
  `HAUS.EXE` lacks the Circus project path. It has its own location
  logic, lines and flags and no Circus Alibi logic.
- *VW Sharan: Pack 'n Puzzle* uses `.FLZ` files and 470 small sprites,
  many 31×47 or 47×47, for a packing puzzle instead of 320×200 rooms.
  The text names Luzi and the VW Sharan. `INSTALL.EXE` gives the install
  path `C:\ADGAMES\SHARAN\`.

Neither of the latter two games has `loc*.pal` or the DIALOG and SPEECH
archives. The `.ANX` container occurs in *Haus* and is absent from Crazy
Circus. Its first eight bytes suggest two `uint16` fields followed by
one `uint32`. That layout is a hypothesis.

## Borland arcade games

`KALLI.EXE` (283 916 bytes), `SURFEN.EXE` (349 124 bytes) and
`WELT.EXE` (301 806 bytes) are MZ executables without an LE image.
They have no Watcom or DOS/4G strings and no NDX, RSC or BMS files.
`KALLI.EXE` and `WELT.EXE` both contain the Borland C++ copyright
string for Borland Intl., 1991.

Their data comprise `DATA\*.PIC`, `*.PAL`, `*.SPR` and `*.INF`, with
level files `LEVEL01`, `LEVEL` and `DIE_WELT.LEV` respectively.
*Surfen* and *Die Welt* both use `BLOCKS.PIC` and `BLOCKS.PAL`.
*Kalli*'s `SPIEL01.PAL` and *Surfen*'s `BLOCKS.PAL` each occupy 768
bytes, with components in 0–255. The Watcom games use 0–63. The two
*Die Welt* palettes in this copy occupy 624 and 144 bytes.

## Vision and Vision²

The earlier LBS/ad games adventure *Vision* and its sequel share a
different set of DOS programs and data files. Neither file set contains
NDX, TOC, RSC, BMS, Miles `a32*.dll` drivers or `DOS4G.EXE`.

| Trait | Vision | Vision² |
|---|---|---|
| Main data file | `ROCKDATA.PC` 11 287 717 bytes | `ROCKDATA.PC` 14 740 265 bytes |
| `FXDRIVER.EXE` | 27 280 bytes, MD5 `a63c9a8c7d92a19fa1e2dc0d1dac2b1c` | Identical file |
| Other executables | `ROCK.EXE`, `BERUFE.EXE`, `INTRO.EXE`, `GAMES\ROCK*.EXE` | `GAME.EXE`, `BERUFE.EXE`, `GAMES.EXE`, `V2INTRO.EXE` |
| Music and portraits | `SONGS\*.CMF` | No CMF in this copy. `.CM` portraits under `CHARS\`. |
| Levels | `DATA\LEVELS.DAT` | `DATA\LEVELS.DAT` |
| Main program | `ROCK.EXE` lacks Watcom and DOS/4G strings | `GAME.EXE` lacks Watcom and DOS/4G strings |
| `BERUFE.EXE` | German “nicht von der Kommandozeile” | Same message and a Borland string |

## Credits in the executables

The [Crazy Circus credits](games/crazy/README.md) identify “ad games
gmbh”, “kaistraße 3”, “40221 düsseldorf” and “copyright 1995 by ad games”.
The commission credit reads “im auftrag des deutschen sparkassenverlages”.
`SETUP.EXE` mentions three more ad games highlights on the CD-ROM.
The additional `DEKODER` and `DEMO` contents lie outside the CD's
`CRAZY-CD` folder.

`CRAZY.EXE` credits Philip Vorhauer and Axel Rathgeber for the story,
Vorhauer for text, Rathgeber for art direction and animation, and Robert
Köster for production. The programmers are Oliver Brodhage, Cristian
Golumbovici, Dan Golumbovici, Armin Boecker, Jochen Hofmeier and Dieter
Ahrweiler. Peter Jerz has a background credit.

| Name in the credits | Other executables with the same name |
|---|---|
| Robert Köster | `KALLI.EXE` |
| Philip Vorhauer | `KALLI.EXE`, `SURFEN.EXE` and `WELT.EXE` |
| Axel Rathgeber, Jochen Hofmeier | `KALLI.EXE` and `SURFEN.EXE` |

Anke Frey appears as “Anke Frey's-chen” in *Kalli* and in the thanks
in *Surfen* and *Die Welt*. All three credit Mario Knezović, with the
spelling “Mario Knezovic” in *Kalli* and the writing credit “Geschrieben
von Mario Knezovic” in *Surfen* and *Die Welt*.

- *Kalli* also credits Simon Hardy-Francis, Oliver König, Claudia Scholz
  and Fred Moppel and gives the ad games Düsseldorf copyright for 1994.
- *Surfen* credits programming, graphics, level design, concept,
  testing, special thanks, and concept and idea. Other names include
  Bleick Bleicken, Peter Vollberg, Andreas Günther, Axel Schadewald and
  Henkel Cosmetic. The production credit names ad games, 1995, and the
  build string is `Gone Surfin' V1.30  vom 11.05.1995`.
- The `CREDITS` in *Die Welt* also name Oliver Lindau and Bleick
  Bleicken. The production credit identifies ad games as the games
  label of BBDO INTERACTIVE. The build string is
  `Die Welt V1.00  vom 12.03.1996`.

## Open questions

What is not yet known about the related games' files is recorded in the
[open questions](open-questions.md#related-games).

## See also

- [Engine overview](engine/overview.md) — compiler, extender and shared routines
- [Resource archives](formats/archives.md) — NDX, TOC and RSC lookup
- [Graphics](formats/graphics.md) — BMS tables and bitmap pixels
- [Audio](formats/audio.md) — driver names and file formats
- [Crazy Circus](games/crazy/README.md) — credits and CD contents

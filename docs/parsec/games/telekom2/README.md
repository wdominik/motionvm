[← PARSEC documentation](../../README.md)

# Das Telekommando kehrt zurück

*Das Telekommando kehrt zurück (1993), the oldest adventure on PARSEC: its programs, its files, its title program, how a room's handler, the routines the rooms share and the program around them run, its saved game and its two ends, and what of it is held to the original.*

## Where it stands

The game is played, from its title program through its rooms, dialogues,
options and saved game to its end, with its music and its effects. What is
held to the original, and how, is [below](#what-is-held-to-the-original);
where motionvm does something else is in
[departures](../../departures.md#das-telekommando-kehrt-zurück). No run from
the first room to the end has been made yet.

The player is a service technician of Telekom, a woman or a man, called to the
head office of *Umwelt 2000*, whose lines to the outside world went dead
overnight. The title program says *Im Auftrag von Telekom*, shows the pictures
of *The Art Department* and *freelance development*, and names the people:
Markus Scheer and Frank Ziemlinski (project), Oliver Stiller (concept), Ingo
Mesche (graphics), Norbert Schmidt and Jochen Heß (programming), and Ekkehard
Heß, whose name stands under two headings in a row, music and sound effects
and additional programming; Hakan Akbiyik and
Rudolf Stember made a version for the Commodore Amiga.

The game is installed here into `TELEKOM2`, and `telekom2` is its key:
`MOTIONVM_GAMEDATA_TELEKOM2`, `saves/telekom2/`,
`docs/parsec/games/telekom2/`.

## The programs

`TK2.BAT` runs `psmcfg3.exe`, the sound setup, when there is no
`PSMCFG3.DAT` or when it is started as `TK2 S`; then `xp00.exe`, the title
program, and `xp01.exe`, the game, only when the title program left
errorlevel 0. `README.DOC` asks for an 80286, MS-DOS 3.00, VGA or MCGA
and 520 KB of memory, and names AdLib and Sound Blaster cards.

| Program | Packed | Unpacked | `DGROUP` |
|---|---:|---:|---|
| `XP00.EXE` | 31 943 | 59 984 | `0D3Dh` |
| `XP01.EXE` | 67 959 | 128 752 | `1BB0h` |

Both are packed the way the 1994 programs are ([the program
files](../../formats/executables.md)). Addresses on this page are offsets into
`XP01.EXE`'s unpacked image, linear (`seg · 16 + off`).

The game is of the **first generation** of the library: its `XP01.EXE` is
compiled from other sources than the 1994 titles', and it is no build of
the `parsec1994` generation. What the two share at the level of files is
below; as code, nothing of the one is taken to hold for the other.

## The title program

`XP00.EXE` is linked against the library `XP01.EXE` is linked against; its
addresses are offsets into its own unpacked image. Its main routine
(`0x00540`–`0x0062D`) looks whether there is a `TK2.SAV`, shows the makers'
picture, and goes on by the menu:

| Screen | Routine | File | What it does |
|---|---|---|---|
| The makers' picture | `031Eh:0AE5h` | `TKANIM.DAT` | An animation with a sound of its own, once |
| The menu | `031Eh:069Eh` | `TMENUE.DAT` | The picture for thirty seconds or until the player does something, then five lines: the makers, the story, a new game, the old game — out of use where none is saved — and the end. Escape ends it too |
| The makers' names | `031Eh:0C73h` | `CREDIT.DAT`, `ADANIM.DAT`, `FDANIM.DAT` | Names rolling over two pictures that come and go; it cannot be left |
| The story | `031Eh:000Dh` | `TSTORY.DAT`, `CREDIT.DAT` | Seven pictures with a text under each; it cannot be left |
| The figure | `031Eh:1291h` | `CHOOSE.DAT` | Which of two figures the player is, and the name; leads back to the menu when it is left |

A new game writes a saved game of `16h` bytes over the one that is there,
without asking (`0x05B8`–`0x060A`): the player's name and the figure's
number. The program then leaves errorlevel 0, and `XP01.EXE` begins from
that file as it would from a saved one ([the saved game](#the-saved-game)).

## The room files

Each room is a file of its own, `RESOURCE/ROOMnn.DAT`. The room loader
`0251h:000Eh` (`0x251E`) takes the name `RESOURCE\ROOM%%.DAT` (`DS:1261h`)
and writes the room number over the two `%` as two decimal digits
(`0x2562`–`0x259A`). **29 files ship**, rooms 00 to 16 and 19 to 30.

A room file is one [RIB](../../formats/containers.md) of two to five
resources:

| Index | What it is | Kept at |
|---:|---|---|
| 0 | The [`RDV1.00` room](../../formats/rooms.md#the-rdv100-room) | `[33FDh]` its header |
| 1 | The [hotspot table](../../formats/hotspots.md) | `[3405h]` |
| 2 | The walk graphs | `[3411h]` |
| 3, 4 | An `SM8` sample each | `[2F78h]`, `[2F7Ch]` |

The loader has the resources counted by `00B2h:18FCh` (`0x241C`), which
nulls the pointer of each resource that opens with the `NULLPTR` literal
(`0x243E`–`0x2464`). It takes the room from resource 0, finding the room
header `24h` bytes before that resource's end (`0x25CE`–`0x25F8`), and each
of the others only when the file has that many and its pointer is not null
(`0x2746`, `0x27D5`, `0x2866`, `0x2894`).

**The room** is the format the 1994 titles' rooms are, with a bank of 32
colors from DAC 0 where Dunkle Schatten's rooms carry 128. The redraw
`03F1h:01E6h` (`0x40F6`) takes the layers in directory order and in each
its tiles, its objects and its chain, as the 1994 redraw does: a layer of
kind 1 has a map of bytes and one of kind 2 a map of words
(`0x4193`–`0x41A0`), and a tile is its table's entry `k − 1` — the table
pointer less four (`0x4182`) plus four times the map value (`0x41E5`). It
differs in what it draws of the objects and the chain: a record whose `+2`
has bit 0 set (`0x42C4`, `0x42FA`), where the 1994 redraw asks for
`(+2 & 3) == 1`, and it clears the whole byte of a record it does not draw
(`0x42DA`, `0x4310`). The reader composes a room's picture from its tiles
alone, so that difference is the engine's to take.

**The hotspot table** is the 1994 table. The loader follows the pointer at
`+0` to the records, counts them by the word at `+6`, steps `2Eh` from one
to the next and makes pointers of the seven offsets from `+12h` of each
(`0x276D`–`0x27C5`), as Dunkle Schatten's does (`0x7A13`–`0x7A62` in that
game's `XP01.EXE`). 27 files carry a table, 163 records in all; rooms 14
and 19 have the `NULLPTR` literal in its place. With the header's pointer
being 8, a record as the loader frames it starts four bytes before the
record of the [hotspots page](../../formats/hotspots.md), which counts
from `+0Ch`: the fields are the same bytes under either, and the loader's
frame is a far pointer, the active word, the rectangle, the mask, the name
and six texts. The release `0251h:03C6h` walks the same frame, and before
it as many 18-byte mouse objects from `+8` as the word at `+4` counts
(`0x28F1`–`0x2949`); no file has any.

**The walk graphs** are the 1994 node and edge records behind headers of
another stride. The fix-up `0248h:0000h` (`0x2480`) steps `28h` from one
header to the next (`0x24AA`) where the 1994 one steps `2Eh`, and the
loader binds the first header at `+4` and the second at `+2Ch`
(`0x2806`–`0x2840`). The snap `0316h:0A54h` copies a node's x, y, scale and
layer into the walker from the same offsets as the 1994 snap
(`0x3C73`–`0x3CCC`), and the flood at `0x33BB` is Dunkle Schatten's
`0xAD23` byte for byte but for the addresses of the two array pointers it
loads. The 17 files of rooms 00 to 16 carry graphs: one each, and two in
rooms 14 and 16, the second of them two nodes and one edge.

**The samples** are the room's own sound effects. The loader keeps their
pointers as entries 8 and 9 of the sample table at `[2F58h]`, whose first
seven are `PSAMPL.DAT`'s (`0x07D5`–`0x07F8`, the store at `0x07EB`). Rooms 06,
28 and 30 carry one and room 21 two.

## The dialogue file

`RESOURCE/DIALOG.DAT` is one RIB of **66 resources, each an
[`II` blob](../../formats/dialogue.md#an-ii-blob)**: there is no bank
between the file and the dialogues. The program loads it at start
(`0x0816`, the name at `DS:1351h`) and keeps the table at `[2F54h]`
(`0x0842`); a dialogue is entry `index` of it (`0x4B6B`–`0x4B81`).

The player `044Eh:0897h` (`0x4D77`) reads a record as the 1994 one does,
eight bytes from the blob plus four, and tells three kinds of record by the
whole word at `+0` (`0x4E1F`–`0x4E33`):

| `+0` | Record | Count |
|---:|---|---:|
| 0 | A choice among the replies of the record before it | 184 |
| 1 | A line of the player | 190 |
| 2 | A line of the other speaker | 298 |

`+2` is an id the dialogue's callback is told about (`0x4D94`–`0x4DAD`),
`+4` the text and `+6` the reply, which is always a next-list.

**A text has two controls.** The copy `0A51h:0025h` (`0xA535`) copies a
byte above `1Fh` (`0xA555`), ends at a zero (`0xA559`), copies a byte above
2 (`0xA55D`), copies a `01` with the byte after it (`0xA565`–`0xA56B`) and
takes the byte after a `02` as a substitution index, whatever that byte is
(`0xA574`). The 1994 copy has a third control, `03`; here a `03` is a byte
like any other. The 672 records hold 102 `01` and 34 `02`, 26 of them with
a zero for an argument, and no `03`.

## The other files

| File | Container | What it is |
|---|---|---|
| `CMBMOU.DAT` | RIB, 17 resources | The pointer pictures, the font and the DAC banks |
| `PANELS.DAT` | RIB, 30 resources | The strip and the inventory pictures |
| `FIGUR0.DAT` … `FIGUR3.DAT` | RIB, 25, 25, 21 and 21 resources | The figures' cels |
| `PSAMPL.DAT` | RIB, 7 resources | Seven `SM8` samples |
| `PMUSIC.DAT` | FGROUP of 11 RIBs | The songs, one a RIB: a PSM module and its digital part |
| `PSMDRV.DAT` | RIB, 8 resources | The sound drivers ([PSM 2](../../../psm/drivers.md)): `MUSADL.DRV` is resource 5, `DMABLAST.DRV` resource 1 |
| `TKANIM.DAT`, `TMENUE.DAT`, `TSTORY.DAT`, `CHOOSE.DAT`, `CREDIT.DAT`, `ADANIM.DAT`, `FDANIM.DAT` | RIB | The title program's pictures, colors and songs ([above](#the-title-program)); `TMENUE.DAT` is shown again at the end |
| `GMOVER.DAT` | RIB | The newspaper page of the ends, its colors and its song |

Beside them lie `PSMCFG3.EXE`, the sound setup, and `README.DOC`, the
instructions. Neither is opened, and neither is the `PSMCFG3.DAT` the setup
writes.

## The rooms' logic

The main loop calls the handler of the room in the room word `[2F9Ah]`
through a table of far pointers at `DS:250Ch`, for as long as the word is
not negative (`0x0662`–`0x0688`). The table has a handler for each room
file — slots 0 to 16 and 19 to 30, with 17 and 18 null and 26 and 27
sharing one — and three further routines in slots 31 to 33.

A handler is one call that lasts for the whole visit. Most are built
alike:

| Step | Routine | What it does |
|---|---|---|
| Setup | `05C7h:0009h` | Loads the figure's cels for a room below 17 and the room's file, and reads the room's object states back from its row of 32 bytes at `2FA6h` |
| Entry | `05C7h:0157h(room, entry)` | Resets the action block and places the figure by `entry`: a node's number, and the id of the object whose bit 0 the entry sets (an id below 9) or clears (9 to 14), where the room has one |
| Entry's end | `05C7h:003Fh` | Draws and reveals the room, starts its music, zeroes the tick count |
| Each picture | `102Ch:01B0h`, `05C7h:16EFh` | Polls the input; carries out what the mode asks and decodes the event into the action block |
| | the room's own rules | Tests of the action block, below |
| | `05C7h:0129h` | Steps, redraws and presents |
| Exit | `0251h:070Dh`, `05C7h:00D5h`, `0251h:03C6h` | Writes the object states to the room's row, fades out, lets the room's file go |

The loop ends when the room word is no longer the handler's own room,
which it copied to `[2F9Ch]` at its entry. A room's own rules read and
write the action block:

| Word | Meaning |
|---|---|
| `[3386h]` | The node a walk is still under way to; rooms 0 and 1 do nothing of their own until it is 0 |
| `[3388h]` | The mode: −1 leaves an action to the room, 5 asks for an exit, and in mode 1 the shared turn queues a line (`0x64D7`–`0x64ED`). A room writes 11 after it begins a dialogue of its own, and the shared step makes that 0 (`0x7625`–`0x7637`) |
| `[338Ah]` | The step, 0 to 5. For 1 to 5 the status line shows the verb's sentence, and the step says what stands for its `%s`: a name or a "?" (the table at `0x75D6`) |
| `[338Ch]` | The verb, −1 for none: 0 to 7 in the order of the format strings at `DS:02F4h` — "Gib %s", "Öffne %s", "Benutze %s", "Betrachte %s", "Sprich mit %s", "Schließe %s", "Nimm %s", "Benutze %s mit %s" |
| `[338Eh]`, `[3390h]` | The two operands; a hotspot's id comes less 100 (`0x6CAD`–`0x6CD3`), so the exit with id 1 reads −99 |
| `[3392h]` | Bit 0 asks for the status line to be redrawn |
| `[3394h]`:`[3396h]` | The far pointer to the line mode 1 speaks |

A room answers an action by naming a line and setting mode 1, by changing
an object's record, or by writing another room to the room word; what it
has no rule for goes to `05C7h:03FAh`, which picks a line by the verb, or
to `05C7h:036Ah` for two operands that do nothing together.

A handler can hand the engine a routine of its own for an object, as a far
pointer in the object's record at `+18h`. The engine calls it with one
word: 0 when the object is spoken to (the call at `0x646B`), and the
dialogue player's own words while a dialogue the object speaks in runs
(calls through `[2EA0h]`, those at `0x4DAD`, `0x4F13` and `0x4FFD` among
them). What the routine leaves in `AX` is not read: after each of the
engine's calls the register is loaded anew. Room 1 installs one routine
for its objects 125 and 25 (`0B15h:0003h`); thirteen rooms install
eighteen such routines between them.

Some of what a room says is not in its file. Lines like room 19's *Das
Licht geht nicht.*, and the pointer region room 16 registers for itself, lie
in the program's image ahead of `DGROUP`, in the segments of the rooms' own
code, and are reached by far pointers.

The rooms share what they know of the story in the bytes `[33ACh]` to
`[33C1h]`, which one room writes and another tests, and in the objects'
records.

The 28 handlers are rebuilt one by one; rooms 26 and 27 share theirs. The
three routines in slots 31 to 33 are no rooms and are taken up
[below](#the-program-around-the-rooms).

## The routines the rooms share

Segment `05C7h` (`0x5C79`–`0x770A`) is the game's own code that every room
runs through: 21 routines. The rooms call ten of them far; ten are called
near, from within the segment alone; and one, `1970h`, ends in a far
return, has no far call in the image and is called from within the
segment after a `push cs` (`0x5DA3`–`0x5DA4`).

| Routine | Called | What it does |
|---|---|---|
| `0009h`, `0157h`, `003Fh`, `00D5h` | far, by every handler | The visit's setup, entry, entry's end and exit of the table above |
| `0129h` | far, by every handler | The picture: takes the ticks out of `[2E42h]` and hands them to `1970h`, has the room redrawn and the dialogue's text painted, the panel refreshed unless the text has it, and presents |
| `1970h(ticks)` | from `0129h` | Steps the dialogue (`04B4h:090Ah`) and goes by its answer (the table at `0x770B`). For −1 and 0 it clears step and verb where `[2EF8h]` is not 0, turns mode 11 into mode 0, calls `044Eh:0008h` where `[2EFAh]` is not 0, and redraws the status line. For 1 it has the panel suspended (`044Eh:02DCh`) where `[2EFAh]` is above 1, and redraws the status line. For 2 it takes the result of mode 9 out of `[2202h]`. Then the objects and the walkers are stepped by the same ticks (`0x766A`–`0x7672`) |
| `1855h` | near, from `1970h` | The status line: where `[3392h]` is not 0, formats the verb's string with the names at `[3398h]` and `[339Ch]` by the step, hands it to the panel (`044Eh:05D4h`) and zeroes the word |
| `16EFh` | far, by every handler | The turn. While the dialogue has a line or a choice up (`04B4h:0660h` answers 1 or 2) it only notes that in `[2EFAh]`. Otherwise it carries out the mode (`0801h`), takes the panel's answer (`044Eh:02F0h`) — `0100h` or more is a verb button, 0 to `FFh` an inventory item — and goes by the poll's event `[2AF6h]` (the table at `0x74A1`): −1 by the code in `[2AFAh]`, of which `0100h` asks for the options (mode 14, verb 9), and 5 to 7 by the record at `[2B08h]` and bits 15 and 14 of `[2AFAh]` |
| `0801h` | near, from `16EFh` | Carries out the mode, through a table of 17 entries by the mode plus 2 (`0x6692`), once the pending node is the figure's own |
| `0262h`, `0301h`, `05A0h`, `076Ah` | near, from `0801h` | Modes 6, 7, 8 and 10: an item laid down, one operand used, two operands used together, an object spoken to — through the routine in its record at `+18h` (the call at `0x646B`) or, where it has none, with a line drawn from a pool |
| `0A44h(verb)`, `0AC0h(item)` | near, from `16EFh` | A verb button, which chooses the verb or lets it go; an inventory item, by the verb |
| `0DCDh`, `1008h` | near, from `16EFh` | Events 5 to 7 with a record at `[2B08h]`, by the verb: `0DCDh` where `[2AFAh]` has bit 15 set and bit 14 clear, `1008h` where it has both, with the id in its low twelve bits |
| `03FAh`, `036Ah`, `03E2h` | far, by the rooms, and from within the segment | The answers to an action without a rule: a line by the verb, mostly drawn at random from the verb's pool; a line for two operands that do nothing together; one fixed line. Each sets mode 1 |
| `1843h` | far | Lets the action go: bit 0 of `[3392h]`, mode 0, and 1 in `[2EF8h]`, which `1970h` answers by clearing step and verb (`0x7607`) |

The segment calls two routines that lie in room segments.
`0A78h:00ACh(room)`, called at `0x5FAE` with 26 or 27, goes to that room
where bit 0 of the selected object is set and the table has a handler for
the room. `0AE1h:0212h`, called at `0x623D`, goes to room 28 from a room
of 20 or above, or with the byte at `[225Ah]` at 0; in room 28 itself it
is the answer for two operands that do nothing together. To go is to note
the room that is left in the list at `[2F9Eh]` and to ask for the other
with entry 99 and mode 5 (`0xA84C`–`0xA867`, `0xB03E`–`0xB05B`).

Five instructions of the segment cannot be reached, by the reading of
the code around them: `0x717A` to `0x718D` lie behind a test of the id for
59 to 62 (`0x7172`–`0x7178`) on a path only ids 125 to 199 take, and with
them go the four words of the table at `0x72CB`. No case runs them.

The 21 routines are rebuilt beside the rooms, and the two they call with rooms
26 and 28. Rooms and shared routines are written against one boundary, and so
is the program around them: the 104 routines of the rest of the program they
call between them, which the runtime answers; the calls through an object's
own pointer and through the room table; and the fifteen routines of the logic
itself that are called far — the ten of segment `05C7h`, the two above and
three of the saved game's — each of which is held to the original on its own.

## The program around the rooms

The main routine, `0058h:0002h` (`0x0582`–`0x06F1`), is what the start-up code
calls (`0x010D`). It starts the engine (`00B2h:000Ah`) and runs a near routine
of its own, `0058h:0172h`, which scales the palette, asks for two blocks of
memory, loads `RESOURCE\PSAMPL.DAT` where `[00A2h]` is not 0 and copies the
far pointers to its samples into the table at `DS:2F58h`, and loads
`RESOURCE\DIALOG.DAT`, whose table it keeps at `[2F54h]`. Then it has the
panel's data loaded (`0445h:000Ch`), reads the saved game (`0A89h:000Ah`),
clears the picture, calls the options (`0865h:03E5h`) and enters the loop over
the room table. A slot that holds a null pointer stores `FFF6h` in the room
word (`0x0850`), which ends the loop as any negative word does. After the loop
a room word of −1 or −2 goes through `0865h:0AEDh`, with 1 and with 0, and
`0865h:0E9Fh`, [the two ends](#the-two-ends); every other goes straight on.
Then the saved game is written (`0A89h:01CAh`) and the program ends through
`00B2h:0908h`.

Started with `STAT` as its first argument, the program reads `48h` bytes
from `XP01STAT.DMP` into `DS:2EFCh` before the loop, where the file
opens, and writes them back after it. That is the table of a word per
room that the end of every entry raises (`0x5D03`–`0x5D30`).

The three further routines of the room table are no rooms: they load no
room file and call none of the routines the rooms share.

| Slot | Routine | Its number is stored | What it does |
|---:|---|---|---|
| 31 | `0A89h:044Ch` | At `0xACD5`, in `0A89h:0445h`, which the options call (`0x8F2F`) | Copies the saved game's block back into the program's state and stores the room to go on in; it has no loop |
| 32 | `0F9Dh:0009h` | At `0xD507`, in room 14 | Runs a dialogue on a cleared picture, the one whose number is the byte at `DS:29F6h` + `[33BFh]`, to song 10. Where a step of it leaves `[2202h]` other than 0, 12 goes to `044Eh:0479h` and `[33C1h]` is set. Goes on in room 20 by entry 3 |
| 33 | `0FBBh:0000h` | At `0xDD9A`, in room 16 | The same with dialogue `39h` and without that test. Goes on in room 12 by entry 2 |

Each of the three stores is the only one in the image that writes that
number to the room word as a constant. Slots 32 and 33 keep the ten bytes
at `DS:21F8h` aside for as long as they run and store 100, 7, 2 and 800
in the first four words (`0xF9F7`–`0xFA14`, `0xFBC2`–`0xFBDF`).

### The two ends

`0865h:0AEDh` shows the front page of a newspaper out of
`GMOVER.DAT`. What is written on it goes by the word and by the figure: −1 is
the success, −2 an arrest by mistake. The page then shrinks away.
`0865h:0E9Fh` rolls the makers' names over the menu's picture, which comes
out speck by speck, ten a pass. Room 15 stores the −1 (`0xDADB`); no store of
−2 has been found ([open questions](../../open-questions.md)).

### The saved game

`TK2.SAV` is one block of `4AEh` bytes, which the program keeps at `DS:342Ah`.
It is read once, at the start, and written once, at the end; the options fill
the block from the program's state (`0A89h:033Ch`, called at `0x8F11` and
`0x8F5B`) and have it copied back through slot 31.

| Offset | Bytes | What |
|---:|---:|---|
| `+0` | `16h` | `DS:21E2h`; in the file its first word is `4B54h` |
| `+16h` | 4 | The seed of the scrambling: the BIOS tick count at `0000h:046Ch` when the file is written |
| `+1Ah` | 4 | A sum over the words that are scrambled, as they are before it, each taken signed |
| `+1Eh` | 2 | The exclusive or of the same words |
| `+20h` | `20h` | `DS:33ACh`, among it the bytes the rooms share what they know of the story in |
| `+40h` | `3E0h` | `DS:2FA6h`, the rows the rooms' object states are written to |
| `+420h` | 8 | `DS:2F9Eh`, the count and the words of the rooms noted to go back to, with the room the game was saved in as the last |
| `+428h` | `30h` | `DS:2248h`, the figure's walker record |
| `+458h` | `30h` | `DS:2278h`, the walker record behind it |
| `+488h` | `0Ah` | `DS:21F8h` |
| `+492h` | `1Bh` | `DS:33D0h` |
| `+4ADh` | 1 | 0 |

Ten words from `+2` and `246h` words from `+20h` are scrambled. The
random generator is seeded with the two words at `+16h` (`1842h:0010h`);
its first answer for 1 and `FFFEh` (`1842h:002Eh`) starts the sum,
widened by its sign, and its second the exclusive or; and each word is
then exclusive-ored with the next answer (`0xAB0E`–`0xAB1D`, and back at
`0xA9A6`–`0xA9B5`). The reader stops the program with "Der Spielstand
enthält ungültige Daten!" where the first word is not `4B54h`, the sum or
the exclusive or differs, or the word at `+14h` is above 1
(`0xAA10`–`0xAA3D`).

A file of `16h` bytes is taken as well: its first word has to be 0, the string
at `+2` at most 16 characters long and the word at `+14h` at most 1
(`0xA91C`–`0xA950`). Slot 31 then stores that word as the figure's variant
`[2266h]` and goes on in room 0 by entry 0 (`0xAD00`–`0xAD10`). `XP01.EXE`
does not write such a file: the file's name at `DS:1244h` is used by the
reader and by the one writer alone (`0xA8D5`, `0xAA71`), and the writer writes
`4AEh` bytes. The title program does, for a new game: a zero word, up to `12h`
bytes copied from its `DS:1064h`, the name, and its byte `[1075h]`, the
figure, as the word at `+14h`, written through its routine `0062h:108Bh`
(`XP00.EXE` `0x05B8`–`0x060A`). A file of any other length stops the program
with the same text.

The writer returns at once until the block has been filled
(`[26FCh]`, `0xAA5F`), so a game the options never saved leaves the file
as it was.

## What is held to the original

The logic is held to the original routines case by case, as [Dunkle Schatten's
is](../../verification.md#the-location-logic-routine-by-routine): **7 459
cases over 49 entry points** for the room table, the 28 handlers with the 18
routines the rooms hand the engine and slots 31 to 33; **3 079 cases over 23
entry points** for the routines the rooms share, the 21 of segment `05C7h` and
the two it calls; and **1 029 cases over 7 entry points** for the main routine
with its two near routines and the saved game's four. Each case's digest — the
calls the logic makes with their argument words, the bytes it changes and
when, how it ends — is that of the original routine run on the same inputs in
an 8086 sandbox. A comparison is held by two inputs that differ in the one
field it tests and end differently, and a store by a case in which the place
it writes held another value; how the cases were chosen, and what faults
written into the logic they catch, is on the verification page. They are in
`tests/telekom2_logic_cases.txt`, `tests/telekom2_shared_cases.txt` and
`tests/telekom2_program_cases.txt`, the digests in
`tests/digests/telekom2-logic.txt`, `tests/digests/telekom2-shared.txt` and
`tests/digests/telekom2-program.txt`; the tests need the game's files and skip
without them.

A case runs one routine up to its far calls: a near call within segment
`05C7h` is run through, and a far call — a room's call of a shared routine as
much as a call of the engine — is answered by what the case's head says it
answers. So the main routine's cases hold its loop over answered rooms; and
the saved game's reader is run on the blocks the original writer leaves in the
sandbox, whole and with their first word, sum or exclusive or a step off, not
on a file a played game wrote. What the cases do not hold is anything behind
the boundary, nor how the routines follow one another in play. For that the
running game is held to the original's two programs: its title program, its
start and first room, its 66 dialogues, its saved game and its two ends
([verification](../../verification.md#das-telekommando-kehrt-zurück-running)).

## What is held to the files

`tests/telekom2_files.rs` reads every room file and the dialogue file through
the readers and pins what it counts: the resources, layers, hotspots, graphs
and samples of each of the 29 rooms, the header and the record seams of every
hotspot table, the second graph of rooms 14 and 16 at its stride, the 66
dialogues with their three kinds of record, and the controls in their texts.
The tests need the game's files and skip without them.

## See also

- [Rooms](../../formats/rooms.md), [Hotspots](../../formats/hotspots.md),
  [Dialogue](../../formats/dialogue.md) — the formats as Dunkle Schatten's
  programs read them
- [The games and how far each plays](../../../games.md)

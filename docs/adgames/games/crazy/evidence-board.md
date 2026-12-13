[← Documentation index](../../README.md)

# Location 47 — the evidence board

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables. Addresses are preferred LE addresses and `D[x]` is an unrelocated data operand ([conventions](../../README.md#addresses)).*

The ordinary evidence board matches two objects to a suspect. Its object
tables belong to the saved flag block. The rules for selecting, placing
and matching them are instructions in `CRAZY.EXE`. The [final evidence
board](final-evidence-board.md) has its own modal loop at `0x3B060`.
Location 45 is the [ATM](atm.md).

| Routine | Address range in `CRAZY.EXE` |
|---|---|
| Boot initialization | `0x1902D..0x191E4` |
| Item icon | `0x39E80..0x39EF3` |
| Entry and clicks | `0x39F40..0x3ADB3` |
| Frame | `0x3ADB4..0x3B060` |

Flag offsets below are relative to `D[68ED0]`.

## Saved objects and selections

At startup `0x18E53` sets the first-entry byte `0xCF` to 1.
`0x1902D..0x191E4` fills the following arrays of dwords in the saved block.

| Operand | Contents | Initial values |
|---|---|---|
| `D[69174]` | Suspect portrait object IDs | `0..9` |
| `D[6914C]` | Suspect name object IDs | `10..19` |
| `D[6919C]` | Statement object IDs | `20..31` |
| `D[691CC]` | Inventory clue object IDs | `32..39` |
| `D[691EC]` | Ten pairs of object IDs | One pair per suspect, in the order below |
| `D[6923C]` | Eight inventory cursor IDs | `53,50,41,46,13,1B,1F,3F` (hexadecimal) |
| `D[69264..69284]` | Selections and the object, category and row index on each side | Nine dwords, each 99 |

The pairs at `D[691EC]` use decimal **object IDs**. In suspect index order
they are `(20,32)`, `(21,22)`, `(23,24)`, `(25,33)`, `(26,34)`, `(27,35)`,
`(28,36)`, `(29,37)`, `(30,38)` and `(31,39)`. Either order of the two
objects works. For instance, the first pair uses statement row 0, object
20, and clue row 0, object 32. The inventory cursor for that clue is
`0x53`.

Separate globals at `0x86984` start at `[0,9,11,7,7,11,0,0]`. The
limits are 9 for suspects, 11 for statements, 7 for items and 7 for
clues. The inventory scan starts at 11 and the count of rows removed
from the end starts at zero. The score at `D[692C0]` also lies outside
the saved block.

## Entry

Ordinary entry at `0x3A0A2` scans availability bytes `0x25D..0x266` for
suspects and `0x251..0x25C` for statements. Each scan keeps the highest
available index. The inventory scan covers cursor IDs 11 through 83
inclusive. A scan that finds no qualifying entry leaves its limit alone.

Entry sets the item overlay byte `0xCD` and selects cursor 7. Only while
`0xCF` is nonzero does it display the first available suspect and statement,
moving the statement to `(119,22)`. It then hides solved suspects, marked
at `0x267 + 2*index`, including any it just selected. Displaying the first
owned item leaves the inventory scan position at `D[36998]` unchanged.
Its initial value is 11.

If `0xD1 != 0`, entry prepares the final board. It hides objects 0 through
39, disables slots 0 through 5, shows `0x3B` and selects cursor 2. It moves
`0x37..0x3A` to `(3,113)`, hides them and clears the unsaved score. The
12 final-board cards at `0x86774` each consist of 11 signed dwords.

## Controls and placement

The handler at `0x39F40` skips the usual check for movement in progress.
Only the following slot and cursor combinations have an effect.

| Slot | Cursor | Action |
|---|---:|---|
| 0 or 1 | 7 | Advance the suspect, skipping unavailable and solved rows. |
| 2 | 7 | Advance the statement, skipping unavailable, consumed and placed objects. |
| 2 | 6 | Place the selected statement, filling the left side first. |
| 3 | 7 | Advance the inventory item. |
| 3 | 6 | Place the matching clue or draw the unmatched item. |
| 6 | 6 | Evaluate the two sides. |
| 7 | 6 | Clear the item overlay and current item, then load room 19. |

For a suspect or statement, the initial increment wraps at the stored
limit. The scan then goes forward once. If it finds no eligible row from
that point on, the incremented selection stands. There is no second scan
from zero. A placed statement stays visible when the selection advances.

Statement placement at `0x3A54C` looks for an empty side before it reads
the selected row. A full board with the selection sentinel 99 therefore
does nothing. The left position is `(40,108)` and the right is `(128,108)`.
Category 0 means a statement and category 1 an inventory clue. Placing a
recognized clue advances the inventory selection. The player keeps the
item.

An unrecognized item gives the empty side object ID 0 and category 1,
leaving its row index alone. The handler disables hotspot 3 and draws the
inventory bitmap immediately. Byte `0xCE` selects the destination in the
column-major buffer. The origins come from the destination pointers and
palette index zero is transparent.

| Mode (`0xCE`) | Bitmap origin |
|---:|---|
| 0 | `(220,60)` |
| 1 | `(70,120)` |
| 2 | `(150,120)` |

Even with both sides full, this branch disables hotspot 3 and redraws in
the current mode. The clue table still has eight entries.

## Evaluating the pair

Every evaluation shows `0x28` and sets room timer 5 to `ticks + 10`. If
either side holds 99, sound 7 plays and the handler returns. It leaves
the occupied side and its category intact, leaves hotspot 3 as it is and
sets no 35-tick result timer.

With two objects, the handler enables hotspot 3 and clears `0xCE`. A
wrong pair shows `0x29`, plays sound 5 and sets timer 1 to `ticks + 35`.
A correct pair writes 99 into the consumed statement or clue rows, shows
`0x2A`, increments byte `0x23E` with wraparound and writes 1 at
`0x267 + 2*index`. It sets the same result timer, plays the suspect's
response and sound 4, then scans again for the highest available indices.

A nine-case jump table reduces the limits when suspects come off the end
in descending order from 9 through 1. The count of rows removed must be
0 through 8 and the suspect must equal `9 - counter`. Each case sets the
suspect, statement and clue limits. The subsequent availability scan can
overwrite the reductions for suspects and statements.

For either outcome the handler hides the placed objects and resets the
six dwords at `D[69270]..D[69284]` to 99, clearing the object, category
and row index on each side. The inventory remains intact. Only success
advances the suspect.

### The first case and the office

For the first pair, the handler writes 99 to `D[6919C]` and `D[691CC]`,
sets `0x267` to 1 and increments `0x23E`. The receipt stays in inventory.
The [office](locations/loc-19.md) tests `0x267 == 1` and `0x268 == 0` at
`0x293FA`. That branch removes items `0x2A`, `0x4E` and `0x53`, writes
`0x58 = 1` at `0x2946A` and `0x268 = 1` at `0x2947B`, and starts scene
`0x34` at `0x29482` with a deadline of `ticks + 20`.

## Frame timers and the tutorial

Entry sets timer 2 only when chapter byte `0x10` is 1 and progress byte
`0x97` is 4. The deadline is `ticks + 40` and progress advances to 5.
All other entry states hide the tutorial heads.

Deadline additions wrap at 32 bits. A deadline fires only if nonzero and
strictly less than the current tick in a signed dword comparison. The
frame checks run in order and several can apply in one frame.

| Check, in order | Effect |
|---|---|
| `0xCC` nonzero | Hide `0x48..0x4E` and clear `0xCC`. |
| Timer 5 | Hide `0x28`. |
| Timer 1 | Hide `0x28..0x2A`. |
| Timer 2 | Set timer 3 to `ticks + 20`, set `0xB2`, move `0x5A..0x5D` to `(100,107)`, show the protagonist's absolute head object and start scene `0x94`. |
| Timer 3 | Set `0xCC`, set timer 4 to `ticks + 20`, set `0xB2` and start scene `0x95`. |
| Timer 4 | Clear the scheduled scene dword and hide all six tutorial heads. |

The shared dialogue routine holds up further world frames until the scene
returns. Both scenes use the `ca` voice prefix for the other speaker.
The voice ID in each case is one greater than the scene ID.

| Scene | Table | Records | Voice ID | Absolute player objects, talk / listen |
|---|---|---:|---|---|
| `0x94` | `0x861B8` | 22 | `0x95` | Frank `0x5B/0x5A`, Jenny `0x5D/0x5C` |
| `0x95` | `0x86294` | 20 | `0x96` | Frank `0x5B/0x5A`, Jenny `0x5D/0x5C` |

## See also

- [The office](locations/loc-19.md) — entry to the board and the first case
- [Final evidence board](final-evidence-board.md) — the loop at `0x3B060`
- [ATM](atm.md) — the controls at location 45

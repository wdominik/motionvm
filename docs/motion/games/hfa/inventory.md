[← Documentation index](../../README.md)

# Resource Inventory

*Hilfe für Amajambere — this page describes the game's own data. The engine it runs on is documented under [MOTION 16-bit](../../README.md#motion-16-bit).*

What the two `DATA.-n-` volumes hold, by the numbers.

## The container as a whole

Two volumes, 5 333 609 bytes between them, of which 44 044 are the header and
the two offset tables and 5 289 565 are items. The items are stored **plainly**
— this is the game that shows two volumes and packed items to be independent
choices, where Jeff Jet has both and Die Enviro-Kids greifen ein neither.
Nothing is left over: each volume's items tile it exactly from its own table's
end to its last byte.

| | `DATA.-1-` | `DATA.-2-` |
|---|---:|---:|
| File | 506 066 | 4 827 543 |
| Tables | 26 436 | 17 608 |
| Items | 479 630 | 4 809 935 |
| Slots filled | 324 | 1077 |

The header reserves 4395 slots — `2500, 1000, 700, 25, 10, 10, 150` — which is
the sibling games' geometry except for the text segment, where they reserve 100
and this one 150. Seven spare offset entries follow the table, as in Jeff Jet.

| Segment | Occupied / slots | Bytes |
|---|---:|---:|
| GFX | 1045 / 2500 | 4 765 086 |
| BLK | 153 / 1000 | 170 322 |
| SCR | 76 / 700 | 127 788 |
| PAL | 24 / 25 | 18 432 |
| FNT | 7 / 10 | 25 901 |
| FRT | 1 / 10 | 516 |
| TXT | 95 / 150 | 181 520 |

**What is on which volume matters, and here it is split by kind rather than by
half.** Volume 2 holds everything the game draws through — every one of the
1045 sprites, all 24 palettes, all seven fonts and the font reference table —
and volume 1 holds everything it runs and says: the scripts, the texts and the
music. A reader that opened only the first volume would find every script and
nothing at all to show.

**The occupancy words over-claim by 1534 slots.** The header counts at
DATA.-1- `0x04` and occupancy table at `0x26` show complete flagged segments
for GFX (0–2499, 1455 empty) and FNT (0–9, three empty). BLK instead flags
1–9, 125–220 and the existing per-location ranges, leaving 31 empty flagged
slots; TXT flags 9 and 11–149, with 45 empty. SCR, PAL and FRT have no empty
flagged slots. The complete GFX/FNT ranges are consistent with reservation
by segment, but the numbers do not establish which authoring or packaging
operation creates the flags. Presence is determined by positive item length;
occupancy remains a diagnostic.

## Sprites (GFX)

1045 sprites, ids sparse across the 2500 slots, all on volume 2 and all stored
as `[u16 w][u16 h][u16 0]` followed by `w × h` bytes — `w·h + 6 == itemLen` in
every one. 276 distinct sizes; the largest is 304×162, which fits inside the
320×165 world viewport. Full-screen artwork is a block, not a sprite.

## Palettes

24 palettes, ids 0–23, each exactly 768 bytes of six-bit DAC values (every byte
≤ 63). `RUN` installs 0 and then 1; the rooms install their own.

## Fonts

Seven, more than either sibling ships — ids 0 and 2–7, with slot 1 the one gap,
691 glyphs between them:

| Id | Glyphs | Height |
|---:|---:|---:|
| 0 | 102 | 12 |
| 2 | 102 | 14 |
| 3 | 90 | 18 |
| 4 | 90 | 20 |
| 5 | 102 | 18 |
| 6 | 102 | 20 |
| 7 | 103 | 11 |

`RUN` installs only fonts 2 and 7 (module 100, cells 92–95 and 144–148).
Fonts 3 and 4 are not loaded by the shipped scripts.

The **font reference table** is 516 bytes — `u16 256, u16 120, u16[256]` — with
the same `'A'→0` mapping as both sibling games and 154 codes mapped to nothing.
It was written for a font of 120 glyphs and the largest here holds 103, so two
entries point past every font: `0x8C` at 104 and `0xA0` at 103 — the same two
bytes as Jeff Jet's. Neither occurs in any of the 2709 shipped strings.
Backtick maps to glyph 99 (DATA.-2- `0x49a857`) and occurs in nine strings:
TXT 50:23, 55:4, 57:21, 69:4, 74:11, 74:21, 78:35, 91:3 and 95:11.
Their dialogue line records use template 15, which RUN defines with font 2
before loading font 7. All nine are within that font's 102 glyphs; the
90-glyph fonts' missing glyph 99 is not exercised.

## Text tables

95 tables, ids 9 to 113, 2709 strings, CP437 German. The header reserves 150
slots for them, half again what the sibling games reserve.

## Blocks

153 blocks:

| Ids | Count | What |
|---|---:|---|
| 1–4 | 4 | The PSM 2 songs — see [PSM 2 music](../../motion16/formats/psm-music.md) |
| 125–212 | 70 | Dialogue field tables, 56–952 bytes; see below |
| 300+N | 19 | Per-location item tables, 1120 bytes = `A_LDITEM × S_LDITEM` (35 × 32) |
| 400+N | 20 | Walk routes, 452 bytes |
| 600+N | 20 | Extended routes, 300 bytes |
| 800+N | 20 | Click areas, 182 bytes |

The item table is at 300+N here where both sibling games put it at 200+N;
`INCLLOC` computes the number as `ACTLOC @ 300 + `. **Nineteen of twenty**:
block 307 is absent, so location 7 has no item table. See
[game structure](game-structure.md#open-questions).

### Dialogue field tables

Module 614's `->DIAL` (DATA.-1- `0x4cc1e`) reads the block id from +14 of a
module-607 dialogue descriptor and loads it with `0 _DIALFIELD ROT GET`.
These blocks are dialogue fields, not animation catalogs or GETANIM data.
The original indexes answers by 14 bytes and lines by 8 (`BMZ.EXE`
`0d31:0d8b–0dbd`), then branches by 26 (`0d31:0e3e`). There is no block
header: the descriptor supplies the counts.

| Region | Record layout |
|---|---|
| Answers | 14 bytes: +0 node, +2 next-answer index (FFFF terminates), +4 name storage (10 bytes) |
| Lines | 8 bytes: +0 text, +2 text table, +4 next node, +6 flags (bit 0 selects the right speaker) |
| Branches | 26 bytes: +0 name[9], +9 answer-name[9], +18 kind, +20 target, +22 auxiliary value, +24 next node |

All 70 lengths equal `14 × answers + 8 × lines + 26 × branches`: 25,324
bytes, 501 answers, 2,227 lines and 19 branches. The first u16 is an answer
node, or a text number when there are no answers (blocks 211/212). Its value
is 1–9 throughout; no block starts with FFFF. FFFF inside an answer's +2
field terminates its answer chain, not a catalog-wide flag.

Offsets below are in DATA.-1-; descriptor offsets point at the first data
word after _PutAdr. The four blocks without descriptors have counts inferred
from their named answer runs, following line records and exact lengths.
Block 210 retains descriptor D85 but has no shipped call. Every live row is
selected by `614:XCALCTALK` and loaded by `614:->DIAL`.

| BLK | DATA.-1- offset | Bytes | Answers | Lines | Branches | First u16 | Descriptor | Consumer |
|---:|---:|---:|---:|---:|---:|---:|---|---|
| 125 | `0x20192` | 222 | 5 | 19 | 0 | 4 | counts inferred | no shipped descriptor/call |
| 126 | `0x20270` | 346 | 7 | 31 | 0 | 1 | counts inferred | no shipped descriptor/call |
| 127 | `0x203ca` | 562 | 11 | 51 | 0 | 6 | counts inferred | no shipped descriptor/call |
| 128 | `0x205fc` | 262 | 5 | 24 | 0 | 1 | 607:D03 @0x49f80 | 614:XCALCTALK |
| 130 | `0x20702` | 400 | 8 | 36 | 0 | 6 | 607:D05 @0x49fb8 | 614:XCALCTALK |
| 131 | `0x20892` | 416 | 8 | 38 | 0 | 3 | 607:D06 @0x49ff6 | 614:XCALCTALK |
| 132 | `0x20a32` | 254 | 5 | 23 | 0 | 4 | 607:D07 @0x4a034 | 614:XCALCTALK |
| 133 | `0x20b30` | 494 | 10 | 41 | 1 | 4 | 607:D08 @0x4a06c | 614:XCALCTALK |
| 135 | `0x20d1e` | 230 | 5 | 20 | 0 | 5 | 607:D10 @0x4a0ae | 614:XCALCTALK |
| 136 | `0x20e04` | 418 | 7 | 40 | 0 | 4 | 607:D11 @0x4a0e6 | 614:XCALCTALK |
| 137 | `0x20fa6` | 184 | 4 | 16 | 0 | 2 | counts inferred | no shipped descriptor/call |
| 138 | `0x2105e` | 564 | 10 | 53 | 0 | 4 | 607:D13 @0x4a122 | 614:XCALCTALK |
| 139 | `0x21292` | 638 | 13 | 57 | 0 | 6 | 607:D14 @0x4a164 | 614:XCALCTALK |
| 140 | `0x21510` | 254 | 5 | 23 | 0 | 3 | 607:D15 @0x4a1ac | 614:XCALCTALK |
| 141 | `0x2160e` | 170 | 3 | 16 | 0 | 5 | 607:D16 @0x4a1e4 | 614:XCALCTALK |
| 142 | `0x216b8` | 436 | 5 | 36 | 3 | 7 | 607:D17 @0x4a218 | 614:XCALCTALK |
| 143 | `0x2186c` | 634 | 10 | 52 | 3 | 1 | 607:D18 @0x4a250 | 614:XCALCTALK |
| 144 | `0x21ae6` | 268 | 3 | 25 | 1 | 4 | 607:D19 @0x4a292 | 614:XCALCTALK |
| 145 | `0x21bf2` | 658 | 11 | 63 | 0 | 4 | 607:D20 @0x4a2c6 | 614:XCALCTALK |
| 146 | `0x21e84` | 254 | 5 | 23 | 0 | 1 | 607:D21 @0x4a30a | 614:XCALCTALK |
| 147 | `0x21f82` | 162 | 3 | 15 | 0 | 5 | 607:D22 @0x4a342 | 614:XCALCTALK |
| 148 | `0x22024` | 248 | 4 | 24 | 0 | 1 | 607:D23 @0x4a376 | 614:XCALCTALK |
| 149 | `0x2211c` | 322 | 7 | 28 | 0 | 1 | 607:D24 @0x4a3ac | 614:XCALCTALK |
| 150 | `0x2225e` | 444 | 10 | 38 | 0 | 2 | 607:D25 @0x4a3e8 | 614:XCALCTALK |
| 151 | `0x2241a` | 740 | 18 | 61 | 0 | 3 | 607:D26 @0x4a42a | 614:XCALCTALK |
| 153 | `0x226fe` | 162 | 3 | 15 | 0 | 4 | 607:D28 @0x4a47c | 614:XCALCTALK |
| 154 | `0x227a0` | 310 | 9 | 23 | 0 | 2 | 607:D29 @0x4a4b0 | 614:XCALCTALK |
| 155 | `0x228d6` | 206 | 5 | 17 | 0 | 4 | 607:D30 @0x4a4f0 | 614:XCALCTALK |
| 156 | `0x229a4` | 354 | 7 | 32 | 0 | 1 | 607:D31 @0x4a528 | 614:XCALCTALK |
| 157 | `0x22b06` | 562 | 11 | 51 | 0 | 6 | 607:D32 @0x4a564 | 614:XCALCTALK |
| 158 | `0x22d38` | 326 | 9 | 25 | 0 | 2 | 607:D33 @0x4a5a8 | 614:XCALCTALK |
| 159 | `0x22e7e` | 370 | 8 | 29 | 1 | 1 | 607:D34 @0x4a5e8 | 614:XCALCTALK |
| 160 | `0x22ff0` | 330 | 7 | 29 | 0 | 5 | 607:D35 @0x4a626 | 614:XCALCTALK |
| 162 | `0x2313a` | 184 | 4 | 16 | 0 | 2 | 607:D37 @0x4a662 | 614:XCALCTALK |
| 163 | `0x231f2` | 306 | 7 | 26 | 0 | 5 | 607:D38 @0x4a698 | 614:XCALCTALK |
| 165 | `0x23324` | 200 | 4 | 18 | 0 | 3 | 607:D40 @0x4a6d4 | 614:XCALCTALK |
| 166 | `0x233ec` | 616 | 12 | 56 | 0 | 3 | 607:D41 @0x4a70a | 614:XCALCTALK |
| 167 | `0x23654` | 216 | 4 | 20 | 0 | 2 | 607:D42 @0x4a750 | 614:XCALCTALK |
| 169 | `0x2372c` | 476 | 5 | 41 | 3 | 5 | 607:D44 @0x4a786 | 614:XCALCTALK |
| 170 | `0x23908` | 344 | 8 | 29 | 0 | 1 | 607:D45 @0x4a7be | 614:XCALCTALK |
| 171 | `0x23a60` | 502 | 10 | 42 | 1 | 1 | 607:D46 @0x4a7fc | 614:XCALCTALK |
| 172 | `0x23c56` | 192 | 4 | 17 | 0 | 3 | 607:D47 @0x4a83e | 614:XCALCTALK |
| 173 | `0x23d16` | 388 | 6 | 38 | 0 | 5 | 607:D48 @0x4a874 | 614:XCALCTALK |
| 174 | `0x23e9a` | 356 | 6 | 34 | 0 | 7 | 607:D49 @0x4a8ae | 614:XCALCTALK |
| 175 | `0x23ffe` | 284 | 6 | 25 | 0 | 3 | 607:D50 @0x4a8e8 | 614:XCALCTALK |
| 177 | `0x2411a` | 276 | 4 | 21 | 2 | 4 | 607:D52 @0x4a922 | 614:XCALCTALK |
| 178 | `0x2422e` | 952 | 21 | 79 | 1 | 7 | 607:D53 @0x4a958 | 614:XCALCTALK |
| 179 | `0x245e6` | 682 | 15 | 59 | 0 | 4 | 607:D54 @0x4a9b0 | 614:XCALCTALK |
| 180 | `0x24890` | 186 | 3 | 18 | 0 | 4 | 607:D55 @0x4a9fc | 614:XCALCTALK |
| 181 | `0x2494a` | 278 | 6 | 21 | 1 | 3 | 607:D56 @0x4aa30 | 614:XCALCTALK |
| 182 | `0x24a60` | 338 | 7 | 30 | 0 | 9 | 607:D57 @0x4aa6a | 614:XCALCTALK |
| 183 | `0x24bb2` | 162 | 3 | 15 | 0 | 3 | 607:D58 @0x4aaa6 | 614:XCALCTALK |
| 184 | `0x24c54` | 358 | 9 | 29 | 0 | 2 | 607:D59 @0x4aada | 614:XCALCTALK |
| 187 | `0x24dba` | 280 | 5 | 23 | 1 | 1 | 607:D62 @0x4ab1a | 614:XCALCTALK |
| 188 | `0x24ed2` | 396 | 10 | 32 | 0 | 2 | 607:D63 @0x4ab52 | 614:XCALCTALK |
| 189 | `0x2505e` | 272 | 5 | 22 | 1 | 2 | 607:D64 @0x4ab94 | 614:XCALCTALK |
| 191 | `0x2516e` | 352 | 8 | 30 | 0 | 4 | 607:D66 @0x4abcc | 614:XCALCTALK |
| 192 | `0x252ce` | 438 | 9 | 39 | 0 | 5 | 607:D67 @0x4ac0a | 614:XCALCTALK |
| 193 | `0x25484` | 500 | 10 | 45 | 0 | 3 | 607:D68 @0x4ac4a | 614:XCALCTALK |
| 194 | `0x25678` | 404 | 10 | 33 | 0 | 2 | 607:D69 @0x4ac8c | 614:XCALCTALK |
| 195 | `0x2580c` | 248 | 4 | 24 | 0 | 3 | 607:D70 @0x4acce | 614:XCALCTALK |
| 196 | `0x25904` | 564 | 14 | 46 | 0 | 5 | 607:D71 @0x4ad04 | 614:XCALCTALK |
| 197 | `0x25b38` | 308 | 6 | 28 | 0 | 5 | 607:D72 @0x4ad4e | 614:XCALCTALK |
| 199 | `0x25c6c` | 224 | 4 | 21 | 0 | 3 | 607:D74 @0x4ad88 | 614:XCALCTALK |
| 201 | `0x25d4c` | 404 | 6 | 40 | 0 | 5 | 607:D76 @0x4adbe | 614:XCALCTALK |
| 203 | `0x25ee0` | 634 | 11 | 60 | 0 | 8 | 607:D78 @0x4adf8 | 614:XCALCTALK |
| 207 | `0x2615a` | 200 | 4 | 18 | 0 | 2 | 607:D82 @0x4ae3c | 614:XCALCTALK |
| 210 | `0x26222` | 460 | 10 | 40 | 0 | 4 | 607:D85 @0x4ae72 | no call; 607:D85 retained |
| 211 | `0x263ee` | 56 | 0 | 7 | 0 | 1 | 607:D86 @0x4aeb4 | 614:XCALCTALK |
| 212 | `0x26426` | 88 | 0 | 11 | 0 | 1 | 607:D87 @0x4aee2 | 614:XCALCTALK |


## Script modules

76 modules, 1195 words — 469 colon definitions, 533 variables, 193 constants.
Every module's declared number equals its slot, and every colon body
disassembles under the game's own kernel table with no unknown ordinal and ends
on `##`. The numbering is in the [module map](module-map.md).

## See also

- [Module map](module-map.md) — what each module does
- [Game structure](game-structure.md) — what they add up to
- [The DATA container](../../motion16/formats/container.md) — the format, across the five 16-bit games
- [Resource inventory (Jeff Jet - Abenteuer InfoHighway)](../jeffjet/inventory.md) — two volumes, packed
- [Resource inventory (Die Enviro-Kids greifen ein)](../enviro/inventory.md) — one volume, plain

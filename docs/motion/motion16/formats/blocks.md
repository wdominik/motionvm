[← Documentation index](../../README.md)

# Blocks

*MOTION 16-bit — the engine as shipped in `ENVIRO.EXE` with Die Enviro-Kids greifen ein, in `HPPLAY.EXE` with Jeff Jet - Abenteuer InfoHighway, in `BMZ.EXE` with Hilfe für Amajambere, in `STERN.EXE` with Falsches Spiel mit Eddie M. and in `LL.EXE` with Victor Loomes – Das Spiel, which are older builds of the same player. What is measured here is measured on Die Enviro-Kids greifen ein's files unless a sentence names another game. The 32-bit engine is documented under [MOTION 32-bit](../../README.md#motion-32-bit).*

A BLK item is untyped binary data: the engine hands it to the script with
`GET` or plays it with `STARTTUNE`, and what it means is decided by who asks
for it. The 130 occupied blocks of Die Enviro-Kids greifen ein fall into three
families, told apart by
id range and by what the scripts do with them.

## Music — ids 1–5 and 7–11

Ten blocks, 9 017 to 39 387 bytes, each beginning with the ASCII tag
`MTCVTS PSM 2.00\0`. These are **PSM 2** modules — the Parsec sound
system, played through `MUSADL.DRV` — not HMI songs. Id 6 is empty.

`STARTTUNE ( loop n -- )` plays block `n`; its handler (`ENVIRO.EXE` file
`0xbf89`) formats the id through the same `#F0R3i.blk` template the saves
use — `008.blk` for block 8 — loads that item into a fixed buffer and
hands it to the resident driver — `MUSADL.DRV`, loaded whole at start-up
when the sound configuration names an Ad Lib port. The module's sections,
the driver's sequencer and its OPL back-end are read and rebuilt: see
[PSM 2 music](psm-music.md).

## Dialogue fields

These are headerless tables loaded with `GET` by module 614's `->DIAL` in
Die Enviro-Kids greifen ein, Jeff Jet and Falsches Spiel mit Eddie M. The
module-607 descriptor supplies the block id at +14, answer count A at +4,
line count L at +6 and declared branch count at +8. The consumer resolves
the descriptor through `_ORDER+BE` and the field through `_ORDER+C0`:

| Player | Dialogue consumer | Table boundaries | Branch stride |
|---|---|---|---|
| `ENVIRO.EXE` | `0d34:0ed9` | `0d34:0f25–0f59` | `0d34:0fd0`: multiply by 26 |
| `HPPLAY.EXE` | `0d03:0d3d` | `0d03:0d89–0dbd` | `0d03:0e34`: multiply by 26 |
| `STERN.EXE` | `0cd3:0cdb` | `0cd3:0d27–0d5b` | `0cd3:0dd2`: multiply by 26 |

Each boundary routine multiplies descriptor +4 by 14 and +6 by 8. The
physical size is **14 × A + 8 × L + 26 × B**, with no two-byte prefix:

| Region | Record layout |
|---|---|
| A answers, 14 bytes each | +0 node; +2 next-answer index; +4 name in ten-byte storage |
| L lines, 8 bytes each | +0 text number; +2 text-table id; +4 next node; +6 flags, bit 0 selects the speaker |
| B branches, 26 bytes each | +0 name[9]; +9 answer/word name[9]; +18 kind; +20 target; +22 auxiliary storage; +24 next node |

| Game | Occupied blocks | Count | A / L / physical B | Total bytes |
|---|---|---:|---|---:|
| Die Enviro-Kids greifen ein | 116, 125–129, 131–180 | 56 | 601 / 2058 / 185 | 29 688 |
| Jeff Jet | 125–182 | 58 | 3233 / 5159 / 206 | 91 890 |
| Falsches Spiel mit Eddie M. | 101–108, 125–159 | 43 | 576 / 1795 / 211 | 27 910 |

All lengths reconcile with the physical regions. Two qualifications matter:

- Enviro block 174 is 328 bytes: A=6, L=24, **two** branches, although
  `607:dial50` declares one at +8. The branches start at block +`0x114`;
  line 17's next node at +`0xe0` is 2001 and names the second branch,
  `DODIAL50`. The consumer indexes branches by node minus 2000, without
  using descriptor +8 as a bound (`0d34:0fc8–0fdc`, `0d34:14c8` onward).
  A reader must not truncate this field to the declared branch count.
- Jeff Jet blocks 163, 165, 167 and 174 have no retained descriptor. Their
  A/L/B partitions — 10/46/2, 10/25/7, 3/15/0 and 6/16/3 — are inferred
  from named answer runs, consecutive text IDs in tables 63/65/67/74 and
  the branch tails. The other 54 match their descriptors exactly. These
  four remnants are included in the totals; no live loader is established.

The first u16 belongs to the first answer, or to the first line when A=0.
None of Jeff Jet's 58 field-leading words is `0xFFFF`; they are 1–9.
`0xFFFF` at **answer +2** terminates the answer chain: `HPPLAY.EXE
0d03:114c–1156` loads that link and `0d03:116a–1174` tests it. For example,
Jeff Jet block 125 starts with node 2; its third answer's link at +`0x1e`
is `FFFF`. Blocks 147–151 and 171 have `FFFF` already at the first
answer's +2; their actual leading nodes are 1, 9, 2, 2, 1 and 5. A two-byte-prefix reading mistakes the link for a record's
first word. A next **node** of `FFFF` instead ends the conversation
(`0d03:0ecc–0f1f`, finish routine `0d03:0cff–0d3c`).

Names such as `D1_1`, `G_MISC` and `I_MISC` identify dialogue answers, not
walk cycles. `GETANIM` and `PUTANIM` handle saved display state in `.anm`
files (`ENVIRO.EXE 08f4:0347` names `#F0R3i.anm`), independently of these
BLK fields. The [game inventories](../../games/enviro/inventory.md#blocks)
record the title-specific exceptions.

Victor Loomes has **no corresponding BLK range**: its occupied blocks are
music and location/transit tables. Its dialogue is in the scripts;
`608:SET_ANSWER` indexes six-byte records with `1- 6 * _ANSWER @+`, reads
text/table/next at +0/+2/+4 and calls `SDTXT`/`SDBL` (`LL.EXE 0104:182b`,
`0104:1d1c`). The later 14/8/26-byte layout must not be assigned to it.

## Hilfe für Amajambere — dialogue fields, ids 125–212

This game's 70 blocks in the range are **dialogue field tables**, loaded by
module 614's `->DIAL` with `GET`, not by GETANIM. Module 607's dialogue
records supply the block id at +14 and counts at +4/+6/+8. The original
locates the line table after `14 × answer_count` bytes and the branch table
after another `8 × line_count` (`BMZ.EXE 0d31:0d8b–0dbd`); branch records
are 26 bytes (`0d31:0e3e`). There is no two-byte prefix. The first word is
the first answer's node, or the first line's text id in the two blocks with
zero answers. All 70 lengths reconcile exactly with these three regions;
the [per-block inventory](../../games/hfa/inventory.md#dialogue-field-tables)
records their consumers, counts and unused remnants. The sibling layouts
are established independently from their players above.

## Per-location tables — ids 200+N, 400+N, 600+N, 800+N

For every location N (1–15 and 17) four blocks exist, all loaded by
`INCLLOC` with `GET ( nbytes dest-addr block-id -- )` into arrays that live
in module 601:

| Block | Destination | Size | Layout |
|---|---|---:|---|
| 200+N | `_LDITEM` — the hotspot/item table | 1120 | `A_LDITEM` = 35 records of `S_LDITEM` = 32 bytes. The script's accessor words name the fields: `X1` +0, `Y1` +2, `X2` +4, `Y2` +6 (a rectangle in world coordinates), `TEXT` +8, `ITEXT` +10, `DR` +12, `DX` +14, `DY` +16, `EXIT` +18, `FITEM` +20, `MX` +22, `MY` +24, `DIR` +26, `ORDER` +28, two bytes spare |
| 400+N | `_ROUTE` — walk routes | 452 | `u16 count` (1–14 across the sixteen locations), then `A_ROUTES` = 25 records of `S_ROUTES` = 18 bytes: a segment `x1 y1 x2 y2` and five `u16` link fields padded with `0xFFFF`. Entries past the count are mostly zero; six blocks keep one to four stale records there |
| 600+N | `_XROUTE` — extended routes | 300 | 25 records of `S_XROUTES` = 12 bytes, six `u16` each; the third and fourth are large (320–1120) and read as scaled values |
| 800+N | `_KLICKAREA` — click areas | 182 | `u16 count` (1–10), then `A_KLICKAREA` = 18 records of `S_KLICKAREA` = 10 bytes: `x1 y1 x2 y2 kind`. Every rectangle of every block is ordered (`x1 ≤ x2`, `y1 ≤ y2`) and lies within 0–627 horizontally and 0–155 vertically |

The record sizes and counts are the game's own: `S_LDITEM`, `A_LDITEM`,
`S_ROUTES`, `A_ROUTES`, `S_XROUTES`, `S_KLICKAREA` and `A_KLICKAREA` are
constants in module 601, and each block is exactly `count × size` (plus the
two-byte count where there is one). The item field names come from module
603's accessors `->LDX1` … `->LDORDER`, which store at `.LDITEM. + offset`.
A second, in-memory table `_FITEM` — `A_FITEM` = 60 records of `S_FITEM` =
10 bytes with fields `NAME` +0, `ORDER` +2, `GFX` +4, `INFO` +6, `DIR` +8 —
is the inventory, not a block.

Coordinates go past 320 horizontally because rooms are wider than the
320-pixel viewport — the screens scroll (see
[Boot and frame loop](../engine/game-loop.md)). The vertical bound of
155 matches the world/inventory split the control handler applies at
y = 165.

What the route links, the extended-route values and the click `kind` mean
is **open**: these tables are read by the game's Forth (`FSCANITEM`,
`XYWALK`, `PSETWALK`, the click handlers), not by the kernel, so their
meaning is in the scripts and not in `ENVIRO.EXE`.

## Other blocks

Block 1 sits in the music range; there is no block 0 and nothing between 12
and 115, 181 and 200, or above 817 beyond the per-location ranges. Every
occupied block belongs to one of the three families above.

## Open questions

- Why Enviro block 174's descriptor declares one branch while its field and
  consumer use two, and why Jeff Jet retains four fields without descriptors.
  The layouts and runtime indexing are established; their authoring history
  is not. See the [open-question ledger](../../open-questions.md#motion-16-bit).
- The route links, the extended-route fields and the click `kind`; what `DR`, `DX`/`DY`, `EXIT` and `ORDER` of an item record select.

## See also

- [The DATA container](container.md) — the BLK segment (ids 0–999)
- [PSM 2 music](psm-music.md) — the music blocks' format and their driver
- [Boot and frame loop](../engine/game-loop.md) — `INCLLOC`, which loads the per-location tables
- [Game structure](../../games/enviro/game-structure.md) — the id recipes per location
- [Blocks (MOTION 32-bit)](../../motion32/formats/blocks.md) — the 32-bit engine's counterpart, where the records are mapped

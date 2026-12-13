[← Documentation index](../../README.md)

# Flag map

*Crazy Circus (1995) — `CRAZY.EXE`, read from the disassembly ([conventions](../../README.md#addresses)).*

The program uses 186 distinct sites in `0x68xxx`. A save includes the
`0x3B8` bytes starting at `0x68ED0`. Some fields here control a single
door. Others carry state between rooms, including the chapter and the
lock that keeps room actions out of a dialogue.

## Common fields and the Sparkasse street

| Data operand | Meaning |
| --- | --- |
| `0x68ed0` | Zero at boot |
| `0x68ed1` | Zero at boot |
| `0x68ed2` | Music and sound effects enabled |
| `0x68ed6` | Text and speech mode, subtitle box below 2 |
| `0x68edf` | `BANANE` debug mode |
| `0x68ee0` | Chapter, copied to `0x68EF8` after a withdrawal request |
| `0x68ee1` | Dialogue lock |
| `0x68ee2` | Active `0x13E78` scene ID |
| `0x68ef2` | Complete ATM PIN submission count |
| `0x68ef3` | ATM phase |
| `0x68ef9` | Location 1, Sparkasse door |
| `0x68efa` | Location 1, car-rental door |
| `0x68efb` | Location 1, Tante Emma door |
| `0x68efc` | Location 1, warden busy |
| `0x68efd` | Location 1, mark picked |
| `0x68efe` | Location 1, bike borrowed |
| `0x68fa0` | Bypass player and inventory checks |
| `0x68fa1` | Bypass player and inventory checks |
| `0x68fa2` | Bypass player and inventory checks |

## The four PIN digits

The PIN occupies four ASCII bytes at `[0x6910A…0x6910D]`, zero at boot.
Only `0x1A5A0` writes them. It formats two DOS time bytes with `sprintf`,
using `%d%d`, `%d0%d`, `0%d%d` or `0%d0%d`, and copies the first four
characters. Two paths call it.

- At cursor selection (`0x1A6E8`), `0x1ADB1` calls it if a local first-time
  flag is clear.
- In location 0, `0x1CFC2` calls it after `0x13E78(0x8F)` if `[0x68EF4]`
  is set in the ATM and card sequence.

The `BANANE` debug command displays the digits at `0x1A530` with
`sprintf("%c%c%c%c", …)` and the line player. At the [ATM](atm.md), Enter
compares the four bytes with the digits at `0x6929A…D`. The counter at
`0x68EF2` increments on every complete submission, including a correct PIN.

## Writes by location

Each row lists the values written to one operand and the comparison pairs
near the writes. A pair gives the last `cmp edi` (slot) and `cmp esi`
(cursor) in instruction order. A dash means no preceding comparison for
that register. The pairs are clues to the branches, not a list of the
clicks that reach them.

### Location 0

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68ef4` | 1, 0 | (8, 43), (9, 6) |
| `0x68ef7` | 0, 1 | (–, –), (5, 6) |

### Location 1

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68ef9` — Sparkasse door in location 1 | 0, 1 | (–, –), (2, 6) |
| `0x68efa` — location 1, car-rental door | 0, 1 | (–, –), (4, 6) |
| `0x68efb` — Tante Emma door in location 1 | 0, 1 | (–, –), (6, 5) |
| `0x68efc` — location 1, warden busy | 1 | (12, 5) |
| `0x68efd` — location 1, mark picked | 1 | (7, 6) |
| `0x68efe` — location 1, bike borrowed | 1 | (9, 6) |
| `0x68f35` | 5 | (–, –) |
| `0x68f63` | 1 | (–, –) |
| `0x68f9c` | 0 | (9, 7) |

### Location 2

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68eff` | 0, 1 | (–, 6), (7, 6) |
| `0x68f00` | 1 | (2, 6) |
| `0x68f01` | 1, 2, 3 | (4, 5) |
| `0x68f02` | 1 | (4, 64) |

### Location 3

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f03` | 0, 1 | (5, 6), (9, 6) |
| `0x68f04` | 1, 0 | (9, 6) |
| `0x68f05` | 1, 0 | (9, 5), (9, 6) |
| `0x68f06` | 1 | (9, 5) |
| `0x68f07` | 1 | (9, 6) |
| `0x68f08` | 1 | (3, 6) |

### Location 4

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f01` | 4 | (–, –) |
| `0x68f09` | 0, 1 | (–, –), (1, 6) |
| `0x68f35` | 7 | (4, 6) |
| `0x68f62` | 1 | (4, 7) |
| `0x68f64` | 1 | (4, 7) |
| `0x68f69` | 1 | (–, –) |
| `0x68f70` | 10 | (–, –) |
| `0x68f71` | 5 | (5, 4) |
| `0x68f7b` | 1 | (4, 6) |

### Location 9

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f0a` | 0, 1 | (–, 94), (6, 5) |
| `0x68f0b` | 0, 1 | (–, 94), (8, 6) |
| `0x68f0c` | 0, 1 | (–, 94), (10, 6) |
| `0x68f0d` | 1 | (14, 6) |
| `0x68f2f` | 0 | (–, 94) |
| `0x68f35` | 7 | (15, 6) |
| `0x68f7c` | 1 | (15, 6) |
| `0x68f99` | 1 | (14, 6) |

### Location 10

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f0e` | 0, 1 | (–, –), (4, 6) |
| `0x68f0f` | 0, 1 | (–, –), (6, 5) |
| `0x68f10` | 0, 1 | (–, –), (1, 6) |
| `0x68f11` | 1 | (–, –) |
| `0x68f12` | 0, 1 | (–, –), (2, 6) |
| `0x68f13` | 1, 0 | (2, 6) |
| `0x68f14` | 0, 1 | (–, –), (1, 6), (2, 6) |
| `0x68f15` | 1, 0 | (–, –), (2, 6) |
| `0x68f16` | 1, 0 | (–, –), (1, 6), (2, 6) |
| `0x68f35` | 7 | (8, 6) |
| `0x68f71` | 2, 3 | (–, 5), (–, 46) |
| `0x68f73` | 10 | (12, 6) |
| `0x68f7d` | 1 | (8, 6) |

### Location 11

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f17` | 1 | (15, 6) |
| `0x68f18` | 0 | (4, 35) |
| `0x68f19` | 1, 2 | (94, 72), (15, 6) |
| `0x68f72` | 15, 14 | (2, 6), (15, 6) |

### Location 12

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f1a` | 1 | (–, 5) |
| `0x68f66` | 1, 3 | (–, 5), (13, 40) |
| `0x68f6d` | 3 | (16, 3) |
| `0x68f9c` | 0 | (16, 6) |

### Location 13

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68ef6` | 1 | (5, 6) |
| `0x68f01` | 5 | (5, 6) |
| `0x68f35` | 6 | (5, 6) |
| `0x68f69` | 2 | (–, –) |
| `0x68f6a` | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13 | (5, 6) |
| `0x68f6b` | 1, 2, 3, 4, 5, 6, 7, 8 | (5, 6) |
| `0x68f6c` | 1, 2, 3, 8 | (5, 6) |
| `0x68f6d` | 1, 2 | (5, 6) |
| `0x68f6e` | 10 | (5, 6) |
| `0x68f71` | 10 | (5, 6) |
| `0x68fad` | 1, 0 | (–, –), (5, 6) |

### Location 14

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f1b` | 0, 1 | (–, –), (2, 6) |
| `0x68f1c` | 1 | (–, 5) |
| `0x68f1d` | 0, 1 | (–, –), (3, 6) |
| `0x68f6c` | 4, 5 | (–, –), (7, 6) |
| `0x68fad` | 1 | (–, 5) |

### Location 15

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f1e` | 1, 0 | (–, 92), (4, 6) |
| `0x68f72` | 3 | (10, 79) |
| `0x68f96` | 1, 2 | (6, 7), (7, 5) |

### Location 16

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f20` | 0, 1 | (–, –), (4, 6) |
| `0x68f21` | 0, 1 | (–, –), (6, 5) |
| `0x68f22` | 1 | (2, 6) |
| `0x68f35` | 2, 1 | (11, 6) |
| `0x68f50` | 4 | (12, 5) |
| `0x68f9c` | 0 | (11, 6) |
| `0x68fa4` | 1 | (11, 6) |
| `0x68fa8` | 1 | (–, –) |

### Location 17

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f23` | 0, 1 | (–, 6) |
| `0x68f24` | 0, 1 | (1, 6), (13, 6) |
| `0x68f25` | 0 | (3, 6), (4, 6), (4, 17), (5, 29) |
| `0x68f4b` | 20 | (2, 6) |
| `0x68f50` | 1 | (16, 6) |
| `0x68f5a` | 7 | (6, 20) |
| `0x68f72` | 9, 10, 8 | (3, 4), (3, 6), (4, 6), (4, 17), (5, 29) |
| `0x68f94` | 1 | (10, 24) |
| `0x68f95` | 1 | (11, 6) |
| `0x68f9c` | 0 | (13, 6) |

### Location 18

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f26` | 1 | (6, 71) |
| `0x68f27` | 0, 1 | (9, 6), (13, 6) |
| `0x68f71` | 4 | (–, –) |

### Location 19

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68ef9` — Sparkasse door in location 1 | 0 | (10, 6) |
| `0x68f11` | 0 | (10, 6) |
| `0x68f28` | 2, 1 | (–, –), (10, 6) |
| `0x68f29` | 0, 1 | (7, 6) |
| `0x68f30` | 10, 11, 12, 13 | (–, –), (10, 6) |
| `0x68f67` | 4 | (–, –) |
| `0x68f72` | 1 | (–, –) |
| `0x68f73` | 1 | (–, –) |
| `0x68f74` | 1, 2 | (–, –), (4, 6) |
| `0x68f82` | 1 | (–, –) |
| `0x68fa9` | 1 | (–, –) |
| `0x68faa` | 1 | (–, –) |

### Location 20

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f17` | 2, 3, 5 | (92, –), (8, 7) |
| `0x68f2a` | 1 | (10, 6) |
| `0x68f2b` | 1, 2 | (1, 5), (4, 6) |
| `0x68f2c` | 1 | (2, 6) |
| `0x68f2d` | 1 | (3, 6) |
| `0x68f2e` | 1, 0 | (92, –), (8, 6), (8, 7) |
| `0x68f2f` | 1, 4, 2, 5 | (92, –), (8, 7) |
| `0x68f71` | 1, 9 | (1, 5), (9, 49) |
| `0x68f72` | 16 | (92, –) |

### Location 21

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f30` | 72, 3, 4, 5, 6, 7, 8, 9, 58, 2 | (–, 95), (11, 7) |
| `0x68f31` | 0, 1 | (–, 95), (11, 6) |
| `0x68f35` | 4 | (11, 7) |
| `0x68f69` | 3 | (–, 95) |
| `0x68fa7` | 1 | (12, 6) |

### Location 22

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f30` | 64, 1 | (9, 6) |
| `0x68f32` | 1 | (9, 6) |
| `0x68f35` | 3 | (9, 6) |
| `0x68f71` | 6 | (10, 5) |
| `0x68f73` | 2 | (11, 5) |
| `0x68fac` | 1 | (9, 6) |

### Location 23

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f25` | 1, 0 | (4, 28), (2, 6) |
| `0x68f33` | 0, 1 | (11, 6), (2, 6) |
| `0x68f35` | 2 | (3, 6), (2, 6) |
| `0x68f73` | 3, 4 | (4294967295, 21), (4, 28) |
| `0x68f9c` | 0 | (2, 6) |

### Location 24

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f37` | 1 | (2, 6) |
| `0x68f38` | 1, 3, 2 | (7, 6), (16, 75), (14, 6) |
| `0x68f39` | 1 | (3, 6) |
| `0x68f72` | 6, 4 | (1, 5), (1, 18) |

### Location 25

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f3a` | 0, 1 | (9, 6), (1, 6) |
| `0x68f3b` | 1 | (1, 6) |
| `0x68f73` | 5 | (4, 6) |
| `0x68f97` | 1 | (3, 5) |

### Location 26

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68ef6` | 2, 3 | (–, –), (1, 5) |
| `0x68ef9` — Sparkasse door in location 1 | 1 | (1, 34) |
| `0x68f3d` | 0, 1 | (–, –), (10, 6) |
| `0x68f72` | 12 | (1, 5), (1, 23) |
| `0x68f9a` | 1 | (2, 6) |

### Location 27

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f3f` | 1 | (–, 73) |

### Location 28

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f40` | 1, 0 | (3, 6) |
| `0x68f9c` | 0 | (4, 6) |

### Location 29

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f41` | 0, 1 | (9, 6) |
| `0x68f42` | 1 | (11, 6) |
| `0x68f43` | 1, 2, 3, 0 | (–, –), (11, 6) |
| `0x68f44` | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 | (11, 6) |
| `0x68fa3` | 1 | (4, 6) |

### Location 30

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f46` | 1 | (–, 37) |
| `0x68f47` | 0, 1 | (–, –), (5, 6), (6, 4), (9, 4) |
| `0x68f71` | 8 | (3, 6) |

### Location 31

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f18` | 1 | (1, 45) |
| `0x68f48` | 0, 1 | (–, –), (4, 6) |
| `0x68f49` | 0, 1 | (–, –), (6, 5) |
| `0x68f4a` | 0, 1 | (–, –), (5, 1) |

### Location 32

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f4b` | 1, 15, 10 | (–, 28), (10, 4), (11, 6), (12, 6) |
| `0x68f4c` | 0, 1 | (13, 6), (3, 6) |
| `0x68f5a` | 99 | (–, –) |
| `0x68f72` | 11 | (3, 6) |

### Location 33

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f4d` | 0, 1 | (4, 6), (7, 6) |
| `0x68f4e` | 1 | (10, 6) |
| `0x68f9b` | 1 | (2, 68) |

### Location 34

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f25` | 0, 1, 2, 3 | (13, 6), (4, 6) |
| `0x68f50` | 2, 3 | (7, 27), (6, 7) |
| `0x68f51` | 0, 1 | (11, 27), (12, 6), (4, 6) |
| `0x68f52` | 0 | (3, 5) |
| `0x68f53` | 2, 1 | (4, 6) |
| `0x68f72` | 13 | (7, 27) |
| `0x68f73` | 6 | (2, 62) |

### Location 35

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f54` | 0, 1 | (–, –), (1, 6) |
| `0x68f55` | 0, 1 | (–, –), (3, 6) |
| `0x68f71` | 5 | (7, 4) |

### Location 36

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f56` | 0, 1 | (5, 6), (5, 7) |
| `0x68f71` | 7 | (5, 7) |

### Location 37

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f57` | 1, 2 | (–, 5) |
| `0x68f58` | 0, 1 | (–, –), (2, 6) |

### Location 38

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f59` | 0, 1 | (5, 6), (5, 7) |
| `0x68f5a` | 1, 2, 3, 4, 5 | (–, 5), (5, 7) |
| `0x68f72` | 5, 7 | (–, 5) |

### Location 39

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f5b` | 0, 1 | (–, –), (5, 6) |

### Location 40

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f5d` | 3, 0, 2 | (3, 6), (4, 6) |

### Location 41

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f5e` | 0, 1 | (–, –), (1, 6) |
| `0x68f5f` | 0, 1 | (–, –), (3, 6) |

### Location 42

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f74` | 7 | (–, –) |
| `0x68f75` | 1 | (–, –) |
| `0x68f76` | 1 | (–, –) |
| `0x68f77` | 1 | (–, –) |
| `0x68f78` | 1 | (–, –) |
| `0x68f79` | 1 | (–, –) |
| `0x68f7a` | 1 | (–, –) |
| `0x68fa5` | 1 | (–, –) |

### Location 43

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68f11` | 1 | (6, 59) |
| `0x68f60` | 0, 1 | (5, 6), (5, 7) |
| `0x68f61` | 1, 2, 3 | (1, 5), (1, 38), (6, 59) |
| `0x68f74` | 3, 4, 5 | (1, 5), (1, 38), (6, 59) |

### Location 45

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68ef2` — complete ATM PIN submission count | 0 | (–, –) |
| `0x68ef3` — ATM phase | 0, 1, 2, 3 | (–, –), (–, 6) |

### Location 47

| Data operand | Values written | Last comparisons (slot, cursor) |
| --- | --- | --- |
| `0x68edf` — `BANANE` debug mode | 1 | (12, 8) |
| `0x68f67` | 5 | (–, 83) |
| `0x68f82` | 1 | (–, 83) |
| `0x68f98` | 1, 0 | (–, 12) |
| `0x68f9c` | 0, 1 | (–, 83) |
| `0x68f9d` | 1 | (–, 83), (–, 10), (–, 12) |
| `0x68f9e` | 1, 2 | (–, 83) |
| `0x68f9f` | 0 | (–, 83) |
| `0x68fa0` — bypass player and inventory checks | 1, 0 | (–, 12) |
| `0x68fa1` — bypass player and inventory checks | 1, 0 | (–, 83) |
| `0x68fab` | 1 | (–, 12) |

## See also

- [ATM](atm.md) — PIN submission and the phases of location 45
- [Save files](../../formats/saves.md) — the flags block and fields that share it
- [Location handlers](locations/lines.md) — line calls by room and handler

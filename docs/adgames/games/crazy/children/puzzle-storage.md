[← Documentation index](../../../README.md)

# The sliding puzzle's first board and save file

*Crazy Circus (1995) — `CRAZY.EXE` and `SUB2/PUZZLE.EXE`, read from their disassembly and the shipped `OLD.PUZ` ([conventions](../../../README.md#addresses)).*

The CD already contains `SUB2/OLD.PUZ`. The parent starts the puzzle in `SUB2`
with argument `1`, so a first launch can take the same path as a resumed game.
The child opens the file in its current directory.

## Starting in `SUB2`

In `CRAZY.EXE` the code and data objects begin at file offsets `0x24000` and
`0x5E000`. The branch for launcher index 1 at `0x1AF9D` passes object-2
displacement `0x4A2A4` (`sub2`) to `0x466F3`. This helper changes directory at
`0x466F8` with `INT 21h`, `AH=3Bh`. The caller formats `puzzle.exe` and argument
`1` from strings at displacements `0x4A2B0` and `0x4A2AC`.

In `SUB2/PUZZLE.EXE` the two objects begin at file offsets `0x3800` and
`0x8800`. Its data object starts at `0x20000`. The child's SHA-256 is
`3d091fcda24f0e1ac3d5a79b9bb4947827c2f91efd872bf35f0cf4de7119158c`.

## Reading the board

The filename `old.puz` and the modes `rb` and `wb` are at data offsets `0x3AC`,
`0x3A4` and `0x3A8` in `PUZZLE.EXE`.

| Child address | Action |
| --- | --- |
| `0x11321..0x11330` | Parse argument 1, store its byte and select the resume path |
| `0x11332..0x11347` | Open `old.puz` in mode `rb` and test the stream pointer |
| `0x11349..0x11361` | Read 16 bytes, ignore the count and close the stream |
| `0x11366..0x11389` | Scan columns, then rows, keeping the last position of tile 15 |
| `0x1138B..0x113AF` | For argument zero or a null stream, draw one random value modulo five and copy the corresponding initial board |

The LE fixup on operand `0x13378` points to object 2 + `0x13378`, address
`0x33378`. This puts the board outside the initialized page, in zero-filled BSS.
A successful open of an empty or short file leaves zeros in the unread cells.
The loader ignores bytes beyond the first 16. Only a failed open takes the
random path with argument 1.

The 16 bytes in the shipped `OLD.PUZ` match level zero.

```text
01 00 0d 07 05 0f 09 02 0c 0b 0e 03 06 04 08 0a
```

## What the next launch sees

Cancellation at `0x11809..0x11822` calls the save routine before the fade. At
`0x112AC..0x112E6` the child writes the current 16 bytes with mode `wb`. It
fades, restores the machine state and returns 2. A later launch with argument 1
reads that board.

The solved branch at `0x1172A..0x117A2` waits, fades, restores the machine state
and returns 1 without writing the file.

## See also

- [Departures](../../../departures.md#files) — the puzzle's board is saved beside the slots
- [Sliding puzzle](puzzle.md) — initialization, tile movement and cancellation
- [Minigame launcher](launcher.md) — how the parent selects the program
- [File inventory](../files.md) — the files in `SUB2`
- [Documentation index](../../../README.md) — the adgames family

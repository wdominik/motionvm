[← Documentation index](../../../README.md)

# Location 35 — the chapter 2 city street

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The circus entrance leads to this street on side 1 in chapter 2. From here the
bank is room 0, the shop is room 36 and the way back to the circus is room 5.
The return crossing can start the sliding puzzle.

## Dispatch and room data

The two dispatch tables have 48 entries each. Index 35 in the click table at
`0x3F968` selects `0x3FC47..0x3FC55`, which calls `0x35F88`. Entry and clicks
occupy `0x35F88..0x363D0` with three bytes of padding at the end. In the frame
table at `0x3FCF4` index 35 selects the shared `pop ebp` and `ret` at
`0x3FF2A..0x3FF2C`. All ranges have exclusive ends.

There is no room-specific frame update. The empty routine at `0x363D0..0x363D8`
has no entry in the frame table. The adjacent handler at `0x363D8` and frame
routine at `0x36638` belong to room 36.

Palette ID 36 names `loc32.pal`, the background is BMS index 35 and the music is
`ZOFF05.XMI`. The selector-2 walk record at `0x82CEE` starts at `(109,85)`.
Slots 0–8 use polygons 375–383. Slots 9–16 are absent and player slot 17 has
disabled polygon 485. Flag offsets below count from `D[68ED0]`.

## Entry and clicks

Entry clears bank-door flag `0x84`, hides `0x51`, clears shop-door flag `0x85`
and hides `0x52`. It calls room music and then walk-in. It sets no local timer
and starts no scene.

The busy list at `0x86728` holds only −1, count 1. Only the shared arrival, walk
and swap deadlines block clicks. The handler sets colors `(E0,99,80)` after that
check.

Each handled slot has default Talk and its own Look branch. Slots 0, 2, 4, 5, 6,
7 and 8 have default Use. Other combinations outside the table do nothing.

| Slot | Walk | Use |
| ---: | --- | --- |
| 1 | Room 0, side 1 if `0x84 != 0` | Toggle flag `0x84` and object `0x51` |
| 3 | Room 36, side 1 if `0x85 != 0` | Toggle flag `0x85` and object `0x52` |
| 7 | Room 5, side 2 unless the puzzle starts | Default |

Either door closes with sound 2 and opens with sound 3. Walk does nothing at a
closed door. Look at slot 6 uses the literal `694.VOC` at `D[51088]`, without
the `SP` prefix of the neighboring lines. Playback depends on the lookup of that
exact name.

## The puzzle on the way back

The Walk branch for slot 7 at `0x36133` tests four bytes together. Progress
`0xA1` must equal 4, chapter `0x10` must equal 2, flag `0x4C` must equal 1 and
completion byte `0x249` must equal 0. If any test fails, the ordinary walk to
room 5 on side 2 proceeds without a launch.

At `0x3616C` the call `0x1AF4C(1)` starts `SUB2/PUZZLE.EXE` with argument `1`.
The launcher occupies `0x1AF4C..0x1B24E`. It writes `0x249=1` at `0x1AF5B`
before the child starts, so at this point the byte records an attempt. After the
launcher restores the room, execution resumes at `0x36171`.

| Raw result | Effect |
| --- | --- |
| 1 | Play sound 4 and write `0xA1=5` and `0x249=1` |
| Other | Stop any current sample, play `LACHER.VOC` if the full sound-mode DWORD permits it and clear `0x249` |

Both branches sample the mouse through `0x40342` and keep its button state. They
enter room 5 directly through `0x11FA0` at `0x361E1`. Only the epilogue follows.

## See also

- [Circus entrance](loc-04-08.md) — the same test on the way into town
- [Sliding puzzle](../children/puzzle.md) — play and results
- [Puzzle storage](../children/puzzle-storage.md) — the initial board and `OLD.PUZ`
- [Minigame launcher](../children/launcher.md) — how control returns to the street

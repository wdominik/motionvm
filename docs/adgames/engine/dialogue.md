[← Documentation index](../README.md)

# Listening poses at the end of a dialogue

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../README.md#addresses)).*

When a mouth closes, `CRAZY.EXE` chooses the listening pose from the
speaker byte of the **next** line. It reads that byte before testing the
line count. On the last line of a scene the byte can belong to another
scene.

## The two deadlines

The signed `CMP/JGE` at `0x19C81..0x19C8C` leaves the pose alone while
the mouth deadline is at or beyond the current tick. Once the deadline
passes, `0x19C92..0x19CA6` reads `table + D[68EE6] * 10 + 4`. The cursor
`D[68EE6]` already points one record past the line playing.

- Exactly 1 hides the player's talking head and shows the listening head.
  If there is no listening head, the saved actor takes its place
  (`0x19CAC..0x19CE9`).
- Any other value closes the other character's mouth and shows that
  character's listening or idle sprites (`0x19CEE..0x19D69`).

Only then does `0x19D6E..0x19D8C` test the line deadline and the declared
count, in that order. When the line expires with the cursor at the count,
`0x16DD0` ends the scene. The program never plays an extra line.

## The byte after the last record

Scene `0x4B` starts at `0x84604` and holds eight ten-byte records. The
next speaker byte at `0x84658` is `01`, in the first record of scene
`0x4C`. As Serge speaks the last line of `0x4B`, the mouth routine changes
the player's pose and leaves Serge's talking sprites drawn. For the last
line of `0x4C` it reads `00` at `0x84702` and puts the other character
in the listening pose.

These are selected scenes. Other scenes can also have a nonzero byte
past the end. Scene ids, addresses and bytes are hexadecimal, line counts
decimal.

| Scene | Lines | Adjacent speaker address | Byte |
| --- | ---: | --- | --- |
| `22B` | 12 | `0x83F90` | `01` |
| `22D` | 12 | `0x84050` | `01` |
| `25` | 6 | `0x838EC` | `01` |
| `3F` | 6 | `0x842E8` | `01` |
| `40` | 6 | `0x84324` | `01` |
| `47` | 8 | `0x84494` | `01` |
| `49` | 24 | `0x845B8` | `01` |
| `4B` | 8 | `0x84658` | `01` |
| `48` | 5 | `0x844C6` | `00` |
| `4C` | 17 | `0x84702` | `00` |
| `4D` | 6 | `0x84740` | `00` |
| `4E` | 19 | `0x847FE` | `00` |
| `4F` | 7 | `0x84846` | `00` |
| `50` | 34 | `0x8499C` | `00` |

## See also

- [Serge's room](../games/crazy/locations/loc-22.md) — the two conversations
- [Text and speech](text-and-speech.md) — line playback and subtitle timing

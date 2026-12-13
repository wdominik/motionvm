[← Documentation index](../README.md)

# Default talk and use responses

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

The default talk and failed use handlers each choose one of ten lines. Both use
the centisecond of the DOS time of day. The interrupt-driven game clock plays no
part in the choice.

| Helper | Text table | Voice table | Result |
| --- | --- | --- | --- |
| `0x193A8..0x193FC` | `0x11038`, ten DWORDs | `0x11060`, ten DWORDs | Default talk response |
| `0x19400..0x19454` | `0x11088`, ten DWORDs | `0x110B0`, ten DWORDs | Default use failure |

## Selecting a line

Each handler copies its two tables to the stack and calls `0x46633` once. The
wrapper at `0x46633..0x4664C` issues `INT 21h` with `AH=0x2C`. It stores CH, CL,
DH and DL in destination bytes 0 through 3, giving the hour, minute, second and
centisecond in that order.

At `0x193D9` for talk and `0x19431` for use, the handler zero-extends byte 3
into EDX. A signed `IDIV` by ten gives the row in the **quotient**. For a valid
DOS time the row ranges from 0 to 9. There is no random draw, remainder
selection, second clock read or selector state between calls. The handler passes
the text pointer in EAX and the matching voice pointer in EDX to the line routine
`0x128E4`.

## Pointers and text

The operands that copy the tables have object-1 LE fixups. All 40 pointers in
the four tables have object-2 fixups and lead to NUL-terminated strings. The
channel buffer holds 256 bytes. The text uses CP437, with low control bytes left
to the font and layout routines. Talk row 0 begins `da redet man`. Use row 2
spells the word `figüren`.

## See also

- [Hardware and timing](hardware-time.md) — the game clock and click dispatch
- [Text and speech](text-and-speech.md) — line playback and subtitle channels
- [Documentation index](../README.md) — the adgames family

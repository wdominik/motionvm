[← Documentation index](../README.md)

# The program's architecture

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

A click reaches `0x3FA28` as two numbers, a cursor in `eax` and a hotspot
slot in `edx`. The location selects the handler. Each handler also has an
entry path that puts sprites in place, starts the music and walks the player
in. The picture and the clickable areas have separate tables.

The program uses the 32-bit Watcom calling convention. The first arguments
go in `eax`, `edx`, `ebx` and `ecx`. The callee saves registers with explicit
pushes and pops and returns its result in `eax`.

## Shared state

| Operand | Use |
| --- | --- |
| `[0x6971C]` | Current location, 0–47 for dispatch. The object lookup multiplies it by `0x1B8`. |
| `[0x69102]` | Player object base, added to local IDs below `0x49` (73). It also selects the usual Frank or Jenny speech prefix. |
| `[0x69106]` | Base for placing sprites on entry. The Sparkasse uses offsets 2, 6 and `0xB`. |
| `[0x32F8C]` | Cursor 0–7. Right-click cycles the cursor and `0x1854C` changes between idle and hover. |
| `[0x36B7C]` | Audio context for sample loading and status. This value does not select the protagonist. |
| `[0x69964]` | Tick counter, advanced by the timer interrupt. Sparkasse timers add `0x3C`, `0x14` and `0x6E`. |
| `[0x68ED6]` | Below 2 the line player draws a subtitle box before speech. |
| `[0x68FA0]`, `[0x68FA1]`, `[0x68FA2]` | Any nonzero byte bypasses the player and inventory checks at `0x3FA28`. |
| `[0x697BE]`, `[0x697C2]`, `[0x697AE]` | Any nonzero value makes `0x17BC8` report busy. |
| `[0x68F35]` | Local state. The Sparkasse changes 4 to 5 and starts a timer. |

On the Sparkasse street these flag bytes record the doors, the coin and
the traffic warden, each written by one hotspot slot and verb of the
room's handler ([location 1](../games/crazy/locations/loc-01-sparkasse.md),
[flag map](../games/crazy/flags.md)).

| Operand | Use in location 1 | Slot and verb |
| --- | --- | --- |
| `[0x68EF9]` | The Sparkasse's door open | Slot 2, Use |
| `[0x68EFA]` | The car rental's door open | Slot 4, Use |
| `[0x68EFB]` | The shop's door open | Slot 6, Use |
| `[0x68EFD]` | The coin picked up | Slot 7, Use |
| `[0x68EFC]` | The traffic warden spoken to | Slot 0, Talk |

## From a polygon to a handler

At `0x40080` the caller takes the cursor from `[0x32F8C]` and the slot
from `0x122BC`. The latter scans 18 slots at
`location*72 + slot*4 + 0x550F0`. The word at offset 0 is the polygon ID,
the word at 2 the enable flag. The first enabled polygon hit by `0x12140`
wins. The result is a slot from 0 to 17, or −1. Sparkasse entry writes the
enable word for slot 14 (slot offset `+0x38`).

The other call at `0x1208B` follows the assignment of the new location to
`[0x6971C]`. Its entry path also involves −1 in `edx`. Dispatch at
`0x3FA28` proceeds in this order.

1. With all three lock bytes `0x68FA0..A2` clear, the program calls
   `0x183EC` and `0x18450`. If both succeed it clears the current line,
   opens `0x12E64` and skips room dispatch.
2. It loads `[0x6971C]` into `eax` and returns for values above `0x2F`.
3. The instruction `jmp dword ptr [eax*4 + 0x2F968]` selects a stub from a
   table of code offsets. Each stub passes the slot in `edx` and the
   cursor in `eax` to the location handler.

The handler copies the two signed 32-bit arguments to `esi` (cursor) and
`edi` (slot). Cursor −1 means entry from `0x11FA0`. Entry places sprites
with `0x17B60`, starts music with `0x17A60`, calls `0x19458` for the walk
in and clears local object flags.

On a click a handler can first call `0x17BC8(list, count)` and return if
busy. Sprite IDs such as `0x50` and `0x55` refer to the object table at
`0x7D29C`. For a listed ID below `0x49` the busy check adds `[0x69102]`.
The handler branches on slot, then cursor. Unhandled pairs share an exit,
`0x1D976` on the Sparkasse street.

## Four tools, eight cursor values

The executable leaves the tools unnamed. The routine at `0x1854C` adds or
subtracts 4 when the cursor crosses a polygon. The Sparkasse click paths
use the hover values. The
[street handler](../games/crazy/locations/loc-01-sparkasse.md) and
[pixel overlay](pixel-overlay.md) cover slots 0–13.

| Idle / hover (`eax`, then `esi`) | Tool | Sparkasse action |
| --- | --- | --- |
| 0 / 4 | Walk | `0x195F4` through an open door |
| 1 / 5 | Talk | Default `0x193A8` or the traffic warden on slot 0 |
| 2 / 6 | Use | Toggle doors, pick up the mark |
| 3 / 7 | Look | Building names, `plätscher`, motorcycle, city |

The [default responses](default-responses.md) use parallel text and voice
pointer tables. Talking to scenery (`0x193A8`) draws from ten lines with
`SP1.VOC` through `SP10.VOC` at code offsets `0x1038` and `0x1060`.
An unsuccessful Use (`0x19400`) draws from ten lines with `SP11` through
`SP20` at `0x1088` and `0x10B0`. Both pairs of tables use the index
`rng_byte / 10`. The byte comes from the clock's centiseconds.

## Text and speech

At `0x128E4`, `eax` points to text and `edx` to a VOC filename. Both are
offsets to NUL-terminated strings in object 2. A typical pair is an examine
sentence and `SPnnn.VOC`. The fixup for the text `die sparkasse` identifies
offset `0x4A568` at `0x9A568`.

If `[0x68ED6] < 2`, the line player opens subtitle channel 0 through
`0x40F40`, `0x40EF0`, `0x40FBC` and `0x40E7C(text)`. It tests the filename
with `strlen` and calls `0x12840(voc_name)` for a nonempty name. This plays
the sample. The glyph loops are at `0x40A10` and `0x407EC`. The speech
lookup uses `SPEECH.NDX` and the pattern `sp%d.voc`.

The cursor prompt is `such dir 'nen cursor aus...`. Frank and Jenny have
four starting inventory names each. The walk routine at `0x195F4` refers
to `FRANK.VOC`. The voice routine at `0x19BD4` formats `fr%d_%d.voc`,
`je%d_%d.voc` and `%s%d_%d.voc`.

## Sprites, walking and music

Each location has 110 (`0x6E`) objects in a row of `0x1B8` (440) bytes at
`0x7D29C`. The row index is `[0x6971C]`.

| Offset | Width | Role |
| --- | --- | --- |
| `id*4 + 0` | Word | Type index into `0x55EB8` |
| `id*4 + 2` | Word | Drawn flag, 0 hidden and 1 drawn |

For a positive type and a zero drawn word, `0x13320` takes the object ID
in `eax`, walks 30 six-byte slots at `0x55EB8 + type*180`, loads the BMS
index and sets the drawn word to 1. Placement at `0x17B60` takes the ID in
`eax`, x in `edx` and y in `ebx`. It writes the coordinates into successive
type slots up to an x word of −1. Sparkasse entry places objects 38, 42
and 47 (`[0x69106]` plus 2, 6 and `0xB`) at (53, 64).

The [walk in](walking.md) at `0x19458` uses `location*0x1A + 0x82966` for
x and `location*0x1A + 0x8296A` for y. Location 1 gives (119, 73). The
frame lists are sprite types 12–15 and 25–26. To leave, `0x195F4` takes
the destination in `eax` and side in `edx`, starts a timed walk and leads
to `0x11FA0(dest)`.

Music selection at `0x17A60` copies 44 XMI name pointers from code offset
`0xE10` and plays the [location's entry](../games/crazy/locations/README.md)
indexed by `[0x6971C]`. `ZOFF21.XMI` is absent from `FILES.RSC`.

## Pixels and timing

The main game's 320×200 bitmaps are column-major, with pixel `(x,y)` at
`data[x*height + y]`. The DAC palette has six-bit components. Blitters
`0x4441F`, `0x444B5` and `0x4467F` take packed pixel pointers and handle
the object buffer in RAM and the VGA planes. In the minigames `Init256N`
sets VGA mode 13h and unchains it (Mode X). The plane is `x & 3` and the
offset is `y*80 + x/4`.

The PIN uses two time reads. The game counter is in BSS. At file
offset `0x1F2D7` the relocation bytes
`07 10 CD 01 02 64 99 06 00` resolve the operand at `0x401CD` to
`D[69964]`, at `0xB9964`. Initialized data ends at offset `0x55000` and the
virtual extent is `0x75830`. The file bytes at address `0x69964` therefore
say nothing about the initial counter.

DOS/4G temporarily disables paging during real-mode calls. A measurement
under DOSBox-X needs the physical identity alias and must exclude reads
with paging disabled. Watching only the high linear address can give
spurious changes. The debugger's `VRT` stop marks the frame origin. The
game waits for retrace at port `0x3DA`, so the clock readings identify
intervals without fixing the precise instant a page becomes visible.

## Open questions

What is not yet known about the blitters is recorded in the
[open questions](../open-questions.md#the-program).

## See also

- [Pixel overlay](pixel-overlay.md) — polygon hit testing and sprite placement
- [Sparkasse street](../games/crazy/locations/loc-01-sparkasse.md) — door clicks
- [Text and speech](text-and-speech.md) — subtitle channels and sample playback

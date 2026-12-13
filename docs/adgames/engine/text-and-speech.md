[← Documentation index](../README.md)

# Text and speech

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and measured over the shipped files ([conventions](../README.md#addresses)).*

The line routine `0x128E4` takes text in `eax` and a VOC filename in
`edx`. The call at `0x1C8D1` supplies `eax=0x4A414` for “ein ec-geldautomat”
and `edx=0x4A408` for `SP104.VOC`. The speech mode at `[0x68ED6]`
selects 0 for text alone, 1 for text and speech or 2 for speech alone.

When `[0x68ED6] < 2`, the routine sets up channel 0 with countdown
`0x55`, origin (10, `0x19`), right margin `0x12B` and style 1. It
copies the text with `0x40E7C`. It then tests `strlen(voc)`. Any
nonempty name calls `0x12840(voc)`, even when speech is off.

`0x12840` first stops the preceding sample with `0x42218` on
`[0x32FA0]`. Only if `[0x68ED6] != 0` does it load and start the new
VOC through `0x41F90([0x36B7C])` and `0x42270`.

## Subtitle channels

Four channels at `0x69978` have stride `0x128` (296 bytes). Each starts
with a `0x100`-byte text buffer. The operand at `0x41023` is `D[69978]`.
`eax` holds the channel number 0–3 or −1.

| Offset | Setter | Field |
|---:|---|---|
| `+0x000` | `0x40E7C(ch, str)` | Copy the C string and set `+0x114 = +0x110`. Channel −1 selects whichever of 2 and 3 has the shorter remaining countdown. |
| `+0x100/+0x104/+0x108` | `0x40F70(ch, a, b, c)` | Main glyph, cardinal outline and diagonal outline colors. A negative outline color disables that ring. The line routine leaves boot values 13/9/1. Status and wait lines set `0xE0`/`0x99`/`0x80`. |
| `+0x10C` | `0x40F10(ch, v)` | Font slot for `0x4078C` |
| `+0x110` | `0x40F40(ch, v)` | Countdown seed, `0x55` for a line (85 ticks, about 4.7 s), `0x48` for status |
| `+0x114` | — | Remaining ticks. `0x41070` subtracts one per tick and `0x41004` skips the channel at zero. |
| `+0x118/+0x11C/+0x120` | `0x40EF0(ch, x, y, wrap)` | Origin and right margin. The line routine gets (10, `0x19`, `0x12B`) because Watcom registers `ebx` and `ecx` survive `0x40F40`. |
| `+0x124` | `0x40FBC(ch, v)` | Style. Value 1 selects centering at `0x40A90`. |

Boxes and flags persist between calls. `0x1A118` leaves the flag alone
and `0x1A5A0` leaves the color alone. The item name on the manual check
screen is centered only after the intro credits select centering.

## Line layout

Every frame `0x41004` calls `0x40A90` with `x0, y, text, color` and
stack arguments `p1, p2, wrap, flag`. The running width `linePx` starts
at `x0`. Before adding a word the routine breaks the line if
`linePx + wordPx > wrap`. Thus `wrap` is the **absolute right margin**.
The separating space goes on the line and counts toward its centered
width. Left alignment starts at `x0`. Centering starts at
`x0 + (wrap − linePx)/2`, truncating toward zero.

A line advances by the font height plus one, 12 pixels here. The pair
`\r\n` advances twice. An overlong word first produces a blank line.

## Fonts and glyphs

Initialization loads [`crazy2.fnt` and `crazy3.fnt`](../formats/fonts.md),
both byte-identical to `crazy1.fnt` and 11 pixels high. `crazy4.fnt`
is 9 pixels high. Loader `0x405C0` subtracts one from every file width,
dropping the trailing blank column.

The loaded slots use `D[69E18]` at `0x4060F`. Font selection
`0x4078C..0x407A9` steps by `0x2156` (8 534 bytes) per slot. Each
holds an 80-byte name, three header words, 256 width bytes and 256
glyph slots of 32 bytes each.

| Store | Destination | Selected field |
|---|---|---|
| `0x407B0` | `D[369B0]` | Height |
| `0x407BD` | `D[369B4]` | Second header field |
| `0x407CF` | `D[369B8]` | Last row |
| `0x407DD` | `D[72374]` | Width pointer |
| `0x407E3` | `D[72370]` | Glyph pointer |

`0x40A10(eax=x, edx=y, ebx=str, ecx=color)` takes two more arguments
of −1 on the stack. For each byte before NUL it calls `0x407EC` and
advances x by `width[ch]` from the 256-byte table at `[0x72374]`.
The F5 save menu uses this call for names at x = `0xB9` (185) and
`y = 54 + 10*row`, color `0xFF` when selected and `0xBF` otherwise.

`0x407EC` draws from `[0x72370] + ch * 32` into the column-major buffer
`0x591D0` at offset `(x-1)*200 + (y-1)`. The outline at `x±1` and
`y±1` takes four diagonal passes in color `+0x108` and four cardinal
passes in color `+0x104`. The last call to `0x40580` draws the main
glyph exactly at (x, y).

## Music and effects

Playback uses 32-bit AIL with the `a32*.dll` drivers from `FILES.RSC`
selected by `SOUND.INI`. Music routine `0x17A60` copies 44 pointers from
code offset `0xE10` and calls `0x1273C` for `table[[0x6971C]]`. The
names match the [location table](../games/crazy/locations/README.md).
`ZOFF21.XMI` is absent from `FILES.RSC`. Cursor selection plays
`ZOFF19.XMI`. Pressing `s` calls `0x174DC`, which stops XMI through
`0x41D6C` and can play “jetzt ist aber ruhe hier!”.

Like the speech routine, `0x12888` stops the current sample first. It
uses `[0x68ED2]` and `0x41E4C` for digital effects and walking samples.
The inline intro code also stops the sample unconditionally. The walk
paths and `0x17ADC` skip a busy handle (`0x43F96(handle) == 2`), so
footsteps never interrupt speech.

`0x17ADC(eax=index)` copies 21 pointers from code offset `0xEC0`. It
plays `table[eax]` through `0x41E4C` if `[0x68ED2] != 0` and
`0x43F96(handle) != 2`. The Sparkasse door calls `0x17ADC(2)` or
`0x17ADC(3)`. Pickup uses index 1.

| Index | File in `FILES.RSC` |
|---:|---|
| 0, 1 | `KUCKUK.VOC` |
| 2 | `DOOR2.VOC` |
| 3 | `DOOR.VOC` |
| 4 | `APPLAUS.VOC` |
| 5 | `STAN.VOC` |
| 6 | `POLAROID.VOC` |
| 7 | `DUCK.VOC` |
| 8 | `SHUBLADE.VOC` |
| 9 | `SHUBLAD2.VOC` |
| 10 | `TUSCH.VOC` |
| 11 | `MONSCRTH.VOC` |
| 12 | `PROPF.VOC` |
| 13 | `PUI.VOC` |
| 14 | `FISHWALL.VOC` |
| 15 | `GLUCGLUC.VOC` |
| 16 | `TUSCH2.VOC` |
| 17 | `VORHANG.VOC` |
| 18 | `FFFT2.VOC` |
| 19 | `FXHUB.VOC` |
| 20 | `SHNARCH.VOC` |

## Default responses

The Talk response for scenery at `0x193A8` and the failed Use response
at `0x19400` both index their tables by `DOS-time-byte / 10`. The Talk
text and VOC pointers start at code offsets `0x1038` and `0x1060`.
For Use the offsets are `0x1088` and `0x10B0`.

## Cost of drawing a frame

The following static calculations use the DOSBox-X normal core at a
fixed 20 000 cycles/ms, revision
`b6abbd5980a885f5f310a4088c59a8688d1b116c`. These units describe the
emulator's instruction budget. They give no physical 386 timing.
Resuming REP instructions, interrupts, faults, time-slice bookkeeping,
memory and I/O charges, cache state and the display update require
separate accounting.

### One glyph

The entry at `0x40580` matters because the preceding bytes include data.
For positive width and height in ordinary RAM, the stamp routine at
`0x40580..0x405B8` has the following cost excluding the caller's CALL.

```text
stamp_base_cycles(width, height, set_bits)
    = 17 + width * (7 + 5 * height) + set_bits
```

Ten entry and seven return instructions give 17. Each LODSW loads a
16-bit column and costs two units, one instruction dispatch and one
string element. Reloading height costs one, the column tail four. For
each row SHR shifts one bit and JAE, INC, DEC and JNE complete the loop.
Taken and untaken branches each cost one base dispatch. A set bit adds
one MOV to ordinary RAM. Zero dimensions and malformed fonts lie outside
this calculation.

With both outline colors nonnegative, `0x407EC..0x40A0D` executes 170
instructions, including all nine CALLs. The nine stamp bodies count
separately. Disabling either outline takes a different path.

### The F1 page

The help string at `0x999FC` (displacement `0x499FC`) has 254 bytes
before NUL and no CR or LF. The shipped `CRAZY1.FNT` is 11 pixels high,
SHA-256 `4d0445cb2501d3d41a252f7c107072e24b811392a0775b845f9226571c4457eb`.
For each occurrence the calculation uses file width minus one, two
bytes per glyph column and set bits in rows 0–10. Spaces also call the
glyph routine. Widths sum to 1 156 and foreground bits to 2 508. The
modal page enables both outlines.

```text
nine stamp bodies = 9 * (254 * 17 + 1 156 * (7 + 5 * 11) + 2 508)
                  = 706 482 base cycles
glyph wrappers    = 254 * 170 = 43 180 base cycles
known subtotal    = 749 662 base cycles
nominal duration  = 749 662 / 20 000 = 37.48310 ms
```

This subtotal covers the help string with the first font alone. The
running game's channel and font contents are a separate measurement
under DOSBox-X.

### Sprites and display

The sprite blitter starts at `0x4015C`. Decoding at `0x4015B` is one
byte out of alignment. For positive dimensions `w, h` after clipping
at `0x11F06..0x11F4D`, ordinary RAM and `opaque` nonzero source pixels,
the cost is

```text
sprite_base_cycles = 26 + w * (5 + 7 * h) + opaque
```

Setup takes 18 instructions and return takes eight. Each column has one
height reload and four tail instructions. Each pixel takes LODSB (two
units), OR, JE, INC, DEC and JNE. A nonzero pixel adds MOV. Width zero
returns early in 18 instructions. The formula excludes other invalid
dimensions.

`0x11DD0` also copies 64 000 background bytes in 16 000 MOVSD elements,
examines all 110 object records in descending order and can take the
resource cache miss path at `0x11E99..0x11F01`.

The program selects the drawing page with `0x10D99`, waits for retrace,
converts and copies the pixels through `0x100B4` and selects the visible
page with `0x10DB7`. That last call has its own port `0x3DA` wait and
hardware register writes.

## Open questions

What is not yet known about what composing a scene costs is recorded in the
[open questions](../open-questions.md#timing).

## See also

- [Fonts](../formats/fonts.md) — file widths and glyph data
- [Location table](../games/crazy/locations/README.md) — tracks for locations 0–47
- [Audio](../formats/audio.md) — VOC and XMI formats
- [Default responses](default-responses.md) — how the game selects a line

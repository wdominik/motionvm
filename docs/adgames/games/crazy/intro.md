[← Documentation index](../../README.md)

# Introduction

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

Boot at `0x18818` loads the fonts and reads `SOUND.INI` before calling
the introduction at `0x3C528`. The call at `0x188B2` is unconditional.
`WAHNSINN` bypasses only the [manual check](../../engine/manual-check.md)
that follows. As `READ.ME` says, Esc skips the introduction.

## Location 48

The prologue sets `[0x32F8C] = 0x54` for the cursor and calls `0x1273C`
with `eax=0x484B4` to play `ZOFF02.XMI`. It loads location 48 with
`0x11FA0(0x30)`, outside the range of handlers 0–47. Palette record 48
names `umzug.pal`, ID 49, and selects `CIRCUS.BMS` 48. After the room
load applies that palette, `0x42AF4` takes a filename and fades to a
768-byte palette in `FILES`. The prologue uses `SPAR.PAL`. Later cases
use `BOMBE.PAL`, `TITELPAL.PAL` and `LOC04.PAL`.

All the room's objects start with `drawn=0`. Case 0 makes just one call,
`0x13320(29)`. The routine takes the type from the object table. Object
`0x1D` (29) is type 818, BMS 2567, at (80, 17). Walk type 29 at (150, 100)
is a different figure. Types 789 and up are intro art. Later cases hide
objects before showing others. The animator `0x18590` steps only drawn
objects and wraps when the next slot is empty.

## The case loop

The 56 dwords at `0x3C448` (displacement `2c448h`), immediately before
the routine, hold code-object offsets. `esi` runs from 0 to `0x37`.
Case 0 starts at `0x3C5F9`. In the following selection of cases, sprite
IDs are the immediate call arguments below `0x80`. `ZOFF13.XMI` plays
in cases 9 and 46.

| `esi` | Music, sound or fade | Sprites | Wait |
|---:|---|---|---|
| 0 | | Show `0x1D` | Frame 29 |
| 1 | | | Ticks + 30 |
| 2 | Effect 12 `PROPF.VOC`, `ZOFF14.XMI` | | |
| 3 | Fade `0x52BDC` | Show `0x1F`, `0x21` | Frame 28 |
| 5 | | Hide `0x21`, show `0x23` | Frame 18 |
| 9 | `ZOFF13.XMI` | Show `0x1E` | Frame 7 |
| 14 | `ZOFF01.XMI` | Show `0x28`, `0x40` | |
| 16 | `SP22.VOC`, “hier laufen sie” | | Ticks + 110 |
| 17 | `SP23.VOC`, “sie freuen sich” | | Ticks + 100 |
| 18 | `SP24.VOC` | | |
| 21 | `ZOFF18.XMI`, `SP25.VOC` | Show `0x2B`, `0x29` | |
| 22 | `ZOFF04.XMI` | | |
| 29 | `ZOFF30.XMI` | Show `0x40`, `0x3D`, `0x3B`, `0x39`, `0x34` | |
| 46 | `ZOFF13.XMI` | Show `0x40`, `0x28` | |

## Waiting and drawing

After each case, `0x3DE16` reads `[ebp-8]`. The path at `0x3DE04`
sets a deadline of ticks + 10. At `0x3DE0C` the kind is `0x63` and
`eax` supplies the deadline from the case.

| `[ebp-8]` | Wait condition |
|---|---|
| `0x63` | Until `[0x69964] >= [ebp-0ch]` |
| `0x6F` | Wait for the tick deadline and for the VOC to finish |
| Other | Until object `[ebp-4]` reaches frame `[ebp-8]` or later |

If a line enters the queue with `[0x68ED6] == 2`, the flag at
`[ebp-0x14]` records it. In cases `0x10..0x12`, `0x15` and
`0x1D..0x2A` the deadline then drops to ticks + 10 as soon as the sample
handle is free (`0x43F96 != 2`).

Only kind `0x6F` shows the cursor, ID `0x55`. It draws with `0x11DD0`
and `0x11D04`. Other waits call `0x3C1CC`, which draws clipped sprites
with `0x4015C` and subtitles with `0x41004`.

## Input during the bomb scene

The left-click test at `0x122BC` and the wait and input paths at
`0x3DE16` and `0x3DF33` use the static hotspots at `0x550F0+48*72`.
Slots 0–2 are enabled. Case 12 enables them again and case 13 disables
them, so clicks cease to skip waits after the bomb scene.

Slot 2, polygon 495, covers nearly the whole screen. A click hides
`0x1E..0x41`, clears channels 0–2 and advances `esi` past this wait.
Slots 0 and 1 are quadrilaterals at the bottom, polygons 493 and 494.
They put “wenn's um geld geht - sparkasse” or the ad games GmbH address
on channel 1 in color `0xA3`, play `KUCKUK.VOC` and show object `0x24`.
The timer at `[ebp-0x20]` hides it again and plays `BOIN17A.VOC`.

Esc hides `0x1E..0x41`, clears the channels and leaves the introduction.
Pressing `c` during case 8 sets `[0x68EDF]=1`. This debug flag selects
alternate kidnapping dialogue and displays the unspoken stage directions.

## Text and speech

| Routine and arguments | Effect |
|---|---|
| `0x3C388(eax=color, edx=text, ebx=seed)` | Dialogue on channel 0 in the ordinary line box, with speaker colors `0xA7` and `0xD7` |
| `0x3C2E0(eax=voc, edx=color, ebx=text, ecx=seed)` | Credits on channel 1 at (`0xA0`, `0x64`), wrap `0x13F`. The nine strings come from the prologue table at code offset `0x14F4`. Duration `[ebp-0x18]` is `0xA0`. |
| `0x3C3E0(eax=color, edx=x, ebx=y, ecx=text, stack=seed)` | Channel 2 for narration when `[0x68ED6] < 2` and for debug stage directions |
| `0x127D0(eax=voc)` | Plays dialogue through `0x420D4` when speech is enabled. A missing file starts a substitute timer of about `0x19` ticks so the wait can finish. |

Dialogue cases 29–42 wait until `ticks + [ebp-0x10] + 0x19`, with
`[ebp-0x10] = 0x64`. The VOC names follow `frtt_*`, `satt*` and
`jett_*`. The German lines lie at `0x52E18..0x5351C`.

## See also

- [Music](../../engine/music.md) — XMI playback
- [Text and speech](../../engine/text-and-speech.md) — channel state and sample handling
- [Manual check](../../engine/manual-check.md) — the check after the introduction

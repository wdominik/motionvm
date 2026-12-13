[← Documentation index](../../../README.md)

# Location 22 — Serge's room

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` and measured over the shipped voice files ([conventions](../../../README.md#addresses)).*

Both the ordinary exit and the encounter with floating Serge lead to
room 21. In chapter 1 with companion stage zero, entry starts neither
a conversation nor a local deadline. The 48-tick fall, scene `0x4B` and
the automatic return begin only if the player talks to Serge at slot 12.

Only index 22 selects these stubs. The five DWORDs at `0x2C510..0x2C524`
belong to the next handler's table. No branch here calls the child
launcher, the chapter interlude, the evidence board or another special
modal routine.

| Routine | Dispatch range | Range, end exclusive | Last `RET` |
|---|---|---|---|
| Entry and clicks | `0x3FB91..0x3FB9F` | `0x2B6F8..0x2BFD6` | `0x2BFD5` |
| Frame | `0x3FE4B..0x3FE52` | `0x2BFD8..0x2C510` | `0x2C50F` |

## Room data and entry

Palette 23 (`loc19.pal`) selects BMS background 22. The walk selector
is 2, with both destination and current position (82, 91). The music
pointer at `0x10E68` holds `50 85 04 00`, pointing to `D[48550]`.
Rooms 21 and 22 share `ZOFF22.XMI`. Room 23 uses `ZOFF23.XMI`.

Slots 0–13 use polygons 220–233. All start enabled except 10 and 11.
Slots 14–16 have polygon −1 and slot 17 has disabled polygon 485.
Objects `0x50..0x60` have types 370–386. Initially `0x50`, `0x51` and
`0x52` are drawn.

The entry loop at `0x2B70C` increments `eax` before storing through the
drawn base minus four. It hides `0x52..0x60` inclusive and leaves
`0x50/0x51` alone. Entry disables slots 10 and 3 before testing the
chapter.

| Condition | Object and slot changes |
| --- | --- |
| Chapter 4 and inventory byte `D[69801]==0` (item `0x15` absent) | Enable slot 11, show `0x56`. Slot 12 keeps its state. |
| Chapter 4, item `0x15` present, `D[68F73]==10` and `D[68F6D]==3` | Disable slot 12, hide `0x52`. |
| Other chapter-4 state with item `0x15` present | Enable slot 12, show `0x52`. |
| Chapter 5 | Enable slot 12, show `0x52`. |
| Other chapters, `4 < D[68F71] < 9` (unsigned byte comparisons) | Hide `0x52`, disable slot 12, show `0x57`, enable slot 10. |
| Other chapters and other `D[68F71]` values | Enable slot 12 and show `0x52`. If `D[68F32]==0`, also show top hat `0x5D` and enable slot 9. |

Unwritten hotspot states persist. In particular, the last branch leaves
slot 9 alone if the hat is already taken. Every exit from entry calls
music `0x17A60` before walk-in `0x19458`, at `0x2B7EC/0x2B7F1` or
`0x2B8CA/0x2B8CF`.

## Clicks

The busy list at `D[36658]` contains `[0x5A,0x59]`, count 2. Both ids
are absolute because `0x17BC8` adds the protagonist base only to entries
below `0x49`. A drawn word of exactly 1 on either object or a nonzero
walk, arrival or reach deadline rejects the click before the channel
colors `E0/99/80`. Talk and use take the shared defaults except where
specified. Other unlisted combinations do nothing.

| Slot | Look | Distinct behavior |
| ---: | --- | --- |
| 0 | `SP455` | Walk to room 21, side 2. Talk and use take the defaults. |
| 1 | `SP454` | Talk and use take the defaults. |
| 2 | `SP453` | Talk and use take the defaults. |
| 3 | `SP452` | Talk and use take the defaults. Entry disables this slot. |
| 4 | `SP451` | Talk and use take the defaults. |
| 5 | `SP450` | Talk and use take the defaults. |
| 6 | `SP449` | Use toggles `0x5F`. A drawn word of 1 closes it with sound 2. All other values open it with sound 3. |
| 7 | `SP448` | Use toggles object `0x60`. On opening, if item `0x33` is absent, grant/select that letter and play `SP458`. No pickup animation or automatic cursor-2 selection is performed here. |
| 8 | `SP447` | Use toggles object `0x5E`, with the same test and sounds 2/3 as slot 6. |
| 9 | `SP456` | Use collects the hat only if object `0x52` is drawn exactly 1. |
| 10 | `SP445` | Talk raises `D[68F71]` to 6 only if its unsigned value is below 6, then starts scene `0x4E`. Use takes the default. |
| 11 | `SP444` | Only in chapter 4, Talk sets `D[68F73]=2`, starts scene `0x4F` and sets `D[69782]=ticks+10`. Use takes the default. |
| 12 | `SP443` | Talk can start the fall. Walk and Use both take the default use response. |
| 13 | `SP446` | Talk and use take the defaults. |

The letter grant on slot 7 checks the threshold `D[69710]` and the item
enable byte, rebuilds the inventory list and selects the cursor. Closing
the drawer leaves the letter alone.

### The hat

In the flag and inventory tables, `F[x]` is byte `D[68ED0+x]` and
`I[x]` is byte `D[697EC+x]`. Item and flag ids are hexadecimal.

The ordinary route takes the hat before puzzle success. Use opens
rear-wagon slot 4, then Walk leads into sitting room 21. Slot 9 there
leads to room 22, side 2. Entry normally shows floating Serge and
enables hat slot 9 while `F[62]==0`.

Within `0x2BF2E..0x2BFD0`, the test at `0x2BF37` reads **Serge's drawn
word** on `0x52`. Only 1 succeeds, regardless of the hat sprite `0x5D`.
Sound 0 and `SP457` precede hiding `0x5D` and disabling slot 9.
`0x17C48` takes top hat `0x2E`, direction 2, side 0 and position
`(current_x+30, current_y-15)`. It selects cursor 2. Only on return
does the handler write `D[68F32]=1` (`F[62]`). Once `5 <= F[A1] < 9`,
the sick Serge branch hides the floating character, preventing this
pickup on the ordinary route.

### Talking to floating Serge

In chapter 5 the test is for item `0x42`. If absent, the room sets the
persistent deadline `D[6979E]=ticks+48`. If present, it plays `SP442`
with the text at `D[4E1CC]`.

Outside chapter 5 the fall requires pig stage `D[68F35]==2` or companion
stage `D[68F30]==0`. It uses the room deadline `D[6977E]=ticks+48`.
Failure plays `SP442` with the separate identical string at `D[4E1F0]`.

Both fall branches disable slot 12, hide `0x52`, show `0x53` and play
`ABSTURZ.VOC`. The sample replaces a playing VOC without waiting for a
free channel.

## Frame order

Deadlines are inactive at zero and expire only when signed
`deadline < ticks`. The consuming branch clears its deadline before the
effects, except for `D[697DE]` in row 7. The five room deadlines
`D[6977E]..D[6978E]` share storage across rooms, as do `D[6979E]`,
`D[697AA]` and `D[697DE]`.

| Order | Test | Effects |
| ---: | --- | --- |
| 1 | `0x2BFDE`, companion stage `D[68F30]==1` | Write `0x40`, sample the mouse at `0x2BFEE`, immediately load room 21 at `0x2BFF8`, and return at `0x2C001`. No later room-22 tests run. |
| 2 | `D[6979E]`, `0x2C002` | Hide `0x53`, start scene `0x48`, arm `D[6978A]=ticks+20`. |
| 3 | `D[6978A]`, `0x2C05E` | Play sound 1, grant/select item `0x42`, enable slot 12, show `0x52`, hide `0x54/0x55`. If item `0x43` exists, perform the photo merge below. |
| 4 | `D[69782]`, `0x2C1CA` | Disable slot 11, hide `0x56`, show `0x5A`, arm `D[69786]=ticks+20`. |
| 5 | `D[69786]`, `0x2C244` | Hide `0x5A`, show `0x59`, arm `D[697AA]=ticks+20`. |
| 6 | `D[697AA]`, `0x2C2A0` | Arm `D[697DE]=ticks+20`, hide `0x59`, show `0x55`, start scene `0x50`. |
| 7 | `D[697DE]`, `0x2C306` | Only if due **and `D[68F30]!=2`**, hide `0x59/0x54/0x55`, disable slot 11, enable slot 12, show `0x52`, grant/select item `0x15`, clear this deadline, play sound 0. If stage equals 2, retain the due deadline. |
| 8 | `D[6977E]`, `0x2C3D8` | In chapter 1 hide `0x53` and show `0x55`, then use the stage tests below. Other chapters start scene `0x4D`. |
| 9 | `D[6978E]`, `0x2C48A` | Enable slot 12, show `0x52`, hide `0x54/0x55`. |

### Returning to room 21

In row 8, chapter 1 with pig stage 2 reaches `0x2C434`. It sets
`D[68FAC]=1` (flag `0xDC`), advances the pig stage (flag `0x65`) to 3,
starts scene `0x4C` and sets timer 5, `D[6978E]=ticks+20`. Row 9
restores floating Serge and slot 12. The player leaves through slot 0.

Otherwise, in chapter 1 with companion stage zero, row 8 starts scene
`0x4B` and sets the stage to 1. Row 1 has already run, so the load waits
for another eligible frame after the dialogue lock lifts. Its call to
`0x40342` polls the mouse (INT 33h function 3). The fade-out routine
is `0x11580`. Room 21 entry sets companion state `0x48` and starts its
35-tick deadline before the common loader blocks for the transition.
No further room-22 tests run on that return.

### Vanessa's photo

In row 3, if the second half `0x43` is present, the merge sets
`D[6912C]=1`. It removes `0x42` and `0x43`, rebuilding the list after
each removal, then grants and selects the combined photo `0x4A` followed
by cursor 2. The usual missing-item and grant-threshold tests apply.
The routine sets the channel colors and plays `SP298` with the text at
`D[4E4CC]`.

## Sick Serge and the walk back

At `5 <= F[A1] < 9` entry enables slot 10. Talk at `0x2BB41..0x2BB6B`
raises the unsigned stage to 6 only if it is below 6 and starts scene
`0x4E`. The scene leaves Talk cursor 5 selected. There is no automatic
exit.

Slot 0 returns to room 21, side 2, with no door flag. Its record at
`0x55720` uses polygon 220 at `0x52582`, with vertices (1, 88),
(104, 113), (83, 195) and (26, 169). Both (50, 140) and (60, 140) lie
inside it. At (60, 140), three right clicks through `0x4002F` select
6, 7 and 0. Hover at `0x1854C` selects Walk 4 before the left click
reaches `0x2BEB3..0x2BEC2`. Two right clicks leave Look selected and
give the exit description instead.

## Conversations

All seven scenes use prefix `se`, the scene id as voice id and Serge's
color `D0`. Each takes the current walking actor with no override and
the keep-walker flag clear. The ids, offsets and sprite pairs below are
hexadecimal. Counts are decimal.

| Scene | Script table | Count | Player talk/listen offsets | NPC idle / talk / listen pairs | Setup |
| --- | --- | ---: | --- | --- | --- |
| `48` | `0x84490` | 5 | `+9/+2` | `55,0 / 54,5C / 55,0` | `0x14234` |
| `4B` | `0x84604` | 8 | `+9/+2` | Same as `48` | `0x14234` |
| `4C` | `0x84654` | 17 | `+9/+2` | Same as `48` | `0x14234` |
| `4D` | `0x84700` | 6 | `+9/+2` | Same as `48` | `0x14234` |
| `4E` | `0x8473C` | 19 | `+A/+3` | `57,0 / 58,5B / 57,0` | `0x15BC9` |
| `4F` | `0x847FC` | 7 | `+9/+2` | `56,0 / 56,0 / 56,0` | `0x15C62` |
| `50` | `0x84844` | 34 | `+9/+2` | Same as `48` | `0x15CDF` |

The four counts for setup `0x14234` come from code table `0x13DF0`.
Indices 0, 3, 4 and 5 resolve to `0x1558A`, `0x156C1`, `0x15BB2` and
`0x158A3` respectively. Every one of the 96 records points to an
initialized string. Across Frank, Jenny, Serge, the crash and standalone
lines, all 138 distinct required VOC files have valid Creative Voice
headers. Number 99 marks a continuation and requires no separate file.

## See also

- [Location 21](loc-21.md) — the sitting room and companion sequence
- [Listening poses](../../../engine/dialogue.md) — scenes `0x4B` and `0x4C`
- [Inventory](../../../engine/inventory.md) — grants and cursor selection

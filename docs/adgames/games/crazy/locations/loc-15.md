[← Documentation index](../../../README.md)

# Location 15 — lion room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The lion room opens onto the backstage passage. In chapter 1 the room can send
the player back automatically after a greeting and an animation. Three deadlines
control the sequence, and dialogue suspends the room's frame routine while the
clock keeps advancing.

## Dispatch and room data

Only index 15 selects click stub `0x3FB2F` and frame stub `0x3FE1A`. The entry
and click handler occupies `0x250EC..0x2590C` including alignment after its
return. The frame routine occupies `0x2590C..0x25A8C` and returns at `0x25A8A`.
The four DWORDs at `0x25A8C..0x25A9C` form room 16's jump table. Room 15 has no
inline jump tables, direct fade calls or external engine calls.

Palette ID 16 names `loc12.pal`. The background is BMS index 15 and the music is
`ZOFF14.XMI`. The walk row has selector 2 and coordinates `(34,41)`. Startup
assigns protagonist +2 as the default standing actor. Slots 0–10 map to polygons
129–139, all initially enabled except slot 3. Slot 17 has disabled polygon 485.

| Flag offset or timer | Operand | Meaning in this routine |
| --- | --- | --- |
| `0x4E` | `D[68F1E]` | Return-door open byte |
| `0x65` | `D[68F35]` | First-chapter entry skips animals only at exact value 6 |
| `0xA2` | `D[68F72]` | Chapter 3 state. Values 1 and 2 hide animals. Item use writes 3 |
| `0xC6` | `D[68F96]` | Looking at either picture advances 0 → 1 → 2. Other values stay unchanged |
| `0x261` | `D[69131]` | Pickup flag for item `0x10` |
| Timer 1 | `D[6977E]` | Animation/return deadline |
| Timer 2 | `D[69782]` | Greeting deadline |
| Timer 3 | `D[69786]` | First-chapter animation deadline |

## Entry

`0x25100..0x2518B` resets the frame words for `0x51` and `0x52` and hides
objects `0x51` through `0x5B`. The hide loop increments ESI before applying
displacement `D[2D29A]`, so it ends just short of `0x5C`. Entry disables slots
0, 1 and 2, shows the open door `0x5C`, sets its byte to 1 and shows `0x5D`.

The animal setup shows `0x54` and enables slot 1, shows `0x53` and enables slot
0, then shows `0x58` and enables slot 2.

| Chapter | When the animals appear |
| ---: | --- |
| 1 | Unless `D[68F35]==6`, show the animals and set timer 2 to `ticks + 50`. At exactly 6 they stay hidden and any existing timer 2 survives |
| 3 | If item `0x10` is absent, show `0x50` and enable slot 3. When `D[68F72]` is 1 or 2, keep the animals hidden and play text `D[4C620]` with voice `D[4C614]`. Otherwise show the animals |
| Other | Show the animals without scheduling a greeting |

Every branch calls room music `0x17A60` before walk-in `0x19458`. There is no
general reset of the three timers, object `0x50` or slot 3. In particular,
holding `0x10` leaves the object and slot untouched.

## Clicks and items

The busy list at `0x86618` has count 2 and IDs `0x51` and `0x52`. Both are at
least `0x49` and therefore absolute. Any of the three common walk deadlines
blocks input, as does a drawn word of exactly 1 for either animation object. A
value of 2 does not block the click. The handler then sets narrator colors
`(E0,99,80)`. There is no separate show-lock test.

The cursors are 4 for Walk, 5 for Talk, 6 for Use and 7 for Look. All slots 0–10
have default Talk. Slots 0, 1, 2 and 5–9 have default Use. Unlisted pairs do
nothing.

| Slot | Look text | Look voice |
| ---: | --- | --- |
| 0 | `D[4C65C]` | `D[4C650]` |
| 1 | `D[4C67C]` | `D[4C670]` |
| 2 | `D[4C6A0]` | `D[4C694]` |
| 3 | `D[4C6C4]` | `D[4C6B8]` |
| 4 | `D[4C740]` | `D[4C734]` |
| 5 | `D[4C764]` | `D[4C758]` |
| 6 | `D[4C79C]` | `D[4C790]` |
| 7 | `D[4C7BC]` | `D[4C7B0]` |
| 8 | `D[4C7D8]` | `D[4C7CC]` |
| 9 | `D[4C808]` | `D[4C7FC]` |
| 10, `D[68F72]` equal to 1 or 2 | `D[4C854]` | `D[4C848]` |
| 10, other states | `D[4C89C]` | `D[4C890]` |

Looking at either picture in slot 6 or 7 first advances `D[68F96]` from 0 to 1
or from 1 to 2. Other values stay unchanged. Talking at slot 7 leaves the state
alone.

**Slot 3.** Use at `0x2551F` sets flag `0x261` to 1, plays `D[4C6FC]` with voice
`D[4C6F0]` and plays sound 1. It calls `0x17C48` with item `0x10`, direction 1,
side 1 and the current walk coordinates. The helper grants the item and selects
cursor 2. It places the reach and arrival poses at protagonist offsets `+0x0C`
and `+0x1A` and schedules the pose swap for `ticks + 10`. The handler hides
`0x50` and disables slot 3.

**Slot 4.** Use toggles the door byte and `0x5C`, with sound 2 on closing and 3
on opening. Walk takes the player to room 14, side 2 only if the byte is
nonzero.

**Slot 10.** Walk plays `D[4C834]` with voice `D[4C828]`. Use plays `D[4C8C8]`
with voice `D[4C8BC]`. Offering `0x4F` at `0x25844` removes the item, clears the
cursor, plays sound 0 and plays `D[4C8F8]` with voice `D[4C8EC]`. It writes 3 to
the chapter 3 state and runs the animal setup without scheduling a greeting.
This branch has no further chapter or possession test.

## Greeting and automatic return

Each deadline is a signed DWORD. Only nonzero values strictly less than `ticks`
are due. The frame routine checks them in this order.

1. In chapter 1 only, a due timer 3 clears. The routine sets the idle deadline
   to `ticks + 200`, hides `0x54` and `0x5D`, shows `0x51` for Frank (base 0) or
   `0x52` for Jenny (nonzero base) and sets timer 1 to `ticks + 50`.
2. In any chapter, a due timer 2 clears. The routine sets timer 3 to
   `ticks + 30`, hides the current actor, restores and shows the default actor
   and starts scene `0x2B`. A simultaneous old timer 3 expires before this new
   value is written.
3. While timer 1 is nonzero, a signed frame word of at least 15 for either
   `0x51` or `0x52` hides the current actor, even before expiry. When the timer
   comes due, the routine clears it, samples the mouse through `0x40342` at
   `0x25A77` and enters room 14 at `0x25A81`. Only the epilogue follows the
   blocking call.

At `0x18688..0x18696` the caller `0x18590` chooses between dialogue and the walk
and room updates. In chapter 1 the initial 50 ticks lead to the greeting. Timer
3 can pass its 30-tick deadline during scene `0x2B`, but the animation waits for
both expiry and the end of dialogue. Only then does the next 50-tick interval
begin, measured from the current tick.

## Scene `0x2B`

The four records at `0x83A90` use prefix `sc` and voice scene 43 decimal. Setup
`0x15033` keeps the current actor. The player talks and listens with offsets
`+9` and `+2` and color `A7`. The other speaker uses `(54,0)` at rest and
listening, `(57,55)` talking and color `D0`. Sprite IDs are hexadecimal. All six
distinct voices for the two protagonist choices are present and parse as VOC
files.

## The two doors

In room 14, point `(78,65)` is on the lion door in slot 2, polygon 123. Use
opens it and Walk enters the lion room. The return door in slot 4, polygon 133,
starts open and contains `(50,60)`. The chapter 1 sequence can also return the
player automatically.

## See also

- [Backstage passage](loc-14.md) — the lion door and the other exits
- [Dialogue](../../../engine/dialogue.md) — the choice between dialogue and room updates
- [Hardware and timing](../../../engine/hardware-time.md) — busy checks and signed deadlines
- [Documentation index](../../../README.md) — the adgames family

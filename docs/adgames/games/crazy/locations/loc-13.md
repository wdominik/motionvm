[← Documentation index](../../../README.md)

# Location 13 — circus ring

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

In chapter 1 the player enters through the open curtain in
[room 12](loc-12.md) and returns there. The ring has separate entry,
click and frame paths. The chapter sequences run from the frame routine.
Only dispatch index 13 selects the two stubs below.

| Routine | Instruction range, exclusive end |
|---|---|
| Entry and clicks | `0x234E4..0x23A38` |
| Frame | `0x244D8..0x248F8` |
| Chapter 1 sequence | `0x23A6C..0x24078` |
| Chapter 2 sequence | `0x24098..0x242E4` |
| Chapter 3 sequence | `0x242FC..0x243F4` |
| Chapter 4 sequence | `0x243F4..0x244C4` |
| Chapter 4 animation loop | `0x233E4..0x234D0` |
| Final animation loop | `0x3F770..0x3F968` |
| Modal text pages | `0x17164..0x174B4` |
| Complete chapter interlude | `0x3E2C0..0x3EC2B` |
| Dispatcher stubs | `0x3FB13..0x3FB21`, `0x3FE0C..0x3FE13` |

Five jump tables lie between routines. Decoding these bytes as
instructions gives false calls. In particular, chapter 3 states 3 and 4
share a return address. Only state 5 launches a child program.

| Table | Index | Targets in hexadecimal |
|---|---|---|
| `0x234D0` | Chapter minus 1, 0–4 | `2356B,235AC,235CF,23626,23656` |
| `0x23A38` | Chapter-1 state, 0–12 | `23AB0,23AF9,23B1D,23BE2,23C1B,23C4F,23CDF,23D73,23DE2,23E5B,23EB9,23F41,23FDF` |
| `0x24078` | Chapter-2 state, 0–7 | `240B6,240FF,24123,24163,241B0,24230,2426D,242B2` |
| `0x242E4` | Chapter-3 state, 0–5 | `2431A,24363,24387,243EE,243EE,243AC` |
| `0x244C4` | Chapter minus 1, 0–4 | `24515,24569,245A3,24640,24673` |

## Entry

Palette ID 14 is `loc10.pal`, the background is BMS 13 and the music is
`ZOFF12.XMI`. The 26-byte walk record has selector 2 and gives both the
default and current actor as 0 at (35, 99). Slots 0–5 have polygon IDs
115–120. Slots 0, 1, 3 and 4 start enabled. Slot 17 is disabled polygon
485.

Entry clears all 110 drawn words and disables slots 0, 1 and 2. Each
return in the table bypasses both music and walk-in.

| Chapter | Early-return condition and action |
|---:|---|
| 1 | If `D[68F70]==10` and `D[68F6A]!=13`, hide the current actor and return |
| 2 | If `D[68F71]==9`, hide the current actor and return. This test also succeeds in state 8 |
| 3 | If `D[68F72]==16`, `D[68F50]==4`, and either `D[68F6C]<=1` or `D[68FAD]!=0`, hide the actor and return |
| 4 | If `D[68F73]==10` and `D[68F6D]!=3`, hide the actor and return |
| 5 | If `D[68FAB]!=0`, show `0x6A` for protagonist base 0 or `0x6B` otherwise, show `0x6C`, set `D[68FAD]=1`, restore, place and show the default actor, and return |

On the remaining chapter 1 path, entry enables slots 0 and 1, shows
`0x51` and `0x57`, sets shared phase `D[6976D]=0` and starts timer 5 at
ticks + 80. If `D[69124]==0`, it also sets timer 2 to ticks + 50.

On the ordinary entry path, if companion byte `D[68F30]==0` and
`D[68F69]<3`, entry sets `D[68F69]=2` and shows the other protagonist's
object `0x26` or `0x02` at (70, 85). Otherwise it hides both. It then
calls music `0x17A60` followed by walk-in `0x19458`. Other deadlines,
quest flags and enabled slots receive no general reset.

## Clicks

The busy test `0x17BC8` takes the table at `0x86608`, count 1, object
`0x1E`. Since the ID is below `0x49` the test adds the protagonist base.
A drawn word of exactly 1 blocks input. So do nonzero arrival, walk or
swap deadlines and, separately, `D[68FAD]!=0`. Only then does the handler
set colors `(E0,99,80)`. Entry bypasses these checks.

Cursors 4–7 are Walk, Talk, Use and Look. Other pairs do nothing.

| Slot | Walk | Talk | Use | Look |
|---:|---|---|---|---|
| 0 | No action | Default | Default | SP282, text `D[4C2BC]` |
| 1, clown | Default use | Scene `0x18` | Default | SP283, `D[4C2D4]` |
| 2 | No action | Default | Default | SP284, `D[4C300]` |
| 3, front exit | Hide `0x50`, walk to room 12 side 1 (`0x238CF..0x238F7`) | Default | Default | SP285, `D[4C320]` |
| 4, rear curtain | If the drawn word of `0x6D` equals 1, hide `0x50`, walk to room 14 side 1. Otherwise SP269 | Default | Sound `0x11`, toggle `0x6D` | SP286, `D[4C348]` |
| 5, photograph | No action | Default | Default | SP287, `D[4C374]` |

The front exit has no curtain or story condition. The rear exit uses
[room 14](loc-14.md)'s own handler. No click starts a minigame or calls
a fade directly.

## Chapter selection

Each active sequence in chapters 1–4 hides the current actor and refreshes
the idle deadline `D[697B6]=ticks+200`. The frame usually resumes at the
shared timer checks at `0x246A7`, without another call to `0x18590`.
The numbered timers are shared with other rooms.

| Chapter | Sequence gate or early return |
|---:|---|
| 1 | `D[68F70]==10 && D[68F6A]!=13` calls `0x23A6C` |
| 2 | `D[68F71]==9 && D[68F6B]!=8` calls `0x24098` |
| 3 | Requires `D[68F72]==16 && D[68F50]==4`. State 8 removes item `0x15`, selects cursor 0, rebuilds inventory, calls chapter interlude `0x3E2C0(4,11)`, then returns. State >1 with `D[68FAD]==0` returns immediately. Otherwise call `0x242FC` |
| 4 | With `D[68F73]==10`, state 3 returns immediately. Other states call `0x243F4` |
| 5 | If `D[68FAB]!=0` and timer 7 is zero, refresh idle for 200 ticks, arm timer 7 for ticks + 60, and play SP289 |

### Shared timer checks

The routine checks each deadline in order. It must be nonzero and
strictly less than the signed current tick. The routine clears it before
the action.

1. Timer 7 at `0x246A7` runs `0x3F770`, plays `SP818.VOC`, shows modal
   pages 5 and 6, writes `D[68F6E]=10`, polls the mouse and enters room
   21. The frame returns here.
2. Timer 2 at `0x24712` refreshes idle by 150, sets `D[6979E]=ticks+50`
   and `D[69124]=1` and hides the current actor. It resets the frame of
   protagonist + `0x1E`, places and shows it at the current coordinates
   and plays sound 6.
3. `D[6979E]` at `0x247C4` hides protagonist + `0x1E`, restores and
   shows the default actor, shows `0x50` and sets timer 1 to ticks + 150.
4. Timer 1 at `0x24840` hides `0x50`.
5. Timer 5 at `0x24885` resets the frame of `0x57` to zero, sets phase
   1 and rearms for 8 ticks if `D[6976D]==0`. Otherwise it plays sound
   `0x12`, sets phase 0 and rearms for 70 ticks. Neither path changes
   object visibility.

## Chapter 1

Each call sets channel 0 colors and takes one branch on `D[68F6A]`.
Frame comparisons are signed 16-bit. Timer 1 uses the signed 32-bit test
`deadline < ticks` without a separate test for zero. Object and sound
IDs in the sequence tables are hexadecimal. Resetting an object sets
its frame to zero.

| State | Wait for | Actions in order |
|---:|---|---|
| 0 | — | Lock `D[68FAD]=1`, play SP290 with `D[4C38C]`, show `0x6D`, reset and show `0x59`, play sound `0x0A`, enter state 1. |
| 1 | Frame `0x59>=21` | Enter state 2 and start scene `0x19`. |
| 2 | — | Fade out. On return play sound 4, set timer 1 to ticks + 30 and enter state 3. Hide `59,5A,5B` and absolute object **0**. Show `69,5C,5D,65,5E,63`. |
| 3 | Timer | Play sound `0x10`, rearm +30, enter state 4 and fade in. |
| 4 | Timer | Start scene `0x1A`, rearm +20 and enter state 5. |
| 5 | Timer | Play SP288, clear the timer and play sound 4. Hide `65`, show `64`, hide `5E`, reset and show `5F`, enter state 6. |
| 6 | Frame `5F>=19` | Hide `5F`, reset and show `60`, show `5E`, replace the sample with `DAMAGE2.VOC` and enter state 7. |
| 7 | Frame `60>=10` | Play SP288, hide `5E,60`, reset and show `5F` and enter state 8. |
| 8 | Frame `5F>=19` | Hide `5F`, reset and show `61`, replace the sample with `UPDOWN2.VOC` and enter state 9. |
| 9 | Frame `61>=28` | Play SP288, **show and then hide** `5E`, reset and show `5F` and enter state 10. |
| 10 | Frame `5F>=19` | Hide `61,5F`, reset and show `62`, replace the sample with `BANG.VOC` and enter state 11. |
| 11 | Frame `62>=9` | Play `SP817.VOC`, show modal page 3 and then 4, hide `62,64,65,66`, show `68,67`, arm the timer +10 and enter state 12. |
| 12 | Timer | Clear the timer, enter state 13 and set `D[68F01]=5` and `D[68F35]=6`. Set the walk actor to protagonist + 1 at (45, 90), place the player parts, show the actor, start scene `0x1B` and unlock. |

Explicit sample replacement always stops the old sample. Digital sound
`D[68ED2]` controls only the load and playback of the new one. The
separate sound-effect calls retain their own positions in the sequence.

## Chapter 2

At `0x24569` the second show requires chapter 2, flag `A1==9` and
`9B!=8`. Flag IDs here are hexadecimal, with `F[x]` at `D[68ED0+x]`
and item byte `I[x]` at `D[697EC+x]`. The state is `D[68F6B]`. Each
timed step waits strictly past its deadline.

| State | Wait for | Actions in order |
|---:|---|---|
| 0 | — | Lock, play SP290 with `D[4C3E4]`, show `6D`, reset and show `59`, play sound `0A` and enter state 1. |
| 1 | Frame `59>=21` | Enter state 2 and start scene `0x1C`. |
| 2 | — | Fade out. On return play sound 4, set the timer +30, enter state 3 and hide `59`. |
| 3 | Timer | Show `51,57`, play sound `10`, rearm +8, enter state 4 and fade in. |
| 4 | Timer | Play sound `12`, replace the sample with `FFFT2.VOC`, reset frame `57`, rearm +50 and enter state 5. |
| 5 | Timer | Play sound `12`, reset frame `57`, rearm +30 and enter state 6. |
| 6 | Timer | Hide `57`, clear the timer, enter state 7 and start scene `0x1D`. |
| 7 | End of scene | Enter state 8, write `D[68EF6]=1` and `D[68F71]=10`, unlock, poll the mouse and enter [room 26](loc-26.md). Resume the common timer checks. |

The last branch at `0x242B2..0x242DD` thus writes `9B=8`, `26=1` and
`A1=10` and clears `DD` before the mouse sample and room load.

## Chapter 3

State 0 of `D[68F6C]` locks input, plays SP290 with `D[4C40C]`, shows
`6D`, resets and shows `59`, plays sound `0A` and enters state 1. State
1 waits for signed frame `59>=21`, enters state 2 and starts scene
`0x1E`. State 2 plays sound 4, enters state 3, polls the mouse and enters
room 14. States 3 and 4 do nothing locally.

Only state 5 calls `0x1AF4C(3)` at `0x243AC`. This starts
[`SUB3/MEMORY.EXE`](../children/memory.md) with argument `1`. Launcher
index 2 gives the same program argument `0`. Result **1** plays sound 4
and sets state 8. Every other result plays sound 5, polls the mouse and
enters room 14. Both paths clear `D[68FAD]`. On failure the unlock at
`0x243E7` waits until room entry returns.

State 8 leads to chapter 4. After removing item `0x15`, selecting cursor
0 and rebuilding inventory, the caller runs `0x3E2C0(4,11)`. This
[interlude](../chapter-interlude.md) includes the 35-case movement loop,
the unskippable animated chapter card and the blocking return to room 11.
The frame returns immediately at `0x2463B`.

## Chapter 4

States 0 and 1 of `D[68F6D]` follow chapter 3 with text `D[4C434]` and
scene `0x1F`. State 2 hides `59`, unlocks, plays sound 4, calls `0x233E4`,
polls the mouse and enters room 19.

The helper polls the mouse, enters room 44 and shows object 0. It waits
for signed frames 26, 26 and 29 on objects 0, 1 and 2, respectively.
The loop runs `0x18590`, catches up the channels, composes the scene
and displays it on VGA. At each of the first two limits it hides the
old object and shows the next. At the third it sets stage 3 and hides
object 2. It consumes no keys and runs no minigame.

## Blocking calls and returns

[Modal pages](../../../engine/modal-pages.md) at `0x17164` save and hide
the helper sprite, hide the current actor, show `4F` and temporarily
select cursor 2. The loop updates channels, composes scene and cursor,
displays them at VGA boundaries, samples right-clicks and drains the
keyboard. World animation stands still because the loop omits `0x18590`.
Esc or a newly sampled right-click closes the page. Page 3 also expires
strictly after 240 ticks and page 5 after 140. Pages 4 and 6 have no
timer. Flags govern restoration of the actor, helper and music.

The [final animation](../ending.md) at `0x3F770` enters room 48, loads
`LOC04.PAL`, calls the fade-in routines, selects cursor `0x54`, plays
`ZOFF30.XMI` and runs a three-stage animation and display loop.
`D[68EF5]` selects the final sprite. The helper polls the mouse and
reenters room 13 before returning. Its caller handles pages 5 and 6 and
the move to room 21.

`0x40342` samples mouse position and buttons with `INT 33h, AX=3`.
It neither fades nor waits for retrace. The local sequences make four
explicit palette calls, two to fade out (`0x11580`) and two to fade in
(`0x11528`). Room loads and animation helpers handle their own display
and fades. The common tail sees any elapsed time and any timers a new
room resets during a blocking call.

| Call | Resume point |
|---|---|
| `0x23B1D` fade-out | `0x23B22` in chapter 1, state 2, then the common timer checks |
| `0x23C11` fade-in | Sequence returns at `0x23C16`, then common tail |
| `0x24123` fade-out | `0x24128` in chapter 2, state 2, then the common timer checks |
| `0x241A6` fade-in | Sequence returns at `0x241AB`, then common tail |
| `0x242D8` room 26 | Sequence returns at `0x242DD`, then common tail in the destination |
| `0x243A2` room 14 | Sequence returns at `0x243A7`, then common tail |
| `0x243E2` room 14 after MEMORY failure | Clear lock at `0x243E7`, then common tail |
| `0x244B7` room 19 | Sequence returns at `0x244BC`, then common tail |
| `0x24708` room 21 | Return immediately at `0x2470D`, skipping later timers |

## Dialogue

The eight scenes contain 30 ten-byte records. The voice scene ID always
equals the logical scene ID. The NDX catalogs contain all 14 distinct
voice filenames for the two protagonists. This establishes file presence
only. Most show records use VOC 99 for continuation subtitles, so file
counts do not give record counts.

| Scene | Prefix/table | Lines | Player talk/listen | Actor | NPC idle / talk / listen | Player/NPC colors |
|---|---|---:|---|---|---|---|
| `18` | `cl`, `836C0` | 3 | protagonist+9/+2 | Current | `(57,0) / (54,58) / (57,0)` | `A7/D0` |
| `19` | `se`, `836E0` | 4 | 0/0 | 0 | `(59,0) / (5B,5A) / (59,0)` | `A7/D0` |
| `1A` | `ca`, `83708` | 3 | 0/0 | 0 | `(65,0) / (66,68) / (65,0)` | `A7/D0` |
| `1B` | `ca`, `83728` | 5 | protagonist+10/+3 | Current | `(67,68) / (66,68) / (67,68)` | `A7/D0` |
| `1C` | `se`, `8375C` | 4 | 0/0 | 0 | Same as `19` | `A7/D0` |
| `1D` | `cl`, `83784` | 3 | 0/0 | 0 | `(57,0) / (55,58) / (57,0)` | `00/D0` |
| `1E` | `se`, `837A4` | 4 | 0/0 | 0 | Same as `19` | `A7/D0` |
| `1F` | `se`, `837CC` | 4 | 0/0 | 0 | Same as `19` | `A7/D0` |

Only line counts are decimal in this table. The count lookup for scenes
`19`, `1C`, `1E` and `1F` follows the table at `0x13D98` to the
four-line branch at `0x14658`.

## See also

- [Modal pages](../../../engine/modal-pages.md) — F1 help and the waits on pages 3–6
- [Ending animations](../ending.md) — the loops in rooms 44 and 48
- [Chapter interlude](../chapter-interlude.md) — timing, display and Esc handling
- [Child launcher](../children/launcher.md) — arguments and return values for MEMORY

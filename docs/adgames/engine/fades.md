[← Documentation index](../README.md)

# Fades and main loop order

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

The game clock, VGA retrace, sprite animation and subtitle countdowns
advance separately. During a fade the picture stays still and the
palette changes. The interrupt handler `0x401B0` keeps advancing the
clock at `[0x69964]` (`0xB9964`). The main loop reads that clock. Each
VGA wait at `0x10010` polls port `0x3DA` for the end of retrace and then
the start of the next one.

The ordinary loop calls `0x18590` once per rendered iteration. Only the
sprite frame increment depends on a difference between
`current_ticks & ~1` and `last_animation_ticks & ~1`. A delayed call
advances animation at most once. Hover, dialogue, movement and room logic
still follow when the values match.

Each main or modal loop keeps its own previous tick and calls `0x41070`
to decrement the four subtitle counters until that local tick catches
the clock. Neither the interrupt nor the fade decrements them. On return
the caller can charge elapsed time to text it creates **after the fade**
if it writes the text before catching up.

Audio interrupts continue through retrace waits. Fades leave voices and
music playing. A sound call after a fade waits for that fade to return.

## Room entry

A ramp writes each level after four calls to `0x10010`. Each component
is `((source_component & 63) * level) >> 4`. Fade-out uses levels 15
through 0, fade-in 0 through 16. Loading the source palette and writing
the DAC are separate operations. Neither ramp draws pixels, polls input,
advances sprites or runs room logic.

1. Clear the transition's timers and channels, change the location, set
   `[0x68FA2]` and dispatch the new entry handler at `0x1208B`. Load
   and reset room resources at `0x12090`.
2. Fade out the displayed picture at `0x12095` over 64 retrace waits.
3. Compose the room at `0x1209A`, add the optional overlay and draw the
   cursor at `0x120B2`. Copy the frame at `0x120B7..0x120E9`, including
   one retrace wait at `0x120CC`.
4. Load the new palette source at `0x1211D` and fade in at `0x12122`
   over 68 retrace waits with the new picture frozen.
5. On return, `0x12127..0x12133` reads the clock, clears the transition
   byte and sets `last_animation_ticks`. The routine returns at `0x1213D`.

The 133 retrace waits exclude CPU work and resource loading. They give
no fixed count of game ticks. Direct intro fades omit the final reset
of the animation timestamp.

For example, the bank at `0x1C8A2..0x1C8B3` polls the mouse and enters
[location 45](../games/crazy/atm.md). The ATM sets its welcome deadline
to `ticks + 100` at `0x38F7B..0x38F8D`, **before both fades**. Time
passes against that deadline even though the ATM frame routine has to
wait for the caller to resume.

## Intro

Each call in the middle column blocks the actions in the last column.

| Caller | Blocking call | Operations after return |
| --- | --- | --- |
| Prologue | `0x3C5AF`, enter location 48 | Load `spar.pal`, then call fade-in at `0x3C5C8` |
| Prologue, second ramp | `0x3C5C8` | Set case index to 0, then run case 0 and show object `0x1D` |
| Case 3 | `0x3C685`, fade-in after `bombe.pal` | Set wait object `0x1F`, show it and `0x21`, set frame threshold `0x1C` |
| Case 10 | `0x3C8BD`, fade-in after `titelpal.pal` | Show `0x27`, then read the clock and arm a 30-tick wait |
| Case 14 | `0x3CBD4`, fade-in after `loc04.pal` | Resume the common wait tail with the preceding wait state |
| Case 16 | `0x3CBFC`, fade-in | Start the narration with `SP22.VOC`, then read the clock and arm a 110-tick wait |
| Case 19 | `0x3CCCD`, fade-out | Hide current wait object and `0x40`, clear channel 2, compose through `0x3C1CC`, then arm a 10-tick wait |
| Case 21 | `0x3CD55`, fade-in | Start `zoff18.xmi`, show `0x2A`, `0x2B`, `0x29`, start `SP25.VOC` and its text, then arm a 100-tick wait |
| Case 28 | `0x3D0DF`, fade-out | Hide `0x2D`, `0x33`, `0x40`, and current wait object, clear channel 2, compose, then arm a 5-tick wait and start `pui.voc` |
| Case 29 | `0x3D1F1`, fade-in | Start `zoff30.xmi`, show `0x3D`, `0x3B`, `0x39`, `0x34`, then set dialogue deadline from the new clock reading and start the first line |
| Natural completion | `0x3E215`, fade-out | Return to boot, which next calls the manual-check routine |

Case 10 sets the wait object ID and composes before the ramp. Case 29
already shows `0x40` when the ramp starts. The other objects in its row
appear after the ramp.

Only natural completion takes `0x3E1C7..0x3E215`. Escape at
`0x3E0DB..0x3E124` hides sprites, clears channels and jumps to `0x3E21A`
past the last fade-out. In the common tail, `0x3DE74..0x3DE7A` and
`0x3DEA7..0x3DEAD` require `deadline < current_ticks`. Frame waits use
`frame >= threshold`.

## Startup and movement

The `WAHNSINN` branch of the manual check enters bank location 0 at
`0x1A170` and returns success only when entry finishes. Startup then
initializes the camera and inventory at `0x188CF` and calls the opening
at `0x191E4`.

The ordinary check enters location 46 at `0x1A1AC`. Channel colors,
random question selection and question text start at `0x1A1B1` after
the fade. Success enters the bank at `0x1A400` before returning to
startup initialization. Failure skips this entry.

After the account opening returns, `0x191E9..0x19220` schedules the
street scene, fills the walk actors and sets the cursor. The last bank
entry at `0x1922C` completes startup on return.

Movement calls room entry at `0x197E9`. The voice check and optional
`brems.voc` at `0x197EE..0x19847` follow its return. Arrival, swap,
idle and bank scenery checks continue in the same call.

## The ordinary loop

1. Poll `INT 33h` at `0x4000B`.
2. A nonzero button mask with previous full mask `[0x69730]` zero gives
   a new press. Right takes priority. Left also needs the conversation
   lock clear.
3. When the handler returns, `0x40085..0x4008A` stores the most recently
   polled mask. A blocking handler can poll the mouse again.
4. Call `0x18590`, catch subtitle counters up to the current tick, draw
   the scene, overlay and cursor, wait for retrace and display the page.
5. Drain the keyboard through `0x17D9C` until empty and repeat.

Left clicks act on a sampled press. Pressing a second button while the
first stays down gives no new press. A press and release entirely inside
a fade can go unseen. Keys can stay buffered until the separate poll
after display.

## Opening conversations and form

Both modal conversations refresh the clerk deadline, call the dialogue
runner directly, poll the mouse and call `0x18590`. If the first call
leaves the lock set, `0x18590` runs dialogue again. If it clears the
lock, movement and room logic run in that iteration. Escape acts after
drawing. The next loop-head test transfers to the form without another
dialogue iteration.

Animation advances in `0x18590` before the bank scenery test. On expiry
the scenery routine hides `0x56..0x5B`, selects the next table entry,
zeros that object's frame and sets `ticks + 80`. The same pose can span
several VGA iterations before the next even game tick advances it.

The opening form uses the ordinary press test with the previous mask in
local `EDI` (`0x1A9B9..0x1A9EE`). Every iteration sets the actor idle
deadline to `ticks + 150` at `0x1A9AA..0x1A9B4`, polls the mouse, handles
a choice, calls `0x18590`, catches up subtitles, draws, waits and
displays the page. Only then does it drain name-entry keys. Selecting
Jenny calls `0x18590` at `0x1AA34`, Frank at `0x1AA68`. Neither branch
resets the clerk's 80-tick scenery timer.

## See also

- [Timers](timers.md) — interrupt time and audio scheduling
- [Intro](../games/crazy/intro.md) — the cases around each fade
- [Opening](../games/crazy/opening.md) — conversations and account form
- [Manual check](manual-check.md) — question selection and bank entry

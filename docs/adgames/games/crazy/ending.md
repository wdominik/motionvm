[← Documentation index](../../README.md)

# Ending animations

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

Three loops take over from the calling room. The fourth show follows
three objects in room 44. Solving the final evidence board starts a
longer sequence in room 46. The finale in room 48 runs on deadlines
and returns to the ring for two modal pages.

| Routine | Range, end exclusive |
|---|---|
| Fourth show | `0x233E4..0x234CF` |
| Room 13 call to the fourth show | `0x2447F..0x244C1` |
| Board success | `0x39998..0x39E7D` |
| Room 46 setup and dispatch | `0x39924..0x3993D`, `0x3FCC5..0x3FCD8` |
| Board return | `0x3B4D4..0x3B562` |
| Finale | `0x3F770..0x3F966` |
| Room 13 timer and finale call | `0x246A7..0x24712` |

## Frame order

Each loop saves a local subtitle clock before its first entry or case.
It tests the current phase at the loop head, including the first time
through. Several satisfied phases can pass before the next wait. Frame
tests sign-extend a 16-bit object frame to a signed dword. Timed phases
use signed 32-bit absolute ticks and require `deadline < ticks`. A zero
local deadline still takes the test. Arithmetic wraps at 32 bits, so a
deadline that wraps negative can already be due at a positive tick.

An ordinary iteration calls `0x18590`, then `0x41070` until the local
clock catches the tick counter under signed `JL`. It composes through
`0x3C1CC`, toggles the page byte and displays the page through the VGA
routines. The outer caller keeps its own channel clock across the call.
None of the loops consumes mouse clicks.

Only the board animation drains the keyboard. In room 44 and the finale
keys stay buffered for a later caller. The board loop checks the frame
threshold and the special frame-18 condition before draining keys, then
runs frame service. It discards all keys except Escape, including
extended keys. Escape runs cleanup and returns before another frame.
Cleanup adds no final display pass.

## Fourth show in room 44

The caller at `0x2447F..0x244A3` hides room 13 object `0x59`, clears
`D[68FAD]` (flag `0xDD`) and plays sound 4. The helper saves its clock
at `0x233F2`, polls the mouse and enters room 44 at `0x23402..0x2340C`.
The room dispatch points to `0x3FCEF` and the frame dispatch to
`0x3FF2A`. Both return directly. The room has no music call, subtitle
color setup or click action of its own.

The only frame threshold table the helpers copy holds three signed
dwords at `0x114B8`. The helper shows object 0 and waits for frames
**26, 26 and 29** on objects 0, 1 and 2 respectively. At each threshold
it hides the current object and tries to show the next **before**
incrementing and testing the phase count. The last call therefore tries
object 3. Its shipped type is `-1`, so `0x13320` leaves it hidden. Only
then does the helper set `D[68F6D] = 3` (flag `0x9D`) and hide object 2
again.

On return `0x244AD..0x244B7` polls the mouse and enters room 19. Control
returns to room 13's frame caller and its common timer checks continue.

## Success on the final evidence board

At `0x3B51E..0x3B52F` the board caller sets `D[68FA0]` (flag `0xD0`) to
1 before entering room 46. Dispatch at `0x3FCC5` tests for any nonzero
value on every call, regardless of cursor and slot. When set, `0x39924`
plays `ZOFF13.XMI` at `D[52498]` and shows object 32 without setting
colors. The frame dispatcher returns directly.

Room entry at `0x120EC..0x1211D` also tests this byte. Any nonzero value
selects `LOC01.PAL` at `D[49960]`, overriding the room's `abfrage.pal`.
The ending sequence under DOSBox-X shows this override in room 46. The
background still comes from the room table. After entry the caller clears
the flag and calls `0x39998`.

The animation enables and selects cursor `0x54`. A 22-entry jump table
at `0x39940` selects code blocks. Case 0 calls show and then clears the
drawn field directly for each object from 0 through 30. This gives each
one the frame handling of the show routine and leaves 31 and 32 alone.
With the usual nonnegative frame 0, the zero threshold advances at once
to case 1.

| Case | Ordered object changes | Tracked object / threshold |
| --- | --- | --- |
| 1 | Show 0, 5, 6, 7, 8, 9, 10, 11, 12, 27 | 0 / 19 |
| 2 | Show 13, hide 11, then show 15 | 0 / 21 |
| 3 | Hide 13, 5, then show 14 | 0 / 29 |
| 4 | Hide 0, then show 1 | 1 / 29 |
| 5 | Hide 1, then show 2 | 2 / 2 |
| 6 | Show 17 | 2 / 5 |
| 7 | Hide 9, then show 18 | 2 / 8 |
| 8 | Hide 6, 27, then show 19, 20 | 2 / 18 |
| 9 | No object change | 2 / 23 |
| 10 | Hide 7 | 2 / 25 |
| 11 | Show 21 | 2 / 29 |
| 12 | Hide 2, then show 3 | 3 / 1 |
| 13 | Hide 8, 12, then show 22 | 3 / 2 |
| 14 | Hide 10, then show 23, 24 | 3 / 5 |
| 15 | Hide 22, 24 | 3 / 7 |
| 16 | Show 26 | 3 / 8 |
| 17 | Hide 26 | 3 / 16 |
| 18 | Show 25 | 3 / 20 |
| 19 | Hide 25 | 3 / 29 |
| 20 | Hide 18, 3, then show 4, 9 | 4 / 4 |
| 21 | Set deadline to `ticks + 50` | Timed sentinel 99 |

Whenever the tracked object is 1 and its raw 16-bit frame equals 18,
the helper hides 15 and shows 16. It repeats the operation before every
keyboard poll at that frame. Showing an object already drawn keeps its
frame. Showing a hidden one resets it.

Both Escape and natural completion hide objects 0 through 32 and pass
the empty string `D[4995C]` to `0x40E7C` for channels 0, 1 and 2. Each
countdown takes its existing seed. Buffer bytes after the new NUL stay
intact, as does channel 3. The animation leaves the cursor and item
state in place. The caller polls at `0x3B540` and enters room 13 at
`0x3B545..0x3B556`.

## Finale in room 48

Room 13 tests timer `rt[7]` at `0x246A7`. This world timer must be
nonzero and strictly overdue. The caller clears it before the call at
`0x246D4`. The helper saves its clock at `0x3F77B`, polls the mouse and
enters room 48 at `0x3F78B..0x3F795`.

Room 48 exceeds the unsigned bound 47 at `0x3FA84` and `0x3FDBC`. Both
dispatches take the default return, leaving the room without a handler
or frame routine. After room entry the helper loads `LOC04.PAL` at
`D[52C14]` and fades in at `0x3F7B3`. It enables and selects cursor
`0x54` and plays `ZOFF30.XMI` at `D[4DF30]`. The cursor passes the
first-item threshold of 10 set at initialization, so the inventory
includes it when it reads the enable bytes.

Each phase waits for strict signed expiry of its deadline.

| Phase | Actions in order |
|---:|---|
| 0 | Show `0x5B`, set `deadline = ticks + 60`, compose through `0x3C1CC` and fade in again at `0x3F821`. |
| 1 | Set `deadline = ticks + 1` and leave the sprites alone. |
| 2 | Set `deadline = ticks + 60`, hide `0x5B`, show `0x5F` and select a helper sprite from `D[68EF5]`. |

Values 0, 1 and 2 show `0x5C`, `0x5E` and `0x5D` respectively. Other
values show none of the three. Completion hides `0x5F`, `0x5C`, `0x5E`
and `0x5D` in order, polls the mouse at `0x3F950` and enters room 13
before returning. There is no local Escape action or restoration of
the wait cursor.

The caller at `0x246D9..0x24708` plays `SP818.VOC` at `D[4C48C]`, opens
pages 5 and 6 in order, sets flag `0x9E` to 10, polls the mouse and
enters room 21. It returns directly at `0x24711`, skipping the later
room 13 timer checks. Both pages accept Escape. Page 5 has a
`ticks + 140` timeout and page 6 waits for input.

## From the board to the credits

| Address | Action |
|---|---|
| `0x3B525` | Board success writes `D[68FAB] = 1` in room 47. |
| `0x3B556` | After the animation in room 46, EAX requests room 13. |
| `0x246D4` | Room 13 calls the finale. |
| `0x246E8`, `0x246F2` | EAX selects pages 5 and 6 in turn. |
| `0x24708` | On return from page 6, set `D[68F6E] = 10` and request room 21. |
| `0x2ADF0`, `0x2ADFF` | Room 21 starts scene `0x23` and writes the absolute dword deadline 10. |
| `0x2B421`, `0x2B3DD`, `0x2B399` | Start scenes `0x25`, `0x4A` and `0x49` in turn. |
| `0x2B6EC` | The timer requests room 0. |
| `0x1CE00`, `0x1CE44` | Bank scene 6 leads to the quit routine starting in case 1. |
| `0x3EDD7`, `0x3F007` | Case 1 takes its deadline branch and case 14 starts the credits. |
| `0x3F769`, `0x40124` | Set quit dword `D[69724] = 1` and call the outer loop's final fade-out. |

During world dialogue, Escape at `0x18154..0x181A8` calls the shared
cleanup at `0x16DD0` if the dialogue lock is nonzero. It sets no extra
completion flags.

## See also

- [Final evidence board](final-evidence-board.md) — the success branch
- [Location 13](locations/loc-13.md) — the ring and its timers
- [Modal pages](../../engine/modal-pages.md) — the two pages after the finale
- [Quitting](../../engine/quitting.md) — the credits and final fade

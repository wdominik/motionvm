[← Documentation index](../../../README.md)

# Location 21 — Serge and Sabrina's sitting room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The sitting room has walking exits to rooms 10, 22 and 23. Its frame routine can
also take the player straight to room 19 or 0 after sampling the mouse. Thirteen
dialogue scenes share the current walk actor. Scene `0x49` chooses its other
speaker according to `D[68EF5]`.

## Dispatch

Only index 21 selects the click stub `0x3FB83..0x3FB91` and frame stub
`0x3FE44..0x3FE4B`. The entry and click handler occupies `0x2AB48..0x2B307` with
its last return at `0x2B306`. The eight DWORDs at `0x2B308..0x2B328` form the
state jump table. Execution of the frame routine begins at `0x2B328` and ends
with the return at `0x2B6F5`, just before `0x2B6F6`. All ranges have exclusive
ends.

Neither routine calls launcher `0x1AF4C` or chapter interlude `0x3E2C0`. The
room has no separate loop. Rooms 22 and 23 have their own handlers.

## Room data and the chapter 1 route

Palette ID 22 names `loc18.pal` and selects zero-based background BMS index 21.
The usual music is `ZOFF22.XMI`. Before actor initialization the walk row has
selector 2, with destination and current coordinates `(29,58)`. Objects `0x50`
through `0x65` have types 348–369. Only `0x55` starts drawn and entry hides it.

Slots 0–13 use polygons 206–219. Slots 0–4 and 12 start disabled, 5–11 and 13
enabled. Slots 14–16 have polygon −1. Slot 17 has disabled polygon 485. Slots 12
and 13 have identical geometry, so the first-hit scan picks 12 whenever it is
enabled.

In room 10, Use opens the right door in slot 4. Walk enters room 21 on side 1.
In chapter 1 with `D[68F30]==0` and no pig return, entry starts neither a local
timer nor a dialogue. After the fade and walk-in, Use opens the door in
slot 11 and Walk returns to room 10 on side 1. Point `(155,60)` lies within that
door's polygon 217, whose vertices are `(139,27)`, `(172,35)`, `(169,85)` and
`(150,87)`.

## Entry

The loop at `0x2AB61` increments the index before storing through the
drawn-field base minus four, hiding `0x50` through `0x5E`. Entry clears door
byte `D[68F31]`, explicitly hides `0x52` and `0x53` and shows `0x54`. Wherever
entry selects one of the pair, it shows `0x53` for Frank and `0x52` for Jenny.

Two tests precede the chapter switch.

- If `D[68F30]==0x40`, show `0x65/0x50/0x57/0x56`, write `0x48` to that byte,
  show the protagonist-dependent object and set `D[69786]=ticks+35`.
- At `0x2AC0E`, if pig stage `D[68F35]==3` (flag `0x65`), set timer 2 at
  `D[69782]=ticks+50` and show `0x57/0x56`.

| Chapter | Entry action |
| ---: | --- |
| 1 | If `D[68F30]==0`, set `D[68F69]=3` and show `0x53` for Frank or `0x52` for Jenny. Both branches bypass the default rose action |
| 2 | For `D[68FA7]==0` show rose `0x5D` and enable slot 12. Taking the rose leaves no explicit slot reset on the next entry |
| 5 | Run the special entry only for `D[68F6E]==10`. Otherwise bypass the default rose action |
| Other, including 3 and 4 | Hide `0x5D` and disable slot 12 |

### Chapter 5 and music

At `0x2ACD5` the special entry hides `0x54`, shows `0x64` and shows `0x54`
again. It selects `0x61` for `D[68EF5]==0`, `0x5F` for 1 and `0x63` otherwise.
It shows `0x65/0x57/0x50/0x56`, the protagonist-dependent `0x53` or `0x52`, then
`0x5A/0x5B`. It hides the current actor, puts protagonist +1 at `(218,48)`,
makes that actor current, updates the walk coordinates, shows the actor and
starts scene `0x23`.

`0x2ADF5` writes **absolute deadline 10** to `D[6978E]` without adding the
clock. After the scene starts, EDX carries zero into the common tail. The tail
applies the following tests in order.

1. `D[68F30]==0x48` takes priority. Place protagonist +1 at `(218,48)`, update
   its current coordinates, hide it, make it current, play normal room music and
   return without walk-in.
2. Otherwise a nonzero EDX selects normal music followed by walk-in.
3. With EDX zero, `0x2AEB2` calls `0x1273C` for `ZOFF30.XMI` and skips walk-in.

## Clicks

At `0x2AEC2` the busy check calls `0x17BC8` with list `D[3664C]` (`0x1D,0x1E`)
and count `D[36654]` (2). Walk, arrival and reach timers block clicks, as does a
drawn word of exactly 1 for either protagonist-relative object. A busy click
leaves channel formatting alone. Otherwise the line colors become `E0/99/80`.

| Slot | Walk (4) | Talk (5) | Use (6) | Look (7) |
| ---: | --- | --- | --- | --- |
| 0 | None | Default | Default | SP426 |
| 1 | None | Default | Default | SP427 |
| 2 | None | Default | Default | SP430 |
| 3 | None | Default | Default | SP431 |
| 4 | None | Default | Default | SP432 |
| 5 | None | Default | Default | SP433 |
| 6 | None | Default | Default | SP434 |
| 7 | None | Default | Default | SP435, shared text `ich sehe... nichts!` |
| 8 | None | Default | Default | SP436 |
| 9 | Room 22, side 2 | Default | Default | SP437 |
| 10 | Room 23, side 2 | Default | Default | SP438 |
| 11 | Room 10, side 1, only if door byte `D[68F31]!=0` | Default | Toggle door | SP440, shared outside text |
| 12 | None | None | Collect rose | SP428 |
| 13 | None | Default | Default | SP439 |

Unlisted pairs have no local action. Closing the door plays sound 2, clears
`D[68F31]` and hides `0x5C`. Opening plays sound 3, shows `0x5C` and sets the
byte. Entry here always resets both the byte and the object, unlike the door in
room 19.

Rose pickup at `0x2AF85` plays SP429 and then sound 1. At `0x2AF9E..0x2B000` it
sets `D[68FA7]=1` (flag `D7`), hides `0x5D`, disables slot 12 and calls
`0x17C48` with cursor `0x34`, direction 2, side 0 and the current walk
coordinates. The helper grants the rose (`0x34`), enables cursor 2 and selects
it. Slot 13 stays available. Disabling slot 12 prevents a second pickup in
ordinary play. The handler itself has no such guard. Flag and item offsets are
hexadecimal from `D[68ED0]` and `D[697EC]` respectively.

## Frame order

A deadline is due only when nonzero and strictly below `ticks` as a signed
DWORD. The routine clears it before acting.

| Order | Check | Action |
| ---: | --- | --- |
| 1 | `D[6978A]` at `0x2B32E` | Sample the mouse at `0x2B35B`, load room 0 at `0x2B6EC` and return |
| 2 | `D[69792]` at `0x2B367` | Start scene `0x49`, then set `D[6978A]=ticks+30` |
| 3 | `D[697AA]` at `0x2B3AB` | Start scene `0x4A`, then set `D[69792]=ticks+30` |
| 4 | `D[6978E]` at `0x2B3EF` | Start scene `0x25`, then set `D[697AA]=ticks+30` |
| 5 | `D[68F30]` at `0x2B433` | Run one state branch, then continue with the remaining timers |
| 6 | `D[69786]` at `0x2B595` | Set `D[68F30]=2` and start scene `0x3F`. State 2 waits for the next pass |
| 7 | `D[69782]` at `0x2B5D3` | Set `D[68F35]=4`, hide the current actor, restore the default actor ID without showing it and start scene `0x47` |
| 8 | `D[6979E]` at `0x2B63E` | Hide photo pose `+0x1D`, show the current actor, hide `0x65/0x50/0x57/0x56`, sample the mouse at `0x2B6E2`, load room 19 at `0x2B6EC` and return |

Both loads end the routine. The first bypasses all later checks. `0x40342`
samples the mouse (`INT 33h`, function 3) without calling fade-out `0x11580`.
The room loader changes the room state, resets timers and runs the entry handler
before its blocking wait. It resets `D[697AA]`, shared with room 19, but
preserves `D[6979E]`, the rental and photograph timer.

### The state table at `0x2B308`

| Branch | Old state | New state | Scene or action |
| --- | ---: | ---: | --- |
| `0x2B44D` | 2 | 3 | Scene `0x40` |
| `0x2B463` | 3 | 4 | Scene `0x41` |
| `0x2B479` | 4 | 5 | Scene `0x42` only if `D[69121]==1`, otherwise no dialogue |
| `0x2B49C` | 5 | 6 | Scene `0x43` |
| `0x2B4B2` | 6 | 7 | Scene `0x44` |
| `0x2B4C8` | 7 | 8 | Scene `0x45` |
| `0x2B4DE` | 8 | 9 | Scene `0x46` |
| `0x2B4F4` | 9 | `0x3A` | Set up the photograph pose and play the line below |

The last branch sets `D[6912D]=1` and `D[69121]=1`, hides the current actor,
places and shows protagonist `+0x1D` at `(218,48)` and sets `D[6979E]=ticks+50`.
It sets line colors and plays `SPFR441.VOC` or `SPJE441.VOC` with the same text
for both protagonists. There is no separate camera sound. Room 19 receives state
`0x3A` on entry.

## Dialogue scenes

All 13 scenes use the current walking actor. The player talks and listens with
offsets `+8` and `+1` except in `0x47`, which uses `+9` and `+2`. NPC IDs are
absolute hexadecimal values, with zero for an absent object. All NPC sets have
color `D0`. Counts are decimal.

| Scene | Table VA | Count | NPC prefix | Setup |
| --- | --- | ---: | --- | --- |
| `0x23` | `0x83850` | 9 | `va` | A |
| `0x25` | `0x838AC` | 6 | `va` | A |
| `0x3F` | `0x842A8` | 6 | `se` | B |
| `0x40` | `0x842E4` | 6 | `sa` | C |
| `0x41` | `0x84320` | 7 | `se` | B |
| `0x42` | `0x84368` | 4 | `sa` | C |
| `0x43` | `0x84390` | 4 | `sa` | C |
| `0x44` | `0x843B8` | 5 | `se` | B |
| `0x45` | `0x843EC` | 3 | `sa` | C |
| `0x46` | `0x8440C` | 5 | `se` | B |
| `0x47` | `0x84440` | 8 | `sa` | C, player heads `+9/+2` |
| `0x49` | `0x844C4` | 24 | State-dependent | D |
| `0x4A` | `0x845B4` | 8 | `va` | A |

| Setup | Idle | Talk | Listen | Routines |
| --- | --- | --- | --- | --- |
| A | `(5A,0)` | `(59,5B)` | `(58,5B)` | `0x14D7B` and `0x159E5` |
| B | `(65,50)` | `(51,65)` | `(65,0)` | `0x157AC`, count table `0x13DD0` |
| C | `(57,56)` | `(55,57)` | `(57,0)` | `0x1582D`, `0x158BA` and `0x1594C` |

Setup D at `0x15A74` and the scene `0x49` runner at `0x1BF0A` both test
`D[68EF5]`. Setup uses the same fallback pair for every value above 1. The
runner accepts only three values.

| `D[68EF5]` | Idle and listen | Talk | Voice prefix |
| ---: | --- | --- | --- |
| 0 | `(64,61)` | `(64,60)` | `ge` |
| 1 | `(64,5F)` | `(64,5E)` | `al` |
| 2 | `(64,63)` | `(64,62)` | `vl` |
| Other | `(64,63)` | `(64,62)` | Return without running a line |

All 13 tables contain valid initialized string pointers. The shipped archives
contain all 152 distinct required VOC files across both protagonists, the three
scene `0x49` speakers and the standalone lines. The count excludes voice 99
continuation records. That exclusion has no effect on the voice loader.

## See also

- [Room 19](loc-19.md) — the photograph sequence after the return
- [Location graph](graph.md) — the three walking exits
- [Dialogue](../../../engine/dialogue.md) — speaker setup and continuation records
- [Documentation index](../../../README.md) — the adgames family

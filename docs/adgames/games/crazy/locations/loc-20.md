[← Documentation index](../../../README.md)

# Location 20 — the kitchen

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The kitchen uses palette ID 21 (`loc17.pal`), background 20 and music
`ZOFF32.XMI`. The selector-2 walk record gives `(55,49)` for both
default and current coordinates. Slots 0–10 use polygons 195–205.
Slots 1 and 5–10 start enabled. Slot 17 has disabled polygon 485.

Only index 20 in each of the two 48-entry dispatch tables selects
the kitchen stubs. The ranges below exclude their end addresses.

| Routine | Dispatch | Range |
|---|---|---|
| Entry and clicks | `0x3FB75..0x3FB83` | `0x29A80..0x2A6F8` |
| Frame | `0x3FE3D..0x3FE44` | `0x2A6F8..0x2AB47` |

Item and flag IDs are hexadecimal. `F[x]` is byte `D[68ED0+x]` and
`I[x]` is byte `D[697EC+x]`.

## Entry

Entry runs before the busy check. It hides objects `0x48` through
`0x4E`, `0x51` through `0x5B`, `0x61`, `0x5E` through `0x60`, `0x65`
and protagonist offsets `0x1D/0x1E`. It disables slots 10, 4 and 0.
The loop at `0x29ADF` increments the index before writing through the
drawn field's base minus four. Cabinet contents `0x5C/0x5D` and slots
2, 3 and 1 therefore escape the general reset on reentry.

Entry shows exit `0x64` and writes `D[68F2E] = 1`. If the sugar byte
`D[68F2A]` is zero it shows `0x65` and enables slot 10. The five
entries at `0x29A6C` select the chapter branches.

| Chapter | Target | Actions |
|---|---|---|
| 1 | `0x29BFD` | Test the kitchen stage and the kitchen-entry byte as below. |
| 2 | `0x29CD9` | At puzzle stage `D[68F71] == 0`, show the cook and enable slot 1. Call walk-in. |
| 3 | `0x29D27` | If `D[68F72] == 15`, write 16, set story stage `D[68F17] = 2`, enable slot 0, restore the default actor and start `0x3B`. Call walk-in. |
| 4 | `0x29E17` | Take the ordinary branch, calling walk-in and repeating the exit-open writes. |
| 5 | `0x29D9E` | At meal stage `D[68F2B] == 0`, show meal `0x62`, enable slot 4, show the cook and enable slot 1. Call walk-in. |

The ordinary branch also handles other chapters. Room music follows
every entry branch.

In chapter 1, kitchen stage 5 skips walk-in and all actor and idle
setup. Otherwise entry shows the cook `0x51/0x58`. A zero kitchen-entry
byte sets stage 1 and greeting `D[69782] = ticks + 40` and calls
walk-in. A nonzero byte sets stage 4, places the default actor and
player parts, copies the default point to the current walk coordinates
and sets the idle timer for 150 ticks.

This placement at `0x29C62..0x29CC9` bypasses `0x19458`. It leaves the
previous actor visible if already shown, makes no show call for the
default actor and consumes no companion.

## Clicks

The busy check at `0x17BC8` can return before channel 0 takes colors
`(0xE0,0x99,0x80)`. Cursors 4, 5, 6 and 7 mean Walk, Talk, Use and Look.
Look text and voice names use CP437. Unlisted pairs do nothing.

| Slot | Look | Use |
|---|---|---|
| 0 | `SP410` | Default |
| 1, cook | `SP411` | Default |
| 2, funnel | `SP412` | Take `0x36`, set `D[68F2C]`, hide `0x5C`, disable slot 2 and reach at `(x+90,y)`, direction 2, side 1. |
| 3, gloves | `SP413` | Take `0x38`, set `D[68F2D]`, hide `0x5D`, disable slot 3 and reach at `(x+30,y)`, direction 2, side 1. |
| 4, meal | `SP414` | Before permission play `SP424`. With permission take `0x44` at the current point, direction 1, side 0, set meal stage 2, hide `0x62`, disable slot 4 and play `SP415`. |
| 5 | `SP417` | Toggle cabinet `0x5E`. |
| 6 | `SP418` | Toggle cabinet `0x61`. Closing hides gloves `0x5D` and disables slot 3. Opening shows them and enables the slot only if the gloves remain. |
| 7 | `SP419` | Toggle `0x5F` and `0x60` together. Closing hides funnel `0x5C` and disables slot 2. Opening shows it and enables the slot only if the funnel remains. |
| 8, exit | `SP423` | Toggle the exit byte and `0x64`. |
| 9 | `SP422` | With the mixture enabled play `SP421`, otherwise do nothing. Applying cursor `0x31` itself tests the Strudel requirements. |
| 10, sugar | `SP416` | Only with the exit closed, set the sugar byte, hide `0x65`, disable slot 10 and take `0x30` at the current point, direction 2, side 0. |

Talk on slot 0 starts `0x3B`. Slots 2–8 and 10 give default Talk. Slot
9 has no default Talk. Slot 1 has just two Talk branches, with the
departure timer set at different points.

- In chapter 2, `0x29ED0..0x29F01` requires puzzle stage `A1 == 0`.
  It writes `A1 = 1`, starts `0x3A` and sets departure for 20 ticks later.
- In chapter 5 at meal stage 0, set departure for 20 ticks later, set
  meal stage 1 and start `0x3E`.

Closing a door or cabinet plays sound 2 and opening one plays sound 3.
Pickups play sound 1 and use `0x17C48` with its ten-tick pose swap and
selection of cursor 2.

### The cook's departure

From the office, Use on slot 7 opens the door and Walk leads to room 9.
Use on room 9 slot 6 opens the kitchen. Walk through slot 5 or 6. In
chapter 2, stage zero makes the cook available. Talking to
the cook leaves the player in the kitchen. The cook's departure reopens
the exit at signed frame 22 or above. Walk on slot 8 requires the exit
byte to be nonzero and returns to room 9, side 2.

## Frame order

The first test reads story stage `D[68F17]`. Stage 2 becomes 3 and
starts `0x3C` if variant byte `D[68EF5]` is zero, `0x3D` otherwise.
The call continues into the timer checks. Stage 3 plays sound 0 and
becomes 5. If `D[68F50] == 4`, it enters room 13 at `0x2A754`.

That room call resumes **at `0x2A759`**. The loader resets room timers,
so the checks run with those reset timers and the destination's mutable
object row. The story stage test does not repeat. The room calls at
`0x2A9A4` and `0x2AAFB` return immediately without any more kitchen
checks.

All deadlines below require a nonzero value and signed
`deadline < ticks`. Equality waits. The frame takes the tests in table
order.

| Test | Action |
|---|---|
| Greeting `D[69782]` | Clear the deadline, set the throw for 30 ticks later, restore the default actor and start `0x38`. |
| Kitchen stage 1, throw `D[69786]` | Clear the deadline, hide the cook and current actor, zero the frame of `0x55` for Frank or `0x56` otherwise, show it and set the pan timer for 30 ticks later. |
| Kitchen stage 4 | Only if the drawn words of both `0x53` and `0x54` are zero, hide the cook and current actor, make protagonist `+2` current, show `0x53` for Frank or `0x54` otherwise and set the pan timer for 30 ticks later. |
| Pan `D[6977E]` | Stop the sample. If sound is enabled, play `PFANNE2.VOC`. Stage 1 becomes 2 and enters room 9 at `0x2A9A4` with an immediate return. Otherwise, unless already at stage 5, hide the four pan poses, set stage 5, start `0x39`, hide protagonist `+0x22`, show the current actor and set departure for 20 ticks later. |
| Departure `D[6978A]` | Hide `0x51` through `0x58`, show `0x57` and disable slot 1. |
| Puzzle return `D[6978E]` | Enter room 13 at `0x2AAFB` and return immediately. |
| Departure animation | If the raw drawn word of `0x57` equals 1 and its signed frame word is at least 22, hide it, show exit `0x64` and set the exit-open byte. |

## Dialogue

Setup runs at `0x15627..0x157AC`. The counts and branch selections
come from `0x142B7..0x1435F`, `0x153A5` and `0x158A3`. Dispatch runs at
`0x1BD8A..0x1BE32`. All seven scenes use prefix `ge`, protagonist
offsets `9/2` for talking and listening and color `0xD0` for the other
speaker. Sprite IDs in the last column are hexadecimal.

| Scene | Table | Count | Other speaker, idle / talk / listen |
| --- | --- | ---: | --- |
| `0x38` | `0x8404C` | 1 | `(51,58) / (52,58) / (51,58)` |
| `0x39` | `0x84058` | 6 | Same |
| `0x3A` | `0x84094` | 12 | Same |
| `0x3B` | `0x8410C` | 11 | `(59,5B) / (5A,5B) / (59,5B)` |
| `0x3C` | `0x8417C` | 8 | Same as `0x3B` |
| `0x3D` | `0x841CC` | 14 | Same as `0x3B` |
| `0x3E` | `0x84258` | 8 | Same as `0x38` |

The 60 ten-byte records contain CP437 text and reference VOC files for
both protagonists. VOC 99 follows the shared missing-sample behavior.

## Ingredient dependencies

**Gloves and funnel.** Use cabinet slot 6 and then slot 3 to take
gloves `38` at `0x2A0B4`, setting taken byte `5D`. Use cabinet slot 7
and then slot 2 to take funnel `36` at `0x29FF6`, setting byte `5C`.

**Sugar.** Entry opens exit slot 8 and exposes slot 10 if `F[5A]==0`.
The sugar remains out of reach while the exit is open, even with its
hotspot enabled. Close the exit at `(74,84)` in polygon 203, then Use
slot 10 at `(126,47)` in polygon 205, the rectangle `(120,39)..(133,56)`.
Slot 5 only toggles a cabinet.

At `0x2A1A6` the handler tests slot `0A`, at `0x2A1D9` cursor 6 and at
`0x2A1E2` the closed exit `F[5E]==0`. It sets `F[5A]=1` at `0x2A1F9`,
hides `65`, disables slot 10 and grants `30` at `0x2A25B..0x2A260`.
Reopen slot 8 to walk out. The
[fore-tent termites](loc-12.md#ingredient-dependencies) take the sugar
and expose the wooden hand needed to convert the brush.

## Strudel

Applying mixture `31` from inventory to slot 9 takes the branch at
`0x2A538..0x2A5FB`. The first test requires a nonzero brush conversion
byte `D[68F94]` (`F[C4]`), otherwise the reply is `SP425`. The next
requires scissors byte `D[6981B]` (`I[2F]`) to equal 1, otherwise
`SP420`. At `0x2A565` the [launcher](../children/launcher.md) calls
child 5, `SUB5/MPLAY.EXE`, with the [Strudel program](../children/mplay.md)
`STRUDEL`. The caller waits with the mixture still in inventory.

Only result **11** (`0x0B`) takes the success branch at `0x2A56A`.
Other results leave the mixture available for another try. Success
writes `D[6911D]=2` (`24D=2`) and puzzle stage `D[68F71]=9`
(`A1=9`), selects cursor 0, clears `I[31]` and rebuilds the cursor
list. It requests sound 0, writes scene dword `D[68F84]=1`, plays
`SP815` and calls `0x17164(1)` to open page 1.

Escape closes the page through its input loop. Only after the page
returns does `0x2A5BE` set the deadline for 20 ticks later. The kitchen
frame then loads room 13 when the timer is due. Room 13 runs the show.

## See also

- [Child program launcher](../children/launcher.md) — return to the kitchen
- [MPLAY](../children/mplay.md) — the construction games
- [Location 12](loc-12.md) — the hand and brush conversion
- [Location 13](loc-13.md) — the show in the ring
- [Modal pages](../../../engine/modal-pages.md) — page 1 after Strudel

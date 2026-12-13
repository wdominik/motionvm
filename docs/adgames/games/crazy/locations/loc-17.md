[← Documentation index](../../../README.md)

# Location 17 — The utility room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The utility room has two timed sequences that share one state byte. The
route through this room in chapter 1 and the local fades run entirely
inside `CRAZY.EXE`. A later puzzle at slot 3 calls `MPLAY.EXE` in `SUB8`.

| Routine | Range or entry |
| --- | --- |
| Entry and clicks | `0x267DC..0x279B0`, return at `0x279AE` |
| Frame | `0x279D0..0x27F40`, return at `0x27F3E` |
| Dispatch | Click `0x3FB4B` and frame `0x3FE28`, unique to index 17 |
| Dialogue setup | `0x14387`, counts at `0x158A3` and `0x16B6B` |
| Dialogue runner | Scenes `0x2E` and `0x14D` |
| Minigame | Launcher index 8, branch at `0x1B0A8` |

The ranges exclude their end addresses. The eight DWORDs between the
routines, `0x279B0..0x279D0`, are the frame sequence jump table. The five
DWORDs at `0x27F40..0x27F54` belong to room 18. Neither room 17 routine
calls the mouse sampler `0x40342`.

## Entry and the door to the dressing room

In dressing room 16, slot 6 is polygon 146 and contains (170, 60). Use
opens the door with flag `0x51` and object `0x5F`. Walk enters room 17
on side 2. The return door has its own flag and object. Entry leaves
that door as it is.

Palette 18 is `loc14.pal`, the background is BMS index 17 and the music
is `ZOFF16.XMI`. The walk record has selector 2 and both current and
default position (74, 55). Slots 0–16 map to polygons 153–169. Slot 17
is disabled and names polygon 485.

Entry always disables slot 11 and hides `0x5C`. In chapter 3, if the
drawn words of `0x58` and `0x56` are both zero and unsigned stage
`F[0xA2] < 10`, it shows `0x61` and `0x59` and enables slot 4. In chapter
4 it hides `0x61`. Other object states and door flags survive. All paths
finish with room music followed by the walk in.

Item and flag IDs are hexadecimal. `F[x]` is byte `D[68ED0+x]` and
`I[x]` is byte `D[697EC+x]`.

| Flag | Operand | Local use |
| --- | --- | --- |
| `F[0x53]` | `D[68F23]` | Door to room 16, nonzero means open |
| `F[0x54]` | `D[68F24]` | Open cabinet at slot 1 |
| `F[0x55]` | `D[68F25]` | Shared byte for both local timed sequences |
| `F[0x7B]` | `D[68F4B]` | A value of 15 reveals `0x60`. Pickup writes 20. |
| `F[0x80]` | `D[68F50]` | Slot-16 item pickup writes 1 |
| `F[0x8A]` | `D[68F5A]` | Installing item `0x14` writes 7 |
| `F[0xA2]` | `D[68F72]` | Third-chapter puzzle stage |
| `F[0xC4]` | `D[68F94]` | Slot-10 item-conversion state |
| `F[0xC5]` | `D[68F95]` | Item `0x1D` already taken |
| `F[0xCC]` | `D[68F9C]` | Scheduled helper cleanup request |
| `F[0x250]` | `D[69120]` | External puzzle completion byte |
| Idle step | `D[6976C]`, byte | Installation writes 2 |
| Companion departure | `D[697AA]` | Shared DWORD deadline for the fade sequence |

## Clicks

The busy list at `0x8662C` holds a single sentinel, −1. Only the common
arrival, walk and swap timers can block a click. After this check the
handler sets the narrator colors to `(E0,99,80)`.

Cursors 4–7 are Walk, Talk, Use and Look. Every slot from 0 through 16
has default Talk. Slots 5, 6, 8, 9, 14 and 15 have default Use. Walk on
1 and 7 also gives the default Use line. Other unlisted pairs do nothing.
The paired operands below give the CP437 text and voice name in that order.
Object tests use the raw drawn word.

| Slot | Look, text / voice | Other actions |
| ---: | --- | --- |
| 0 | `D[4CCFC]` / `D[4CCF0]` | At (45, 60) in polygon 153, Use toggles `F[0x53]` and `0x68` with sounds 2/3. Walk with a nonzero flag returns to room 16, side 2. |
| 1 | `D[4CD24]` / `D[4CD18]` | Before chapter 3 Use toggles the cabinet. From chapter 3 on it plays `D[4CD48]` / `D[4CD3C]`. |
| 2 | `D[4D150]` / `D[4D144]` | Use plays sound 1 and grants `0x0F` with a reach at the current coordinates, direction 2, side 1. Set `F[0x7B] = 20`, hide `0x60`, disable slot 2 and play `D[4D184]` / `D[4D178]`. |
| 3 | `D[4CE3C]` / `D[4CE30]` | Walk and Use depend on the chapter, object and item tests below. |
| 4 | `D[4CEF4]` / `D[4CEE8]` if `0x63 == 1`, otherwise `D[4CF38]` / `D[4CF2C]` | Use and the cable (`0x11`) have separate branches below. |
| 5 | `D[4D03C]` / `D[4D030]` | Item `0x1D` plays sound 1 and `D[4D070]` / `D[4D064]`, shows `0x63`, selects cursor 2 and disables slot 5. If `0x58 == 1`, set shared state 0, stage 8 and timer 5 to `ticks+5`. Keep `0x1D`. |
| 6 | `D[4D090]` / `D[4D084]` | Item `0x1D` only plays `D[4D0C4]` / `D[4D0B8]`. Installing `0x14` plays sound 1 and `D[4D0E4]` / `D[4D0D8]`, shows `0x62`, disables slot 6, enables slot 5, removes the item, clears the cursor and sets the idle byte to 2 and `F[0x8A]` to 7. |
| 7 | `D[4D1DC]` / `D[4D1D0]` | Use plays sound 1, grants `0x23` with a reach in direction 2, side 0, hides `0x65` and disables slot 7. |
| 8 | `D[4D1A4]` / `D[4D198]` | |
| 9 | `D[4D1C4]` / `D[4D1B8]` | |
| 10 | Depends on whether `F[0xC4]` is nonzero | Use tests the same flag. Item `0x18` sets it, removes `0x18`, clears the cursor, grants `0x0D` if its byte is zero, selects it and plays sound 1 and `D[4D37C]` / `D[4D370]`. |
| 11 | `D[4D244]` / `D[4D238]` | Use requires `F[0xC5] == 0`. Play sound 1 and `D[4D278]` / `D[4D26C]`, grant `0x1D` with a reach in direction 2, side 0, hide `0x5B`, set the flag to 1 and disable slot 11. |
| 12 | `D[4D424]` / `D[4D418]` | Use toggles `0x66` with sounds 2/3. Closing hides `0x66` and `0x5B` and disables slot 11. Opening shows `0x66`, then shows `0x5B` and enables slot 11 only if `F[0xC5]` is zero. |
| 13 | `D[4D450]` / `D[4D444]` | Use toggles `0x67` with sounds 2/3. Closing hides `0x67` and `0x64` and disables slot 10. Opening shows both and enables slot 10. |
| 14 | `D[4D120]` / `D[4D114]` | |
| 15 | `D[4D218]` / `D[4D20C]` | |
| 16 | `D[4D3A4]` / `D[4D398]` if `0x59 == 1`, otherwise `D[4D3D0]` / `D[4D3C4]` | Use sets `F[0x80] = 1`, plays `D[4D40C]` / `D[4D400]` and sound 1, grants `0x1A` with a reach in direction 2, side 1, hides `0x5A` and disables slot 16. |

### The cabinet at slot 1

Opening plays sound 3, sets `F[0x54]` to 1, hides `0x50` and `0x61`,
shows `0x53` and `0x51` and arms timer 3 for `ticks+20`. It then starts
`0x2E` in chapter 1 or `0x14D` otherwise. Closing plays sound 2, clears
the byte, shows `0x50` and hides `0x53` and `0x51`. The timer keeps running.

| Scene | Prefix/table | Count | Voice scene |
| --- | --- | ---: | ---: |
| `0x2E` | `te`, `0x83AE0` | 6 | 46 |
| `0x14D` | `te`, `0x83B1C` | 9 | 333 |

Both setups use the current actor, protagonist offsets +9/+2 and player
color `A7`. NPC idle and listen use `(52,0)`, talk uses `(51,0)` and the
color is `D0`. Sprite IDs are hexadecimal. Measured over the shipped NDX
archives, all 23 distinct VOC names for the two protagonists are present
and their payloads decode.

### Slot 3 and the minigame

Walk requires the drawn word of `0x61` to equal 1. The item test and
stage `F[0xA2]` then determine the result.

| Condition | Walk result, text / voice |
| --- | --- |
| `I[0x21] == 1`, stage below 8 | `D[4CD78]` / `D[4CD6C]` |
| `I[0x21] == 1`, stage 8 | Launch the minigame |
| `I[0x21] == 1`, stage above 8 | `D[4CDAC]` / `D[4CDA0]` |
| Item test fails, chapter 3 | `D[4CDE4]` / `D[4CDD8]` |
| Item test fails, other chapters | `D[4CE1C]` / `D[4CE10]` |

In chapter 3 Use has the same object, item and stage tests. Its three
refusals use `D[4CE4C]`, `D[4CE74]` and `D[4CEA0]`. In chapter 4 Use
toggles `0x61` and forces a sample change. Sample mode controls playback
independently of speech mode. Closing uses `CARDOOR.VOC`, hides `0x60`
and disables slot 2. Opening uses `STAHLTUR.VOC` and reveals `0x60` and
enables slot 2 only if `F[0x7B] == 15`.

In other chapters Use clears the shared sequence byte, places the sprite
at protagonist base + `0x0F` at (current x + 70, current y), zeros its
frame and shows it. The handler hides the current actor, sets timer 1 to
`ticks+8` and the idle deadline to `ticks+500`.

The launch branch at `0x26B5A` or `0x26C5B` plays `SP816.VOC` through
`0x12840` and opens [page 2](../../../engine/modal-pages.md) through
`0x17164`. The two calls return at `0x26B6E` and `0x26C6F` to identical
launch and result handling. The call `0x1AF4C(8)` enters `SUB8` and runs
[`MPLAY.EXE`](../children/mplay.md) with `MINIF.TOK` for Frank (base 0)
or `MINI.TOK` otherwise. Only `eax == 11` sets `F[0x250]` to 2 and the
stage to 9.

### Slot 4 and the cable

Use tests the drawn words in order.

1. If `0x63` and `0x58` both equal 1, clear the shared state and arm
   timer 5 for `ticks+5`.
2. Otherwise, if `0x56` equals 1 at stage 9, disable slot 4, hide `0x56`,
   show `0x54`, play `D[4CF7C]` / `D[4CF70]`, advance to stage 10 and
   arm timer 2 for `ticks+10`. Grant the cable (`0x11`) only if its byte
   is zero, then select cursor 2.
3. At another stage with `0x56` equal to 1, play `D[4CF94]` / `D[4CF88]`.
   Otherwise play `D[4CFD4]` / `D[4CFC8]`.

Using `0x11` plays `D[4D010]` / `D[4D004]` and sound 1, removes the cable,
clears the cursor, hides `0x59` and shows `0x58`. If the stage is already
8, the handler clears the shared state and arms timer 5 for `ticks+5`.
At any other stage a drawn value of 1 for `0x63` sets the stage to 8
**without arming the timer**.

The direct grants of the returned cable at `0x26FAB` and painted brush
`0x0D` at `0x27692` preserve any existing nonzero enable byte. The cursor
selections still take place.

## Frame order

Every deadline must be nonzero and satisfy the signed DWORD comparison
`deadline < ticks`. The routine clears the deadline before acting.

1. For a nonzero `F[0xCC]`, hide absolute objects `0x48..0x4E` through
   `0x13464` and clear the flag.
2. At the scheduled scene deadline call the shared helper `0x170E8`.
3. Timer 1 (`D[6977E]`) shows `0x61`, hides protagonist + `0x0F` and
   resets and shows `0x5C` for Frank or `0x5D` otherwise. It arms the
   shared deadline `D[697AA]` for `ticks+8`.
4. Timer 2 (`D[69782]`) plays sound 3 and hides `0x54` and `0x61`.
5. Timer 3 (`D[69786]`) plays sound 2, clears the cabinet byte and hides
   `0x53`, `0x51` and `0x52`.
6. Timer 5 (`D[6978E]`) sets the idle deadline to `ticks+200` and runs
   the short sequence.
7. The shared deadline `D[697AA]` sets idle to `ticks+200` and runs the
   eight-entry fade sequence. Each branch returns after its own last step.

### Timer 5

Both sequences read and increment the same byte, `F[0x55]`. Timer 5
interprets it as follows.

| State | Action |
| ---: | --- |
| 0 | Place the current actor at (0, 51), leaving the walk record's coordinates intact. Hide `0x59` and `0x63`, show `0x55`, rearm for `ticks+12` and increment the byte. |
| 1 | Hide `0x58`, show `0x57` and `0x5A`, enable slot 16, rearm for `ticks+23` and increment. |
| 2 | Hide `0x55` and `0x57`, show `0x56`, restore the actor position from the walk record, leave the timer at zero and increment. |
| Other | Leave the timer at zero and the state unchanged. |

### Fades

The table at `0x279B0` dispatches on that same byte. Fade-out `0x11580`
and fade-in `0x11528` both block. A deadline set after either call uses
the tick on return. Execution resumes inside the frame branch.

| State | Target | Action |
| ---: | --- | --- |
| 0, 4 | `0x27EE3` | Fade out. At `0x27EE8` arm `D[697AA]` for `ticks+10` and increment the state. |
| 1 | `0x27D9C` | Arm `ticks+20`, play sound 2, hide `0x61`, `0x5C` and `0x5D` and increment. |
| 2 | `0x27DEC` | Play SP367 with `D[4D47C]` and fade in. At `0x27E00` arm `ticks+20` and increment. |
| 3 | `0x27E18` | Arm `ticks+20`, show `0x61`, play sound 2, show `0x50`, show `0x5E` for Frank or `0x5F` otherwise and increment. |
| 5 | `0x27E60` | Play SP368 with `D[4D49C]` and fade in. At `0x27E74` arm `ticks+20` and increment. |
| 6 | `0x27E8C` | Hide `0x61`, `0x5E`, `0x5F` and `0x50`, show the current actor and take the fade-out path of states 0 and 4. |
| 7 | `0x27F00` | Clear the shared deadline and fade in. At `0x27F0F` set narrator colors, play SP369 with `D[4D4C8]` and increment. |
| Above 7 | `0x27F34` | Leave the deadline clear and increment the byte with wraparound. |

## Ingredient dependencies

The **scraper** (`23`) is in this room. From dressing room 16 open slot
6 and walk through, then use slot 7 here. The grant at `0x2748F` disables
the scraper's object and hotspot.

The strudel test for the **painted brush** reads `F[C4]`. The player
can put down cursor `0D` after the conversion. The route to that flag
goes through three other rooms.

1. With the kitchen exit closed, collect sugar `30` at slot 10
   (`0x2A1D9..0x2A260`).
2. Apply it to the termites at fore-tent slot 8. The
   [termite animation and +50 deadline](loc-12.md#ingredient-dependencies)
   expose hand slot 1 (`0x23307..0x233D2`). Use grants `47` at `0x22375`.
3. In ticket office 18 open cabinet slot 13 to expose slot 6. Applying
   `47` there consumes it, sets `F[56] = 1` and grants brush `18`
   (`0x28267..0x2830D`).
4. In this room open cabinet slot 13 to enable slot 10. Applying `18`
   there sets `F[C4] = 1`, consumes `18`, grants `0D` and selects it
   (`0x2765D..0x276C7`).

## See also

- [Location 16](loc-16.md) — the dressing room door
- [Location 18](loc-18.md) — the ticket office cabinet
- [Minigame launcher](../children/launcher.md) — the call to `SUB8`
- [Fades](../../../engine/fades.md) — the waits inside the frame sequence

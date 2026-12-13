[← Documentation index](../../../README.md)

# Location 1 — Sparkasse street

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../../../README.md#addresses)).*

The Sparkasse, the car rental office and the Tante-Emma store face the
same street in Düsseldorf. With `[0x6971C] == 1` the game uses palette 2
(`loc02.pal`), background 1 in `CIRCUS.BMS` and music `ZOFF01.XMI`. The
player enters at (119, 73).

The jump stub at `0x03FAA3` selects `0x01D018`. Entry and clicks occupy
`0x1D018..0x1D97C`, the frame routine `0x1D97C..0x1DB12`. The apparent
opcode `C8` at `0x1D580` belongs to the immediate `0x4A6C8`. The same
function continues through the motorcycle, circus and Düsseldorf lines.

## Entry

With `eax == -1` the handler runs these steps in order.

1. At `0x1D02C..0x1D05B` it compares `[0x68F7E]` with the game tick
   `[0x69964]`. If the deadline is nonzero and strictly earlier, it clears
   the deadline and sets `[0x697E6] = ticks + 0x3C`.
2. It clears several object drawn flags (`+0x2D29E`) and the three door
   bytes `0x68EF9..FB`.
3. At `0x1D0CC`, if `[0x68F35]==4`, the stage advances to 5 and
   `[0x6977E]` takes `ticks + 0x14` (20 ticks).
4. At `0x1D0E9..0x1D152` a nonzero rental-clerk departure byte
   `D[68F07]` sets `D[68F63]=1`, disables slot 0 and hides `0x55..0x58`.
   A zero byte leaves those fields alone.
5. If `D[68F30]` and `D[68F69]` are both zero, `0x1D195` sets
   `D[697BA]=ticks+110` (`+0x6E`). Three calls to
   `0x17B60(id, 0x35, 0x40)` place the companion's objects at (53, 64).
   The offsets from `[0x69106]` are `+6`, `+0xB` and `+2`, giving the
   set of ids 38, 42 and 47. `0x13320([0x69106]+2)` shows only offset
   `+2`. Entry enables slot 14 at `0x550F0 + location*72 + 0x38` and
   writes `[0x69106]+2` into the modal companion DWORD `D[68F8C]`.
6. `0x17A60` starts the music and `0x19458` places the player.

The companion timer `D[697BA]` is separate from the departure deadline
`D[697AA]`. Boot at `0x18FB5`, room entry at `0x12035` and the reset
helper `0x179B8` at `0x17A47` clear `D[697BA]`. Together with `0x1D195`
these account for four writes. The disassembly shows no read.

## Clicks

For `eax != -1`, `esi` holds the cursor from `[0x32F8C]` (0–7) and
`edi` holds the slot from `0x122BC` (0–17). The busy check
`0x17BC8(0x365B4, [0x365B8])` sees a count of 1 and just `-1` at
`D[365B4]`. No object can block the click, though the walk globals can.
Only a zero return reaches `0x1D256` and the color call
`0x40F70(?, 0xE0, 0x99, 0x80)`.

Dispatch tests the slot and then the raw cursor. Hover supplies the
active cursors 4 (walk), 5 (talk), 6 (use) and 7 (look). The room never
adds four to cursors 0–3. Calls to `0x128E4` take a VOC and text pair
as object-2 offsets. Unhandled pairs return at `0x1D976`.

### Buildings and doors

Talk on slots 1–9 and 12 goes to the scenery response at `0x193A8`.
Use on the three buildings goes to the default failure at `0x19400`.

| Slot | Polygon | Building | Look |
|---:|---:|---|---|
| 1 | 10 | Sparkasse | `SP112.VOC`, `die sparkasse` |
| 3 | 12 | Car rental | `SP116`, `eine autovermietung` |
| 5 | 14 | Tante-Emma | `SP119`, `ein tante-emma-laden` |

Use toggles each door's flag and object. On the Sparkasse door, a set
flag calls `0x17ADC(2)`, hides `0x50` and clears the flag. A clear flag
calls `0x17ADC(3)`, shows it with `0x13320(0x50)` and sets the flag.

| Slot | Polygon | Door flag | Object, type, position, BMS | Look open / closed | Walk open / closed |
|---:|---:|---|---|---|---|
| 2 | 11 | `[0x68EF9]` | `0x50`, 86, (31, 69), 526 | `SP113` / `SP114` | `0x195F4(0, slot)` / `SP115` |
| 4 | 13 | `[0x68EFA]` | `0x51`, 87, (178, 58), 527 | `SP117` / `SP118` | `0x195F4(3, 1)` / `SP115` |
| 6 | 15 | `[0x68EFB]` | `0x5A`, 96, (264, 84), 544 | `SP120` / `SP114` | `0x195F4(2, 2)` / door line `0x4A6EC` |

The open-door lines name the entrances in the same order as the buildings.
`SP114` says the door opens, `SP118` that it is unlocked. `SP115` is the
closed-door response (`wer wird denn gleich`).

### The street

| Slot | Polygon | Target | Look | Other actions |
|---:|---:|---|---|---|
| 0 | 9 | Traffic warden, type 91 at (267, 132) | `SP129` with `[0x68EFC]` set, otherwise `SP130` | Talk starts scene 7 once, then plays `SP128`. |
| 7 | 16 | Coin | `SP123` (`plätscher!`) with `[0x68EFD]` set, otherwise `SP122` | Use picks up the coin once. |
| 8 | 17 | No-parking sign | `SP125` | Use plays `SP124`. |
| 9 | 18 | Helmet | `SP135` with `[0x68EFE]` set, otherwise `SP134` | Use takes the helmet or starts scene 8. |
| 10 | 19 | Circus in the distance | `SP131` | |
| 11 | 20 | Düsseldorf | `SP132` | |
| 12 (`0xC`) | 21 | Motorcycle | `SP127` | Use plays `SP126`. |

## The two pickups

Coin use at `0x1D600` requires `D[68EFD]==0`. It calls `0x17ADC(1)`,
plays `SP121`, hides object `0x53` (type 89 at (72, 162)) and calls
`0x17C48` with item `0x28`, direction 1, side 1 and y = 77 (`0x4D`).
At `0x1D63F..0x1D664` a zero actor-base DWORD selects x = 67 (`0x43`),
any other value x = 100 (`0x64`). Only after the call does `0x1D669`
write 1 to the taken byte. A second use takes the default response at
`0x1D85F`.

Helmet use at `0x1D8AA` requires both `D[68EFE]==0` and `D[68F63]!=0`.
Either failed test calls `0x13E78(8)`. Success plays sound 0 and `SP133`,
hides `0x52`, disables slot 9 and calls `0x17C48` with item `0x26`,
direction 1, side 1 and (148, 90). Then `0x1D927` sets `D[68EFE]=1`.
The access byte comes from the clerk test on entry.

The shared pickup helper keeps a nonzero item byte, selects cursor 2,
positions the reaching and still sprites and sets a ten-tick return.
Both items matter in chapter 1. Room 12 tests the coin (`'ne mark!`)
before the Alfred conversation and accepts it at the popcorn machine.
The show at the circus entrance requires item 38 (`0x26`), the helmet
(`ein integral-helm!`).

## The warden's conversations

Talk with `[0x68EFC]==0` calls `0x13E78(7)`, sets the flag and hides
`0x55`. The write at `0x1D761..0x1D781` follows the start of the scene
immediately. It does not wait for the conversation to end.

Both scenes reach `0x14859` through `0x14538..0x1454D`. The dispatcher
at `0x1B8EC..0x1B913` supplies prefix `po`. The count is `4 + (id != 7)`.

| Scene | Table | Lines | Subject |
|---:|---|---:|---|
| 7 | `0x83238` | 4 | The motorcycle drawing and the parking ban |
| 8 | `0x83260` | 5 | The motorcycle and the warning to leave the helmet alone |

| State | Value |
|---|---|
| Warden idle A/B | `0x55` / 0 |
| Warden talk A/B | `0x58` / `0x57` |
| Warden listen A/B | `0x58` / `0x56` |
| Warden color | `0xD7` |
| Player talk / listen | Object base `+9` / `+2` |
| Player color | `0xA7` |

The first talk and listen objects coincide. Both `0x148B5` and
`0x148C1` store `ebx` with the value `0x58`.

## Frame order and the scheduled scene

A strictly overdue room timer 1 loads room 29 and returns immediately.
Otherwise the frame handles helper cleanup, the scheduled scene and
finally the warden's animation. The dialogue lock prevents street updates
while a conversation runs, including its last tick. An expired request
waits for the next eligible frame. A conversation that starts inside
this frame still leaves the animation pass to run.

After account opening, `0x191E9..0x19205` writes scene `0xA1` to
`[0x68F84]`, `ticks + 10` to `[0x68F7E]` and 1 to the separate helper
field `[0x68F88]`. The last field is independent of the line count.
When street entry consumes the request, it sets the second deadline
`[0x697E6]` 60 ticks ahead. Both comparisons use strict `<`. Every
room entry clears that second timer at `0x1203F`. Leaving early discards
it without scheduling a retry.

At expiry, `0x170E8` hides the current player pose, takes the base actor
from the room's walk record as the current actor and shows it. It then
sets `[0x68F9C]=1` for later cleanup and `[0x68F82]=1` for a text width
of `0xE7` instead of `0x12B`. It requests effect 12 (`propf.voc`) and
passes `[0x68F84]` to `0x13E78`.

Dialogue completion clears `[0x68F82]`. Cleanup at `0x1D9C3..0x1DA12`
precedes the start timer, so only the first street update after the
dialogue hides `0x48..0x4E` and clears `[0x68F9C]`.

### Scene 161 and the voices for scene 146

Cash calls back through the window with tips and the F1 key for keyboard
help. The logical scene in `[0x68EE2]` remains `0xA1` (161) for scene
tests. At `0x1B2DD..0x1B2E4` the dispatcher jumps to `0x1C59E` and
calls `0x19BD4` with `ebx=92h` (file number 146, `0x92`),
`edx=4a378h` and `eax=360cch`.

Setup at `0x145D2` uses the entry `0x13D48 + (0xA1 - 0x92)*4`, which
points to `0x14BB5`. It sets a count of 7 for text table `0x860CC`.
Cash uses prefix `ot`, idle/talk/listen objects `0x49/0x4C/0x49` and
color `0xD7`. The player talks on base `+9` and listens on `+2`.

Line four has VOC number 99, a continuation without a voice file. The
other lines use `ot146_*`, `fr146_*` and `je146_*` files.

### Warden animation

`0x1DA4B..0x1DB0D` skips the animation when `[0x68F07]` is set. Its
timer `[0x697D2]` survives room changes. The store uses the same phase
byte `[0x6976D]`. Expiry here includes equality in a signed comparison.

| Condition | Sprite changes | New phase | Next deadline |
|---|---|---:|---|
| Timer zero | None | 0 | `ticks + 80` |
| Due in phase 0 | Hide `0x55`, show `0x58` and `0x56` | 1 | `ticks + 25` |
| Due in phase 1 | Hide `0x58` and `0x56`, show `0x55` | 0 | `ticks + 80` |

## Open questions

What is not yet known about the Sparkasse street is recorded in the
[open questions](../../../open-questions.md#the-program).

## See also

- [Pixel overlay](../../../engine/pixel-overlay.md) — polygons and sprites
- [Scene helpers](../../../engine/helper-scenes.md) — pickups and scene timing
- [Location 12](loc-12.md) — Alfred and the popcorn machine
- [Walking](../../../engine/walking.md) — the destination and side arguments

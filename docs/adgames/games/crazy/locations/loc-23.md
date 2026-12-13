[← Documentation index](../../../README.md)

# Location 23 — Sabrina's room

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Only location 23 among the 48 entries in each dispatch table uses these
two routines. In chapter 4 a click can start an eight-state hypnosis
sequence. Two of its states wait for a palette fade. The handler and frame
make no calls to the minigame launcher `0x1AF4C`, the chapter interlude
`0x3E2C0` or any other unbounded room loop.

| Routine | Range, end exclusive |
| --- | --- |
| Entry and clicks | `0x2C524..0x2CFA9` |
| Frame | `0x2CFCC..0x2D47B` |
| Click and frame dispatch | `0x3FB9F..0x3FBAD`, `0x3FE52..0x3FE59` |
| Scheduled scene and door helpers | `0x170E8..0x17147`, `0x1794C..0x179B8` |

The data immediately before each routine forms a jump table. The first
selects a chapter on entry. The second selects a frame state.

## Entry

Entry sets `D[6977A]` to `ticks+10`, shows door `0x64`, hides `0x63`
and `0x62` and disables slot 6. The loop increments before storing, hiding
`0x54` through `0x5F` inclusive. The program arms `D[697DE]` for
`ticks+80` and clears blink phase `D[6976D]`.

| Chapter | Target | Action |
| --- | --- | --- |
| 1 | `0x2C60F` | Play SP217 only if item `0x2A` has enable byte 1. |
| 2 | `0x2C630` | If `D[68F71] < 3`, show `0x5D` and enable slot 4. Otherwise hide it and disable the slot. |
| 3 | `0x2C705` | Go straight to the common tail. |
| 4 | `0x2C67C` | Show `0x61` and `0x5A` and enable slot 4. At `D[68F73] == 2`, schedule scene `0x99` for room 23 in 500 ticks through the shared scheduler. |
| 5 | `0x2C6DF` | Hide `0x61` and `0x5A` and disable slot 4. |

All paths finish by showing `0x54`, starting room music and calling the
walk in.

## Clicks and the door

The handler checks the single busy object `0x5E` at `D[36664]` before
setting the channel color. A slot of −1 has its own test before ordinary
hotspot dispatch. Cursor `0x15` works within x 80–240 and y 30–270,
inclusive. The upper bound really is 270 on a 200-line display. This
branch changes the chapter 4 state and starts scene `0x53`.

Other branches include chapter-dependent Talk, two pickups, consumption
of item `0x29` depending on the state of the pigs and a reveal of object
`0x63` with slot 6. Cursor `0x1C` starts the hypnosis sequence in chapter 4.

The only ordinary exit is slot 11. Walk (4) goes to room 21, side 1, if
`D[68F33]` is nonzero. Use (6) toggles that byte and object `0x64`,
playing sound 2 on closing and 3 on opening.

## Dialogue

The six setups consume 42 ten-byte records. Counts are decimal and come
from the setup code. Scene and voice IDs are hexadecimal.

| Scene | Table | Count | NPC prefix / voice scene | Setup |
| --- | --- | ---: | --- | --- |
| `51` | `0x84998` | 6 | `pa` / `51` | `0x15D6B` |
| `DE` | `0x849D4` | 6 | `pa` / `DE` | `0x15D6B` |
| `52` | `0x84A10` | 3 | `sa` / `52` | `0x15E02` |
| `53` | `0x84A30` | 13 | `sa` / `53` | `0x15F36` |
| `54` | `0x84AB4` | 10 | `sa` / `54` | `0x15E9F` |
| `99` | `0x863D8` | 4 | `ot` / **`9A`** | `0x145D2`, count at `0x14658` |

| Scene | Player talk/listen | NPC idle → talk → listen | NPC color |
| --- | --- | --- | --- |
| `51`, `DE` | Offsets 9/2 | `54/0` → `55/0` → `54/0` | `D0` |
| `52` | Offsets 9/2 | `5D/0` → `5C/60` → `5B/0` | `D0` |
| `53` | Absolute IDs `66/65` for Frank, `68/67` for Jenny | `5A/61` → `59/61` → `5A/61` | `D0` |
| `54` | Offsets 9/2 | `5A/61` → `59/61` → `5A/61` | `D0` |
| `99` | Offsets 9/2 | `49/0` → `4C/0` → `49/0` | `D7` |

Scene `53` chooses both player heads by protagonist. Scene `99` takes
voice ID `9A` and the literal prefix `ot` at `0x9A378`, passed at
`0x1C64B`. The file `ca154_2.voc` is absent. Across the shipped files
the narrator and conversation VOC references in all 42 records resolve
to readable voice data for both protagonists. This checks the resources
alone, without measuring playback.

Teardown at `0x16DD0..0x16FB7` takes the same path for all scenes. It
restores the saved actor and NPC idle heads, clears attention and
dialogue state, sets the idle deadline to `ticks+150` and restarts room
music if speech mode is nonzero.

## Frame order

The frame first handles `D[68F9C]` by hiding objects `0x48` through
`0x4E` inclusive and clearing the flag. The scheduled deadline
`D[697E6]` uses a strict signed comparison. When due, `0x170E8`
restores the default actor, sets cleanup and attention flags, plays
sound 12 and starts the scene at `D[68F84]`. The frame continues
after this call.

The door deadline `D[6977A]` accepts signed equality as well as a late
tick. The call `0x1794C(0x64)` clears the timer, stops the old sample,
plays `DOOR2.VOC` if sound is enabled and hides the door. The flag clears
at `0x2D07A`.

### Hypnosis and blinking

A strict deadline at `D[6977E]` dispatches on `D[68F25]`. Each state
sets the idle deadline to `ticks+100`. The sequence plays lines, changes
player and NPC objects, writes flags for the evidence board and uses
scene `0x54`. The frame targets and delays run in the following order.

| Target | Ticks to next state | Fade and return |
| --- | ---: | --- |
| `0x2D0E6` | 30 | |
| `0x2D145` | 60 | |
| `0x2D215` | 50 | |
| `0x2D265` | 50 | |
| `0x2D2B6` | 15 | Fade out through `0x11580`. Resume at `0x2D2BB`, change player and NPC objects, enable slot 2, increment the state and arm the timer. |
| `0x2D352` | 15 | Fade in through `0x11528`. Resume at `0x2D357`, increment the state and arm the timer. |
| `0x2D36C` | 10 | |
| `0x2D38D` | — | Final cleanup |

Both returns reach the blink code at `0x2D3B3`. It consumes `D[697DE]`
and leaves it clear if `0x56` is visible. Otherwise phase `D[6976D]`
alternates `0x54` and `0x55` with deadlines of +50 and +20 ticks.

## See also

- [Location 21](loc-21.md) — the other side of the door
- [Helper scenes](../../../engine/helper-scenes.md) — scheduling a scene
- [Dialogue](../../../engine/dialogue.md) — scene records and speaker sprites
- [Fades](../../../engine/fades.md) — the waits inside the frame routine

[← Documentation index](../../../README.md)

# Location 14 — backstage passage

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

The passage connects the ring, the lion room, the dressing room and the outside.
In chapter 2, talking to Mr. Magic here sets the flag for the sliding puzzle
before the practice game of Memory starts.

## Dispatch and room data

Only index 14 selects the click stub `0x3FB21..0x3FB2F` and frame stub
`0x3FE13..0x3FE1A`. The entry and click handler occupies `0x248F8..0x25008` and
the frame routine `0x25008..0x250EC`, both with exclusive ends. Neither range
contains an embedded jump table or a call to `0x11528` or `0x11580`. The two
calls to `0x40342` sample the mouse. The following calls to `0x11FA0` perform
the blocking room entries.

Palette ID 15 names `loc11.pal`. The background is BMS index 14 and the music is
`ZOFF12.XMI`. The walk row starts with selector 1, actor 0 and both default and
current coordinates `(107,52)`. Startup assigns the selected protagonist's
standing pose as the default actor.

Slots 0–7 use polygon IDs 121–128. Only slots 1–5 start enabled. The large
rectangle for disabled slot 6 has no action in the handler. Slot 17 has disabled
polygon 485.

## Entry

At `0x2490C..0x24B40` entry hides `0x50`, clears door byte `D[68F1B]` and hides
`0x56`, then clears `D[68F1D]` and hides `0x57`. It hides ring curtain `0x54`,
disables slot 0 and hides `0x51` before checking the chapter.

| Chapter | Additional action |
| ---: | --- |
| 2 | At `0x249DC`, enable Mr. Magic in slot 0 and show `0x51` if `D[68F71]<5`. Otherwise keep the slot disabled and the object hidden |
| 3 | For `D[68F6C]==3`, write 4, show `0x51`, set the current walk actor to protagonist +2 and start scene `0x2A` with slot 0 still disabled. For state 5, enable slot 0 and show `0x51` |
| 5 | If `D[6912C]==0`, show photograph `0x55` and enable slot 7 |
| Other | No additional action |

Music `0x17A60` and walk-in `0x19458` follow the chapter branch, including any
start of scene `0x2A`. Entry leaves other timers and the show lock `D[68FAD]`
alone. On a revisit it has no general reset for `0x55` or slot 7, even with the
photograph already collected in chapter 5.

## Clicks

The busy table at `0x86610` contains only −1, count 1. Nonzero arrival,
room-walk or pose-swap deadlines block clicks. Room 13's separate check of
`D[68FAD]` does not apply here. The handler sets colors `(E0,99,80)` after the
busy check and ignores unlisted cursor and slot pairs.

| Slot | Walk (4) | Talk (5) | Use (6) | Look (7) |
| ---: | --- | --- | --- | --- |
| 0, Mr. Magic | None | Depends on chapter | Default | SP291, `D[4C4A4]` |
| 1 | None | Default | Default | SP292, `D[4C4C8]` |
| 2, lion room | Room 15, side 2 if `D[68F1B]!=0` | Default | Toggle `D[68F1B]` and `0x56` | SP293, `D[4C500]` |
| 3, dressing room | Room 16, side 1 if `D[68F1D]!=0` | Default | Toggle `D[68F1D]` and `0x57` | SP294, `D[4C524]` |
| 4, outside | Room 10, side 1 | Default | Default | SP295, `D[4A434]` |
| 5, ring curtain | Room 13, side 1 if `0x54` has drawn word 1, otherwise SP269 | Default | Sound `0x11` and toggle `0x54` | SP296, `D[4C558]` |
| 7, photograph | None | None | Pick up or combine | SP297, `D[4C57C]` |

Both doors close with sound 2 and open with sound 3. Either door byte admits any
nonzero value. The curtain requires exactly 1, so a drawn word of 2 leaves the
way shut. The lion and dressing rooms have separate handlers.

### Mr. Magic and the practice game

In chapter 2, Talk at `0x24B79..0x24BA6` sets timer 1 to `ticks + 20`, writes
`D[68F1C]=1` and starts scene `0x29`. The frame branch at `0x250AE..0x250E5`
launches [Memory](../children/memory.md) after the timer expires and discards
the result. Escape can return the player to the passage with the flag still set.
The sliding puzzle requires flag `4C==1`, which the conversation supplies
regardless of a win. The entry check on `D[68F71]` is flag `A1<5`. Flag and item
offsets here are hexadecimal from `D[68ED0]` and `D[697EC]` respectively.

In chapter 3 with `D[68F6C]==5`, Talk sets `D[68FAD]=1`, starts scene `0x1BC`
and then sets timer 2 to `ticks + 30`. All other cases do nothing.

### Photograph pickup and combination

At `0x24EE9` the handler hides `0x55`, disables slot 7 and plays sound 1.
At `0x24F2F` it grants item `0x43` only if its byte is zero, preserving any
nonzero value. It selects cursor `0x43` either way. There is no reach animation
or delay. If item `0x42` is absent, the branch ends here.

Any nonzero byte for `0x42` triggers the combination. The handler writes
`D[6912C]=1`, removes `0x42` and `0x43` and rebuilds the cursor list after each
removal. At `0x24F97` it grants `0x4A` only if its byte is zero. It selects
`0x4A` and immediately selects cursor 2, which is below the item threshold and
grants nothing. Finally it plays SP298 with text `D[4C59C]`, shows `0x50` and
sets timer 6 to `ticks + 150`.

## Frame order

Timers require a nonzero deadline strictly below `ticks` in a signed comparison.
Each due timer clears before its action.

| Order | Test | Effect |
| ---: | --- | --- |
| 1 | Timer 6, `D[69792]` at `0x2500E` | Hide `0x50` |
| 2 | Timer 2, `D[69782]` at `0x25053` | Sample the mouse at `0x25080`, enter room 13 at `0x2508A` and resume at `0x2508F` |
| 3 | `D[68F6C]==4` at `0x2508F` | Write 5, sample the mouse, enter room 13 at `0x250A9` and resume at `0x250AE` |
| 4 | Timer 1, `D[6977E]` at `0x250AE` | Call `0x1AF4C(2)` at `0x250E0` and return, discarding EAX |

A due timer 2 and state 4 can produce **two consecutive entries** into room 13.
The checks continue with the destination's mutable object row and timers reset
by its loader. Neither return makes a second call to `0x18590`.

Launcher index 2 at `0x1AFC4` runs `SUB3/MEMORY.EXE` with argument `0`. Room 13
later uses index 3 and argument `1` for the other mode. The
[launcher](../children/launcher.md) handles `D[69118+index]`, starts the process
and restores the parent before the timer branch resumes.

## Dialogue

Setup `0x14F82` uses the current actor, player talk and listen offsets `+8` and
`+1` and player color `A7`. The other speaker uses `(51,0)` at rest and
listening, `(52,53)` talking and color `D0`. Sprite IDs and offsets are
hexadecimal.

| Scene | Prefix | Table | Records | Count routine | Voice scene |
| --- | --- | --- | ---: | --- | --- |
| `0x29` | `bl` | `0x838E8` | 33 | `0x1501C` | `0x29` |
| `0x2A` | `bl` | `0x83A34` | 3 | `0x14C69` | `0x2A` |
| `0x1BC` | `bl` | `0x83A54` | 6 | `0x158A3` | `0x29A` |

Scene `0x1BC` (444) selects its runner at `0x1B2CE`. The call at `0x1BBA1`
passes the literal voice scene `0x29A` (666). The 42 records imply 55 distinct
voice filenames across both protagonists. Counting every entry in `FILES.NDX`,
`DIALOG.NDX` and `SPEECH.NDX` gives all the scene-666 voices. Only `fr41_24.voc`
is missing and takes the short missing-voice delay.

## Routes through the passage

Room 10 slot 11 leads here on Walk. The first-chapter route from room 13 needs
no minigame. The polygon coordinates give the following points inside the exits.

| From | Slot and polygon | Point | Action |
| --- | --- | --- | --- |
| Room 13, rear curtain | 4, 119 | `(160,60)` | Use to open, then Walk to 14 |
| Room 14, ring curtain | 5, 126 | `(20,180)` | Use to open, then Walk to 13. No earlier enabled slot overlaps the point |
| Room 14, outside | 4, 125 | `(160,60)` | Walk directly to 10 |

## See also

- [Ring](loc-13.md) — the rear curtain and the other Memory mode
- [Lion room](loc-15.md) — the return through slot 4
- [Circus entrance](loc-04-08.md) — the sliding puzzle prerequisite
- [Minigame launcher](../children/launcher.md) — Memory arguments and return to the parent

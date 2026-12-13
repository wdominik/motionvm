[← Documentation index](../../../README.md)

# Location 29 — Alfred's tent

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Walk on slot 9 in the service yard, room 11, enters the tent on
side 1. A separate street timer starts the visit for the pig sequence.
The city exits at the circus entrance lead to rooms 1, 35, 37, 39 and
41 according to chapter. None leads to the tent.

| Routine | Range, end exclusive | Purpose |
| --- | --- | --- |
| Handler | `0x30EF0..0x317DA` | Entry and clicks |
| Local sequence | `0x31804..0x31B6C` | Ten states, final byte is padding |
| Frame routine | `0x31B6C..0x31EC8` | Sequence selection, timers, plant animation |
| Dispatch stubs | `0x3FBF3..0x3FC01`, `0x3FE7C..0x3FE83` | Both resolve table index 29 |
| Dialogue setup | `0x162B6..0x1635F`, two count leaves | Scenes `0x62` and `0x63` |
| Dialogue dispatch | `0x1C18D..0x1C1BA` | Tables and voice prefix |
| Street detour | `0x1D0CC..0x1D0E9`, `0x1D97C..0x1D9C3` | Arm and perform the automatic visit |
| Busy helper | `0x17BC8..0x17C48` | Shared timers and object-index rules |

The ten dwords at `0x317DC..0x31804` form the jump table between
the click handler and the local sequence. Neither the chapter
interlude `0x3E2C0` nor the child launcher `0x1AF4C` occurs in the
room routines.

## Resources and entry

The tent uses palette 30, `loc26.pal`, BMS background 29 and music
`ZOFF27.XMI`. Walk record `0x82C52` has selector word 1, actor 0 and
current and target coordinates `(114,56)`. Objects `0x50..0x67` have
types 495–518 and `0x68..0x6D` have type −1. The hotspots refer to
polygons 302–314 and the disabled player slot to 485. These are IDs
in a sparse list, independent of the positions in the list.

Flag offsets are relative to `D[68ED0]`. Entry clears the separate
dword `D[366E4]`, shows `0x66`, hides `0x55`, `0x56` and `0x58` and
disables slots 4 and 12. The door flag, local sequence state and other
persistent objects survive unless a branch writes them.

1. With pig flag `0x65 == 5`, show `0x58` only if the drawn word of
   `0x5B` is zero. Hide the walker, set idle to `ticks+200` and return
   without music or walk-in.
2. With chapter byte `0x10 == 1`, enable slot 12, hide `0x5B`, reset
   `0x57` to frame zero, show it, play sound 7 and set plant state
   `0x73 = 1`. Finish with music, then walk-in.
3. Otherwise, when story byte `0xA1 >= 5`, hide `0x52` and disable
   slot 12. Lower values enable slot 12. Hide `0x5B` and show `0x66`.
4. At `0xA1 == 6`, show `0x5D` and `0x64` and enable slots 0 and 1.
   If helper flag `0x25 == 1`, show `0x58`. Otherwise show `0x5A`
   and, only if byte `0x258 == 0`, set room timer 3 to `ticks+40`.
   Finish with music and walk-in.
5. At `0xA1 > 6`, hide `0x5A`, `0x5D` and `0x64` and disable slot 0.
   A nonzero drawn word on `0x5B` skips the plant setup. The program
   tests this word even after hiding the object. With a zero
   word, enable slot 1, show `0x57`, play sound 7 and set timer 1 to
   `ticks+80`. Finish with music and walk-in.

## Clicks

The list at `0x866C8` holds `[0x60, 0x61, 0x62, 0x5E, 0x5F, 0x1D]`
followed by count 6. The threshold at `0x17C09` is `0x49`. Only `0x1D`
takes the player base, leaving the first five absolute. A drawn word
of exactly 1 or a shared arrive, walk or swap timer blocks the click
before the handler sets text colors `(E0,99,80)`.

Talk and Use take the shared defaults except where specified. There
is no general response to an inventory item. Other unlisted cursor
and slot combinations do nothing.

| Slot | Look | Other actions |
|---:|---|---|
| 0 | `SP563` | Talk tests two objects independently |
| 1 | `SP564` | Item `0x1E` acts on the carnivorous plant |
| 2 | `SP566` | |
| 3 | `SP567` | |
| 4 | `SP573` | Use takes the cable |
| 5 | `SP568` | |
| 6 | `SP569` | |
| 7 | `SP570` | |
| 8 | `SP571` | |
| 9 | `SP278`, reusing text `D[4A434]` | Walk to room 11, side 1 if `0x71 != 0`, otherwise `SP269`. Use always plays sound 17 and toggles flag `0x71` and door `0x67`. |
| 10 | `SP572` | |
| 11 | `SP575` | Use takes the candle once |
| 12 | `SP582` | |

**Talk.** Slot 0 hides the walker and restores the row's normal actor.
A drawn word of 1 on `0x5A` starts scene `0x63`. The next test starts
`0x62` if `0x58` is drawn exactly 1 and calls default Talk otherwise.
Both scene setup calls can run on a single click.

**Plant and cable.** Item `0x1E` on slot 1 plays `SP581` if `0x5A`
has a nonzero drawn word. With a zero word, it enables cable slot 4
if `0xD3 == 0`, plays `SP565`, hides `0x57` and `0x58`, shows `0x5B`,
ensures cursor 2 is available and clears timers 2 and 1. The player
keeps the item. Taking the cable plays sound 0 and `SP574`, hides
`0x65`, disables slot 4, calls `0x17C48(0x11, 1, 0, current_x, current_y)`
and sets `0xD3 = 1`.

**Candle.** With `0x72 == 0`, Use on slot 11 plays sound 0 and `SP576`,
hides `0x51`, disables slot 11 and calls
`0x17C48(11, 2, 1, current_x + 15, current_y + 35)`. It then sets
`0x72 = 1`. Later uses give the default response. The additions at
`0x317AF` and `0x317B2` wrap as dwords before the reach helper narrows
the coordinates to signed pose words.

## Frame order

`0x18590` runs either the dialogue runner or the room frame, so dialogue
suspends the room's timers and animation checks. When pig flag `0x65`
equals 5 the room grants and selects cursor `0x54`, calls the local
sequence and returns. The grant at `0x31B87..0x31B90` writes 1 only
when inventory byte `I[54]` is zero.

Otherwise the room checks the following deadlines in order. Each must
be nonzero and satisfy signed `deadline < ticks`. The program clears
each due deadline before acting.

| Deadline | Action |
|---|---|
| Timer 3 | Play sound 6, hide the walker, restore the normal actor ID, place and show player `+0x1D` at the current coordinates, set byte `0x258 = 1` and arm timer 4 for 40 ticks |
| Timer 4 | Set `D[6979E]=ticks+150`, hide `+0x1D` and show the current actor and `0x50` |
| `D[6979E]` | Hide `0x50`. This persistent deadline also times the rental clerk's greeting. |
| Timer 1 | Play sound 7, reset the frame of `0x57` and arm timer 2 for 80 ticks |
| Timer 2 | Play sound 7, reset the frame of `0x57`, play `SP578` and schedule a walk to room 11, side 1 |

The plant check still runs in the same frame after timer 2. State byte
`0x73` uses signed frame thresholds. Values above 3 return unchanged.

| State | Frame condition | Action |
|---:|---|---|
| 1 | `0x57 >= 17` | Set idle to `ticks+200`, reset that frame, play sound 7 and advance to 2 |
| 2 | `0x57 >= 17` | Set idle to `ticks+200`, hide `0x57`, reset and show `0x55`, play `SP579`, schedule room 11 side 1 and advance to 3 |
| 3 | `0x55 >= 11` | Hide `0x55`, reset and show `0x56`, play `SP580` and clear the state |

### The candle in chapter 2

With `A1=7`, entry at `0x311D7..0x31206` tests for a zero drawn word
on `5B`, enables slot 1, shows `57` and sets the first 80-tick deadline.
At `0x31D02..0x31DAD` the two successive strict deadlines each reset
frame `57`. The first sets the next 80 ticks and the second plays
`SP578` and calls `0x195F4(11,1)`.

Candle pickup at `0x31735..0x317C9` grants `0B` at `0x317BD` and writes
`F[72]=1` at `0x317C2` without canceling either timer. Measured against
the original running under DOSBox-X, the player takes the candle before
the automatic departure and reaches room 11. Subsequent curtain clicks
therefore fall outside the tent.

## The pig sequence

In the street, `0x1D0CC` changes pig flag `0x65` from 4 to 5 and sets
timer 1 to `ticks+20`. Once the deadline passes, the frame head at
`0x1D982` consumes it, polls the mouse, enters room 29 and returns
immediately. It skips street cleanup, the scheduled scene and the
warden for that call. The yard blocks Walk with pig flag 5, leaving
the street detour as the route to this sequence.

Byte `0x74` indexes the ten targets at `0x317DC`. Values above 9 return
without action. Frame comparisons use signed 16-bit words. The routine
computes `ticks+200` before dispatch. Transitions from states 1 through
8 store that value as the idle deadline when advancing the state.

| State | Target | Frame test | Transition |
|---:|---|---|---|
| 0 | `0x31843` | None | Stop XMI with `0x1273C` and the empty string, play `SP577`, write frame 22 to `0x5E`, show it and set state 1 |
| 1 | `0x3187C` | `0x5E >= 22` | Set state 2 and idle, hide `0x5E`, write frame **10 to `0x5E`** and show `0x5F` |
| 2 | `0x318D2` | `0x5F >= 20` | Set state 3 and idle, hide `0x66` and `0x5F`, reset and show `0x60` |
| 3 | `0x31942` | `0x60 >= 6`, then `0x60 >= 19` | Test the guitar latch first. At 19 set state 4 and idle, hide `0x60`, reset and show `0x61`. |
| 4 | `0x319C4` | `0x61 >= 13` | Set state 5 and idle, hide `0x61`, reset and show `0x62` |
| 5 | `0x31A00` | `0x62 >= 24` | Set state 6 and idle, hide `0x62`, reset and show `0x61` |
| 6 | `0x31A3C` | `0x61 >= 13` | Set state 7 and idle, hide `0x61`, reset and show `0x62` |
| 7 | `0x31A78` | `0x62 >= 24` | Set state 8 and idle and reset frame `0x62` while it stays visible |
| 8 | `0x31AA1` | `0x62 >= 24` | Set state 9 and idle, hide `0x62`, reset and show `0x63`, stop any live sample and play `GLUCGLUC.VOC` only if the full sound dword `D[68ED2]` is nonzero |
| 9 | `0x31B20` | `0x63 >= 20` | Set state 10, hide `0x63`, disable cursor `0x54`, select cursor 0, rebuild the cursor list, poll the mouse at `0x40342` and enter street room 1 through `0x11FA0` |

In state 0, `0x13320` resets a hidden object's frame to zero on show.
Only an already drawn object keeps frame 22. In state 1 the frame
write still goes to the old object.

In state 3, at frame 6 or above with `D[366E4] == 0`, the program
sets this dword to 1, calls the speech-controlled `0x12840("GUITAR.VOC")`
and returns. Even at frame 19 or above, the transition must then wait
for another call. The latch starts at zero and resets on room entry.

Both calls to `0x40342` on the street detour and return are mouse polls.
The last blocking load returns through the sequence and frame epilogues
without further room timers or another call to `0x18590`.

## Dialogue

| Scene | Table | Records | Voice prefix |
|---|---|---:|---|
| `0x62` (98) | `0x84FC8` | 13 | `al`, scene number 98 |
| `0x63` (99) | `0x8504C` | 9 | `al`, scene number 99 |

Both scenes use the current actor, player talk and listen offsets 7
and 0 and player color `A7`. The NPC uses `5D/64` at rest and listening,
`5C/64` talking and color `D0`. The shipped NDX catalogs list all 25
distinct voice resources for both protagonist variants, excluding
continuations with voice number 99. This count establishes file
presence only.

## See also

- [Service yard](loc-11.md) — the walk through slot 9
- [Sparkasse street](loc-01-sparkasse.md) — the automatic pig visit
- [Car rental office](loc-03.md) — the shared greeting deadline
- [Item use](../../../engine/item-use.md) — dialogue setup

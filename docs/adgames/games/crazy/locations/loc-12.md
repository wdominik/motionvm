[← Documentation index](../../../README.md)

# Location 12 — the fore-tent, Alfred and the popcorn machine

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Slot 3 in entrance rooms 4–8 leads to the fore-tent at
`0x1F1AC..0x1F1C0`. Room 11 has no direct exit here. The chapter 1
route can visit the tent and leave without playing the popcorn game.

| Routine | Dispatch | Range, end exclusive |
|---|---|---|
| Entry and clicks | `0x3FB05` | `0x22110..0x23028` |
| Frame | `0x3FE05` | `0x23028..0x233E4`, final return `0x233E2` |

Only dispatcher index 12 selects these stubs. The five dwords before
the handler at `0x220FC` form the exit table for chapters 1–5. They
point to `0x22D3B`, `0x22D47`, `0x22D53`, `0x22D5F` and `0x22D6B` in
order. Neither routine calls the adjacent [fourth show](../ending.md)
at `0x233E4`. Room 44 entry and the write to `D[68F6D]` belong to that
show.

The room uses palette ID 13 (`loc09.pal`), background BMS 12 and music
`ZOFF18.XMI`. The selector-2 walk record gives `(58,57)` for both
default and current coordinates. Slots 0–16 use polygon IDs 98–114.
Polygon 100 in slot 2 has zero vertices. Slots 3 and 8–16 start
enabled. Slot 17 has disabled polygon 485.

## Entry

Entry at `0x22124..0x2223B` makes the following changes in order.

1. Hide the ring curtain `0x50`.
2. In chapter `D[68EE0] == 1`, with companion byte `D[68F30] != 0` and
   Alfred's departure byte `D[68F1A] == 0`, show `0x54/0x57` and enable
   slot 0. Otherwise hide both objects and disable the slot.
3. In chapter 2 only, test for stage `D[68F71] == 7`, item bytes `0x22`
   and `0x0B` both exactly 1 and item `0x24` zero. If all pass, write
   scene dword `D[68F84] = 0x9D` and location dword `D[68F88] = 12`,
   then set `D[697E6] = ticks + 500`. The two dwords occupy flag ranges
   `0xB4..0xB8` and `0xB8..0xBC`, ends exclusive.
4. Set `D[6978E] = ticks + 100`, call music at `0x17A60` and walk-in at
   `0x19458`.

Entry leaves the other objects, slot enables and quest bytes alone.
The busy table at `0x86600` has count 1 and contains just `-1`. The
test at `0x17BC8` rejects a click only for nonzero arrival, walk or
swap timers. An accepted click sets channel 0 to `(0xE0,0x99,0x80)`.
Rejected clicks keep the old colors.

## Clicks

Walk, Talk, Use and Look are cursors 4, 5, 6 and 7. A drawn test
requires the raw word to equal 1 unless stated otherwise. Room timer
`rt[n]` is `D[6977A + 4*n]`. Unlisted pairs do nothing. Selection and
hide routines run at `0x13464..0x134C8`.

| Slot | Talk | Look | Use |
|---|---|---|---|
| 0, Alfred | Without `0x28` start `0x15`. With it set `D[68F1A]=1` and `D[68F66]=1`, start `0x16` and set `rt[3]=ticks+30`. Keep the item. | `SP248` | Default |
| 1, wooden hand | Default | `SP249` | Play sound 1, hide `0x58`, disable slot 1 and grant `0x47` at `(x+10,y+30)`, direction 2, side 0. |
| 2, empty polygon | Default | `SP250` | None |
| 3, outlet | Default | `SP251` | Unplug the toaster or toggle `0x5A` as below. |
| 4, product | Default | `SP256` | Default if `rt[1]!=0`, otherwise take the product. |
| 5, toaster | Default | `SP257` | Start the toaster if `0x5D` or `0x5B` is drawn. |
| 6, popcorn | Default | `SP260` | Play sound 1 and `SP260`, grant `0x29` at the current point, direction 1, side 1, hide `0x51` and disable slot 6. |
| 7, returned coin | Default | `SP261` | Play `SP262` and sound 1, grant `0x28` at the current point, direction 1, side 1, hide `0x52` and disable slot 7. |
| 8, termites | Chapter 2 starts `0x17`, otherwise silent. | Chapter 2 starts `0x17`. In other chapters the first match wins. A drawn `0x65` gives `SP263`, a drawn `0x60` gives `SP264`, otherwise `SP265`. | Chapter 2 starts `0x17`, otherwise `SP266`. |
| 9 | Default | `SP267` | Default |
| 10 | Default | `SP268` | Default |
| 11, ring | Default | `SP270` | Play sound `0x11` and toggle `0x50`. |
| 12, exit | Default | `SP271` | Default |
| 13, coin slot | Default | `SP272` | None for cursor 6. Item `0x28` starts the coin sequence. |
| 14, fortune teller | Default | `SP276` if `0x5A` is drawn, otherwise `SP281` | Default |
| 15 | Default | `SP277` | Default |
| 16, duplicate exit | Default | `SP278` | Default |

Walk on slot 11 goes to room 13, side 2, if `0x50` is drawn and gives
`SP269` otherwise. Slot 12 takes chapters 1–5 to rooms 4–8 respectively,
side 1. Other chapters have no action. Slot 16 always leads to room 4,
side 1, but its polygon duplicates slot 12's. Enabled slot 12 wins the
scan.

In chapter 1, `(250,70)` lies inside entrance slot 3, polygon 45. The
player can inspect the tent and toggle the curtain without entering the
ring. Point `(30,25)` lies in exit slot 12, polygon 110, clear of earlier
enabled slots, and returns the player to room 4.

### Outlet and toaster

**Slot 3.** Use with `0x5B` drawn hides it, disables slot 5, replaces
the sample with `PONG.VOC`, grants `0x22` at the current point,
direction 2, side 0, and plays `SP252`. Otherwise Use hides a drawn
`0x5A` and plays `SP253`, or shows it and plays `SP254`.

Applying `0x22` clears the scheduled deadline `D[697E6]`, shows `0x5B`,
enables slot 5, clears the held cursor, removes the item, forces
`PROPF.VOC` and plays `SP255`.

**Slot 5.** Applying `0x0B` hides `0x5B`, shows `0x5D`, clears the
cursor, removes the item and plays sound 1 and `SP259`. Use tests
`0x5D` first. If drawn, it hides `0x5B/0x5D`, shows `0x5E` and plays
sound 1. Otherwise a drawn `0x5B` is hidden, `0x5C` appears and
`PROPF.VOC` replaces the sample. Both branches play `SP258` and set
`rt[1] = ticks + 30`. With neither object drawn, Use does nothing.

### Product pickup and the write to room 17

At `0x22625..0x22776` the pickup disables slot 4, hides
`0x5C/0x5D/0x5E/0x5F` and shows `0x5B`. The slot write in
`0x226AA..0x226DD` uses the **object ID** still in EDX.

| Address | Operation |
|---|---|
| `0x226AF` | Set `EDX = 0x5B`. |
| `0x226B4` | Show `0x5B` through `0x13320`, which pushes and restores EDX. |
| `0x226D3` | Write 1 to the enabled word indexed by `room * 72 + EDX * 4`. |

For room 12 this reaches `0x555BE`, **room 17 slot 1**. Room 12 slot 5
gets no enable write here.

The handler forces `PONG.VOC`, grants cursor `0x0C` with a reach in
direction 2, side 0 at the current point, enables `0x24` if absent,
selects `0x24` and plays sound 1. The item threshold `D[69710]` is 10,
so `0x24` passes. The two inventory writes and the write to room 17
all occur in `0x226AF..0x22766`.

### Popcorn machine

Applying `0x28` to slot 13 forces `KASSE.VOC`, removes the coin, clears
the cursor and rebuilds the list. When `D[68F66] != 1` the machine
plays `SP275`, shows the returned coin `0x52` and enables slot 7.

At stage 1 the call at `0x22E59..0x22E5E` uses launcher `0x1AF4C`,
index 4, for `SUB4/MPLAY.EXE` with `POPCORN.TOK`. Result `0x0B` sets
`D[6911C]=2`, sets stage 3, shows `0x51`, enables slot 6, plays `SP273`,
sets `D[6911C]=1` and plays sound `0x13`. Other results show `0x52`,
enable slot 7, play `SP274` and clear `D[6911C]`.

## Frame order

Ordinary deadlines must be nonzero and satisfy signed `deadline < ticks`.
The two tests of `rt[4]` at the end have their own rules.

1. If `D[68F9C]!=0`, hide `0x48` through `0x4E` and clear the byte.
2. When `D[697E6]` is due, clear it and call `0x170E8`. The helper
   restores the default actor, sets `D[68F9C]=1` and narrow text byte
   `D[68F82]=1`, plays sound `0x0C` and starts the scene in `D[68F84]`.
   The same room frame continues.
3. When `rt[3]` is due, clear it, hide `0x54/0x57`, disable slot 0 and
   show `0x56/0x53`. Independently, if `0x56` has drawn word 1 and its
   signed frame reaches `0x12`, hide `0x56/0x53`.
4. When `rt[1]` is due, clear it, hide `0x5C` and show `0x5B`. If
   `0x5E` is drawn, play sound 1, show `0x5F`, enable slot 4, restore
   ordinary channel 0 colors and play `SP279`. Leave `0x5E` drawn.
5. When `rt[5]` is due, clear it. If `0x60` is drawn, reset the timer
   for 10 ticks, hide `0x60/0x61` and show `0x64/0x65`. Otherwise, if
   `0x64` is drawn, hide it at signed frame 4 or above and reset the
   timer for 10 ticks below 4. With neither drawn the timer stays zero.
6. If `rt[4]` is nonzero and `0x63` is drawn, wait for its signed frame
   to reach 4 regardless of the deadline. A lower frame leaves the state
   alone. At 4 or above hide `0x63`, show `0x61`, hide `0x59`, show
   `0x60`, set `rt[4] = ticks + 50` and **return immediately** at
   `0x2335C`.
7. Otherwise a nonzero `rt[4]` with signed `deadline <= ticks` hides
   `0x61`, explicitly zeros the frame of `0x64` and shows it, hides
   `0x60`, shows `0x58`, clears the timer and enables slot 1.

Changes from `rt[5]` can therefore affect the object tests for `rt[4]`.
This frame routine never enters another room or blocks on a fade.

## Dialogue

The room has 70 strings and 23 dialogue records. Sprite IDs below are
hexadecimal. All four scenes use player offsets `+9/+2` for talking
and listening. The other speaker's sprites are independent of the
protagonist.

| Scene | Prefix and table | Lines | Other speaker, idle / talk / listen | Color |
|---|---|---:|---|---|
| `0x15` | `al`, `0x83630` | 3 | `(54,0) / (55,57) / (54,0)` | `EF` |
| `0x16` | `al`, `0x83650` | 9 | `(54,0) / (55,57) / (54,0)` | `EF` |
| `0x17` | `xx`, `0x836AC` | 2 | All zero | `EF` |
| `0x9D` | `ca`, `0x86498` | 9 | `(49,0) / (4C,0) / (49,0)` | `D7` |

Both lines of `0x17` belong to the player. The second uses VOC 99. The
count for `0x9D` comes from `0x13D48[0x9D-0x92]`, which points to the
nine-line return at `0x16B6B`. The runner at `0x1C676` passes voice scene
**`0x9C`** (156).

Across all 24-byte records of the shipped `DIALOG.NDX`, `SPEECH.NDX`
and `FILES.NDX`, 17 of the 31 distinct expected voice names for both
protagonists are present. The 14 missing names are
`ca156_{1,3,5,7,9}.voc`, `fr156_{2,4,6,8}.voc`, `je156_{2,4,6,8}.voc`
and `je21_2.voc`.

Voice startup stops the previous sample before loading the next one.
For a missing file `0x12821` clears voice status, `0x1282E` writes the
literal mouth deadline 25 and `0x12838` sets the line deadline to
`ticks + 25`. The nine hint lines keep the narrow text width, literal
mouth deadline and strict signed expiry even without voice files.

## Ingredient dependencies

Item and flag IDs here are hexadecimal. `F[x]` is byte `D[68ED0+x]`
and `I[x]` is byte `D[697EC+x]`.

**Candle and wax.** Walk at room 11 slot 9 enters Alfred's tent in room
29. Use on slot 11 with `F[72]==0` takes candle `0B` at `0x315A8`. The
stage-7 visit includes the
[plant's two strict 80-tick waits](loc-29.md#the-candle-in-chapter-2)
and an automatic return to room 11. In the fore-tent apply toaster `22`
to outlet 3 and candle `0B` to toaster 5. Each action consumes its item.
Use slot 5, wait past the 30-tick deadline, then Use slot 4 once the
timer is zero. The pickup grants **both `0C` and `24`**.

**Sugar and the wooden hand.** Take sugar `30` from
[kitchen slot 10](loc-20.md#ingredient-dependencies) with the exit
closed (`0x2A1D9..0x2A260`). Termite slot 8 uses polygon 106 and contains
`(239,119)`. In chapter 2, applying item `0x30` at
`0x22B62..0x22BC1` consumes it, clears the held cursor, shows
`0x59/0x63`, hides `0x65` and sets `rt[4] = ticks + 10`. Other chapters
give `SP280` and leave the sugar in place.

Hand slot 1, polygon 99 at `(208,156)`, starts disabled at `0x55456`.
Neither entry nor dialogue `17` enables it. The game consumes the sugar
before object `63` advances. The hand requires frame 4 and the 50-tick wait
at `0x23307..0x233D2`. The `JG` at `0x2336D` accepts equality. Only
after `0x233D2` can Use on slot 1 grant hand `47` at `0x22375`.

**Brush conversion.** In ticket office 18, Use on cabinet 13 exposes
slot 6. Applying `47` there at `0x28267..0x2830D` consumes the hand,
sets `F[56]=1` and grants brush `18`. In props room 17, Use on cabinet
13 enables slot 10. Applying the brush there at `0x2765D..0x276C7`
sets `C4=1`, consumes `18`, grants `0D` and selects it. Strudel checks
the flag regardless of whether the player holds cursor `0D`.

## See also

- [Kitchen](loc-20.md) — sugar and the Strudel requirements
- [MPLAY](../children/mplay.md) — the popcorn game
- [Pixel overlay](../../../engine/pixel-overlay.md) — slot order and empty polygons
- [Text and speech](../../../engine/text-and-speech.md) — missing samples

[← Documentation index](../../../README.md)

# Location 34 — Vanessa's room

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` and measured over the shipped files ([conventions](../../../README.md#addresses)).*

Vanessa's room keeps the music already playing. Its music pointer at
`0x10E98` names `ZOFF29.XMI`, but the last call on entry at `0x34B60`
is the walk-in `0x19458`, followed directly by the epilogue. Entry makes
no music request.

| Routine | Range, end exclusive | Purpose |
| --- | --- | --- |
| Handler | `0x34A8C..0x35778` | Entry and every click branch |
| Frame | `0x357A4..0x35F88` | Door, photograph, monster, coffin, and Vanessa sequences |
| Dispatch | `0x3FC39..0x3FC47`, `0x3FEC9..0x3FED0` | Index 34 in both dispatch tables |
| Dialogue setup | `0x16611..0x1671D`, line counts at `0x14842..0x14859`, `0x158A3..0x158BA`, `0x165FA..0x16611` | Two sprite configurations and exact counts |
| Dialogue dispatch | `0x1C27A..0x1C2F2` | Five table addresses, prefixes, and voice IDs |

Two jump tables occupy the space between the handler and the frame
routine. The coffin has four DWORDs at `0x35778` and Vanessa's sequence
has seven at `0x35788`. Flag offsets are relative to `D[68ED0]`.
Item enable bytes start at `D[697EC]`.

## Entry

Palette 35 (`loc31.pal`) selects BMS background 34. The walk selector
is 1 and the default position (192, 38). Objects `0x50..0x6D` have types
582–611 in order. Only `0x51`, `0x58` and `0x59` start with drawn word
1. Slots 0–15 use polygons 359–374. Slot 16 is the sentinel and slot 17
the disabled protagonist polygon 485.

Entry sets `D[6977A] = ticks + 10`, shows `0x66` and clears Vanessa's
phase byte. Two loops hide exactly `0x50..0x55` and `0x5A..0x5E`.
Both increment the index before storing through the drawn base minus
four. Entry explicitly hides `0x51` again and disables slot 3. Only in
chapter 3 does it then show `0x51` and enable slot 3. Walk-in follows.
The door flag, drawer and imprint states and unrelated deadlines keep
their values.

## Clicks

The busy table at `0x86718` contains `[0x1D,0x60,0x5F]`. Only `0x1D`
is relative to the protagonist. A drawn word of exactly 1 on any of
these objects or an active walk, arrival or swap deadline blocks input.
The channel colors `(E0,99,80)` follow this test.

The cursors are walk 4, talk 5, use 6, look 7 and inventory ids from 10
upward. Look takes its text and voice from the room's pointers. Talk
on slots 1–15 uses the shared default except on 2 and 3. Unsupported
combinations have no effect.

| Slot | Action |
| ---: | --- |
| 1, 3, 5, 11, 14, 15 | Use calls the shared default |
| 2 | Talk plays `SP665.VOC`. Use plays `SP667.VOC` |
| 2, item `0x3E` | Select cursor 0, remove the potion, hide `0x6B`, show `0x6C`, play `GLUCGLUC.VOC`, set chapter-4 progress `0xA3 = 6`, and arm `D[69786] = ticks + 20`. The handler makes no further chapter or ownership check |
| 3, Talk | Only chapter 3 proceeds. Holding key `0x1B` plays the refusal `SP663.VOC`. Otherwise conversation byte `0x82` values 0, 1, 2 select scenes `0x6D`, `0x6E`, `0x6F`, advance the byte cyclically, and set Vanessa phase 1. Other byte values are unchanged and silent |
| 7, Look | Object `0x65` drawn exactly 1 selects `SP670.VOC`. Otherwise use `SP671.VOC` |
| 7, Use | If `0x65` is drawn exactly 1, hide `0x61`, disable slot 6, hide `0x65`, and play sound 8. Otherwise unsigned drawer byte `0x80 > 1` permits opening. Show `0x61` and enable slot 6 only if shoe cream `0x16` is absent, then show `0x65` and play sound 9. Lower progress plays `SP671.VOC` |
| 7, key `0x1B` | Require byte `0x80 == 1`. Write 2, play sound 1, then write 3, chapter-3 progress `0xA2 = 13`, and flag `0x266 = 1`. Select cursor 2, show `0x61`, enable slot 6, show `0x65`, play sound 9, and start scene `0x70`. Failure uses `SP672.VOC` |
| 8, 9, 10 | Use toggles objects `0x62`, `0x64`, `0x63`, respectively, using exact drawn-word equality to 1. Closing plays sound 8 and opening plays sound 9 |
| 11, key `0x1B` | Outside chapter 4 play `SP678.VOC` and return. In chapter 4 clear door byte `0x81`, hide `0x66`, select cursor 2, and show `0x6D`. If unsigned progress `0xA3 >= 6`, return. Otherwise show `0x6B`, enable slot 2, disable slot 11, play `SP677.VOC`, immediately replace its voice with `SHLOSAUF.VOC`, and arm `D[69782] = ticks + 20` |
| 13, Use | Only chapter 2 starts the coffin sequence. Set the idle deadline to `ticks + 360`, phase `0x55 = 0`, `D[6977E] = ticks + 100`, hide `0x58`, `0x59`, and the current walker and show `0x5F` for Frank or `0x60` for Jenny. Other chapters are silent |
| 13, wax `0x0C` | Play sound 8, show `0x56`, enable slot 4, remove the wax, select cursor 0. There is no chapter gate |
| 12, Walk | A nonzero door byte `0x81` starts a walk to room 31, side 2. Zero does nothing |
| 12, Use | With a nonzero door byte play sound 2, clear the byte and hide `0x66`. With zero hide `0x6D` and `0x6B`, disable slot 2, enable slot 11, play sound 3, show `0x66`, and set the byte to 1 |
| 6, Use | Play sound 1 and `SP684.VOC`, hide `0x61`, disable slot 6, set drawer byte `0x80 = 2`, and pick up shoe cream `0x16`, direction 1, side 1, at `(current_x - 30,current_y)`. There is no object or ownership test |
| 4, Look | Zero imprint byte `0x83` selects `SP685.VOC` and a nonzero byte selects `SP686.VOC` |
| 4, Use | Zero imprint byte plays `SP687.VOC`. With nonzero state, object `0x51` drawn exactly 1 blocks pickup silently. Otherwise play sound 1 and `SP689.VOC`, hide `0x57`, disable slot 4, pick up impression `0x37`, direction 1, side 0 at the current position, then set imprint byte 2 |

Both key branches keep item `0x1B`. Cursor 2 falls below the first
inventory id, 10. Selecting it leaves the corresponding item byte alone.

For Look on slot 14, the shipped archive lacks `SP680.VOC`. The text
still appears. The shoe-cream Look line names `683.VOC` literally,
without the `SP` prefix.

## Frame order

While dialogue runs, `0x18590` services it in place of the room frame.
If a scene starts during a room frame, that frame finishes its remaining
tests. Later room frames wait for the dialogue to end.

| Operand | Meaning in this room |
| --- | --- |
| `D[6977A]` | Automatic entry-door close |
| `D[6977E]` | Coffin phase deadline |
| `D[69782]` | Start photograph |
| `D[69786]` | Delay between drinking and `SHOT.VOC` |
| `D[6978A]` | Start monster dialogue |
| `D[69796]` | Hide photograph object |
| `D[6979E]` | Finish camera pose |
| `D[697DE]` | Monster cleanup |
| `D[6976D]` | Vanessa phase byte |
| `D[697AA]` | Vanessa phase-5 deadline |
| `D[6976C]` | Shared idle phase, cleared at the end of Vanessa's sequence |

The deadlines are shared DWORDs. Additions wrap at 32 bits. Except for
the door and Vanessa's phase 5, expiry requires a nonzero deadline and
signed `deadline < ticks`. Raw sample calls replace the current sample
independently of the speech setting.

1. With `D[6977A]` nonzero and signed `deadline <= ticks`, clear it,
   play `DOOR2.VOC`, hide `0x66` and clear door byte `0x81`.
2. On expiry of `D[69782]`, clear it even if photograph flag `0x25A`
   is already set. If the flag is zero, hide the current walker, place
   protagonist `+0x1D` at the current coordinates, reset its frame and
   show it. Set idle to `ticks + 400` and `D[6979E]` to `ticks + 40`,
   set the flag to 1 and play sound 6.
3. On expiry of `D[6979E]`, clear it, hide protagonist `+0x1D`, show
   the current walker and `0x50` and set `D[69796] = ticks + 150`.
4. On expiry of `D[69796]`, clear it and hide `0x50`.
5. On expiry of `D[69786]`, clear it, hide `0x6C`, show `0x67`, set
   `D[6978A] = ticks + 20` and play `SHOT.VOC`.
6. On expiry of `D[6978A]`, clear it, hide `0x67`, disable slot 2,
   show `0x68` and `0x6A`, play `ARROW.VOC`, start scene `0x71` and set
   `D[697DE] = ticks + 20`.
7. On expiry of `D[697DE]`, clear it, play `SHOT.VOC`, hide `0x68`,
   `0x6A`, `0x6D` and `0x6B`, disable slot 2 and enable slot 11.
8. On expiry of `D[6977E]`, clear it and run one coffin phase.
9. Run one Vanessa phase.

### The coffin

Flag byte `0x55` selects one of four cases. Values outside this range
have no case.

| Phase | Action |
|---:|---|
| 0 | Advance to 1 and set the next deadline 10 ticks ahead. |
| 1 | Advance to 2, set the deadline 35 ticks ahead and reset the frame of `0x5F` for Frank or `0x60` for Jenny. |
| 2 | Advance to 3, store the current tick as the deadline, show the current walker, `0x58` and `0x59`, then hide both coffin sprites. |
| 3 | Restore the colors, play `SP688.VOC` and clear both phase and timer. |

The strict deadline test makes phase 3 wait until a later tick.

### Vanessa

Every nonzero phase first sets idle to `ticks + 200`. The frame
comparisons use signed words, so negative frames fail every threshold.

| Phase | Gate and action |
| ---: | --- |
| 1 | Become 2, place the current actor at `(260,117)` and update current walk coordinates, hide `0x51`, disable slot 3, show `0x5A` |
| 2 | When the signed frame word of `0x5A` reaches 16 or more, become 3, hide `0x5A`, reset and show `0x5B` |
| 3 | When the signed frame word of `0x5B` reaches 17 or more, call the empty line, then become 4 |
| 4 | Become 5 and arm the shared deadline `ticks + 100` |
| 5 | If signed `deadline < ticks` even for a zero deadline, clear it, become 6, hide `0x5B`, reset and show `0x5C` |
| 6 | When the signed frame word of `0x5C` reaches 10 or more, become 7, hide `0x5C`, show `0x5D`, then explicitly reset frame `0x5D` |
| 7 | When the signed frame word of `0x5D` reaches 24 or more, restore default walk coordinates and position the actor, become 8, hide `0x5D`, show `0x51`, enable slot 3, and clear `D[6976C]`. If `0x56` is drawn exactly 1, set imprint byte 1, hide `0x56`, show `0x57`, and enable slot 4 |

The store at `0x35F31` clears the shared idle phase `D[6976C]`.
Vanessa's adjacent phase byte `D[6976D]` stays at 8. This value has
no table case and still refreshes the idle deadline.

## Conversations

All five scenes use the current actor, player color `A7` and other
speaker color `D0`. Each voice scene id equals the dialogue id. The
records are ten bytes each. The other speaker's sprite ids are
hexadecimal.

| Scene | Table | Count | Prefix | Player talk/listen offsets | NPC idle/listen | NPC talk |
| --- | --- | ---: | --- | --- | --- | --- |
| `0x6D` | `0x85530` | 10 | `va` | 9/2 | `51/0` | `55/52` |
| `0x6E` | `0x85594` | 6 | `va` | 9/2 | `51/0` | `55/52` |
| `0x6F` | `0x855D0` | 6 | `va` | 9/2 | `51/0` | `55/52` |
| `0x70` | `0x8560C` | 27 | `va` | 9/2 | `51/0` | `55/52` |
| `0x71` | `0x8571C` | 16 | `mo` | 8/1 | `68/6A` | `69/6A` |

Scene `0x6F` has a speaker byte of 1 just past its last record. Voice
number 99 denotes a subtitle continuation with no separate recording.
All other voices in these tables are present and readable for both Frank
and Jenny. File presence alone cannot establish playback during the game.

## See also

- [Listening poses](../../../engine/dialogue.md) — the byte after the final line
- [Location 31](loc-31.md) — the destination through the door
- [Bluff's wagon](loc-25.md) — the potion used on slot 2

[← Documentation index](../../README.md)

# Opening an account

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

Boot at `0x18818` calls the opening scene `0x1A6E8` just after the
manual check. The call at `0x191E4` falls between the check's
`0x11FA0(0)` and the second `0x11FA0(0)` at the end of boot. The scene
has its own input loop but calls the normal frame service `0x18590`,
so the room routines at `0x3FDB4` and `0x1B250` run inside it.

## Boot and keyboard input

The `WAHNSINN` argument sets `D[3295C]=1` at `0x3FF4F`. Boot still
calls the intro at `0x188B2` before the manual check at `0x188B7`.
At `0x1A160` the check skips its question and enters room 0 at `0x1A170`.

After the check, `0x188CF` clears `[0x69840]`, the enable byte for cursor
`0x54` in the array at `[0x697EC]`. `0x188E0..0x18902` enables cursor
`0x35` at `[0x69821]` and `0x18981` selects it. This is the instant
camera. Entry `item - 11` in the description table at `0x10F14` points
to data displacement `0x48CE8`, `deine sofortbildkamera!`. Looking at
the item selects `SP68.VOC`. Both text and voice ship with the game.

Boot clears the scenery index at `0x18EF3` and its deadline at
`0x18FA1`. No call intervenes between these stores and `0x191E4`.

The first conversation starts at `0x1A7A4`. The drain at
`0x1A7A9..0x1A7CA` discards pending keys before the loop. Each iteration
updates the scene before polling at `0x1A857..0x1A878`. Only the caller
that polls an Escape consumes it. A single Escape therefore does not
skip both the intro and the opening.

## The first conversation

The opening selects cursor 2 after boot's handling of cursors `0x54`
and `0x35`. It hides objects `0x52`, `0x50` and 0, places Jenny's `0x26`
at `(0x75,0x37)` and Frank's 9 and 2 at `(0x89,0x4B)`, then shows 2
and `0x26`. Walk record 0 takes `(0x89,0x4B)` as its current position.
`0x13E78(0)` starts the 12 lines of item 0, with voices `ca0_*.voc`.
Escape skips through `0x16DD0`. The `s`, `d` and `t` keys work here.

Both conversations defer the clerk's idle cycle before advancing the
dialogue. The last deadline survives Escape. Ordinary dialogue leaves
this deadline alone.

| Instructions | Clerk action |
|---|---|
| `0x1A7D9..0x1A7E1` | First conversation writes `[0x697B2] = ticks + 80` |
| `0x1ABD8..0x1ABE0` | Card handover writes the same deadline |
| `0x19A94..0x19A9F` | Run the idle cycle when the deadline is at or before the current tick |
| `0x19ADD..0x19AEB` | Rearm for 80 ticks on each advance |

## The form

At `0x1A903` the program hides the twins, shows `0x52` and `0x50` and
enables slots 0–3.

| Slot | Area | Field |
|---:|---|---|
| 0 | `y = 77..83` | Name line |
| 1 | `(66,118)–(74,124)` | Play as Jenny |
| 2 | `(133,118)–(139,124)` | Play as Frank |
| 3 | `(67,139)–(73,145)` | Accept and take the card |

Name entry `0x1A410` accepts letters, digits, umlauts and spaces, folds
uppercase to lowercase and takes up to 15 characters at `[0x690B2]`.
Backspace removes the last character. Channel 1 draws the name flush
left at `(0x42,0x46)` with seed `0x4650`.

Choosing Jenny sets `[0x69102]=0x24` and `[0x69106]=0` and places
`0x50` at `(0x40,0x73)`. Choosing Frank swaps the two bases and places
the mark at `(0x82,0x73)`. The player can change the choice repeatedly.

## The EC card and PIN

Slot 3 hides `0x56..0x5B`, disables slots 0–3, hides `0x52` and `0x50`
and clears channel 1 with seed `0x46`. The program places the twins
again and calls `0x13E78(1)` for the 13 lines of the card handover.
Line 2 grants the EC card, setting `[0x697EC+0x2B]=1` and selecting
`[0x32F8C]=0x2B`. The Escape branch at `0x1ACB0` also grants the card.

After item 1, `0x1AD2A` hides the twins, enables slot 9 (full-screen
polygon 31), shows the large green card `0x51`, enables cursor 6,
sets `[0x32F8C]=6` and calls `0x1A5A0` to print the PIN.

Two time-based rolls give four ASCII digits at `[0x6910A..D]`.
`0x1A5A0` uses `"%d%d"`, `"%d0%d"`, `"0%d%d"` or `"0%d0%d"`. Channel 1
shows the digits at `(0x46,0x67)` with wrap `0xA0`, color 1 and seed
`0x4650` until dismissal. The ATM keypad in location 45 compares these
same digits with `memcmp` at `0x39592`.

A click anywhere takes slot 9 to `0x1AE5B`. It disables the slots,
hides `0x51`, `0x52` and `0x50`, clears channel 1 with seed `0x48`
and clears the current line. Back in boot, `0x19238` fills the walk
actors. Boot arms the street scene (`[0x68F7E]` and `[0x68F84]=0xA1`)
and enters location 0.

## See also

- [Intro](intro.md) — the sequence before the manual check
- [Manual check](../../engine/manual-check.md) — entry to room 0
- [Item use](../../engine/item-use.md) — dialogue setup and the Escape grant
- [Sparkasse interior](locations/loc-00.md) — the first location
- [ATM](atm.md) — checking the PIN

[← Documentation index](../../../README.md)

# Location 19 — the detectives' office

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables. Addresses are preferred LE addresses ([conventions](../../../README.md#addresses)).*

The office uses background 20, palette `loc16.pal` and the location music
table's `ZOFF20.XMI`. The twins have separate object bases. `D[69102]`
belongs to the protagonist and `D[69106]` to the companion, whom the
office places independently.

| Routine | Dispatch stub | Range, end exclusive | Last `RET` |
|---|---|---|---|
| Entry and clicks | `0x3FB67` | `0x288F8..0x2931B` | `0x2931A` |
| Frame | `0x3FE36` | `0x2931C..0x29A6B` | `0x29A6A` |

The next room's data starts at `0x29A6C`.

## Entry

Entry at `0x28916..0x289F0` hides objects `0x48..0x4E`, `0x11`, `0x35`
and `0x52..0x5F`, then disables slots 0 and 1. The loop for the last
range increments before each store and addresses the drawn field from
its base minus four. The office door flag and object `0x60` keep their
values.

The five entries in the chapter table at `0x288E4` select the following
branches.

| Chapter | Target | Entry actions |
|---:|---|---|
| 1 | `0x28A15` | If `D[68F67] == 3`, repeat the pig line and `SP177.VOC`, advance the count to 4, set `D[68F82]=1` and set `D[6978E]=ticks+70`. |
| 2 | `0x28A51` | If `D[68F28] == 1`, place companion objects `+2/+9` at `(63,66)`, show `+2`, change the state to 2 and set `D[69782]=ticks+30`. |
| 3 | `0x28AB2` | If `D[68F72] == 0`, set it to 1, hide absolute objects 2 and `0x26`, show `0x58/0x59`, enable slot 1, show `0x5B` for Frank or `0x5A` for Jenny and set `D[69786]=ticks+40`. |
| 4 | `0x28B3C` | A zero `D[68F73]` becomes 1 and sets `D[69786]=ticks+40`. Otherwise hide companion `+2`. At state 10 with `D[68F6D]==3`, show `0x55/0x54` and enable slot 0. `D[68FA9]` lets this branch set `D[697E2]=ticks+40` just once. |
| 5 | `0x28BE4` | A zero `D[68F74]` becomes 1. Show video object `0x51`, enable slot 4, hide companion `+2`, set the ordinary line colors and set `D[69786]=ticks+30`. |

In chapter 5 the test at `0x28C7B` is
`D[68F6F]==1 && D[68F74]==7 && D[68FA5]!=0`. When it passes, entry puts
absolute objects `0x25/0x2C` at `(119,64)` and 1 and 8 at `(143,75)`. It
shows both standing heads, makes protagonist `+1` the current actor and
sets its coordinates according to the protagonist. It clears the room
change timer and suppresses the ordinary walk-in. On first entry it shows
`0x55/0x54`, sets `D[68FAA]` and sets `D[69792]=ticks+40`. Later entries
start a walk within the room and set the idle deadline to `ticks+150`.

All chapters then test `D[68F30]`. State 12 hides `0x11/0x35/0x55/0x54`
and calls walk-in even if the earlier branch suppresses it (`0x28E04`
to `0x28EB0`). State `0x3A` starts scene `0x31`, places both twins' heads
as above, shows 1, `0x25`, `0x55` and `0x54`, changes the state to 10,
calls room music and returns without a walk-in. In all other states the
local flag decides whether to call walk-in.

## Clicks

The busy table at `0x8663C` has count 1 and its only entry is the `-1`
sentinel. That leaves `0x17BC8` just three globals to test, `D[697BE]`,
`D[697C2]` and `D[697AE]`, and no objects. A busy click returns before
the line colors reset. An accepted click sets channel 0 to `E0/99/80`.
The text and voice names use CP437.

| Slot | Talk (5) | Use (6) | Look (7) |
|---:|---|---|---|
| 0 | Only if `D[68F73]==10 && D[68F6D]==3`, set `D[697DA]=ticks+30` and start `0x22C` | Default | `SP396` |
| 1 | `SP397` | Default | `SP398` |
| 2 | Default | Default | `SP399` |
| 3 | Default | Default | `SP400` |
| 4 | Default | Pick up the video | `SP401` |
| 5 | Default | Default | `SP403` |
| 6 | Default | Default | `SP404` |
| 7 | Default | Open or close the office door | `SP405` |
| 8 | Default | Check access to the evidence board | `SP406` |
| 9 | Default | Toggle furniture object `0x50` | `SP408` |
| 10 | Default | Default | `SP409` |

Walk (4) on slot 7 goes to room 9, side 1, only if `D[68F29]!=0`.
Slot 0 has no walk action. Unhandled cursor and slot combinations return
without acting.

**Video.** At `0x29023..0x29099` the handler plays sound 1, raises
`D[68F74]` to at least 2, hides `0x51` and disables slot 4. It calls
`0x17C48` with cursor `0x3B`, direction 2, side 0 and the current walk
coordinates `(current_x, current_y)`, with no offset. The helper grants
the video, then selects and enables cursor 2. The closing line is `SP402`.

**Door and furniture.** Closing the door plays sound 2, clears `D[68F29]`
and hides `0x60`. Opening it plays sound 3, shows the object and sets the
byte. Furniture closes only when the drawn field of `0x50` equals 1.
Here the object changes first. Closing hides it and then plays sound 2,
and opening shows it and then plays sound 3.

**Evidence board.** At `0x291FB` a pig count below 5 gives `SP407`.
Otherwise the chapter 5 test at `0x28C7B` determines whether to call the
[final board](../final-evidence-board.md) loop at `0x3B060`. For the
[ordinary board](../evidence-board.md) the handler polls the mouse at
`0x40342`, immediately calls `0x11FA0(47)` and returns with no further
office actions.

The poll loads `EAX` with 3, executes `INT 33h`, stores the coordinates
and buttons and returns. It dispatches no input. Fade-out is `0x11580`.
Both the click path (`0x29248..0x2925C`) and the frame path
(`0x29606..0x29619`) enter room 47 before any further wait. The loader
changes the room and resets the timers before the first retrace. The
palette stays unchanged until that retrace. The loader waits for the
transition, including the fade-in, to finish.

## Frame order

The signed `CMP/JGE` test admits a deadline only when
`deadline != 0 && (int32_t)deadline < (int32_t)ticks`. Equality waits.
The frame routine clears each due deadline before taking its branch.

| Order | Address | Deadline (room timer number) | Action |
|---:|---|---|---|
| 1 | `0x29322` | `D[6979A]` (8) | Call the final evidence board loop at `0x3B060` and return as soon as it finishes. |
| 2 | `0x29359` | `D[697DA]` | Launch game 0 (`SUB1/VLADDER.EXE`) through `0x1AF4C`. The result controls the continuation at `0x293AC`. On zero, play sound 4, clear `D[68F11]`, call the chapter 5 interlude `0x3E2C0(5,19)` and return. |
| 3 | `0x293B6` | `D[697E2]` | Set `D[697DA]=ticks+30` and start `0x22B`. |
| 4 | `0x293FA` | — | In chapter 1 with `D[69137]==1 && D[69138]==0`, play sound 0, remove cursors `0x2A/0x4E/0x53`, select cursor 0, set `D[68F28]=1`, `D[6977E]=ticks+20` and `D[69138]=1`, then start `0x34`. |
| 5 | `0x29487` | `D[69796]` (7) | Start `0x22D`, then set `D[6979A]=ticks+20`. |
| 6 | `0x294CB` | `D[69792]` (6) | Hide the current actor, restore and show the default actor, start `0x20` and set `D[69796]=ticks+20`. |
| 7 | `0x29543` | `D[6977E]` (1) | Clear `D[68EF9]` and call the chapter 2 interlude `0x3E2C0(2,19)`. Return at `0x29586` as soon as the destination finishes loading. |
| 8 | `0x2958B` | `D[6978E]` (5) | Set `D[6978A]=ticks+20`, write dword 1 at `D[68F84]` and start `0x93`. |
| 9 | `0x295D9` | `D[6978A]` (4) | Poll the mouse at `0x29606`, enter room 47 through `0x29610` and return at `0x29619`. |
| 10 | `0x2961A` | `D[697DE]` | Walk to room 9, side 1, and return. |
| 11 | `0x29651` | `D[69786]` (3) | Chapter 3 starts `0x36`. Chapter 5 plays `SP394` or `SP395` according to the protagonist. All other chapters set `D[697DE]=ticks+20` and start `0x37`. |
| 12 | `0x296D4` | `D[69782]` (2) | Set `D[697AA]=ticks+20` and start `0x35`. |
| 13 | `0x29718` | `D[697AA]` | Hide companion `+2`, place and show companion `+0x11` at `(63,66)`, stop the current sample and, if sound is enabled, play `JENNY.VOC` or `FRANK.VOC`. |
| 14 | `0x297F9` | — | Read the companion state once and take the corresponding branch below. |

Talking at slot 0 and the frame branch at `0x293B6` both set the same
ladder deadline, `D[697DA]`. The room loader clears the companion's
departure timer `D[697AA]` at `0x11FA9`.

### Companion movement

Only one state transition runs per call to `0x297F9`.

- **10 → 11.** Restore and show the default actor, start `0x32` and return.
- **11 → 12.** Set the protagonist's coordinates to `(143,75)` for Frank
  or `(119,64)` for Jenny. Place companion `+0x11` at the other point.
  In text-only mode play the companion sample. Hide the companion's standing
  and talking objects, reset the companion walk frame to 0 and show it.
  Start a walk within the room to the protagonist's coordinates, start
  `0x33`, enable slot 0 and return.
- **12 → 13.** Hide `0x52/0x53`, show `0x54/0x55`, walk to room 9,
  side 1, and return.

A walk to another room sets `ticks+35` at `0x19749`. A walk within the
room sets arrival to `ticks+30`.

### The first case and chapter 2

`F[x]` denotes byte `D[68ED0+x]` and `I[x]` denotes byte `D[697EC+x]`.
Item and flag IDs are hexadecimal. The office branch after the first
evidence board case leaves `F[58]=1`. Chapter 2 entry places the companion,
changes `F[58]` to 2 and sets `D[69782]=ticks+30`.

Once the tick passes that deadline, `0x296D4..0x29718` sets departure
for 20 ticks later **before** starting the five lines of scene `0x35`
(count at `0x1558A`). The departure test can change the pose only once
dialogue lets the frame routine resume and the deadline has passed.
This leaves `F[A1]` alone, grants no hat and solves no further case.

## Dialogue tables

Each scene uses 10-byte text records. Scene IDs, table addresses and
voice IDs are hexadecimal. The record counts are decimal.

| Scene | Table | Records | Other speaker's prefix | Voice ID |
|---|---|---:|---|---|
| `0x20` | `0x837F4` | 9 | `se` | `0x20` |
| `0x31` | `0x83C08` | 2 | `se` | `0x31` |
| `0x32` | `0x83C1C` | 5 | `se` | `0x32` |
| `0x33` | `0x83C50` | 7 | `se` | `0x33` |
| `0x34` | `0x83C98` | 40 | `se` | `0x34` |
| `0x35` | `0x83E28` | 5 | `je` with Frank, `fr` with Jenny | `0x35` |
| `0x36` | `0x83E5C` | 13 | `ca` | `0x36` |
| `0x37` | `0x83EE0` | 5 | `je` with Frank, `fr` with Jenny | `0x37` |
| `0x22B` | `0x83F14` | 12 | `se` | `0x1BC` |
| `0x22C` | `0x83F8C` | 7 | `se` | `0x22B` |
| `0x22D` | `0x83FD4` | 12 | `fr` with Frank, `je` with Jenny | `0x8C` |

At `0x152A5`, scenes `0x20`, `0x31`, `0x33`, `0x34`, `0x22B` and `0x22C`
use protagonist heads `+8/+1`. The other speaker uses `0x54/0x55` when
idle or listening, `0x53/0x55` when talking and color `EF`. Scene `0x32`
keeps those pairs but uses companion heads `+8/+1`, overrides the actor
with companion `+1` and sets `D[69739]=1` to keep the walker.

Scenes `0x35` and `0x37` use protagonist heads `+8/+1`. The companion
uses `+2` when idle or listening, `+9` when talking and color `E0`.
Zero secondary objects are sentinels. In scene `0x36` the other speaker
uses `0x58/0x59` when idle or listening, `0x57/0x59` when talking and
color `D0`.

Scene `0x22D` gives the player lines to the companion, with heads `+8/+1`
and actor `+1` relative to the companion. The protagonist takes the other
part, using `+1` when idle or listening, `+8` when talking and color `EF`.
The dialogue routine swaps the player voice in both `0x32` and `0x22D`.

### Scene `0x93` and the evidence board

The office timer starts scene `0x93`. Dispatch runs from `0x1B319` through
`0x1B351` to `0x1C5CE`, which passes voice ID `0x94` and table operand
`D[36148]` (address `0x86148`) to `0x19BD4`. The count table entry at
`0x13D4C` leads to `0x1577E`, which writes the count of 11. All 11 text
pointers and the corresponding voice files are valid.

The preceding branch at `0x1C5B6` belongs to scene `0x92`. The same
dispatch covers five consecutive scenes.

| Scene | Table | Records | Voice ID |
|---|---|---:|---|
| `0x92` | `0x86114` | 5 | `0x93` |
| `0x93` | `0x86148` | 11 | `0x94` |
| `0x94` | `0x861B8` | 22 | `0x95` |
| `0x95` | `0x86294` | 20 | `0x96` |
| `0x96` | `0x8635C` | 3 | `0x97` |

Scene `0x92` requests voice 147 (`0x93`). All five entries are absent
from all three shipped archive indexes. The files for scenes `0x93`
through `0x96` are present. Scenes `0x94` and `0x95` use absolute
protagonist heads `0x5A/0x5B` or `0x5C/0x5D`, including the saved actor
override.

## See also

- [Ordinary evidence board](../evidence-board.md) — location 47 and the first case
- [Final evidence arrangement](../final-evidence-board.md) — the loop at `0x3B060`
- [Child program launcher](../children/launcher.md) — the ladder result
- [Chapter interlude](../chapter-interlude.md) — transitions to chapters 2 and 5

[← Documentation index](../README.md)

# Hardware, input and game time

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

The 48 location handlers share the main loop at `0x03FF2C`. The timer interrupt
advances game time, the VGA retrace sets the pace of page flips, and DOS time of
day selects default responses.

## Startup

Execution runs from EIP `0x36ABC` to `0x18818`. The startup sequence reads the
clock, loads the fonts and sound settings, and runs the opening before entering
the main loop.

1. `0x46633` stores four bytes of local time from `INT 21h`, `AH=2Ch`.
2. `0x405C0` loads `crazy2.fnt` into slot 1, `crazy3.fnt` into slot 2 and the
   third name into slot 3. Font slots start at `0x69E18` with a stride of 8 534
   bytes.
3. `0x40544` reads the on/off settings from `SOUND.INI` into `[0x68ED2]` for
   digital sound and music and `[0x68ED6]` for text and speech. At values ≥ 2,
   the line routine `0x128E4` skips the subtitle box.
4. `0x3C528` runs the intro and title.
5. The [manual check](manual-check.md) at `0x1A118` plays `ZOFF19.XMI` and calls
   `0x11FA0(0x2E)` for location 46 (`abfrage.pal`). Failure sets `[0x69724]=1`
   to exit the main loop. With the `WAHNSINN` switch `[0x3295C]==1` the game skips
   the check and enters location 0.
6. The object bases are `[0x69102]=0` (Frank) and `[0x69106]=0x24`. The main
   loop starts with cursor 0.

## Timer interrupts and retrace

Before audio initialization, `0x4022C` installs the timer interrupt routine
`0x401B0`, which increments `[0x69964]`. The selected FM driver registers an AIL
timer with an integer period of 8 333 microseconds. AIL sets the PIT divisor to
9 943 and chains the previous interrupt through its reserved 54 925-microsecond
accumulator. As measured under DOSBox-X, the game receives a callback after six or
seven fast interrupts, with intervals alternating between those counts. A
uniform BIOS-divisor clock would miss that variation. VGA retraces run
independently. The measurements do not establish the starting phase of either
clock relative to the displayed frames.

The caller catches its local subtitle counter up to `[0x69964]` by calling
`0x41070` once per elapsed tick. The interrupt itself leaves the channel
countdowns alone. Only sprite advancement depends on the game clock masked to an
even value. Every ordinary iteration reaches a retrace wait, and the work before
that wait can span several VGA frames. Under DOSBox-X with `core=normal` and
`cycles=fixed 20000`, composing the closing frame of F1 help takes 61.7 ms
before the wait.

## One pass through the main loop

1. Read the mouse at `[0x369A0]` (x), `[0x369A4]` (y) and `[0x369A8]` (buttons).
   Bit 0 is left and bit 1 cycles the cursor.
2. A right click sets `[0x32F8C] = ([0x32F8C]+1) % 8`.
3. A left click calls `0x3FA28([0x32F8C], 0x122BC())` unless the inventory or
   overlay lock `[0x68EE1]` is set.
4. `0x18590` updates animation, the hover cursor and the walk timers at
   `0x19760`.
5. `0x11DD0` composes the scene and `0x11D04` draws the cursor. The loop toggles
   the page at `[0x32E74]` with XOR, waits for retrace at `0x10010` (bit 3 from
   `in 3DAh`), blits `0x591D0` through `0x100B4` and sets the visual page
   through `0x10DB7`.
6. `0x465A0` and `0x465B7` return ASCII in EAX. For an extended key the loop
   negates the second result from `0x465B7`. A nonzero EAX goes to `0x17D9C`.

## Keyboard

F1 has scan code `0x3B`, so the dispatcher at `0x17D9C` receives −59.

| Key | EAX | Action |
| --- | --- | --- |
| F1 | −59 | Help overlay `0x17164(0)` with string `0x999FC` and sprite object `0x4F` |
| F4 | −62 | Inventory at `0x12E64` |
| F5 | −63 | Save and load at `0x12A14` |
| Escape | `0x1B` | End an active dialogue in the world |
| Alt+Q | −16 | `0x17F5E..0x17FA1` calls the [quit sequence](quitting.md) at `0x3ECD0` |
| `s` / `S` | `0x73` / `0x53` | `0x174DC` cycles sound at `[0x68ED2]` |
| `d` / `D` | `0x64` / `0x44` | `0x1762C` cycles text and speech at `[0x68ED6]` |
| `t` / `T` | `0x74` / `0x54` | `0x17730` cycles `[0x68EDE]` through 1–4 only when `[0x68ED6]==0` |

In location `0x2D` (45), ASCII digits `0` through `9` call the ATM routine
`0x38F38(6, digit)`. Typing `BANANE` advances `[0x32958]` through states
0–5. The final `E` sets `[0x68EDF]=1`, enabling debug keys for `0x127D0`, the
inventory cursor dump `0x0B` through `0x53`, `0x16FB8` and `0x1A530`.

### Escape during dialogue

The world branch at `0x18154..0x181AC` first tests the dialogue lock `D[68EE1]`.
If clear, it leaves the playing sample alone. Otherwise it releases the current
sample handle, tests the full sound-mode DWORD and conditionally tries the empty
filename at `D[4995C]`. At `0x181A4` it calls the ordinary dialogue teardown
`0x16DD0`. It leaves pending room timers intact and never dispatches the room
recursively. The opening dialogue and modal pages have separate Escape paths.

### Sound, speech and text speed

With `[0x68EE1]` set, S and D call `0x1294C` for the status line beginning
`laß die beiden`. Status messages use subtitle channel 2 with seed `0x48`, y
`0xAA`, wrap `0x13F` and color `0xE0`.

S compares the full DWORD at `D[68ED2]`. Only values 0, 1 and 2 change mode.

| Transition | Sound action |
| --- | --- |
| 2 → 0 | Release XMI sequence `[0x32F9C]` and its allocation `[0x32F94]`, preserving digital speech (`jetzt ist aber`) |
| 0 → 1 | `kannst du misch ören?` with `SP820.VOC` |
| 1 → 2 | Restart music through `0x17A60`, then try `SPPPP.VOC` through `0x12840` only if the digital channel is idle (`lausche den klängen...`) |

The acknowledgment name is `SPPPP.VOC` at `D[4A00C]` (`0x9A00C`). The
idle test precedes the speech gate in `0x12840`. An active voice keeps its PCM
data and position across the mode changes, even when speech becomes disabled.

D cycles from 2 (speech only, the shipped `SOUND.INI` default) to 0 (subtitles
only, `da kommt kein` with `SP8.VOC`), then 1 (subtitles and speech,
`kannst du misch ören?` with `SP820.VOC`), then 2 (`ich sehe... nichts!` with
`SP435.VOC`). The four T settings in order are `mittel`, `schnell`, `langsam`
and `mega-super-schnell`.

## Click dispatch and locks

At `0x3FA28`, any set byte among `[0x68FA0]`, `[0x68FA1]` and `[0x68FA2]`
bypasses the player check and lets the location handler run. With all three
clear, `0x183EC` and `0x18450` run before the location jump. If both succeed, an
empty line (`0x128E4`) and inventory call `0x12E64` take the place of room dispatch.
Otherwise the click reaches the handler. `0x11FA0` sets `[0x68FA2]` around its
own `0x3FA28(-1)` so entry always reaches the room.

`0x18450` returns 1 for a current walk object with a player facing ID. These are
offsets `+1`, `+2`, `+5`, `+6`, `+8`, `+9` and `+0x13` through `+0x18` from
`[0x69102]`. With `[0x68F9D]` set, `0x39E80([0x68F90])` blits the held cursor
bitmap over the scene each frame.

### When input is busy

`0x17BC8` first checks three deadlines. Any nonzero value blocks input,
even when the deadline has passed.

| Deadline | Global | Operand |
| --- | --- | --- |
| Arrival | `[0x697BE]` | `D[697BE]` |
| Room change | `[0x697C2]` | `D[697C2]` |
| Actor swap | `[0x697AE]` | `D[697AE]` |

With all three clear, a list beginning with −1 allows input. Otherwise the
helper adds the full protagonist base to each ID below `0x49` and takes the
remaining IDs as absolute. Only a drawn word of exactly 1 blocks a click. This
test precedes channel styling and actions.

The 40 lists at direct calls include room 3's relative IDs `0x20,0x1E` at
`0x1E27C`. Room 9 passes relative IDs `0x22,0x1D` and absolute IDs `0x5C,0x5B`
at `0x1FA01`. Rooms 0, 1, 2, 4–8 and 10 use the sentinel list with the shared
movement checks. This count covers direct calls only.

## Protagonist and voice selection

The opening form writes the bases at `0x1AA1E` and `0x1AA52`. The 0/1 selector
at `[0x36B7C]` indexes the AIL handle table at `0x36B38`.

| Value | Frank | Jenny |
| --- | --- | --- |
| `[0x69102]` | 0 | `0x24` |
| Walk sample | `FRANK.VOC` at `0x4A200` | Name at `0x4A20C` |
| Dialogue sample (`0x19BD4`) | `fr%d_%d.voc` | `je%d_%d.voc` |

For [default responses](default-responses.md), talk (`0x193A8`) and failed use
(`0x19400`) call `0x46633(dst)`. It stores the hour, minute, second and
centisecond from `INT 21h AH=2Ch`. Each handler zero-extends byte 3 and divides
by ten to select one of ten text and voice pointer pairs.

## Minigames

`0x1AF4C` takes an index from 0 to 8 in EAX, changes to `subN`, starts the
program through Watcom `0x45901` and waits through `0x45AEC`. The status byte
`[0x69118+index]` starts at 1 and becomes 2 on wait status 0. The
[location graph](../games/crazy/locations/graph.md) lists callers and arguments.

## Signed deadlines

The program compares the absolute deadline and clock directly as signed 32-bit
values, including across the sign boundary. `JGE` skips the action for a
deadline at or above the clock, so expiry requires strict `<`. `JG` skips only
above the clock and admits equality. The intro uses `JL` to select strict expiry
directly.

| Caller | Jump addresses | Required comparison |
| --- | --- | --- |
| Room 0 — automatic talk, ending, deposit, idle rearm | `0x1CD71`, `0x1CE26`, `0x1CE5D`, `0x1CFEA` | `<` signed |
| Room 1 — scheduled entry, scene deadline | `0x1D03E`, `0x1DA2D` | `<` signed |
| Room 1 — warden idle | `0x1DA79` | `<=` signed |
| Room 2 — door, blink | `0x1E0B3`, `0x1E0E7` | `<=` signed |
| Room 2 — grab flash, wake | `0x1E168`, `0x1E1AD` | `<` signed |
| Room 3 — entry door, departure, delayed door, inspection, first greeting, later greeting, idle rearm | `0x1E88C`, `0x1E9BF`, `0x1EAD4`, `0x1EB23`, `0x1EB89`, `0x1EC4C`, `0x1ECC0` | `<` signed |
| Room 3 — blink | `0x1E8F1` | `<=` signed |
| Shared rooms 4–8 — transition, show call, departure, greeting | `0x1F4FE`, `0x1F53A`, `0x1F57E`, `0x1F5B2` | `<` signed |
| Walk transition, arrival, pose swap, player idle, bank clerk | `0x197A1`, `0x19864`, `0x19907`, `0x1998A`, `0x19A9F` | `<=` signed |
| Dialogue mouth and line | `0x19C8C`, `0x19D79` | `<` signed |
| Intro ordinary wait, special wait, auxiliary deadline | `0x3DE7A`, `0x3DEAD`, `0x3DEC2` | `<` signed |

Zero tests are separate from equality. The bank clerk and the dialogue checks
accept zero as an absolute deadline. An expired deadline can remain set, as in
room 22 where the state check can block the action at `D[697DE]`. The jumps
establish the behavior at the signed boundary, which low tick values alone
cannot demonstrate.

## See also

- [Departures](../departures.md#starting) — the clocks start from the local time, in phases of their own
- [Timer initialization](timers.md) — the AIL driver and chained interrupt
- [Fades](fades.md) — blocking palette changes and main-loop order
- [Manual check](manual-check.md) — the startup test at `0x1A118`
- [Default responses](default-responses.md) — the four tables and the DOS clock

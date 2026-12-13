[← Documentation index](../README.md)

# Quit dialogue and credits

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

The quit sequence at `0x3ECD0..0x3F770` has 41 cases. The menu and Alt+Q
start at case 13, just before the credits. A timer in location 0 starts
at case 1, adding a spoken exchange. The table at `0x3EC2C` holds 41
DWORD code offsets. The executable supplies the CP437 text, voice names,
palettes and music names.

## Entry

At `0x3ECE3..0x3ECED` two local DWORD clocks take the value of `[0x69964]`.
The routine clears `esi` and tracks object 0 throughout. It polls the mouse
at `0x3ECF3`, enters room 48 at `0x3ECFD`, loads `LOC04.PAL` at `0x3ED11`
and calls the explicit fade-in at `0x3ED16`. The room load completes its
own work before the palette change and fade.

At `0x3ED1B..0x3EDAD` the routine performs four operations in order.

1. It grants cursor 84 only if its item byte is zero, preserving any
   nonzero value, then selects it. The first-item threshold is 10.
2. It calls the music helper with the literal `xxx`. This stops the
   previous music and finds no replacement.
3. It writes 1 to the full speech DWORD `[0x68ED6]`.
4. It hides objects 0 through 94, shows and then hides 95 and 96 with the
   usual conditional frame resets, then shows 97 followed by 96.

At `0x3EDAD` the program composes a page without displaying it. The first
case runs only after that composition. Each pass through the loop head
dispatches a case and evaluates its wait.

## Cases

The dialogue cases set a deadline and a subtitle countdown seed. They
agree through case 11. In case 12 the line can outlast the wait. Channel
setters leave the chosen font and the text bytes beyond the NUL intact.

| Case | Action |
| --- | --- |
| 1 | Wait for the counter to pass `ticks+10`. |
| 2–7 | Alternate colors `D7` and `A7` for the spoken lines. The delay and seed are both 100 ticks. |
| 8 | Color `D7`, delay and seed 40 ticks. |
| 9–10 | Colors `A7` and `D7`, delay and seed 70 ticks. |
| 11 | Color `A7`, delay and seed 50 ticks. |
| 12 | Color `D7`, **30 ticks to the deadline and a seed of 70** at `0x3EFC2..0x3EFCF`. |
| 13 | Play `ZOFF30.XMI` and wait past `ticks+30`. |
| 14 | Put `sprecher:` on channel 0 at (160, 100), wrap 299, color `E0`, seed 33333 (`0x8235`). Start the first channel 2 credit and speech. |
| 15–38 | Put each credit on channel 2 at (160, 130), wrap 319, seed 250. Start speech with `0x127D0`. |
| 39 | Use the same layout and call `0x12840` at `0x3F4E4`, preserving the shared voice status and deadlines. |
| 40 | Play an empty line, start `ZOFF13.XMI` and put the copyright line on channel 2 at (160, 120), seed 200. Play `BOIN17A.VOC` and wait past `ticks+150`. |
| 41 | Put the publisher line at (160, 120), seed 5000. Play the same sample and wait past `ticks+5000`. |

## Waiting for a line or frame

The case counter is a wrapping DWORD. The loop bound `< 42` is signed,
while the unsigned dispatch bound rejects cases below 1. The wait loop
at `0x3F5E4..0x3F664` interprets `esi` as follows.

| `esi` | Test |
| --- | --- |
| 74 | Wait while the signed DWORD deadline is at least the current tick. Once it passes, restore 99 and advance the case. |
| 99, signed case 14–39 | Wait while digital sample status is 2. On completion set the deadline to `ticks+20` and `esi` to 74. Continue to input and frame work in this iteration. |
| 99, other cases | Advance only for signed `deadline < ticks`, including when the deadline is zero. |
| Other | Compare object 0's signed 16-bit frame index with the signed threshold. |

Cases 15–39 leave `esi` alone. The ordinary path restores 99 before them.
A direct entry at case 15 instead retains zero and can advance through
the credits to case 40 without a voice wait.

## Keyboard and frame order

Before each frame, `0x3F664..0x3F6B0` drains DOS keyboard input. Zero means
no key. An extended key consumes a second byte and negates it. The program
ignores ordinary keys and negative scan codes alike, except for Escape,
which exits before the next global frame and display.

An ordinary iteration calls `0x18590` for global frame service. The room
frame call is at `0x186C1`, followed only by the epilogue at
`0x186C6..0x186CB`. The instruction at `0x185B3` is inside the routine.
At `0x3F6B7..0x3F6C8` the program catches up its own local channel clock
with signed `<`. It composes through `0x3C1CC`, toggles the page, waits
for retrace, displays the page and returns to the wait test.

## Foreground sprites

Both ordinary composition (`0x11F4D`) and intro composition (`0x3C2C0`)
call the clipped sprite blitter at **`0x4015C`**. Starting at `0x4015B`
would decode padding as part of the first instruction. At `0x40185` the
blitter reads a source byte. The zero test at `0x40186..0x40188` skips
the write at `0x4018A` for transparent pixels in both callers. Source
columns are the full image height apart and destination columns are 200
bytes apart.

Both compositors start with the room background, then visit objects from
109 down to 0. They skip a negative signed type or a drawn word other
than 1. The type and frame slots supply the image and its coordinates.
Intro composition omits the ordinary zero-image test and lazy loading.
The foreground images here already have positive IDs and are loaded.

Room 48's palette table selects BMS background 49. Quit entry then loads
`LOC04.PAL`. The executable tables and resource headers give these images.

| Object | Type | Frame | BMS ID | Position |
| --- | --- | --- | --- | --- |
| 97 | 886 | 0 | 2747 | (0, 1) |
| 96 | 885 | 0–5 | 2741–2746, all 156×135 pixels | (8, 45) |

At `0x18597..0x185B6` the frame service compares the two DWORD clocks
with their low bits cleared. When the results differ, it stores the
current counter and advances every drawn object once. It never makes up
missed steps. Entry shows 96 and composes once before the first global
frame call at `0x3F6B0`. The time spent loading, composing and starting
music affects the first step, so the interval is variable.

## Return and shutdown

Escape and normal completion both hide **only 95 and 96**. Object 97
stays visible. The routine sets channels 0, 1 and 2 to the empty string
through `0x40E7C`, rearming each channel's seed while leaving the bytes
after the first NUL intact. Channel 3 is untouched. Audio, cursor and room
stay as they are. At `0x3F75F` the program sets the quit DWORD to 1 and
returns to its caller.

- **Menu command 101** sets the menu exit flag and calls case 13 at
  `0x187C7..0x187DF`. The menu finishes mouse release and page display
  before checking the exit condition.
- **Alt+Q** (DOS key −16) selects `0x17F5E..0x17FA1`, ends any active
  dialogue, grants and selects cursor 84 and calls case 13 at `0x17F99`.
- **Location 0** tests the nonzero timer `[0x69786]` at
  `0x1CE12..0x1CE3B`, clears it on expiry and calls case 1 at `0x1CE44`.
  Execution resumes at `0x1CE49`. The deposit timer, PIN reveal and idle
  checks through `0x1D015` use the current clock and the current location,
  which is 48.

The world loop checks the quit flag only at `0x3FFFE`. It finishes the
current frame call, channel catch-up at `0x40094`, composition, display
and the entire keyboard drain at `0x400F6..0x40122`. At the next loop
head `0x40124` runs the final fade-out. Video teardown at `0x10E08` and
audio teardown at `0x41618` follow.

## See also

- [Save menu](save-menu.md) — the menu command and mouse release
- [Location 0](../games/crazy/locations/loc-00.md) — the timer that starts case 1
- [Text and speech](text-and-speech.md) — voice status and subtitle channels

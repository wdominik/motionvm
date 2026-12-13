[← Documentation index](../README.md)

# F1 help and informational pages

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

F1 opens page 0 at `0x17FA2` only when the dialogue lock is zero. It is
one of seven pages selected by the switch at `0x17148`. The modal routine
runs from `0x17164` through `0x174B3` (`0x174B4` exclusive). While a page is
open the hardware clocks and audio continue, but the loop never calls
`0x18590`. Room timers and animation stay frozen.

## Entry and display

The street handler at `0x1D210` writes the companion's object ID to the
DWORD `D[68F8C]`. On entry the page routine saves that object's raw drawn
value, hides the companion and current actor, shows object `0x4F` and
selects cursor 2. In speech mode it releases the music sequence and the
memory behind it. The separate digital sample keeps playing.

The executable holds the text in CP437. For F1, `0x172AA..0x172C5` puts
the string at `D[499FC]` on channel 0. Each iteration refreshes channel 0
with centered text, color `E0`, glyph parameters `80/80` and a countdown
seed of 72. The local subtitle clock starts at zero. Its signed catch-up
loop can exhaust the countdown before the first page reaches the display.

Page 3 has a deadline of `ticks+240` and page 5 of `ticks+140`. All other
pages, including F1, wait for input. Room 13 opens pages 3 and 4 in two
separate blocking calls, each with its own local state.

## The closing frame

1. At `0x17380` the routine samples the mouse. The right button closes
   the page at `0x173A0` if the caller's previous-button DWORD
   `D[69730]` is zero. This tests the current button against a saved mask
   that the modal loop never updates.
2. Even a closing poll reaches composition at `0x173B7`, the retrace wait
   at `0x173E9` and display through `0x17409`.
3. At `0x17409..0x17435` the routine drains buffered keys. Escape (`0x1B`)
   clears the loop flag. Other keys are consumed without acting on the room.
4. Only after the drain does the routine test for timeout. The signed
   counter must exceed the deadline. Equality keeps the page open.

Closure takes effect at the next loop head. The program hides `0x4F`,
shows the companion if its saved drawn value is nonzero, restores the
current actor and clears channel 0 with the empty string. In speech mode
it restarts location music at `0x174A8..0x174AD`. The caller resumes at
its return point with its own subtitle clock. On return to the world
poll at `0x40010`, the right-button edge test at `0x40026` uses the next
actual mouse read.

## Starting speech

Dialogue and standalone speech share `0x127D0`. It always stops the old
digital sample. With speech disabled it leaves the voice status and
deadlines alone. A successful load sets the shared voice flag. A failed
load clears the flag and writes `ticks+25` to the line deadline and
**literal 25** to the mouth deadline. Only the line deadline is relative.
The sample routine at `0x12840` leaves these shared fields alone.

## See also

- [Text and speech](text-and-speech.md) — subtitle countdowns and sample playback
- [Location 13](../games/crazy/locations/loc-13.md) — the calls for pages 3 and 4
- [Location 17](../games/crazy/locations/loc-17.md) — page 2 before the minigame

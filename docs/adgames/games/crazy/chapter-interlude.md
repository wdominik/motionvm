[← Documentation index](../../README.md)

# The moving circus

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

The circus moves between chapters in a 35-case animation at
`0x3E2C0..0x3EC2A`. Most cases wait for a particular frame of a moving
object. The player can skip the movement with Escape. Both paths show
the [chapter card](chapter-card.md) before the destination room loads.

The 35 jump targets at `0x3E224` and the four chapter-title branches at
`0x3E2B0` are tables immediately before the routine.

## Entry and the two chapter values

The routine saves the chapter DWORD from `eax` and the destination from
`edx`. The case, tracked object and threshold start at zero. The local
channel clock and deadline both take the current game counter. At
`0x3E2E7` only the low chapter byte goes to `D[68EE0]`. The chapter card
reads that byte, while the title in case 32 uses the full saved DWORD.

At `0x3E2EC..0x3E30E` the program enables inventory cursor `0x54` if it
meets the first-item threshold, initially 10. It rebuilds the list from
the enable bytes if necessary and selects the cursor. It starts
`ZOFF11.XMI`, samples the mouse and loads location 48. The mouse read at
`0x40342` takes the coordinates and button state without dispatching a
click or changing the previous-button mask.

After the blocking load at `0x3E323` the routine loads `umzug.pal` and
runs an additional full fade-in. Only then does `0x3E341..0x3E35B` hide
objects 0 through 27 and show 28. It stops the current sample and requests
`BREAKS2.VOC`. The sound-mode DWORD gates playback, so even with sound
disabled the old sample stops. Case 0 begins with the rest of the quest
state intact.

## Animation

The tracked object stays the same until another takes its place. The frame
and threshold are signed 16-bit values. Threshold `0x63` instead selects a
signed DWORD deadline. The counter must pass the deadline, and zero is a
valid deadline here. The room timer helper excludes zero.

| Case | Sprite/sample action | Frame required or deadline set |
|---:|---|---|
| 0 | Track and show 4 | Object 4, frame ≥ 13 |
| 1 | Show 5 | Object 4, frame ≥ 14 |
| 2 | Hide 5 | Object 4, frame ≥ 25 |
| 3 | Show 6 | Object 4, frame ≥ 26 |
| 4 | Hide 6 | Object 4, frame ≥ 29 |
| 5 | Hide tracked 4, track and show 7 | Object 7, frame ≥ 1 |
| 6 | Show 8 | Object 7, frame ≥ 2 |
| 7 | Hide 8 | Object 7, frame ≥ 8 |
| 8 | Show 9, replace sample with `BREAKS2.VOC` | Object 7, frame ≥ 16 |
| 9 | Hide 9 | Object 7, frame ≥ 27 |
| 10 | Show 10 | Object 7, frame ≥ 28 |
| 11 | Show 11 | Object 7, frame ≥ 29 |
| 12 | Hide 10, 11, and tracked 7, track and show 12, `BREAKS2.VOC` | Object 12, frame ≥ 4 |
| 13 | Show 13 | Object 12, frame ≥ 11 |
| 14 | Hide 13 | Object 12, frame ≥ 14 |
| 15 | Hide tracked 12, track and show 14 | Current ticks + 5 |
| 16 | Hide tracked 14, track and show 12, then write frame 12 = 15 | Object 12, frame ≥ 17 |
| 17 | Show 15 | Object 12, frame ≥ 19 |
| 18 | Hide 15 | Object 12, frame ≥ 24 |
| 19 | Hide tracked 12, track and show 16 | Object 16, frame ≥ 28 |
| 20 | Hide tracked 16, track and show 17, show 18 | Object 17, frame ≥ 1 |
| 21 | Hide 18 | Object 17, frame ≥ 29 |
| 22 | Hide tracked 17, track and show 19, `BREAKS2.VOC` | Object 19, frame ≥ 12 |
| 23 | Track and show 20, keep 19 drawn | Object 20, frame ≥ 3 |
| 24 | Show 21 | Object 20, frame ≥ 4 |
| 25 | Hide 21 | Object 20, frame ≥ 17 |
| 26 | Hide 19 | Object 20, frame ≥ 22 |
| 27 | Hide tracked 20, track and show 22, show 23 | Object 22, frame ≥ 1 |
| 28 | Hide 23 | Object 22, frame ≥ 28 |
| 29 | Show 26 | Object 22, frame ≥ 29 |
| 30 | Show 25, hide tracked 22, track and show 24 | Object 24, frame ≥ 18 |
| 31 | Hide 25 | Object 24, frame ≥ 23 |
| 32 | Hide 26, show 27, `BOIN17A.VOC`, show chapter title | Object 24, frame ≥ 27 |
| 33 | Hide tracked 24, track and show 27 again | Current ticks + 30 |
| 34 | Hide 27, 1, 0, 3, 2 and 28 in order. Run the card and load the saved destination | Return |

Two cases also test for sounds on **every poll** before comparing the
frame with the threshold. In case 21, tracked frame 7 forces a request for
`CRASH4.VOC`. In case 29, frame 3 of object 26 requests `ABSTURZ.VOC`.
A frame that lasts several polls can trigger the same request repeatedly.

Case 32 shows object 1, 3, 0 or 2 for saved chapter DWORD 2, 3, 4 or 5,
respectively. Case 33 shows object 27 again. Because the object is already
visible, `0x13320` leaves its current frame intact.

## Polling and the chapter card

The loop checks the frame or deadline first. It can pass through several
satisfied cases before draining the keyboard. It discards keys up to
Escape, which hides objects 0 through 99 and enters the same chapter card
as case 34. Keys queued after Escape remain available to a later caller.

While movement continues, `0x3EB6C` calls the global frame service
`0x18590`, catches up the subtitle clocks with a signed comparison and
composes through `0x3C1CC`. The program waits for retrace, displays the
page and checks the condition again. None of the 35 cases sets threshold
`0x6F`, so they cannot reach the alternate interactive compositor.

The card displays its cleared scene first, loads `LOC17.PAL` and fades
in. At `0x3BC9E` it enters its own phase loop with separate clocks.
The card never drains the keyboard and cannot be skipped. Its last
iteration reaches the display before title cleanup and the destination
load. Chapter 4 keeps one sprite visible.

## Return to the game

After the destination load, `0x3E9EB` or `0x3EB32` removes cursor `0x54`
and selects cursor 0. The item-2 grant requires `D[69710] <= 2`, so the
initial threshold of 10 prevents it. The outer caller resumes with its
own channel clock.

The calls in room 13 at `0x2463B`, room 19 at `0x29586` and room 26 at
`0x2FF47` all return immediately after the interlude. A fourth call at
`0x293AC` follows a raw result of zero from the ladder launcher
`0x1AF4C(0)`.

## See also

- [Chapter card](chapter-card.md) — the phase table, clocks and chapter 4 sprite
- [The clowns' middle room](locations/loc-26.md) — the transition to chapter 3
- [Minigame launcher](children/launcher.md) — the ladder result and return path

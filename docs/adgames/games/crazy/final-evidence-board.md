[← Documentation index](../../README.md)

# The final evidence board

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

The final visit to room 47 uses a separate loop from [ordinary clue
matching](evidence-board.md). The player moves cards from a sidebar
to slots on the board. The program tests both the number of cards
left available and the sum of the weights on the board.

| Part | Address |
|---|---|
| Twelve 44-byte card records | `0x86774` |
| Hover text pointers | `0x114C4` |
| Modal loop | `0x3B060..0x3B562` |
| Click jump table, 19 targets | `0x3B564` |
| Click dispatch | `0x3B5B0..0x3B720` |
| Selection, placement and removal | `0x3B7D4..0x3B963` |
| Evaluation | `0x3B964..0x3BAFF` |

## Entry and input

The caller saves its channel clock before entering room 47 with
`D[68FA1]=1`. Room entry zeros the score, hides the ordinary board
objects and prepares four speaking heads. After both palette ramps
return, the caller clears the flag, puts the twelve cards at their
sidebar coordinates, enables their destination slots and sets each
availability dword to 1.

The loop scans the card rectangles, including their edges, adjusts the
Use cursor, updates the hover caption and services the feedback heads.
It accepts a left-button press only if the **entire** previous button
mask is zero. Right-click has no selection action.

Global frame service comes next, followed by signed channel catch-up.
The loop draws the scene, channels, optional item and cursor in that
order, waits for retrace, displays the frame and drains the keyboard.
Escape closes the board at the next loop head. The same drain discards
any keys after Escape.

## Moving a card

Selecting a card returns any held card to the sidebar without changing
the score. Placement requires the card's cursor and destination slot.
It shows the card at the target coordinates in the table, selects
cursor 2 and adds the card's signed dword weight. Cursor 6 removes a
placed card, returns it to its sidebar coordinates and subtracts its
weight.

The two shared destinations, slots 8 and 14, have separate branches
for checking which placements exclude one another. Other slots skip
these checks. There is no inventory ownership or busy test.

## Score and feedback

Success requires **exactly seven availability fields equal to 1 and
a score of 5**. Cards 0, 5, 7, 8 and 10 each weigh 1.

Failure sets a deadline of `ticks+100` and shows the speaking head for
the actor. At `deadline-50` the idle head takes its place. The feedback
clears at equality with the deadline. The ordinary board's frame
timers retain their strict comparisons. A sprite of type 0 remains
a sentinel, so asking to show it need not display anything.

The subtitle helper tests the full signed speech-mode dword. It centers
the text at `(35,25,285)` and keeps the previous seed. Only the branch
for a nonzero incorrect score sets the seed to 100 and writes formatted
text unconditionally, even in speech-only mode. Both the text and voice
filenames come from the game data.

## Leaving the board

Success sets the saved byte `D[68FAB]`. The caller enters room 46 with
`D[68FA0]=1`, clears that flag after loading, runs the [ending
animation](ending.md) and enters room 13 before restoring the suspended
caller. Cancellation goes through the room 19 loader. A success flag
from an earlier visit survives.

## See also

- [Ordinary evidence board](evidence-board.md) — clue matching in room 47
- [Detectives' office](locations/loc-19.md) — calls to the final board
- [Ending animations](ending.md) — the sequence in room 46

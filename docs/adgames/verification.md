[← Documentation index](README.md)

# Verification

*What motionvm has been held against for Crazy Circus, the game it plays on adgames. Deliberate divergences are a different record and live in [departures](departures.md).*

There are three kinds of check here, as there are for every family in this
project, and the distinctions matter enough to be written down rather than
implied.

A check against the original's **own output** — a screen capture, a
register stream, a file it wrote, a value it returned — says the engine
*behaves* as the original did. A check against the original's **files**
says only that the readers agree with the data. A check against
**motionvm's own earlier output** says neither, and says the thing the
other two cannot: that nothing has moved since.

Every recording of the original named here was made under DOSBox-X with
the normal core at a fixed 20 000 cycles, the Sound Blaster configuration
of `SOUND.INI`, and input delivered on the game's own timer ticks. A
picture is compared whole — all 320×200 pixels, no mask, no tolerance —
and counts as a match only when every pixel agrees.

## Held against the original's own output

### The story, stretch by stretch

The story is held along a chain of the original's own saves, from the
opening through all five chapters to the credits and the return to DOS.
The original plays a stretch on recorded input and writes its save through
its own F5 menu; motionvm starts the same stretch from the save the
original wrote at the end of the stretch before, plays the same input, and
writes its own. The first stretch starts from the opening itself. The
saves are compared byte for byte, all 189 699 bytes of the slot and all
110 bytes of `SAVED.FIL`, and the pictures at the checkpoints of each
stretch pixel for pixel.

| Chapter | Pictures matching | Saves |
|---|---|---|
| 1 | 128 of 171 | Three of eight identical; three differ by one byte each — a room object's drawn word, and twice the countdown of the first subtitle channel. The opening's two differ by 8 and 7 bytes, seven of them the account's PIN, which the game draws from the clock, because that recording's clock was not held to motionvm's |
| 2 | 106 of 145 | All four identical |
| 3 | 54 of 84 | Three of four identical; the fourth differs by one countdown byte |
| 4 | 57 of 83 | Two of four identical; two differ by two bytes each — a dialogue color with the current voice number, and two poses of the bank's scenery |
| 5 | 53 of 72 | All five identical |

Every label file in the chain matches. The countdown byte traces back to a
spoken line whose end the original notices one tick later than motionvm
([open questions](open-questions.md#timing)).

Of the pictures that do not match, most are a matter of a few ticks: the same
whole picture is one motionvm drew one to five ticks earlier. The original
under the emulator draws late after a transition or a load, and the emulator's
cycle count moves it — in one set of recordings, 92 of the 116 mismatches are
motionvm's picture of one to three ticks before. The late pictures still count
as mismatches, and no delay is fitted to close them. Over chapters 3 to 5
there are 56 of them, and 19 pictures that have no match nearby, two of them
explained as an animation running on a phase of its own; the rest are in [open
questions](open-questions.md#pictures-and-saves).

The chain plays Frank; Jenny's story is not recorded. In the Mastermind and
the memory, where the original draws its secret from its clock, the
recorded clicks are those that win against the secret the original drew on
that run, which motionvm then draws too.

### The child programs

Each child program is held against the original program run on its own,
with the argument the game passes it:

| Program | Runs | Pictures matching | Returns |
|---|---|---|---|
| `MMIND.EXE` | win, loss, Escape, time out | 19 of 19 | All four |
| `MPLAY.EXE` | five token programs — the minigame once per player — each won and abandoned | 87 of 102 | All ten |
| `MEMORY.EXE` | five | 35 of 69 | All five |
| `PUZZLE.EXE` | won, abandoned | 25 of 51 | Both, with the board each leaves behind |
| `VLADDER.EXE` | won, given up | 11 of 35 | Both |

Every picture of `MPLAY.EXE`'s construction matches; its fifteen
mismatches are pictures of the machine running. Every one of the puzzle's
26 is the step of the slide before the one the original shows.

In the story's own recordings, the values the children hand back are read
where the game takes them: the popcorn machine's 11, the third show's
memory 1, the generator's 11, the ladder's 0 five times and the lockers'
Mastermind 1 three times — each the value motionvm's child hands back at
the same place.

### The music

The intro's four songs — `ZOFF02`, `ZOFF14`, `ZOFF13` and `ZOFF01`, cut
where the intro cuts them — are held against a register capture of the
original: **6 022 writes**, from the first key-off on, each register and
each value in the capture's order. The test suite keeps a digest of that
stream, *anchored: a capture of the original driver, write for write*. The
times of the writes are not compared, and no other song has a capture.

### Timing

The opening's four checkpoints, with the clerk's moves, match the
original's pictures exactly, and so do the six of the ATM. The timer the
original programs — the music driver's 120 Hz on the PIT, and the clock it
keeps through a child program, which hands the PIT back at divisor 9 943 —
is read off the running original and agrees with what motionvm runs.

## Held against itself

The tick schedule motionvm runs — the PC's timer, the VGA's retrace and
the sound driver's interrupt, interleaved as the hardware interleaves them
— is held against reference runs of twenty-five stretches of the story,
the whole of its five chapters: replayed on the same input, the engine
agrees with them on every tick, in all 555 pictures and all 218 saves they
write. The reference runs are the ones the comparisons above were made
with, so a change to the engine is held to those comparisons.

## Held against the original's files

Every room's handler, every child program and the game's own pages are
held, test by test, to what the program's code does at the addresses their
modules cite, on the shipped files.

The readers read every shipped container and every table out of
`CRAZY.EXE` and the child programs. The save reader takes every slot the
player has saved — `MOTIONVM_SAVES/crazy/` — and gives it back byte for
byte through every record it reads; slots the original wrote are among
those it has been run on.

## What has not been compared

- The sound beyond the intro's register stream: no song's timing, no
  waveform, and of the spoken lines only when five of them start and end.
- The intro's pictures.
- Jenny's story, and the paths the recorded input does not take: refusals,
  wrong answers, other orders.
- A save written by motionvm, loaded into the original.
- A whole game played through without a restart from the original's save.
- The window on Windows, and the window's pointer and sound device on any
  system: what is compared is the game, driven without a window.

## See also

- [Departures](departures.md) — what motionvm does differently on purpose
- [Open questions](open-questions.md) — what is not yet known about the original
- [motionvm-adgames-tools](tools.md) — the replay that drives the game without a window

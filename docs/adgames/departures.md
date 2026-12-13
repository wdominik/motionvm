[← Documentation index](README.md)

# Departures from the Original

*adgames, and Crazy Circus, the game motionvm plays on it — the one ledger of where motionvm knowingly does something else, and why. What is not yet known about the original is a different record and lives in [open questions](open-questions.md).*

The rest of this documentation describes the original programs. This page
is the single ledger of the places where **motionvm knowingly does
something else**, and why — the counterpart to
[open questions](open-questions.md), which records what is not yet known
about the original.

Everything here is a deliberate choice. Faithfulness is the default and
the subsystem pages are written as if it were absolute; each entry below is
a signed exception to that, with the evidence it rests on and what a player
can tell from it.

## Starting

**The clocks start from the local time, in phases of their own.** The original
starts on whatever DOS and the PC's timer hold when it is run. motionvm takes
the local time the window reads at launch: the DOS clock starts at it, and the
BIOS tick count at the whole seconds since midnight times 1 193 182 / 65 536.
The library's timer, the PIT and the VGA's retrace start in phases chosen
apart from that ([hardware time](engine/hardware-time.md),
[timers](engine/timers.md)). What the game draws from the clock — the
account's PIN, the secrets of the Mastermind and the memory game — depends on
the time a run starts, as it does in the original, but the same minute does
not give the same values in both.

**There is no starting in a room.** The window's `--loc` is refused: the
program decides where it begins while it boots, the intro or the room its
menu selects, and a room asked for afterwards would be one it never
entered, with none of what entering it sets up. `--wahnsinn` is the
program's own switch and passes the question from the manual as the
original does ([the manual check](engine/manual-check.md)).

## Timing

**The program's own work takes no time.** motionvm runs the hardware the
program waits on — the PIT's interrupts, the library's timer callbacks, the
VGA's retrace — on their own schedule, and runs the program's code between
two of those events. What the original's processor spends on that code is
not modeled: loading a room or a picture, drawing, decoding a sound,
launching a child program — 4.344 ms from the launch at `0x1AF4C` to the
child's first loop under the emulator — and the few microseconds from an
interrupt to its handler. Under the emulator the original therefore draws
one or more ticks later than motionvm after a load or a transition
([verification](verification.md#the-story-stretch-by-stretch)); no delay is
fitted to imitate that.

**A child program's end costs no time.** When a child returns, the timer
divisors the child and then the game program set — 65 535, then 9 943, at
`0x1B1F0..0x1B217` — follow each other at once; the time DOS spends ending
the child and returning to the game passes between two events
([launching](games/crazy/children/launcher.md)).

## Sound

**The sound is mixed in software, at 22 050 Hz.** The original's Sound Blaster
plays the digital channel at each file's own rate on its DAC, and the OPL
beside it, and the card mixes the two. motionvm mixes them into one signal at
22 050 Hz: the digital channel stepped from its file's rate to the nearest
sample, the OPL's frames averaged into each sample, the sum clamped. The
music's sequence advances by the samples mixed, 120 steps a second, rather
than by the driver's own timer callbacks. The signal is mono and is carried on
both channels; the window converts it to the device's rate. The rate is fixed
because the game asks whether a sound is still playing, and the answer is
counted in the samples mixed.

**`SOUND.INI`'s driver sections are not read.** The music plays through the
Sound Blaster FM driver and its timbre bank and the sounds through the
digital driver, the configuration the shipped `SOUND.INI` names, whatever
`[Midi]` and `[Digi]` say. The switches in `[Noise]` are read as the
program reads them ([audio](formats/audio.md)).

## Files

**Saves are kept apart from the game.** The original writes its slots
`CRAZY0.SAV` … `CRAZY9.SAV` and `SAVED.FIL` to `C:\CRAZY-CD\`, the folder
it runs from. motionvm writes the same files, in the same layout, to
`saves/crazy/` under the platform's data directory, and never into the
game's folder ([saves](formats/saves.md)).

**The puzzle's board is saved beside the slots.** The sliding puzzle reads
its board from `SUB2/OLD.PUZ` and, abandoned, writes the board back there
([the puzzle's first board](games/crazy/children/puzzle-storage.md)).
motionvm writes it to `saves/crazy/OLD.PUZ` and reads it from there first;
only when that file is missing does it read the shipped `SUB2/OLD.PUZ`. A
board saved there that is short or empty is still the one taken, as the
puzzle takes what it reads. A read that fails for another reason is
reported, and the puzzle starts on a board of its own choosing, as it does
when its file cannot be opened.

**A failed write is reported.** The save menu's callers at
`0x13998..0x13B47` close the slot without testing either write's result;
motionvm reports a slot or a label it could not write
([the save menu](engine/save-menu.md)). And where `SAVED.FIL` holds a
label without its closing NUL, motionvm reads on into the next row as the
text routine at `0x40A10..0x40A90` does, but stops at the end of the
110 bytes, where the original would read on into the memory after them.

## The child programs

**A child that cannot start reports an error.** Without a mouse driver or
with a file missing, `MMIND.EXE` prints a DOS message and returns 10, 11
or 12, at `0x115E0`, `0x1160C` and `0x1164A`. In motionvm a child's
missing file stops the game with the file's name, and there is no mouse
to miss ([launching](games/crazy/children/launcher.md)).

**An exchange outside the board stops the game.** A second click during a
shift can move the ladder's selection off the board at `0x11C03..0x11C30`,
and the exchange at `0x114AB..0x114DD` then writes into the memory beside
it, unchecked. motionvm keeps the selection write, and where the exchange
would leave the board, it stops the game with an error naming the cause;
the memory game does the same for a sprite or transfer record outside
its tables ([the ladder](games/crazy/children/ladder.md),
[the memory game](games/crazy/children/memory.md)).

## See also

- [Open questions](open-questions.md) — what is not yet known about the original
- [Verification](verification.md) — what motionvm is held against
- [The game](games/crazy/README.md) — the program and its files

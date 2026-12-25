[← Documentation index](README.md)

# Open Questions

*PARSEC, and the games motionvm plays on it — Dunkle Schatten, Captain Zins, Bi-Fi 2 and Das Telekommando kehrt zurück among them — the one ledger of what is not yet known about the original. Deliberate divergences are a different record and live in [departures](departures.md).*

What is documented as unknown, unverified or not yet read about the
original programs, in one place. A topic page that has something open
says so and points here.

## Timing

**Two ticks between a location's exit fade and its stop.** Leaving a
location fades its song over 1 500 ms (`0x0ED39`), plays the transition,
and stops the song once the transition is over (`0x0ED55`), because the
effect is synchronous ([music](engine/music.md)). Out of the Zimmer, on
the engine's 120 Hz ticks, the fade comes 2 972 ticks after the room's
song starts and the stop 117 ticks after the fade. A capture of the
original under DOSBox-X has 119 ticks between the fade and the stop, the
stop where the engine has it and the fade two ticks sooner, counted from
the song's start. Where the two ticks come from is not found. The fade
does not reach its end before the stop, so the driver's end of a fade-out
does not bear on it. A capture with the Sound Blaster has the Zimmer's
effects 21 to 27 ms sooner in the original than here, and the Küche's song
and effects 28 to 35 ms later ([verification](verification.md)).

## The forest and the maze

**The maze's renaming is read, not observed.** How a maze row's object
map binds the forest picture's objects, hotspots, walk-graph nodes and
chainless `AN` entries is read from the loader (`0x7BFB`–`0x830C`) and the
reset of the entry defaults and of states 7, 8 and 9 that follows it
(`0x7F5B`) ([objects](engine/objects.md)). The pictures it produces agree
with the original's: row 30 pixel for pixel in all 38 frames of a capture
([verification](verification.md)). What the original's memory holds after
the binding — every record's id, position and defaults — has not been held
against a dump of it.

## Captain Zins

**The title program's open readings.** Captain Zins's `XP00` is built
from its listing ([boot](engine/boot.md)); two things in it are not
settled:

- Whether a click during its animation, which polls nothing
  (`0323h:01FFh`), is still latched when the intro's first check polls:
  the buttons are latched in `[268h]` and cleared by the poll (`0x9799`),
  and whether `0970h:0AAAh`/`08DDh` (`0x36CB`, `0x36D0`) clear them first
  is not read. The runtime keeps a press latched until a poll takes it,
  and the title programs' hide and thaw, which stop and restart the
  mouse's sampling in `XP01`, are not mapped onto the runtime in either
  title program: there it samples throughout.
- What becomes of a key sent to it: in a capture, a space injected under
  DOSBox-X during the credits does not end them, where the
  poll (`0970h:00F0h`, `0x9810`) reads a key as an event — unless the
  mouse's word it tests first (`0x9803`–`0x980E`) stands at a value that
  passes the keys by, which is not read. A click does end them. The
  runtime ends them on either.

## Bi-Fi 2

**The frames of the first rooms that no picture matches.** A recording
started through `BIFI.BAT` on `core = normal`, `cycles = fixed 25000`
takes 158 807 draws in its dissolve, and the reference count of 158 808
has not been recorded again; the count moves with the title program's
click ([departures](departures.md)). Against a runtime that takes the
recording's count, 1 851 of the recording's 18 827 frames match no
picture of the replay. Most of them can be put together from rows of
neighbouring pictures, as if taken while the screen was being painted;
three cannot, and two frames in the corridor differ by three pixels. Why
is not established, and the replay's timing is not synchronized with the
recording's ([verification](verification.md)).

The played-through ending's held band is now recorded from an original-layout
save, through the final Bi-Fi-room scene and Kaffee entry 6. The status line
is empty; the retained strip shows the Labyrinth-Karte, Bedienungsanleitung,
Wagenheber, Zettel, Wasserpistole and Eimer. All lower 72 rows agree with the
runtime and remain unchanged over 200 hundredths while the room animates.
This settles that route's retained panel, not every possible final inventory
or a task overlay under other inputs ([verification](verification.md)).

## Das Telekommando kehrt zurück

**How long the options' dissolve is.** It draws from the game's generator
for a second (`0x08C2A`–`0x08C76`), so how many draws it makes is the
machine's to say. The count used here is reckoned from the instructions of
the loop and not measured on the reference machine the 1994 titles were
measured on ([departures](departures.md)); every random choice after it
follows from it.

**Who sends the player to the second end.** The main routine shows an end
for a room word of −1 and another for −2, in which the figure is arrested
by mistake. Room 15 stores −1 (`0xDADB`). Every store to the room word by
its address has been looked at, and none was found that writes −2. Both
ends are built; the second is reached by no known path of the game.

## The way out of `XP01`

The sequences after the main loop ([the way out](engine/ending.md)) are
held against recordings that set the location word as the main loop
begins, out of the start's options. Bi-Fi 2 additionally has a recording
from a played-through save, through the final scene, hold and complete
credits roll, ended by an ordinary letter after the queue flush. Still
not established against the original:

- Full music-stream agreement. Bi-Fi 2's ending has an OPL recording and
  a comparison of snapshots and ordered changed writes. Long runs agree,
  but the inherited register state and transition/fade boundaries do not;
  the complete stream is not verified. The other endings' music requests
  remain read from the program without an original recording comparison.
- The way in through the game: Dunkle Schatten's −1 from the JZ's last
  state or the F1's event, Captain Zins's from Money's third scene, and
  with it the last picture the parade fades out of.
- Captain Zins's title-program key capture remains the separate question
  above. Bi-Fi 2's XP01 roll has now been observed accepting an ordinary
  A after the initial private-queue flush: event word `FFFFh` reaches the
  exit branch (`0x0DD42`, `0x18367`, `0x0DDD4`–`0x0DDE5`).

## See also

- [Departures](departures.md) — every place motionvm knowingly does something else, and why
- [Verification](verification.md) — what is held against the original's own output

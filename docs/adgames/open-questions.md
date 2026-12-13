[← Documentation index](README.md)

# Open Questions

*adgames, and Crazy Circus, the game motionvm plays on it — the one ledger of what is not yet known about the original. Deliberate divergences are a different record and live in [departures](departures.md).*

What is documented as unknown, unverified or not yet read about the
original programs, in one place. A topic page that has something open
says so and points here.

## Timing

**A spoken line's end, one tick apart.** In a conversation on the sweets
route the original notices that a line has finished playing at tick 8 332,
one tick after motionvm does, and the subtitle countdown of the first
channel inherits the difference. It is the one byte that sets three of the
compared saves apart ([verification](verification.md#the-story-stretch-by-stretch)).
The countdown and the save routine are not where it comes from; what moves
the poll by a tick is not found.

**The first reset of the timer's accumulator.** The library's timer has a
known period, but where its accumulator is first reset, relative to the
installation of the input and game-counter handlers and to the VGA's first
frame, is not read; the periods alone leave the startup phase open
([timers](engine/timers.md)).

**Other drivers and transitions.** How another driver choice, a failed
initialization or the hand-over to a child program affects the timer's
allocation and release is not analyzed ([timers](engine/timers.md)).

**The cost of composing a scene.** What a scene costs the original in
time depends on the cache and on the library's and DOS's calls, which the
static counts of [text and speech](engine/text-and-speech.md) do not
reach.

## Pictures and saves

**Pictures without a match nearby.** Over chapters 3 to 5, 17 of the compared
pictures match no picture motionvm drew within a few ticks: six in the last
stretch of chapter 3, nine in chapter 4, and two in chapter 5 — the
Mastermind's mechanism and pointer at tick 1 367 and a figure's animation in
scene 49 at tick 2 970. Two others in chapter 3 come from an animation at
Vanessa's hand that runs on a phase of its own
([verification](verification.md)).

**Bytes in a save.** Two stretches of chapter 4 write saves two bytes
apart from the original's: a dialogue color with the low byte of the
current voice number, and two poses of the bank's scenery left drawn. One
stretch of chapter 1 differs in a room object's drawn word. Where these
come from is not found.

**Loading in the middle of a conversation.** The dialogue lock keeps the
player from saving during a conversation. How the loader would take a file
that names an active dialogue without its line tables, sprites or
deadlines is not read ([save files](formats/saves.md)).

## The program

**Item use.** Whether ordinary play can leave object 0 with a type and a
drawn value that make the unconditional head clears at `0x16E2E` and
`0x16E52` visible; and whether any path besides the direct and the
scheduled selectors starts the seven scenes `55`, `56`, `87`, `92`, `97`,
`98` and `A0` ([item use](engine/item-use.md)).

**Spoken lines.** Some calls to the line routine `0x128E4` leave the text
or the voice unresolved in the instructions before them; which branches
supply those pointers, and which slots and cursors reach the calls, is not
followed ([spoken lines](games/crazy/locations/lines.md)).

**The bank.** The further branches of Cash's conversations and of the bank
in later chapters are only partly described
([location 0](games/crazy/locations/loc-00.md)).

**The Sparkasse street.** Whether ordinary play can leave the street during
the 60-tick delay that follows entry, before the request is taken; what reads `D[697BA]` and
what calls the reset helper at `0x179B8`; which channel `0x1D256` hands to
`0x40F70` ([location 1](games/crazy/locations/loc-01-sparkasse.md)).

**The circus entrance.** Whether a later write gives object `0x57` a
drawable type; its five initial rows and the license branch leave it open
([locations 4–8](games/crazy/locations/loc-04-08.md)).

**The blitters.** The routines at `0x4441F`, `0x444B5` and `0x4467F` take
packed pixels to the object buffer and the VGA planes; what each of them
does beyond that is not read
([the program's architecture](engine/architecture.md#pixels-and-timing)).

## The child programs

**Mastermind.** The child plays no song of its own; whether the game's
music carries on across the launch and the return is not observed. The
return sites for the results 10 to 12 are read; what the program does with
no mouse or with a resource missing or damaged is not seen running
([Mastermind](games/crazy/children/mastermind.md)).

**The ladder.** What a second click during a shift overwrites beside the
board, and whether the program plays on after it: the exchange at
`0x114AB..0x114DD` is read, its run under the emulator is not seen, and
motionvm stops there instead
([the ladder](games/crazy/children/ladder.md)).

**The memory.** How its mouth, transfer and response animations, each on
a timer of its own, line up: under the emulator some pictures agree only a
few ticks apart and others not at all, and a faster processor does not
settle what the program spends between its clock reads
([the memory](games/crazy/children/memory.md)).

**The construction games.** The loudness of the PC speaker statement is
unknown; no shipped token program uses it
([the construction games](games/crazy/children/mplay.md)).

## Related games

**The other titles' files.** What the fields of *Das Haus der Rätsel*'s
`.ANX` files mean, and in which order *Haus* and *Sharan* scan their
pixels, which their record lengths and offset tables alone do not settle
([related games](siblings.md)).

## See also

- [Departures](departures.md) — what motionvm does differently on purpose
- [Verification](verification.md) — what motionvm is held against
- [The game](games/crazy/README.md) — the program and its files

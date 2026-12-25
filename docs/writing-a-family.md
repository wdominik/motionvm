[← Documentation index](README.md)

# Writing an engine family

*For whoever brings a further engine to this program: what the window asks of a game, in the order it asks, and what each answer has to hold — the contract read from the engine's side of it. The procedure that gets a family into the tree (crates, the roster line, the boundary test's list) is in [`CONTRIBUTING.md`](../CONTRIBUTING.md) under *Adding an engine family*, and the shape it follows is in [`ARCHITECTURE.md`](../ARCHITECTURE.md). The MOTION family under [`motion/`](motion/README.md) is the worked example every section below points at.*

## The shape of the deal

Everything about a game crosses through `motionvm-playable` and nothing
else does. A family is a set of crates behind one `Family` implementation;
the window holds a roster of families and never names one of them, and a
family never names the window. What crosses is platform-shaped on purpose:
a picture and the palette its indices mean, a key press as a keyboard
reports one, a button transition, samples for a device, a sentence for a
player to read. Never a format, a word, a code a script compares against —
that translation happens on the engine's side, behind the call.

The engine stays out of reach. The window can start a game, step it, feed
it and take its picture; it cannot move the game's state, and that is what
makes the picture it shows one the original could have shown. A family that
finds itself wanting a method the window could use to reach in has found a
thing that belongs behind `step`.

## The order the window calls in

Once, before the first picture:

1. **`Family::detect(dir)`** on every family in the roster, from file names
   alone — cheap, so all of them can be asked before anything opens, and
   answered with a `GameCard` so the window can say what it recognized
   before the slow open runs. MOTION answers from the container and the
   engine binary beside it. Exactly one claim opens: a directory two
   families claim is refused, naming both cards, rather than handed to
   whichever is listed first.

   A family may recognize a game it cannot play yet. `detect` then still
   answers its card — so the directory is not called "not a game" — and
   `open` refuses it with a sentence a player can read, saying the game is
   recognized and does not play yet. `games()`, which feeds the usage text
   and the folder dialog's complaints, lists only what plays.
2. **`Family::open(dir)`**, which reads what a game needs and answers a
   `Box<dyn Playable>`. For a directory holding none of the family's games
   the error lists what every one of them would need; the window prints it
   or shows it in the folder dialog, so the words are the player's.
3. **`launch_switches()`**, after opening, for the game's own options: each
   a `LaunchSwitch` with a key, a label, a line of help and a default. The
   window offers `--<key>` to turn one on and lists them under
   `motionvm GAMEDIR --help`. A key is lowercase words and digits joined by
   single hyphens, beginning with a letter, and may not be one of the
   window's own flags; a flag the game does not declare, or one given twice,
   is refused by name before anything starts. Asked after opening, so a
   family offers a switch only for the game that has it. Most games have
   none, which is the default body.
4. **`seed`**, once, from the clock. A test never calls it and gets the
   same run every time — see *Determinism* below.
5. **`preferred_audio_rate()`**, only for a game that has a rate of its
   own. The default body answers `None`, and the window then renders at its
   device's rate, so nothing is resampled on the way out. Either way the rate
   arrives in `StartConfig::audio`, with a quantum of about 10 ms; headless
   callers get 44 100 Hz and 441 frames unless they set other nonzero values.
   The game's timing must not depend on the rate it is rendered at. A game
   whose logic reads its own mixer — Crazy Circus asks whether a sound is
   still playing, and the answer is counted in the samples mixed — has one
   rate it is right at: it names that rate here, refuses any other in
   `start`, and the window converts to the device's on the way out.
6. **`set_saves(dir)`** with the platform's data directory. Take a
   subdirectory of your own under it, named by the game, so two games
   pointed at the same directory keep their slots apart — and know that
   slugs are a workspace-wide namespace, shared with every other family.
   Refuse a directory inside the game's data, and resolve both paths with
   `motionvm_playable::resolve_dir` before comparing them and before
   creating anything: a relative path, a `..` or a symlink walks around a
   comparison of the paths as given.
7. **`start(config, pcm)`**, which runs the original's own startup and
   returns once the game is parked at its first wait. Everything after this
   is `step`'s. `StartConfig` carries what is fixed for the whole run: the
   switch values, the render rate and quantum, and the civil time the
   game's clock starts at — a `LocalDateTime`, which the window reads once,
   before startup. A test or a headless caller that wants the same
   run every time uses `StartConfig::default()`, noon on 2000-01-01 with
   every switch at its default.

   A game that answers the time of day — DOS's date and time functions, a
   clock on screen — reads it as that anchor advanced by its own simulated
   time, `LocalDateTime::after`, and never asks the system again: a run
   that passes midnight reaches the next day, and a run replayed from the
   same anchor reads the same times. Open the sound before the first
   command, since a game's first song can fire during its own startup, and
   render whatever startup's waits cover into `pcm`. Sound that should have
   come up and did not is a diagnostic, "sound is off", and not a reason to
   refuse a game that is otherwise playable.
8. **`request_location(at)`**, only behind the window's `--loc` (and
   `--entry`, for the way in), and after `start`: startup assigns the game's
   own first location, and the request goes through the game's own
   mechanism once that has happened, rather than around it. A game with no
   such numbering ignores it; one with no arrival points refuses an `entry`
   by name rather than dropping it.

Then the loop, until `finished` answers true or the window closes:
`step(pcm)`, `frame_duration`, `frame`, present, wait — with input arriving
between the calls, never during one. And once, on the way out,
`diagnostics`.

## What one `step` must do

Run the game on to its next wait. Most of the time that is one round of the
original's native loop: what that program did once per frame — poll its
input, run the script's controller, advance its timers by the ticks a frame
is worth, draw. Not a millisecond, and not as much as it can: a step ends
where the original's own `DELAY`, or its equivalent, waited, and the
window's whole pacing rests on that. The MOTION engine's `Game::step` says
what its frame is — the controller word, the descriptor walk, the drawer —
and `!LTWAIT`-style waits in the scripts count these rounds, not time.

A step may also be less than a round: one band of a transition, a step
with no time in it, or a slice of a long wait cut so its sound
arrives in small pieces — see *Audio* below. Such a step need not paint
anything, and it must not count as one of the game's own ticks or take
input out of its latches. Each step uses up the wait reported before it;
the next one is what `frame_duration` answers after it.

A step owns its time. The game's clock advances by what the step covers,
and by nothing else: no call reads the wall clock anywhere on the engine's
side, which is the rule the next section and *Determinism* both rest on.

A round of the native loop reads its input out of the latches the window
filled since the last one — see *Input* — and takes what it takes: one
keystroke off the buffer, the buttons' level, the pointer where it stands.

A step that cannot go on stops the game. `Err` from `step` becomes "the
game stopped: …" and the window exits; a path the engine has not read or
built should say so by name rather than limp on, because a silently skipped
word is indistinguishable from a working one until something far downstream
goes wrong. The MOTION engine's `Unread` error carries the binary and the
address to go and read.

## What `frame_duration` answers, and why the window batches

Asked *after* each step: how long the picture that step left should stay
on screen — the wait the original performed after painting it. After, and
not before, because a step may paint inside a word and then wait: the
MOTION engine's 16-bit wipe lays its first ring down before its first wait,
and the step that queues a wipe behind a half-second hold paints that ring
the moment the hold is over. Asked before the step, the ring would stand
for the wait that belonged to the picture before it.

During a transition a step may be smaller than a frame. The MOTION engine
runs a curtain a band at a time — one step per band, down to 5 ms on the
title screen — and answers that band's duration, not the frame's. Answering
the frame's would be wrong twice over: the wipe would run at the wrong pace,
and its thirty-one bands would arrive as four pictures with the edge jumping
sixty-four rows, which reads as a cut. The engine's `clock.rs` says which
number it answers when.

Presenting every band separately is the window's problem, not yours. No
display shows two hundred pictures a second, and each present here walks the
whole physical window, so the window gathers steps until their durations add
up to at least a hundred-and-twentieth of a second, presents once, and waits
the sum — the fade's wall-clock pace is untouched, it just arrives in
pictures a screen can show. It is a threshold: a game whose steps each last
a hair under that is shown two steps to a picture, at half its own picture
rate and at its own pace. Two guards stop that loop early, a step count
and a wall-clock budget, so a step that takes long — a location loading, a
savegame written — still lets the window draw and read events. Do not batch
on the engine's side; answer each step's own duration and let the window add
them up.

The answer is an `ExactDuration`: a count of units and how many of them
make a second, both the original's own. A wait of 41 ticks of a 1 020 Hz
counter is `41 / 1020`, not 40.196 ms; a game with waits on two clocks
answers both over a common denominator, and keeps that denominator for the
whole run. Nothing is rounded on the engine's side. The window converts to
its own clock exactly and carries the fraction of a nanosecond from one wait
to the next, so a run does not drift from the original's pace however long
it is — which a sum of rounded waits would. `ExactDuration::truncated` is
for a single interval read on its own, in a test or a message, and never
for pacing.

The window keeps its deadlines on the game's time too. A wake-up that comes
late is made up by the next batch, because a sound device plays in real time
and a game that fell behind it would run the sound dry; only a stall longer
than a tenth of a second is dropped instead of caught up, since catching it up
would turn it into fast-forward. While F12 holds the picture, no step runs and
no time passes for the game.

`Some` of zero is "go on at once", a continuation with no time in it,
under the same two guards. `None` is "no wait at all": the window then paces
the loop at twenty-five pictures a second rather than free-running, and that
pace is the window's own, not time on the game's clock. Every game this tree
ships asks for a real duration from its first frame on, because its startup
sets the pace before a window ever asks; a family should do the same.

## Input: when the pointer, the buttons and the keys arrive

All of it on the window's event thread, between steps, never during one — a
game is driven from one thread at a time, which is why `Playable` promises
`Send` and not `Sync`.

**`pointer(x, y)`** arrives as the hand moves, in the game's own
coordinates, clamped to the picture. The window asks for a repaint at once,
so the pointer a game draws itself — composed in `frame`, over whatever the
drawer left — follows the hand without waiting for the next step. Write the
position through immediately; the MOTION engine puts it straight into the
mouse record its `MOUSEX` reads.

**`button(which, down)`** arrives on every transition, releases included,
so nothing about a button dies before the seam. What a press *means* — a
one-frame click, a held drag — is the engine's reading, made at the game's
pace. One thing that reading has to get right: a press and its release that
both arrive between two steps still count. The MOTION engine keeps the
level and, beside it, a one-frame stretch that a press arms, so the step
that follows sees the button down once — the way the original's loop, which
polled the mouse once a frame, saw a quick click.

**`key_down(press)`** carries a `KeyPress`: the physical key by position,
the character the layout in force types for it, the modifiers that were
down. Translate it into whatever the scripts read and queue it the way the
original's keyboard did — the MOTION engine's `keys.rs` turns a press into
the code `?KEY` answers and drops it into a buffer the size of the BIOS
type-ahead, drained one keystroke per step. Nothing is answered: a press the
game has no code for, or one on a full buffer, is dropped as silently as the
hardware dropped it. Pin the translation with tests that build a `KeyPress`
literally; a translator with no test is how cursor keys end up on the floor.

`key_up`, `wheel`, `text` and `modifiers` have default bodies that do
nothing. Take the ones the engine reads — a game that reads held keys needs
the releases, one with a text field needs the typed stream — and leave the
rest alone. `text(text, origin)` arrives right after the `key_down` that
typed it, with that press as `origin`. `None` is for text no single press
typed, as an input method commits it; the shipped window keeps input
methods off, since one would take keys into its composition that a game
expects to see, so it never sends `None`. The window supplies the control characters
for Escape, Enter, Backspace and Space where a platform reports no text for
them, so a game reading the typed stream sees every key it would have seen
under DOS. `origin` is what lets a game tell a command chord from typing.
Read characters from one place or the other: a game that queues both
`KeyPress::text` and this stream types every letter twice.

**`take_pointer_request()`** is for a game that moves the pointer itself,
as a DOS mouse driver reset recenters it. The game moves its own pointer at
once, as part of the step, and asks the window to move the system's to
match; the window takes the request after it has delivered the input it was
holding, and never during a step. A `pointer` call that arrives before then
cancels an older request, because the hand has moved on since. The window
maps the target back through the picture's scale and margins, and taking
the request changes nothing in the game. A headless driver takes it at the
same moment and has no pointer to move. The default body never asks.

## `frame`: the picture and its palette

One call answers both, borrowed: the indexed picture and the palette its
indices mean. Compose the pointer last. Stay indexed to the end — the window
expands through the palette when it presents, and a comparison against the
original is made on indices, which is what F12's picture is. `display_size`
and `pixel_aspect` are constant for the game's lifetime; the window caches
them, so a family whose original switches modes mid-run renders into one
size and says so — the MOTION engine refuses a second size at `TOGFX`
rather than change it.

## Audio: the game renders its own sound

The game makes its sound as its time passes, the way it makes its
pictures: `start` and `step` write finished stereo frames into the
`PcmSink` they are handed, at the rate `StartConfig::audio` fixed. The
window only carries those frames to a device. Render every one of them even
when nobody listens — a window without a device, a headless run handing
`&mut ()` — because a game whose sound decides anything, a line of dialogue
that has to finish before the next, must decide it the same way either way.

`StartConfig::audible` says whether the music and whether the effects are
heard, speech counting as an effect and a song's digital voices as music.
Turn a part off where it is rendered, never where the game asks for it: the
game must do the same, and wait as long, whatever is heard.

The sound a step renders is the sound of the wait it used up: render that
interval first, then do what the game does at its end. A wait seldom comes
out at a whole number of samples, so carry the fraction to the next one,
and render nothing for a wait of zero or for `None`, which is no game time.
A wait longer than `quantum_frames` is cut into steps of at most that many
samples, so the sound reaches the window in small pieces rather than half a
second at once; those extra steps are not the game's own ticks. `PcmClock`
does all of this arithmetic for a front door whose engine steps from one
native wait to the next — `PcmClock::advance` is the whole of such a
front door's `step`, and MOTION's and PARSEC's use it. adgames's engine
mixes its own sound on the program's hardware clock, so its front door cuts
that clock's stretches into quanta itself, between two hardware events.

What happens after the sink is the window's affair and no family's. It starts
playing once 40 ms of sound are queued — or two of the device's blocks, where
the device asks for larger ones — cuts a queue that stays above that for a
tenth of a second, behind a device that stalled, back to it, and counts the
frames it had to drop or play as silence, which it reports on the way out.
Because the device plays by its own clock and the window paces the game by the
system's, it also trims its waits by a thousandth while the queue's average
strays from where it settles: the game's time stays exact, and only its pace
on the wall follows the device by those few parts in a million. The game's
step and the device's callback never wait for each other. It renders at the
device's own rate unless the game names one, so nothing is resampled on the
way out; where a rate is named and differs from the device's, it interpolates.
F12 stops the game and its sound together, and the queue starts afresh when
play resumes. None of this is the original's hardware: it is how a window
plays finished sound, and a family never sees it.

## Threads, and what `Send` promises

One thread at a time calls a family's code, and today that is the window's
**event thread**: it opens the game, delivers input, steps it — and with
every step renders its sound. `Send` on `Playable` is the promise that
opening, the slowest thing a window does, may move to a worker the day a
window wants a splash screen, and move the game back. The window's **audio
thread** never touches a family: it drains the queue of finished frames
into the device's callback, and nothing of a family's — no player, no
parser, no song — crosses to it. A family that splits its sound across a
channel, as MOTION and PARSEC do between engine and player, keeps both ends
on the game's side of the contract.

The error type is boxed and `Send + Sync`, and its `Display` output is what
a player reads — so a family keeps a rich error of its own behind it, and
its tests pin the messages.

## `diagnostics`: what the run noticed

Not errors. Nothing here stopped anything: these are the things a
reimplementation knows about itself that nobody else can — a word reached
that does nothing, a read into a module that is not loaded, a song that did
not decode — and that would be lost the moment the run ends. A claim about
another program needs a way to say where it fell short of one.

Collect them; do not print them. The window asks once, on the way out, and
prints what it gets, one line each: `subject` is a literal a reader can
group by and the window uses as a prefix, `detail` is one sentence in the
family's own words, with the count and the place. Totals rather than
events, because a run touches one address ten thousand times. The answer
is the report as it stands, not a queue that empties — asking twice answers
twice.

## Determinism

The engine reads no wall clock — its civil time is the start anchor
advanced by its own time — its random numbers come from a seed, no hash map
sits on a drawing path, and directories are walked sorted. A given
input state renders a given frame, every time. That is what lets anyone with
a copy of a game render a scene before and after a change and trust the
difference, and it is the main way this tree's drawing is verified. `seed`
is how the platform gives a player a different game each launch without the
engine reaching for a clock; a run that is never seeded stays on the fixed
seed, and that run is the test suite's baseline.

## Where a family's evidence goes

A family's pages live under `docs/<family>/` with an index of their own and
their own ledgers — departures, open questions, verification — and every
page's scope line says what it covers. The neutral layer's sources and pages
name no family and cite no family's evidence; the boundary test holds that.
What a family measured from its original — a format, a handler, a timing —
is written on the family's side of the line, once, where the code that rests
on it lives.

## See also

- [`ARCHITECTURE.md`](../ARCHITECTURE.md) — the two layers, the seams, and *Extending the tree*
- [`CONTRIBUTING.md`](../CONTRIBUTING.md) — *Adding an engine family*, step by step
- [MOTION](motion/README.md) — the worked example, both generations of it
- [Debugging and diagnostics](motion/debugging.md) — what the window does with a family's report

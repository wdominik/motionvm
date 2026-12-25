# The architecture of motionvm

motionvm virtualizes game engines. It ships three engine *families* today —
MOTION, in a 16-bit and a 32-bit generation, the 16-bit one in five distinct
builds and the 32-bit one in two; PARSEC, in two generations, `parsec1994` and
the older `parsec1993`;
and adgames, ad games' 32-bit program for Crazy Circus — with the games on
top of each, and holds each family apart from the window that plays it, and
from the other families, the same way it holds the generations apart from
each other.
Family, generation, build and game are four different axes, and almost every
decision in this tree is about keeping them apart.

This page is what the shape is. [`CONTRIBUTING.md`](CONTRIBUTING.md) is how to
work in it — the placement law that follows from this, the quality gate, the
procedures for adding a game, a build, or an engine family. `docs/` is the
reverse-engineering record: the original engine, its formats and its behavior,
described without reference to any of the code here.

## Two layers, and where the name of a thing puts it

The tree is two layers inside one workspace:

- **The neutral layer** — `motionvm-render`, `motionvm-playable`,
  `motionvm-app` — knows no engine family. Pixels, palettes, the contract a
  game is driven through, the window and its devices: everything in it holds
  for whatever engine sits behind the contract, and none of it names one.
- **A family** is a set of crates behind one implementation of the contract's
  `Family` trait. MOTION's set is the six `motionvm-motion-*` crates plus its
  front door, `motionvm-motion`, which is the crate a roster line points at;
  PARSEC's is the four `motionvm-parsec-*` crates plus `motionvm-parsec`,
  and adgames's the four `motionvm-adgames-*` crates plus `motionvm-adgames`.

Beside the two stand the **components** — `motionvm-opl` and
`motionvm-psm` — which are neither: shared pieces a family may build on,
below.

The layer is written in the name, not in a directory: a crate that exists for
one family carries the family's name — `motionvm-motion-engine` — and an
unprefixed `motionvm-*` name belongs to the neutral layer, unless the boundary
test lists it as a **component**. A component is a rebuild of one piece the
games ship that is no family's engine — a program the games carry as a file of
its own, or the chip such a program writes to — rebuilt once, from that file.
`motionvm-opl` and `motionvm-psm` are the two: the OPL3 every music stack here
ends at, and the PSM 2 format and drivers, read out of `MUSADL.DRV` and the
`DMA*.DRV` files rather than out of any engine — the one music system the
MOTION and the PARSEC games share. A family may depend on a component; a
component depends on no family and not on the window, and cites only the files
it is rebuilt from; the neutral layer depends on none. Unprefixed names that
would suit genuinely shared code (`motionvm-formats`, say) stay free for the
day two families really share some; nothing is reserved by an empty
placeholder. The `crates/` directory itself stays flat.

The two layers meet only at `motionvm-playable`, and the one sanctioned
crossing above it is the window's roster: one manifest line and one file,
`motionvm-app/src/roster.rs`, naming each family's front door and nothing
deeper. That is not a convention: the rig's boundary test
(`motionvm-workspace-tests`) reads the workspace's manifests and sources and
fails on a dependency or a piece of family evidence on the wrong side of the
line. `motionvm-render` and
`motionvm-playable` compile with no family present, and each family
compiles with no window and without the others; only the roster ties them
together.

## The workspace

Twenty-three crates, dependencies pointing strictly downward.

The neutral layer:

| Crate | Role | Depends on |
|---|---|---|
| `motionvm-render` | Indexed framebuffer, palettes and blits; a PNG reader that only the tools' `compare` uses | — |
| `motionvm-playable` | The contract between the window and whatever engine it drives | `render` |
| `motionvm-app` | The window: winit, softbuffer, cpal, and the roster of families | `playable`, `render`, `motion`, `parsec`, `adgames` |

The components:

| Crate | Role | Depends on |
|---|---|---|
| `motionvm-opl` | The OPL3 every rebuilt music driver ends at, the sample clock a sequencer runs on, and the byte rules between a driver and a register | — |
| `motionvm-psm` | PSM 2: the module format, `MUSADL.DRV`'s sequencer, the `DMA*.DRV` drivers' sample voice, and `DMABLAST.DRV`'s mixer with a song's digital voices | `opl` |

The MOTION family:

| Crate | Role | Depends on |
|---|---|---|
| `motionvm-motion-formats` | Readers for the shipped file formats; std-only, zero dependencies | — |
| `motionvm-motion-forth` | The two Forth machines behind one trait set | `formats` |
| `motionvm-motion-audio` | The two music stacks: the HMI sequencer and FM driver, and the engine's hosting of PSM 2 | `formats`, `opl`, `psm` |
| `motionvm-motion-engine` | The runtime: descriptors, drawing, text, screens, the game loop | `formats`, `forth`, `render`, `playable` |
| `motionvm-motion` | The family's front door: the engine and its music, paired behind the contract | `playable`, `engine`, `audio`, `formats`, `psm` |
| `motionvm-motion-tools` | The CLI that reads and extracts the shipped formats | `formats`, `forth`, `render`, `audio`, `psm` |
| `motionvm-motion-testutil` | Test-data location, shared by every suite; not published | — |

The PARSEC family:

| Crate | Role | Depends on |
|---|---|---|
| `motionvm-parsec-formats` | Readers for the shipped resource formats and the packed program images; std-only, zero dependencies | — |
| `motionvm-parsec-engine` | The runtime: the game's program — its location handlers and puzzle logic over the library they are linked against, the generations `parsec1994` and `parsec1993` — drawing, text, the game loop | `formats`, `render`, `playable` |
| `motionvm-parsec` | The family's front door: the engine and its music, paired behind the contract | `playable`, `engine`, `formats`, `psm` |
| `motionvm-parsec-tools` | The CLI that reads and extracts the shipped formats | `formats`, `render`, `psm` |
| `motionvm-parsec-testutil` | Test-data location and the reference digests, shared by every suite; not published | — |

The adgames family:

| Crate | Role | Depends on |
|---|---|---|
| `motionvm-adgames-formats` | Readers for the shipped archives, pictures, fonts, sounds and saves, and for the tables of the LE program images; std-only, zero dependencies | — |
| `motionvm-adgames-engine` | The runtime: `CRAZY.EXE`'s program — its rooms, conversations, inventory and child programs — on the PC's timer, VGA and sound card, with its own mixer and FM driver | `formats`, `opl` |
| `motionvm-adgames` | The family's front door: the engine's tick schedule and input behind the contract | `playable`, `engine` |
| `motionvm-adgames-tools` | The CLI that replays recorded input without a window and writes down what the game did | `adgames`, `engine`, `formats`, `playable`, `render` |
| `motionvm-adgames-testutil` | Test-data location and the reference digests, shared by every suite; not published | — |

And outside both layers:

| Crate | Role | Depends on |
|---|---|---|
| `motionvm-workspace-tests` | The rig: tests over the tree itself, the layer law above all; not published | — |

Five absences in those tables are load-bearing:

- **`motionvm-motion-engine` does not depend on `motionvm-motion-audio`.** The
  seam is the engine's own `MusicSink`, two methods wide: the engine hands
  whoever is listening the song's bytes exactly as the original hands the
  file to its MIDI layer, and never learns the codec. Only `motionvm-motion`
  knows both worlds: its front door opens the music and installs the sink,
  which is that crate's whole job.
- **`motionvm-parsec-engine` does not depend on `motionvm-psm`.** Its own
  `MusicSink` is the driver's entries — `Play`, `PlayFade`, `FadeOut`,
  `Stop`, and the driver installed afresh between the two programs — with
  a song as the bytes the program hands the driver. `motionvm-parsec` pairs
  it with the component's player of the game's own `MUSADL.DRV`.
- **`motionvm-adgames-engine` depends on neither `motionvm-playable` nor
  `motionvm-render`.** It keeps the program's picture as the program does,
  a column at a time with the DAC beside it, and its time as the PC's
  hardware counts it; the front door is where that becomes a framebuffer,
  an `ExactDuration` and finished sound. The engine mixes its own sound
  because the program reads it back: what the game decides depends on when a sample
  has finished, so the mixer is game state, not output.
- **`motionvm-app` does not depend on `motionvm-motion-engine`.** The window
  drives a `Box<dyn Playable>` and holds a list of families; the only family
  crate it names is a front door, and only in `roster.rs`.
- **What a build decides is a different type from what a frame changes.** The
  engine holds a `Profile` — every capability its opener read off the shipped
  binary, the savegame layout, the display mode — which is `Copy`, has no
  method that changes it, and arrives whole through `Engine::new`. Everything
  else is state, and it is grouped by subject rather than lying flat: `Scene`
  (the descriptors and what a picture is drawn from), `Input`, `Transitions`,
  `Cursor`, `Sound`, `Persistence`, `Dialogue`. So `self.profile.opaque_blocks`
  is visibly a fact about the engine build and `self.input.polls` visibly is
  not; on one flat struct neither would be visibly anything.
- **There are no Cargo features anywhere in the workspace.** Family,
  generation, build and game variance is expressed in crates, modules, types
  and values read from the game's own files — so every configuration is always
  compiled, and CI's data-free floor type-checks all of it.

Policy is central: `unsafe_code = "forbid"` and `missing_docs = "deny"` over
the whole workspace, with private items in the documentation build, because
here the private comments carry as much of the evidence as the public ones.

## Four levels, four mechanisms

The four axes are the workspace's vocabulary, and the first is the
workspace's own mechanism, the same for every family. The other three are
a family's: how it tells a generation, a build and a game apart is that
family's decision, written in its own tree under `docs/`. Below the first
section, what this page describes is MOTION's answer — one interpreter per
generation, builds probed from the binary, a game an enum and a manifest
over it — and PARSEC's and adgames's, where they are others, are said
beside it.

### Family is a crate set and a contract

A family is not a value the program switches on — there is no family enum
anywhere. It is a set of crates behind one `Family` implementation: `name` for
prose, `games` for the roster a window shows, `detect` to claim a directory by
its file names, `open` for the game. What crosses the contract is
deliberately platform-shaped: a `Framebuffer` and a `Palette`, a `KeyPress` as
a keyboard reports one, finished sound — never a format, a word, or a code an
engine's scripts read. The window's usage text and its complaints about a
wrong directory are built from the roster, so what the program plays is what
its help names; the folder dialog itself asks for the game directory in one
sentence.

A game keeps its own time, and the window only follows it. Each `step` runs
the game on to its next wait and `frame_duration` answers that wait as an
`ExactDuration` — the original's own units over a fixed denominator, nothing
rounded — which the window converts to its clock exactly, carrying the
fraction from one wait to the next. The game renders its sound as that time
passes and hands the finished frames to a `PcmSink`; the window queues them
for the device and nothing more, so a game decides the same things with a
device, without one, and in a headless run. What else a run is fixed by
arrives once, in `StartConfig`: the civil time its clock starts at, the
render rate, which parts of the sound are heard (`--no-music`,
`--no-effects`), and the values of the launch switches the opened game
declares,
which become the window's `--flags` without the window naming a family.
[Writing an engine family](docs/writing-a-family.md) is the contract read
from a family's side, call by call.

### Generation is a type

There **is** one `Generation`, in `motionvm-motion-formats`, and what it
selects is *formats*: which container the resources are in, how a script module
is laid out, which savegame magic is written, which music stack plays. It never
selects behavior. What the engine does differently is a capability, named for
the behavior and carrying the address it was measured at — see below, and note
that three of those already vary *within* a generation, which is the whole case
for the split. One type and not one per crate: a roster's, a savegame
layout's and a tool's own enum for the same question would agree by convention
only. The one place two arms still say "which generation" is the engine's
resource holder, and they stay because they hold two different container
types — a place to put them rather than a question to ask.

There is no `EngineVersion` enum and no `if version >= n` anywhere. The two
machines are two concrete types — `motionvm_motion_forth::m16::Vm` and `m32::Vm` —
and they are **two interpreters, not one parameterized by a width**, because
the two originals are: the 32-bit engine keeps a loop's limit in a frame of its
own, the 16-bit one keeps limit and index on the return stack, their `EXECUTE`s
take different things, and each was read out of its own binary. What they do
share is their own bookkeeping — the step budget, the trace, the counters, the
generator, the nesting depth — and that lives in one `Core` both hold. They
meet the rest of the workspace behind three traits at that crate's root:

- **`Machine`** — start, resume and park an execution, look a word up, read a
  variable, and say how many cells and host words it has run. What the generic
  driver drives.
- **`Host<M>`** — how a kernel word the machine does not own reaches the
  engine, *by ordinal*. The engine resolves each of its kernel's ordinals into
  one of its own words when the game opens, and indexes that table thereafter;
  a name is materialized only to report one that is not implemented.
- **`AddressSpace`** — machine-neutral memory access. `cell_size()` answers 2
  or 4, and the shared word groups take `&mut dyn AddressSpace`, so one
  implementation serves both cell widths.

The same split runs through the format readers (`m16`/`m32`), the music stacks,
the CLI, and the documentation trees — where the code module `mNN` and the
directory `motionNN/` name the same generation, module-short and
directory-readable. In the engine's own files the rule is total: an
unqualified name — `text.rs`, a bare word group — holds for both generations,
and anything that holds for one carries its number, `dialogue32.rs` beside
`dialogue16.rs`, `plain_word32` beside `plain_word16`, `m32::Vm` beside
`m16::Vm` at every signature.

### Build is probed from the binary

This is the most distinctive part of the design, and the part that pays for
itself when an unknown build turns up. The five 16-bit builds differ in kernel
size, in ordinal base and in a few behaviors, the two 32-bit builds in kernel
size and in two behaviors, and **none of that is keyed on a game name**:

- The kernel binding is scanned out of the shipped executable, and the domain
  ordinal base is derived by disassembling the registration loop in the MZ
  image — the `cmp %si, imm8` bound gives 105 for three builds and 102 for
  `LL.EXE` and `STERN.EXE`.
- Whether this build's `?XINSIDE` skips an all-zero hot area is read out of its
  code as well, and wired into the engine as a capability — one of the six
  that genuinely vary *within* a generation (see below).
- Which inline ordinals the branch decoder uses come from the same scan, on
  both machines.
- The PSM driver's table location is chosen by counting the driver file's
  entries, not by asking which game is running.
- The 16-bit container's two framings are told apart by a structural identity
  test on the offset tables.
- The 32-bit kernel binding is derived from the binary's own init rather
  than tabled, so both shipped builds — and a third — bind by one reading.
- What a 32-bit build's `SDINSERT` pops — a slot and a value, or a kind
  beside them — is counted off the handler's pop calls, and the text layout
  converts the five insert slots by that reading.
- Whether a 32-bit build's curtains wait between their bands is read off
  `FADEIN` and `FADEOUT`: the one division of the duration by the band count
  is there in R109's handlers and absent from R78's.

### Game is an enum and a manifest

`Title` has one variant per game, and every accessor is a total match, so a
game cannot be added without a line in each — including the one the
"unrecognized directory" message is built from, which is what stops that
message falling behind the roster, and `generation()`, which is how the
family's own front door picks a music stack.

`slug()` is the universal key: it names the environment variable, the saves
subdirectory, the documentation tree and the module. A game's module under
`titles/` is a manifest — the files it ships and what each is for, the binary
its kernel comes out of, where it keeps its location, and for a 32-bit game
the words that tell its container from another's. It holds constants and no
behavior.

**No engine code branches on which game is running.** Not one arm of one match
in `motionvm-motion-engine` names a title. That is MOTION's law, and it
follows from MOTION's shape — one interpreter, every game data on top of it.

PARSEC's original is a compiled program, so it has no such interpreter to
keep title-free, and its answer is the other way round: the game is a
module of its own, `titles/ds1/` — its build (where its program keeps
what the runtime reads, and which file is which), its location handlers,
its global rules and its puzzle logic, each re-expressed from the program
with the addresses it was read from, and its title program — beside the
library that program is linked against, which is the `parsec1994`
generation: its runtime in `titles/parsec1994/` (the program's main loop
and its visits, the mode machine, the animator, the tasks, the dialogue,
the saved game, the walk on past the rows that are not places and the way
back into a loaded game) and the modules beside it (the walk, the
location dispatch, the panel colors). The generation carries no title's
values: where a build keeps what, and what its tables mean, are the
title's build's, handed over when the program opens. The handlers reach the generation through one
trait, `Api`, and through nothing else, which is what lets the location
logic run against a recording stand-in and be held, case by case, against
the original routines traced on the same inputs. The program's tables and
texts are read out of the unpacked image when the game opens, never
transcribed.

*Das Telekommando kehrt zurück* is linked against an older library, and that
is a generation of its own, `parsec1993`, built the same way: the game in
`titles/telekom2/`, its library's runtime in `titles/parsec1993/`, and
between them that generation's own `Api`. Its logic keeps its state where the
program keeps it, so the runtime holds the program's data segment and the
rest of its image as bytes the logic addresses; still nothing of the image is
executed. The two generations share no routine, only the PC around them
(`titles/pc.rs`) and the form of a trace case.

The boundary test holds the layout: a game's directory under `titles/` is
named for its slug, and the only other directories there are the
generations'.

adgames has one program and one game, and no axis to tell apart yet: the
engine crate *is* Crazy Circus's program. It is laid out the way the program
is — a module per room under `locations/`, a module per child program under
`children/` together with the input and the loading the five share, the
presentation loops (intro, chapter cards, the evidence boards, the ending)
beside them — with `Game` and the routines its rooms share under `game/`, and
the PC it runs on under `timing/`: the PIT, the VGA's beam and the sound
driver's timer, advanced on one exact clock. The program's tables, texts and
dialogue records are read out of the LE image when the game opens, never
transcribed. The engine adds the one thing the original never had to: a tick
schedule that stops anywhere the front door asks and resumes exactly, so that
one `step` can be as long as a sound buffer and still change nothing the game
does. A second title on the same program would make its build a type of its
own, as PARSEC's titles are; until there is one, a type with one value would
be ceremony.

## The seams

| Seam | Where | Separates |
|---|---|---|
| `Family` | `motionvm-playable` | the window from the very idea of a particular engine: a roster line is all a family is, from the outside |
| `Playable` | `motionvm-playable` | the window from the engine — and the engine stays out of reach, so a window cannot move the game's state and produce a picture the original could not |
| `KeyPress` | `motionvm-playable` | a key transition as a keyboard reports it — presses and releases both, the typed stream and the wheel beside them — from whatever an engine's scripts read out of one; the translation is the engine's |
| `PcmSink` | `motionvm-playable` | the game's synthesis from whatever plays it: finished frames go out as the game's time passes, nothing comes back, and the device never drives the game |
| `Driven` | `titles/mod.rs` | the front door from the engine: the family's own side of the contract, with `set_music` where the front door pairs the engine with its player |
| `MusicSink` | `motionvm-motion-engine`'s and `motionvm-parsec-engine`'s roots | the engine from the audio stack; bytes go over it, never a parsed song — family-internal, paired in the front door |
| `Runtime` | `motionvm-parsec-engine`'s root | the PARSEC front door from the engine: the contract's shape, method for method, in the family's own trait |
| `Api` | `motionvm-parsec-engine`'s `titles/` | a game's location logic from the engine routines it calls — the engine on one side, the logic traces' stand-in on the other |
| `TickRun` | `motionvm-adgames-engine`'s `game/` | the program's timer tick from the steps the window cuts it into: a run stops at any time limit and resumes where it stopped |
| `Child` | `motionvm-adgames-engine`'s `children/` | each of the five child programs from the session that runs it: one input, one retrace, one picture and palette, whichever program is behind it |
| `SaveStorage` | `motionvm-adgames-engine`'s `save_storage.rs` | the program's save files from the disk: the front door's directory on one side, a test's memory on the other |
| `Machine` / `Host<M>` / `AddressSpace` | `motionvm-motion-forth`'s root | the engine from either machine |
| `Generation` | `titles/mod.rs` | one family-internal answer — which container, savegame layout and music stack — off the roster's total match |
| `Resources` | `resources.rs` | the only place engine code knows which container format is open |
| `Profile` | `profile.rs` | what a build decides when a game opens from what a frame changes; the two generations' readings are its two constructors |
| `Player` | `motionvm-motion-audio`'s root | a song from the driver that sounds it — and, for PSM 2, the engine's hosting of the driver from the component's driver |
| `Picture` | `motionvm-render`'s root | a decoded picture from the container it was decoded out of |
| `LocationScheme` | `game.rs` | one location mechanism from four sets of variable names |
| `Rules` | `order.rs`, `words/` | one algorithm from the generation-different constants it runs on |

## Behavior differences are named capabilities

Where the two generations really do behave differently, the engine carries
nineteen named booleans, three named enums — what `TOGFX` does with the
pointer, what a text record makes of `SDINSERT`, which master clock the frames
count — a display size and a savegame layout
— `opaque_blocks`, `text_runs`, `per_screen_descriptors`, `skips_holes` and
the rest — each documented with the disassembly address it was measured at.
They live on the `Profile`, which is built whole before the engine exists:
`Profile::motion32` and `Profile::motion16` are the two readings. Six of the
fields are probed out of the shipped binary by the opener, which puts what it
read into the profile rather than into a built engine: `skips_holes`,
`walk_defaults_shrink`, `walk_smooths_headings` and `screen_holds_a_hundred`
on the 16-bit side, `inserts` and `curtains_wait` on the 32-bit.

Fourteen of the booleans are, today, two-valued functions of "is this the
16-bit engine", and folding them into the `Generation` above would lose
nothing that is currently true. It is deliberately not done. Each was
*measured separately*, each names a behavior rather than a version, and the
six probed ones already vary within a generation — which is the whole case
for capabilities over version tests in a family whose next build is unknown.

## The rule for sharing, and the rule for not

The tree applies two strategies to the same-looking problem, and which one is
right follows from what differs:

- **When the constants differ, share the algorithm behind a `Rules` struct.**
  The order machine and the inventory bar read the same way on both machines
  over different offsets and coordinates, so there is one implementation and
  two tables of measurements, each field citing where it was read.
- **When the *reading* differs, write twin files.** `dialogue32.rs` and
  `dialogue16.rs` are the same conversation machine read twice, each several
  hundred lines, and they stay twins: the 16-bit engine has two speaker words instead of
  a speaker table, two talking-head descriptors, the answers stacked downward,
  colors and templates out of the block. A `Rules`-parameterized version would
  have to pretend those are the same shape with different numbers, and they are
  not.

The test is not how similar the code looks. It is whether one description of
the original is true of both engines. If it is, parameterize; if telling the
truth about one would require an exception in every other sentence, write the
second file. Mixing the two generations' readers or machines inside one
function is never right either way. Between the layers the same discipline
holds a different way: what an engine measured is said on the engine's side,
and the neutral layer states only its own contract.

## Rejected alternatives

The shapes a reader would want to reach for, gathered from the guard
comments beside the code so that what was weighed is visible without a
search. Each names what it would buy and what it would cost, in the present
tense, because the cost is still there.

- **A loop over function pointers for the kernel-word groups.** `word32` and
  `word16` in `words/mod.rs` ask sixteen or seventeen groups in turn, written
  out. A table of function pointers would fold that to five lines and put a
  layer between the reader and the list of groups — and the list, in the
  original's own section order, is the reader's map of the kernel.
- **Kernel words dispatched by name.** A `match name` per group, the first to
  recognize a string winning, makes the order of the groups load-bearing with
  nothing checking it: sixteen names mean a different handler on the two
  machines, and a call order would be the only thing telling them apart. A
  word is one value of an enum instead, resolved once per kernel when the
  game opens, and a duplicate name is a compile error (`words/word.rs`).
- **One primitive set generic over a cell width.** About twenty-six of the
  two machines' arms are the same one-liners; the rest are two engines read
  separately — the 16-bit one keeps a loop's limit and index on the return
  stack, the 32-bit one in a frame of its own, and `EXECUTE`, `LEAVE`,
  `WHILE` and both string skips differ with it. A `Cell` trait would write
  the twenty-six once and turn the other twenty-one into trait methods, an
  indirection between every measured address and the code it explains. What
  is genuinely one thing — the step budget, the trace, the counters, the
  generator, the nesting depth — is one `Core` (`motionvm-motion-forth`).
- **A `Rules`-parameterized dialogue machine.** The sharing rule above says
  it: the two conversation machines are the same machine *read twice*, and
  a parameterized one would have to pretend that two speaker words and a
  speaker table are the same shape with different numbers.
- **One type for a picture and a framebuffer.** Same three fields; a source
  and a target. Nothing converts one into the other and `Picture` has no
  methods, so folding them would remove three declarations and one compiler
  check — the one that stops a surface being blitted as a sprite
  (`motionvm-render`).
- **Accessors over `Game.vm` and `Game.engine`.** The two are public because
  the test suites are the inspection point. The guarantee accessors would
  hold — that nothing outside replaces an engine — is held by the crate
  graph already: the only crate depending on the engine is the front door,
  and what it hands a window is a `Box<dyn Playable>` (`game.rs`).
- **A `Cell` in place of the stray-read `RefCell`.** The 32-bit memory counts
  reads into modules that are not loaded behind a `&self` fetch. A `Cell`
  total with a fixed array of the first addresses would be one borrow that
  cannot fail and a few allocations saved on a cold path, at the cost of the
  tail of the report; and it is not what keeps the machine `Send` and not
  `Sync` — the music sink is `Send` alone (`m32/mod.rs`).
- **A generation enum that selects behavior.** Sixteen of the twenty-two
  capabilities are two-valued functions of "is this the 16-bit engine" today
  and could be folded into `Generation`. Each was measured separately, six
  already vary within a generation, and the next build is unknown; the
  section above says the rest.
- **The inspection CLI depending on the engine.** It could then say which
  kernel words the engine implements. It reads more games than the player
  plays, and the narrowing would be silent — both crates are the family's,
  so the boundary test would not object. The coverage question is answered
  by the engine's own suite instead (`motionvm-motion-tools/src/main.rs`).
- **`pedantic` as a group.** Two thirds of what it would say is a
  mechanical `#[must_use]` pass and an errors section the `Result` type
  already documents; the manifest carries the numbers, and the three of its
  lints the tree does hold to are on one at a time. The casts, which were
  most of the group, are named instead: every `as` is inside a function
  whose `#[expect]` says which rule it applies, and `as_conversions` is
  denied (`motionvm-motion-forth/src/cell.rs`).

## Extending the tree

The step-by-step procedures live in `CONTRIBUTING.md`, and what the contract
asks of a family, method by method, in `docs/writing-a-family.md`; this is
the shape they follow.

**A further game of a family the tree already plays** is a `Title` variant —
whose total matches then refuse to compile until every answer about the game
is given — plus a manifest module under `titles/`, a lookup function in the
family's testutil crate with its justfile and CI plumbing, its suites, and its
documentation tree under its family's `docs/<family>/games/<slug>/`. In MOTION
no engine code changes, which is the point of the manifests.

**A further engine family** is a crate set of its own, named
`motionvm-<family>-*`, behind one `Family` implementation in its front door
`motionvm-<family>`. It implements `Playable` for its games, translates the
contract's `KeyPress` into whatever its scripts read, and renders its sound
into the `PcmSink` as its time passes, whether or not anything plays it. The
platform changes by one roster line and the two manifest lines that let it
compile (`[workspace.dependencies]` and the window's own) — usage text,
complaints and the window's behavior follow from the trait — plus the family's
line in the boundary test's list, its own test rig and data plumbing, and its
own trees under `docs/`. The roster asks every family and needs no revisiting
for a further one: a directory no family claims is answered with what every
game of every family needs, and one that two families claim is refused, naming
both, rather than opened by whichever is listed first.

## Determinism is engineered

The engine reads no wall clock, the RNG is a seeded LCG, no `HashMap` sits on
any drawing path, and resource directories are walked sorted. A given input
state renders a given frame, every time. That is not a nicety: it is what lets
anyone with a copy of a game render a scene before and after a change and trust
the difference, which is this project's main verification method for the
drawing code.

## See also

- [`CONTRIBUTING.md`](CONTRIBUTING.md) — the placement law, the quality gate,
  and how to add a game, an engine build, or an engine family
- [`docs/README.md`](docs/README.md) — the map of the original engines'
  documentation, one tree per family, written as a specification
- [`docs/motion/departures.md`](docs/motion/departures.md) and
  [`docs/parsec/departures.md`](docs/parsec/departures.md) and
  [`docs/adgames/departures.md`](docs/adgames/departures.md) — every place
  this code knowingly does something else, and why

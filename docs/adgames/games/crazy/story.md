[← Documentation index](../../README.md)

# Story and controls

*Crazy Circus (1995) — `CRAZY.EXE`, read from the dialogue, palette table and launch names, with the controls from `READ.ME` ([conventions](../../README.md#addresses)).*

Frank and Jenny set out to tour Europe. By the time they join the circus,
they have a saboteur to catch. The game addresses both of them at once
(`ihr`). It asks the player to choose a cursor (`such dir 'nen cursor aus...`).

About 3179 German lines of dialogue and description occupy file offsets
`611776`–`728947` in `CRAZY.EXE`. The characters and the final recap give
the order of particular events. The [room logic](../../engine/logic.md)
that determines which clicks lead to them is compiled into the program.

## The two protagonists

`SETUP.EXE` writes `SOUND.INI`. At the start of `CRAZY.EXE` the player
chooses Frank or Jenny. The starting inventory names fall into two groups.

| Frank | Jenny |
| --- | --- |
| `franks nase`, `franks zahn`, `franks rucksack`, `franks jojo` | `jennys locke`, `jennys bluse`, `jennys taschentuch`, `jennys flicken` |

The executable names `FRANK.VOC` and `JENNY.VOC`. The two characters' voice
files follow the patterns `fr%d_%d.voc` and `je%d_%d.voc`. Descriptions and
narration use `sp%d.voc`.

`READ.ME` gives the mouse as the main control. F1 opens help, F4 the
inventory and F5 the ten named save slots (`crazy0.sav` through
`crazy9.sav`). The keys `s`, `d` and `t` control sound, speech and text
speed. Alt+Q quits.

## From the bank to the circus

Frank and Jenny want an EC card for the trip. Cash, the Sparkasse clerk,
opens an account and gives them the card and a PIN. They must memorize the
number and destroy the slip. The ATM needs the card, and the card needs the
number. A balance inquiry follows. Forgetting the PIN means replacing the
card.

An examine line names Düsseldorf. Cash follows the pair from city to city,
first to Luxembourg and then to Paris. A man with a huge nose and horn-rimmed
glasses changes D-Mark into francs. A church tower turns pink. The newspapers
trace the pink painter through Düsseldorf, Luxembourg, Paris and Copenhagen,
and show the pink Eiffel Tower. A line about a nearby bistro identifies Paris.

In town the pair visit the Sparkasse and its ATM, the Tante-Emma-Laden
(batteries, a receipt, sweets and free tickets) and the car rental office.
The descriptions mention a 1974 convertible, a red motorcycle in a no-parking
zone, a parking ticket and a newspaper. The circus is in the distance.
The invitation to come inside mentions a rehearsal in the ring and a wagon
with a letterbox.

Theft, sabotage and death threats bring the investigation to the circus.
Serge and Sabrina hire the pair as replacement helpers. The troupe is on a
European tour, so the two get their trip after all. One takes the role of
“Watson” in the office. They move into the helpers' wagon.

## Serge's briefing

| Person | Place in the troupe |
| --- | --- |
| Serge | The director loves the circus. His livelihood depends on this first tour. |
| Sabrina | Serge's girlfriend organizes the circus. He mentions flowers and a song. |
| Bluff | Magician |
| Don Castillo | Animal tamer. Nobody is to call his “lions” pigs. |
| Pico and Rico | Clowns |
| Viktor, Vladimir and Vanessa | The Vladders, impoverished Transylvanian nobility with a castle and a pet that eats flies |
| Alfred | A pensioner who supplies the music |
| Gerda | Cook, known for her apple strudel |

The descriptions mention the ring, the box office, the poster, the wagons
and the kitchen. Alfred's popcorn machine stands in the fore-tent. Other
destinations include the Vladders' “castle” and the generator (`reine saftbar`).

## The evidence board

Cash explains the `Alibi-Board` on the left in the helpers' wagon. The
events run across the top, each with a face. Photos and objects share a pool.
The player chooses a suspect and **two clues** — two photos, two objects or
one of each. The hand cursor puts the clues on the evidence fields. After
OK, a green lamp means the answer is right and a red lamp means it is wrong.
Clearing a suspect is easier than proving guilt. Cleared suspects and unused
objects leave the board.

Cash's example begins with a ghostly voice on Serge's walkie-talkie.
Someone buys the batteries at Tante Emma. Comparing the time on the receipt
with a photo of Serge rules him out as the buyer. Other lines describe a
pinboard for sorting clues and a Polaroid camera (`deine sofortbildkamera`).

## The tour and the minigames

The ring announcer calls `manege frei` and introduces Don Castillo and
his skateboarding “lions,” then Pico and Rico, Bluff and the three flying
Vladders. Between shows the pair move among the town, circus grounds
and wagons, talking, examining objects and using the inventory and board.
Late in the evening the circus moves to the next city. The next morning
the hunt resumes.

The dialogue and recap link the following incidents. The player can
enter minigames that run as separate LE programs and return to the adventure.
`CRAZY.EXE` names their directories, executables or `.tok` files.

- **Castillo and the tickets.** The frightened pigs escape. All three have
  to be caught on the grounds. No tickets sell despite Vladimir's giant
  poster on display, raising suspicions of sabotage.
- **Alfred.** The popcorn machine breaks down. The player receives
  instructions to watch and experiment (`sub4`, `popcorn.tok`, `mplay.exe`).
- **Gerda.** Her strudel goes missing or turns up laced with castor oil.
  The performers are too sick to go on. The pharmacist and an anti-ricinus
  pastille figure in the remedy. Gerda distributes the antidote in another
  strudel (`sub5`, `strudel.tok`).
- **Vladimir.** A zipper in his forehead gives access to his brain. The
  dialogue distinguishes the spare from the missing real brain and mentions
  a frog brain in its place. The maze of brain folds points to `sub1`,
  `vladder.exe`, whose linker map names a path search.
- **Bluff.** The dialogue links the magician to the pink landmarks,
  including the Eiffel Tower, and a sticky pink brush. Someone sabotages
  his nine-box trick during rehearsal. Remembering the boxes fits the
  nine objects and doors of `sub3`, `memory.exe`.
- **Pico and Rico.** Their lines include a lisp (`fff`) and a gift subscription
  to a butcher's magazine for Castillo. A stolen gold tooth leaves one clown
  unable to speak for the show.
- **The ring.** Someone puts pepper in the “lion” feed and throws termites
  into the ring.
- **The generator and the shrinking machine.** The generator has its own
  game (`sub6`, `generato.tok`). In Viktor's room the player shrinks
  (`sub8`, `mini.tok` or `minif.tok`, with Jenny and Frank sprite sets).
- **The threat.** A letter promises hell on earth unless the troupe
  ends the tour immediately. The player finds a diagram of the tent's
  collapse and shows it to Serge.

The program also launches `sub2`, `puzzle.exe`, and `sub7`, `mmind.exe`.
The dialogue names neither a sliding puzzle nor a Mastermind game, so
the text alone cannot place these two launches in the sequence.

## The unmasking

One examine line addresses the saboteur (`dein letztes stündlein`).
The cutscene lines occur in this order in the executable.

1. The antidote strudel from the kitchen saves the evening performance.
2. The shrinking machine operates in Viktor's room.
3. Someone pushes the termite tank into the ring. The “lions” flee.
4. The smell of a ballet shoe overcomes the saboteur. The culprit is
   tied up and taken to the director's wagon.
5. Sabrina's father attends the unmasking.

The saboteur's first-person confession starts with money and a failed
kidnapping. It continues with the ghost voice, termites, poster, castor oil
strudel and pepper, then stolen teeth and brains. The threat letter and
generator serve to frame others. A real kidnapping and the tent-collapse
diagram close the account.

Sabrina's father admits paying a member of the troupe to persuade her to
leave. He never expects the sabotage to endanger lives. He offers to fund
the troupe. The [credits](README.md#credits) follow.

## Scene palettes

The first table in object 2 has 16-byte records, `uint16 id` followed by
`char pal[14]`. It associates IDs 1–49 with palettes. The place names above
come from dialogue and descriptions. The records carry no room names.

| IDs | Palette |
| ---: | --- |
| 1–4 | `loc01.pal` … `loc04.pal` |
| 5–9 | all `loc05.pal` |
| 10–44 | `loc06.pal` … `loc40.pal` |
| 45 | `loc10.pal` again |
| 46 | `loc01.pal` again |
| 47 | `abfrage.pal` |
| 48 | `loc45.pal` |
| 49 | `umzug.pal` |

`CIRCUS.BMS` holds 63 images of 320×200 pixels. They include menus,
inventory and cutscenes as well as the scenes in the table.

## See also

- [Game logic](../../engine/logic.md) — how the program handles room actions
- [Minigames](children/README.md) — the programs in `SUB1` through `SUB8`
- [Executables](../../formats/executables.md) — the main program and its children
- [Configuration and saves](../../formats/configuration-and-saves.md) — shortcuts

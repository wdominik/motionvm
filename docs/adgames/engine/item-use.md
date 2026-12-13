[← Documentation index](../README.md)

# Item use and dialogue setup

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

`0x13E78` takes an item ID in EAX. The ID doubles as an extra cursor.
The routine sets `[0x68EE1]=1` and `[0x68EE2]=item` and searches a
binary tree of comparisons on ESI. Most branches call `0x16D24` and
then fill in the scene fields from `0x6973E` onward. Other branches
play a single line or start a minigame.

At the Sparkasse, the warden uses item 7 and slot 9 uses item 8.
Looking at an inventory item uses `sp%d.voc` with `item+0x0F` at
`0x19270`.

## Starting a scene

The prologue at `0x13E78` sets the dialogue lock and scene ID, resets
both dialogue deadlines, the line index and the current voice number
(`D[68EEA]`), then calls `0x13C90`. The separate voice-in-progress
dword `D[68EDA]` survives. A scene can therefore start while the
previous voice is still playing.

Except in room 47, `0x13C90..0x13D45` places the protagonist's head
objects `+3,+7,+8,+9,+10` in order at the current walk coordinates.
For each object `0x17B60` updates the signed coordinate words in the
type slots up to the first original x coordinate of −1 or 30 entries.
Neither routine shows the objects.

`0x13C90` saves EBX, EDX and EBP. Its five calls to `0x17B60` preserve
ECX, ESI, EDI and EBP. Only EAX is unspecified on return to the setup
caller.

At `0x16D24..0x16D95` a nonzero speech dword releases the current XMI
sequence and its allocation. Setup leaves the digital sample alone.
The first line can replace it later at `0x127D0`. Setup sets the
walker-visible byte `[0x69738]=1`, clears `[0x69739]` and stores EAX
(the actor), EDX, EBX and ECX at `[0x6973A]`, `[0x69746]`, `[0x69752]`
and `[0x69762]` respectively.

| Parameter | Operand |
| --- | --- |
| Saved actor | `D[6973A]` |
| Player talking/listening sprites | `D[69746]`, `D[69752]` |
| Player color | `D[69762]` |
| NPC idle pair | `D[6973E]`, `D[69742]` |
| NPC talking pair | `D[6974A]`, `D[6974E]` |
| NPC listening pair | `D[69756]`, `D[6975A]` |
| NPC color | `D[69766]` |
| Script line count | `D[6975E]` |
| Keep-walker byte | `D[69739]` |

## Setup calls

There are 102 `cmp esi` instructions in the tree and 72 calls to
`0x16D24`. The last comparisons before the calls identify 30 distinct
item IDs. Other comparisons test ranges or lead to branches without
a setup call. The table gives the item where the comparison identifies
one, the register arguments and the writes following the call. A dash
leaves a value unspecified or indicates no further writes in that row.
Zero is an explicit value.

| Item | Call site | EDX | EBX | ECX | Subsequent writes |
| ---: | --- | ---: | ---: | ---: | --- |
| 2 | `0x1488d` | 9 | 2 | 167 | — |
| 3 | `0x166c7` | 8 | 1 | 167 | `0x6975e`=16 |
| 3 | `0x1674a` | 8 | 1 | 167 | — |
| 4 | `0x161d7` | 8 | 1 | 167 | `0x6975e`=11 |
| 5 | `0x1685e` | 9 | 2 | 167 | — |
| 6 | `0x15711` | 9 | 2 | 167 | — |
| 7 | `0x14928` | 9 | 2 | 167 | — |
| 7 | `0x1584f` | — | — | 167 | `0x6973e`=87, `0x69742`=86, `0x6974a`=85, `0x6974e`=87, `0x69756`=87, `0x6975a`=0, `0x6975e`=6, `0x69766`=208 |
| 8 | `0x14580` | 9 | 2 | 167 | — |
| 8 | `0x145f6` | 0 | 83 | 167 | `0x6973e`=73, `0x69742`=0, `0x6974a`=76, `0x6974e`=0, `0x69756`=73, `0x6975a`=0, `0x6975e`=4, `0x69766`=215 |
| 13 | `0x149c2` | 9 | 2 | 167 | `0x6975e`=7 |
| 15 | `0x14a4d` | 8 | 1 | 167 | `0x6975e`=14 |
| 19 | `0x14c17` | 9 | 2 | 167 | `0x6975e`=3 |
| 21 | `0x14caf` | 9 | 2 | 167 | `0x6975e`=2 |
| 21 | `0x14d24` | 9 | 2 | 167 | `0x6975e`=3 |
| 24 | `0x144a4` | 0 | — | 167 | `0x6973e`=89, `0x69742`=0, `0x6974a`=91, `0x6974e`=90, `0x69756`=89, `0x6975a`=0, `0x69766`=208 |
| 37 | `0x14e26` | 0 | — | 167 | `0x6975e`=3 |
| 41 | `0x15060` | 9 | 2 | 167 | `0x6975e`=4 |
| 45 | `0x143ab` | — | — | 167 | `0x6973e`=82, `0x69742`=0, `0x6974a`=81, `0x6974e`=0, `0x69756`=82, `0x6975a`=0, `0x69766`=208 |
| 49 | `0x153d2` | — | — | 167 | `0x69742`=0, `0x6974e`=0, `0x6975a`=0, `0x6975e`=12, `0x69766`=239 |
| 53 | `0x155ce` | 8 | 1 | 167 | `0x6975e`=13 |
| 53 | `0x1564b` | 89 | 87 | 167 | `0x6973e`=81, `0x69742`=88, `0x6974a`=82, `0x6974e`=88, `0x69756`=81, `0x6975a`=88, `0x6975e`=1, `0x69766`=208 |
| 59 | `0x157ce` | — | — | 167 | `0x6973e`=101, `0x69742`=80, `0x6974a`=81, `0x6974e`=101, `0x69756`=101, `0x6975a`=0, `0x69766`=208 |
| 64 | `0x158dc` | — | — | 167 | `0x6973e`=87, `0x69742`=86, `0x6974a`=85, `0x6974e`=87, `0x69756`=87, `0x6975a`=0, `0x69766`=208 |
| 69 | `0x1598d` | 9 | 2 | 167 | `0x6975e`=8 |
| 74 | `0x14258` | — | — | 167 | `0x6973e`=85, `0x69742`=0, `0x6974a`=84, `0x6974e`=92, `0x69756`=85, `0x6975a`=0, `0x69766`=208 |
| 86 | `0x16097` | 8 | 1 | 167 | `0x6975e`=8 |
| 93 | `0x1416c` | 8 | 1 | 167 | — |
| 99 | `0x16382` | 7 | 93 | 167 | `0x6975e`=6 |
| 105 | `0x1663e` | 9 | 2 | 167 | — |
| 117 | `0x14074` | 8 | 1 | 167 | — |
| 128 | `0x16903` | 7 | 2 | 167 | `0x6975e`=8 |
| 128 | `0x16986` | 9 | 2 | 167 | `0x6975e`=11 |
| 134 | `0x16bae` | 8 | 1 | 167 | `0x6975e`=6 |
| 149 | `0x1472a` | 9 | 2 | 167 | — |
| 222 | `0x15e3e` | 9 | 2 | 167 | `0x6975e`=3 |
| — | `0x14680` | 93 | 92 | 167 | `0x69739`=1, `0x6973e`=73, `0x69742`=0, `0x6974a`=76, `0x6974e`=0, `0x69756`=73, `0x6975a`=0, `0x6975e`=20, `0x69766`=215 |
| — | `0x147a6` | 0 | 88 | 167 | `0x6973e`=87, `0x69742`=0, `0x6974a`=88, `0x6974e`=0, `0x69756`=87, `0x6975a`=0, `0x69766`=215 |
| — | `0x14ada` | 8 | 1 | 167 | `0x6975e`=17 |
| — | `0x14b65` | 8 | 1 | 167 | `0x6975e`=7 |
| — | `0x14d9d` | 0 | 84 | 167 | `0x6973e`=90, `0x69742`=0, `0x6974a`=89, `0x6974e`=91, `0x69756`=88, `0x6975a`=91, `0x69766`=208 |
| — | `0x14ebb` | 10 | 3 | 167 | `0x6975e`=5 |
| — | `0x14f2b` | 0 | 102 | 167 | `0x6975e`=3 |
| — | `0x14fa4` | 0 | 85 | 167 | `0x6973e`=81, `0x69742`=0, `0x6974a`=82, `0x6974e`=83, `0x69756`=81, `0x6975a`=0, `0x69766`=208 |
| — | `0x150f0` | 8 | 1 | 167 | `0x6975e`=4 |
| — | `0x15172` | 8 | 1 | 167 | `0x6975e`=5 |
| — | `0x1524e` | 9 | 2 | 167 | `0x6975e`=9 |
| — | `0x152c7` | 208 | 91 | 167 | `0x6973e`=84, `0x69742`=85, `0x6974a`=83, `0x6974e`=85, `0x69756`=84, `0x6975a`=85, `0x69766`=239 |
| — | `0x15460` | 8 | 1 | 167 | `0x69739`=1, `0x6973e`=84, `0x69742`=85, `0x6974a`=83, `0x6974e`=85, `0x69756`=84, `0x6975a`=85, `0x6975e`=5, `0x69766`=239 |
| — | `0x154ee` | 8 | 1 | 167 | `0x6973e`=38, `0x69742`=0, `0x6974a`=45, `0x6974e`=0, `0x69756`=38 |
| — | `0x1553c` | 44 | 37 | 167 | `0x6973e`=2, `0x69742`=0, `0x6974a`=9, `0x6974e`=0, `0x69756`=2, `0x6975a`=0, `0x6975e`=5, `0x69766`=224 |
| — | `0x15a1a` | 8 | 1 | 167 | `0x6975e`=8 |
| — | `0x15a9c` | 8 | 1 | 167 | — |
| — | `0x15c04` | 10 | 3 | 167 | `0x6975e`=19 |
| — | `0x15c91` | 9 | 2 | 167 | `0x6975e`=7 |
| — | `0x15d11` | 9 | 2 | 167 | `0x6975e`=34 |
| — | `0x15d8f` | 85 | 208 | 167 | `0x6973e`=84, `0x69742`=0, `0x6974a`=85, `0x6974e`=0, `0x69756`=84, `0x6975a`=0, `0x69766`=208 |
| — | `0x15ed3` | 9 | 2 | 167 | `0x6975e`=10 |
| — | `0x15f73` | 104 | 103 | 167 | `0x6973e`=90, `0x69742`=97, `0x6974a`=89, `0x6974e`=97, `0x69756`=90, `0x6975a`=97, `0x6975e`=13, `0x69766`=208 |
| — | `0x16002` | 8 | 1 | 167 | — |
| — | `0x1612a` | 8 | 1 | 167 | `0x6975e`=19 |
| — | `0x16261` | 8 | 1 | 167 | `0x6975e`=3 |
| — | `0x162eb` | 7 | 90 | 167 | — |
| — | `0x16411` | 9 | 2 | 167 | `0x6975e`=3 |
| — | `0x16496` | 10 | 3 | 167 | `0x6975e`=9 |
| — | `0x16510` | 0 | 95 | 167 | `0x6973e`=85, `0x69742`=0, `0x6974a`=84, `0x6974e`=86, `0x69756`=85, `0x6975a`=0, `0x69766`=208 |
| — | `0x16593` | 0 | 95 | 167 | `0x6973e`=90, `0x69742`=0, `0x6974a`=91, `0x6974e`=92, `0x69756`=90, `0x6975a`=0, `0x6975e`=34, `0x69766`=208 |
| — | `0x167cf` | 8 | 1 | 167 | — |
| — | `0x16a05` | 8 | 1 | 167 | `0x6975e`=9 |
| — | `0x16aeb` | 8 | 1 | 167 | — |
| — | `0x16c38` | 8 | 1 | 167 | `0x6975e`=19 |
| — | `0x16cb8` | 32 | 2 | 167 | `0x6975e`=6 |

## Chapter 1 line counts

Scenes can share the setup call and differ in the count written at
`D[6975E]`. Scene IDs and addresses here are hexadecimal and counts
are decimal.

| Scene | Lines | Call to common setup | Count write |
| --- | ---: | --- | --- |
| `0x0D` | 4 | `0x14928` | `0x14983` |
| `0x0E` | 5 | `0x14928` | `0x14983` |
| `0x09` | 3 | `0x14580` | `0x1482B` |
| `0x0A` | 4 | `0x14580` | `0x14658` |
| `0x0B` | 4 | `0x14580` | `0x14658` |
| `0x0C` | 5 | `0x14580` | `0x1558A` |
| `0x15` | 3 | `0x14C17` | `0x14C69` |
| `0x16` | 9 | `0x14C17` | `0x16B6B` |
| `0x4B` | 8 | `0x14258` | `0x156C1` |
| `0x47` | 8 | `0x1598D` | `0x159A3` |
| `0x34` | 40 | `0x152C7` | `0x1538E` |

## Running the dialogue

The runner at `0x19BD4..0x1A114` reads the **full signed speech
dword**. Voice pacing at `0x19C24..0x19C7C` requires both nonzero speech
and nonzero voice status. While a sample plays, both deadlines become
`ticks+25`. When it ends, the runner clears the voice status and mouth
deadline and sets the line deadline to `ticks+6`. This six-tick delay
also applies to a voice already playing when the scene starts.

For each new line `0x19FD9` reads the current subtitle width byte
`D[68F82]`. The width can change between lines. The signed `JGE` at
`0x1A00E` suppresses subtitles for speech values of at least 2.

At `0x1A02E` nonzero speech selects `0x8235` for both timing amounts.
With speech zero, the program initializes both amounts to zero,
decrements the speed **byte** and branches if the unsigned result is
above 3.

| Speed byte before decrement | Timing amounts |
|---:|---|
| 1 | `(15,10)` |
| 2 | `(50,40)` |
| 3 | `(100,70)` |
| 4 | `(3,2)` |
| Other | `(0,0)` |

The channel receives the text with the old seed before the program
assigns the next seed. The voice-number-99 branch at `0x1A0AE..0x1A0F5`
distinguishes a speech dword of exactly 1 from every other nonzero
value. The shared sample helper sets the deadlines on a failed load.
At `0x1A0FD..0x1A103` the line index advances before the call that
clears the narrator.

## Ending a dialogue

Teardown at `0x16DD0..0x16FB6` leaves the digital sample playing.
It performs the following operations in order.

1. Clear channel 1 through its first NUL and rearm the existing seed.
2. Set idle to `ticks+150`. Clear the line index, scene, dialogue lock,
   attention byte and voice status.
3. Hide the heads, restore the saved actor and idle sprites by writing
   the drawn fields directly, then clear the stored head IDs.
4. Restart room music if speech is nonzero.

The current voice number, line count, colors and channel bytes after
the first NUL survive. The music loader compares the full sound dword
with 2 using signed `JL` at `0x1277F..0x12786`. Teardown uses the same
signed dword to set the mixer enable. The location music table has
44 entries. The helper indexes a stack copy without a bounds check.

The stores at `0x16E2E` and `0x16E52` clear the drawn words of the
player's talking head and the first NPC talking head even for ID 0.
Only the later secondary head operations guard against zero. The
following setups pass zero.

| Field | Scene IDs, hexadecimal |
| --- | --- |
| Player talking head | `19,1A,1C,1D,1E,1F` |
| First NPC talking head | `17,5D,65,66,80,81,82,83,89,8E` |

These include the ring scenes in room 13 and the hat scenes in room 39.
In rooms 0, 12, 13 and 39 object 0 starts with type 0 and drawn 0,
so the write often has no visible effect. Type and drawn values persist.

### Escape and the EC card

The opening loops at `0x1A8B6..0x1A8F9` and `0x1ACB5..0x1ACF8` stop
the sample, try the empty sample name if the sound dword is nonzero
and only then call teardown. The world Escape branch has the same
sample behavior at `0x18154..0x181A4`.

The second opening loop grants the EC card **after** teardown at
`0x1ACFD..0x1AD1F`. The ordinary grant on line 2 of scene 1 at
`0x19FB1..0x19FD3` and the Escape grant set the item byte only when
it is zero. Nonzero values, including 2 and 255, survive. Both paths
then select cursor 43.

## Scenes outside the ordinary selectors

The executable contains setup and dialogue records for six more
conversations about lion feeding, a storage box, a video shop and
helpers. The records are 10 bytes each, with speaker bytes and
pointers to CP437 text. The following tables use hexadecimal IDs,
addresses, colors and sprite values. Line counts are decimal.

| Scene | Setup leaf | Count assignment | Lines | Runner call | Text table | NPC prefix | Raw voice ID |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 55 | `0x15FD5` | `0x16B6B` | 9 | `0x1B591` | `0x84B18` | `ca` | 55 |
| 56 | `0x15FD5` | `0x14658` | 4 | `0x1C094` | `0x84B74` | `ca` | 56 |
| 87 | `0x16AB0` | `0x156C1` | 8 | `0x1C517` | `0x85F68` | `hi` | 87 |
| 97 | `0x145D2` | `0x14658` | 4 | `0x1C625` | `0x8637C` | `ca` | 98 |
| 98 | `0x145D2` | `0x1558A` | 5 | `0x1C63D` | `0x863A4` | `ca` | 99 |
| A0 | `0x145D2` | `0x14BB5` | 7 | `0x1C69D` | `0x86564` | `ca` | 9D |

For `97`, `98` and `A0` the dword jump table at `0x13D48` selects the
count by `scene - 0x92`. Its entries are offsets relative to the code
object's base. The selected instructions determine the counts
independently of the adjacent text.

All six use the ordinary prologue and runner. Each calls `0x16D24` with
the room's saved actor, player color `A7` and protagonist-relative head
indices, then writes absolute NPC sprite IDs.

| Scenes | Player talk/listen offsets | NPC idle A/B | NPC talk A/B | NPC listen A/B | NPC color |
| --- | --- | --- | --- | --- | --- |
| 55,56 | 8 / 1 | 5B / 0 | 5C / 5E | 5B / 0 | D0 |
| 87 | 8 / 1 | 54 / 56 | 53 / 56 | 54 / 56 | D0 |
| 97,98,A0 | 9 / 2 | 49 / 0 | 4C / 0 | 49 / 0 | D7 |

### Which scenes the callers select

The code contains **134** relative calls to `0x13E78`. Following the
incoming branches, including joins and possible entries through
relocated pointers, gives **139** constant scene values. Ten joins
allow multiple values at one call. Reading only the nearest immediate
would miss scenes `36`, `3C`, `51` and `86`, among others.

Only `0x1713E` has a nonconstant argument. At `0x17139` it reads the
scheduled-scene dword `D[68F84]`. Of ten exact references in the
initialized code, nine write it. The values are `0`, `1`, `96`, `99`,
`9A`, `9D` and `A1`. None selects the six scenes above. The bank call
at `0x1CBA6` copies ESI, but the preceding branch `0x1CAD1..0x1CAD4`
requires ESI to equal 5. None of the 15 204 LE fixups takes the address
of `0x13E78` for an indirect call.

Together the direct calls and scheduled values account for **144 of
151** runner IDs. The seven exceptions are those six scenes and scene
`92`. This limit applies to the selectors in the executable. The save
loader can replace the containing state block, and the count does not
cover corrupt state, calculated indirect addresses or external code.

### Speech files

The shipped catalogs contain all the required NPC and player files for
scenes `55`, `56` and `87`, respectively 12, 5 and 11 distinct files
including both `fr` and `je` variants. Voice number 99 continues a
subtitle without requesting a VOC.

Scenes `97`, `98` and `A0` have valid text. Their voice IDs produce
decimal filename numbers 152, 153 and 157. All 6, 7 and 10 distinct
requests respectively are absent from `DIALOG.NDX`, `SPEECH.NDX` and
`FILES.NDX`. None of those catalogs contains the same numbers with
another prefix.

## Open questions

What is not yet known about item use is recorded in the
[open questions](../open-questions.md#the-program).

## See also

- [Inventory](inventory.md) — item and cursor selection
- [Dialogue](dialogue.md) — speaker changes at the end of a scene
- [Text and speech](text-and-speech.md) — channel timing and samples
- [Opening](../games/crazy/opening.md) — the two conversations at the bank

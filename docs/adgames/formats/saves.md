[← Documentation index](../README.md)

# Save files and shared state

*Crazy Circus (1995) — `CRAZY.EXE`, read from the load and save routines and measured over the shipped files ([conventions](../README.md#addresses)).*

A save begins with the cursor and location and ends with 50 walk records.
The program opens `c:\crazy-cd\%s` in `rb` or `wb` mode and transfers
blocks of memory at their little-endian widths, even at unaligned file
offsets. There is no header, version, checksum, compression or record-size
prefix. The names the player gives the saves live in a separate file.

## File layout

Each row is one `fread` or `fwrite` item. The font loop makes four calls
of 80 bytes each. Every call must return one item. Otherwise the routine
closes the file and returns zero. A short read can leave earlier blocks
changed in memory, and a failed write can leave a truncated file. The
loader accepts trailing bytes.

| File offset | Bytes | Memory | Content |
| --- | ---: | --- | --- |
| `0x00000` | 4 | `D[32F90]` or `D[32F8C]` | Saved menu cursor or active cursor DWORD |
| `0x00004` | 4 | `D[6971C]` | Location DWORD |
| `0x00008` | 160 740 (`0x273E4`) | `D[5EB8]` | 893 sprite types × 180 bytes |
| `0x273EC` | 21 560 (`0x5438`) | `D[2D29C]` | 49 object rows × 440 bytes |
| `0x2C824` | 3 528 (`0xDC8`) | `D[50F0]` | 49 hotspot rows × 72 bytes |
| `0x2D5EC` | 107 (`0x6B`) | `D[697EC]` | Cursor/item enable bytes |
| `0x2D657` | 1 184 (`0x4A0`) | `D[69978]` | Four subtitle channels × 296 bytes |
| `0x2DAF7` | 80 (`0x50`) | `D[69E18]` | Font slot 0 filename header |
| `0x2DB47` | 80 (`0x50`) | `D[69E18+0x2156]` | Font slot 1 filename header |
| `0x2DB97` | 80 (`0x50`) | `D[69E18+2*0x2156]` | Font slot 2 filename header |
| `0x2DBE7` | 80 (`0x50`) | `D[69E18+3*0x2156]` | Font slot 3 filename header |
| `0x2DC37` | 952 (`0x3B8`) | `D[68ED0]` | Flags, options, and aliased globals |
| `0x2DFEF` | 1 300 (`0x514`) | `D[32960]` | **50** walk rows × 26 bytes |
| `0x2E503` | — | — | End of file written |

The table boundaries account for the full length of each block in memory.

- `0x50F0 + 0xDC8 = 0x5EB8`, the first sprite type.
- `0x5EB8 + 0x273E4 = 0x2D29C`, the first object row.
- `0x2D29C + 0x5438 = 0x326D4`, the cursor-image table.
- `0x32960 + 0x514 = 0x32E74`, the next framebuffer flip variable.

The object block ends exactly after 49 rows. The walk block includes a
fiftieth row and every row's reserved byte at `+1`. At startup the game
updates only the first 49 rows, leaving row 49's current pose and reserved
byte alone. Its initial 26 bytes at `0x82E5A` are
`020000000000640000006b00000000000000640000006b000000`. The selector
is 2 and the reserved byte is zero. Both the default and current actor
are 0 and both positions are (100, 107). The extra record alone does
not establish a playable location 49.

## Routines and pointers

| Routine | Range, end exclusive |
| --- | --- |
| Load | `0x134C8..0x13747`, final RET at `0x13746` |
| Save | `0x13748..0x13986`, final RET at `0x13985` |
| Slot label and save | `0x13998..0x13B47` |
| Slot-name index I/O | `0x12310..0x123B8` |
| F5 menu | `0x12A14..0x12E61` |
| F5 commands | `0x18704..0x18816` |
| F5 keyboard gate | `0x17FDC..0x17FFE` |
| Font reloader | `0x405C0..0x4078C` |
| Channel setters | `0x40E7C..0x40FEC` |

The animation reset at `0x13988` is a separate routine. The 22 pointer
fixups identify the memory blocks used by the save and load instructions.
For example, the channel write at `0x138AD` has operand `0x69978` and
fixup `0x138AE`. The channels at `D[69978]` occupy uninitialized storage
at `0xB9978`. Reading address `0x69978` in the file image would pick up
unrelated initialized data.

## Slots, labels and cursor

The ten filenames `crazy0.sav` through `crazy9.sav` occupy 16-byte rows at
`D[32EE6]`. The labels at `D[32E78]` occupy **11-byte** rows initialized
to `<empty>` followed by zeros. The 110 bytes in `C:\CRAZY-CD\SAVED.FIL`
are exactly these labels. The reader is `0x12364` and the writer `0x12310`.

F5 returns at `0x17FDC` if dialogue lock `D[68EE1]` is nonzero. On entry
the menu saves the cursor in `D[32F90]` and selects cursor 2. On exit it
restores the saved cursor and writes −1 back to `D[32F90]`. The inventory
loop keeps its own copy on the stack.

A save takes the cursor from `D[32F90]` when that signed DWORD is
nonnegative, otherwise from the active cursor `D[32F8C]`. A load tests the
**current** `D[32F90]`. If nonnegative it reads into that field and copies
the value to the active cursor at `0x13530..0x1353A`. Otherwise it reads
straight into the active cursor.

The [menu](../engine/save-menu.md) uses `MENU.BMS`, bitmap data and the
font slots. It updates channel countdowns and displays the menu while the
room frame handler is suspended. Mouse release dispatches the action.
Five slots are visible at once. Scrolling limits `first_visible` to 0–5,
and the command selects `first_visible + command - 0x6C`.

At `0x18777` the save command calls `0x13998` for both label entry and the
save itself. The routine accepts up to ten bytes, handles Backspace and
cancels on Escape. Enter requires a nonempty label. On acceptance it
copies the NUL-terminated label, calls `0x13748` at `0x13B2C`, calls
`0x12310` and sets the menu exit flag without checking either result.
The load command at `0x1879D` also sets menu exit even when the loader
returns zero.

## Subtitle channels and fonts

Each 296-byte channel holds 256 text bytes in the game's encoding followed
by ten DWORDs.

| Offset | Field |
| --- | --- |
| `0x000..0x0FF` | NUL-terminated text and the remaining bytes of the buffer |
| `0x100` | Glyph color, low byte used for drawing |
| `0x104` | Glyph parameter |
| `0x108` | Outline parameter |
| `0x10C` | Font slot, set by `0x40F10` |
| `0x110` | Countdown seed |
| `0x114` | Remaining countdown |
| `0x118/0x11C` | X and Y coordinates |
| `0x120` | Wrap width |
| `0x124` | Centering and style |

The setter at `0x40E7C` resets the countdown from the seed and copies text
through the first NUL. Clearing the text does the same with an empty
string. The bytes after the NUL survive. In the game's save files,
channel 1 can look empty and still contain three digits of the previous
PIN.

A font slot in memory spans `0x2156` (8 534) bytes. Its 80 filename bytes
precede three header words, 256 widths and 256 glyph slots of 32 bytes
each. Only the name goes into the save. On load a nonzero first byte
causes `0x405C0(slot, name)` to reload the external file immediately,
before the next name or the flags and walk blocks. An empty name leaves
the existing glyphs in memory. The font loader reports missing or truncated
files, but the save loader ignores its result.

All four fonts ship with the game. `CRAZY1.FNT`, `CRAZY2.FNT` and
`CRAZY3.FNT` are byte-identical with height 11. A channel can also select
the distinct fourth font, `CRAZY4.FNT`, with height 9.

## Fields inside the flags block

Offsets are relative to `D[68ED0]` at file offset `0x2DC37`. The program
saves all 952 bytes together, including padding and bytes of unknown use.

| Flag offset | Operand | Bytes | Use |
| --- | --- | ---: | --- |
| `0x02` | `D[68ED2]` | 4 | Sound and music mode |
| `0x06` | `D[68ED6]` | 4 | Speech and text mode |
| `0x0A` | `D[68EDA]` | 4 | Dialogue voice start status (raw DWORD) |
| `0x0E` | `D[68EDE]` | 1 | Text speed |
| `0x0F` | `D[68EDF]` | 1 | Debug flag |
| `0x10` | `D[68EE0]` | 1 | Chapter |
| `0x11` | `D[68EE1]` | 1 | Dialogue lock |
| `0x12` | `D[68EE2]` | 4 | Dialogue item |
| `0x16` | `D[68EE6]` | 4 | Dialogue line cursor |
| `0x1A` | `D[68EEA]` | 4 | Current dialogue voice |
| `0x1E` | `D[68EEE]` | 4 | Actor swap |
| `0xAE` | `D[68F7E]` | 4 | Absolute scheduled deadline |
| `0xB2` | `D[68F82]` | 1 | Dialogue width and state |
| `0xB4` | `D[68F84]` | 4 | Scheduled scene |
| `0x1E2` | `D[690B2]` | C-string | Account name, including the region up to the next field |
| `0x232` | `D[69102]` | 4 | Object ID base |
| `0x236` | `D[69106]` | 4 | Sprite placement base |
| `0x23A` | `D[6910A]` | 4 + NUL | Four ASCII PIN bytes and terminator |
| `0x240` | `D[69110]` | 4 | Signed account balance |
| `0x244` | `D[69114]` | 4 | Signed pending deposit |

The account name has 80 bytes before the object base. The input check at
`0x1A45C` rejects a length **greater than 15** before appending, allowing
a sixteenth byte. The append at `0x1A4E1` writes no explicit trailing NUL.
The save-slot label has a separate input routine and limit.

Room 19 and every other caller use the same four bytes at `0xB4..0xB8`
(end exclusive) for the scheduled scene. The deadline at `D[68F7E]`
stays an absolute DWORD across a load. There is no indication that the
loader adjusts it to the current clock.

[Foreign currency](../games/crazy/foreign-currency.md) belongs to the item
block. The currency test reads `D[69839]`, item byte `0x4D` at file offset
`0x2D639`, and a deposit clears that same byte. There is no second flag.

## Loading enters the room again

After the walk records, `0x13718` takes the loaded location. At `0x1371E`
the program polls the mouse through `0x40342`. The blocking call at
`0x13725` then enters the room through `0x11FA0`. Only when it returns
does `0x1372C` set the modal exit flag, followed by file close and success.

Room entry clears local deadlines, assigns the location, sets `D[68FA2]`,
empties channels 0–2, prepares the background and runs the room's entry
handler. It resets sprite frames, fades out, composes and displays the
page, loads the palette and fades in. Finally it clears `D[68FA2]` and
updates the animation clock. Objects, hotspots, timers, music and walk
poses can therefore differ from the values just read.

The file omits the tick counter `D[69964]`, frame indices `D[6962C]`, last
animation tick, most room timers, VGA and framebuffer contents, palette,
mixer handles, playback positions and ATM input buffer `D[69298]`. Each
survives until the loader or its caller changes it. Dialogue line tables,
sprite setup, line count and mouth and line deadlines also lie outside
the saved blocks.

## Open questions

What is not yet known about loading a save made during a conversation is recorded in the
[open questions](../open-questions.md#pictures-and-saves).

## See also

- [Departures](../departures.md#files) — the saves are kept apart from the game, and a failed write is reported
- [Saving and loading](../engine/saving.md) — the order of the transfers
- [Save menu](../engine/save-menu.md) — input and the order of the menu calls
- [Pixel overlay](../engine/pixel-overlay.md) — menu geometry
- [Foreign currency](../games/crazy/foreign-currency.md) — withdrawals and deposits

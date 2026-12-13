[← Documentation index](../README.md)

# Saving and loading

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../README.md#addresses)).*

A save is a 189 699-byte copy of selected parts of the running game. It carries
no header, version marker or checksum. Loading writes directly into those parts
of memory, so a failed load can leave the game partly changed.

## Cursor and read order

The writer at `0x13748` chooses the signed menu cursor `D[32F90]` if it is
nonnegative. Otherwise it writes the active cursor `D[32F8C]`. It writes the
save body alone. Extra bytes after that body in a file have no effect on a load.

The loader at `0x134C8` reads the following items in order.

1. Cursor and location.
2. Sprite types, object rows and hotspot rows.
3. All 107 item bytes and four subtitle channels.
4. Four font headers, each a separate 80-byte read.
5. The flags block, including padding, then 50 walk rows.

Each `fread` writes the available bytes before the loader checks its result. On
a short read, the prefix of the last item and all earlier items remain in
memory. The unread suffix keeps its old bytes. For example, reading just the
first two bytes of `0x01020304` over a balance of `0x11223344` leaves
`0x11220304` on this little-endian machine.

The cursor branch at `0x134FE` tests the menu cursor **before** the read. A
nonnegative value makes that DWORD the destination. Only a complete four-byte
read also changes the active cursor (`0x13530..0x1353A`). The loader never
repeats the sign test on the incoming bytes. With a negative menu cursor it
reads directly into the active cursor, so even a short read changes its low
bytes while the menu cursor stays negative.

## Reloading fonts and entering the room

After each complete font header whose first byte is nonzero, the loader calls
`0x405C0` before reading the next header, flags or walk rows. A short header
read overwrites only the prefix and skips the font call. An initial NUL leaves
glyph memory alone.

The font helper reads into fixed 32-byte glyph slots. A truncated font can
partly overwrite a slot before the helper reports an error. The save loader
ignores that return value, keeps the changed glyph bytes and continues with the
next save item.

Only after all save reads succeed does the program sample the mouse at `0x1371E`
and call the room loader `0x11FA0` at `0x13725`. The menu-exit flag is set at
`0x1372C` after the blocking entry and its fades return.

## Flags and field widths

| Offset in flags | Operand | Contents |
| --- | --- | --- |
| `0x0A` | `D[68EDA]` | Dialogue voice state, DWORD |
| `0x12` | `D[68EE2]` | Dialogue item, DWORD |
| `0x16` | `D[68EE6]` | Dialogue line cursor, DWORD |
| `0x1A` | `D[68EEA]` | Current dialogue voice, DWORD |
| `0x1E` | `D[68EEE]` | Actor swap, signed DWORD |
| `0xAE` | `D[68F7E]` | Absolute scheduled deadline, DWORD |
| `0x1E2..0x231` | `D[690B2]` | 80-byte account name, CP437 |
| `0x232` | `D[69102]` | Object base, signed DWORD |
| `0x236` | `D[69106]` | Placement base, signed DWORD |
| `0x23A..0x23D` | `D[6910A]` | Four PIN bytes |
| `0x240` | `D[69110]` | Balance, signed DWORD |
| `0x244` | `D[69114]` | Pending amount, signed DWORD |

The flags also hold the scheduled scene DWORD at `0xB4` and the sound and speech
option DWORDs. The deadline at `0xAE` stays absolute when loaded. The bytes
after the four PIN digits, including the terminator and padding, survive the
transfer. The whole name region travels with the save, including bytes after the
first NUL or all 80 bytes if there is no NUL.

Each of the four channel records keeps its raw text, bytes after the first NUL
and all ten DWORD fields, including signed parameters and the font index bit
pattern. Loading the text leaves the saved seed and countdown as they stand. The
walk data includes each row's reserved byte and the fiftieth row. Its presence
alone does not establish a playable location 49.

## Values written during play

| Address | Effect on saved data |
| --- | --- |
| `0x13BB5..0x13BF7` | Initialize all four channels with colors 13/9/1, seed 72, wrap 319 and centering 1 |
| `0x191FB` | Write the full DWORD 1 at flags offset `0xB8` after the opening |
| `0x1AD88..0x1ADA5` | Select cursor 6, below the first item ID 10, without granting item 6 |
| `0x17D23..0x17D68` | Grant an item only for an ID of at least 10 and a zero item byte. Select cursor 2 without granting item 2 |
| `0x128EF` | The line routine `0x128E4` compares the full signed speech DWORD with 2. Skipping subtitle output preserves the channel |
| `0x1768C..0x17704` | Speech-mode cycling reads and writes the full DWORD |
| `0x1F85B`, `0x206C3`, `0x2C60F` | Room 9 checks item `26` and rooms 10 and 23 check item `2A` for exactly 1 |

All 107 item bytes keep their full values. Pickup leaves nonzero bytes
unchanged. The inventory list scans only IDs 10 through 98, selecting bytes
equal to 1.

## State outside the save

The read leaves the current tick counter, animation frames and clock, room and
walk timers, ATM input, mouse and keyboard state, ordinary dialogue pointers and
unsaved deadlines in place. It also leaves the framebuffer, palette, mixer and
playback alone. The saved voice-state DWORD can change while the sample itself
continues to play. The room loader makes its own changes after a successful
read.

## See also

- [Save format](../formats/saves.md) — file blocks and offsets
- [Save menu](save-menu.md) — the menu cursor and return to the room
- [Fonts](../formats/fonts.md) — the packed glyphs on disk
- [Inventory](inventory.md) — item selection and pickup
- [Documentation index](../README.md) — the adgames family

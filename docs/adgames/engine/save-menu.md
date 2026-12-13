[← Documentation index](../README.md)

# The save menu

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../README.md#addresses)).*

The F5 handler at `0x17FDC..0x17FFE` checks the dialogue lock and
clears the current line (`0x128E4`) before opening the menu at `0x12A14`. The inventory
button calls `0x12A14` directly at `0x192EB`. The menu runs in its own
loop. The room stands still while subtitle channels continue to advance.

| Routine | Work |
|---|---|
| `0x12A14..0x12E61` | Set up the panel, process mouse and keyboard input, display the menu and return |
| `0x12618..0x12739` | Test the hitboxes in order and select a pressed image |
| `0x18704..0x18816` | Dispatch a command |
| `0x13998..0x13B47` | Edit the name and write the save and index |
| `0x40A10..0x40A90` | Measure and draw unwrapped text from raw bytes |

## The panel and the slot labels

On entry the menu takes the current tick for its local DWORD channel
clock before loading the images. The caller keeps its own clock. The
menu saves the incoming signed cursor DWORD in `D[32F90]` and selects
cursor 2.

The panel starts with the composed world without a cursor. The program
applies the nonzero pixels of `MENU.BTN` once at (160, 20) and keeps that
image for the duration of the menu. The transparent panel is 130×159
pixels in row order. The nine button images in `MENU.BMS` are in column
order, with positions given by signed word pairs at `0x82FBE`.

The ten labels at `D[32E78]` each occupy 11 bytes. The executable supplies
the defaults. The program reads 110 bytes from `SAVED.FIL` and keeps the
existing labels if the file fails to open. The ten save filenames have
their own 16-byte rows at `D[32EE6]`.

The five visible labels start at x = 185 and y = `54 + 10*r` for row
`r`. The selected label uses color 255 and the others 191. Both outline
arguments are signed `-1`. The text routine takes raw CP437 bytes through
the first NUL. Without a terminator in an 11-byte row, it reads into
the next row.

## One pass through the menu

The order at `0x12C65` matters when a command opens another screen or a
key closes the menu.

1. Sample the mouse. A press requires a previous mask of zero and a new
   nonzero mask with bit 0 set. Remember the hit command and image, and
   update the caller's previous mask. Even an Escape on the preceding
   pass leaves this poll in place.
2. Test the exit flag at `0x12C97`. If set, return before updating the
   channels or composing another image.
3. Advance the menu's local channel clock while it trails the game clock
   under signed `JL`. No room frame runs.
4. Restore the frozen panel, render the channels, select font slot 3 and
   draw the five labels. As long as the button mask stays nonzero, draw
   the remembered pressed image. Even a right-only mask suffices after
   the initial left press.
5. On a zero mask, dispatch the remembered command at `0x12D91`. Releasing
   outside the hitbox still runs the command. The press survives calls to
   help, name entry, loading, room entry and the quit routine.
6. Only when the command returns does `0x12D96..0x12DA0` clear the
   command and image. The menu then draws the cursor and displays the
   frame, even when the command sets exit.
7. Drain the keyboard. Escape sets exit. All other keys, including
   extended keys, are discarded. The next pass starts with the mouse.

## Hitboxes and commands

The hit tests include both ends of each range. The side and grid commands
are words at `0x82FB8` and `0x82FAC` respectively. Label hits have no
pressed image. The side images start at y = 54, 70 and 85, while their
hitboxes start at 54, 71 and 88.

| Hit group | Inclusive bounds | Commands in order |
|---|---|---|
| Five labels | x = 185–246, y = `54 + 10*r` through `62 + 10*r` | 108–112 |
| Three side buttons | x = 252–266, y = `54 + 17*r` through `70 + 17*r` | 104, 103, 105 |
| Two rows of three | 24×24 boxes on a pitch of 29 from (185, 108) | 99, 100, 102 / 107, 101, 106 |

The jump table at `0x186CC` selects the command.

| Command | Action |
|---|---|
| 99 | With a selection, edit the name and save. Set exit on return, even on cancellation. |
| 100 | With a selection, load the slot. Set exit when the helper returns, even on failure. |
| 101 | Set exit and call `0x3ECD0` with `eax=13` to quit. |
| 102 | Call the sound-mode routine `0x174DC`. |
| 103 | Set channel 0 colors to `(0xE0,0x99,0x80)` and open help page 0. |
| 104 | Scroll up if the first visible slot is greater than 0. Clear the selection only on a scroll. |
| 105 | Scroll down if the first visible slot is less than 5. Clear the selection only on a scroll. |
| 106 | Set exit. |
| 107 | Call the speech-mode routine `0x1762C`. |
| 108–112 | Select slot `first_visible + command - 108`. |

## Editing a name

The editor at `0x13998` starts empty, even for an occupied slot. The row
is the selected slot minus the first visible slot. The editor clears a
61×9 rectangle at x = 183 and the row's y, then draws the bytes at
x = 185 in color 255. A color-4 caret fills the two columns at the text
end plus 1 and plus 2. Its height is the signed word at `D[7026E]`, font
slot 3's last row index, plus 1.

The editor displays the result once and waits at `0x13A8C` for a nonzero
key. Hardware time and audio continue, but the wait performs no room
updates, channel catch-up, mouse polls or repeated redraws.

- Escape cancels without changing a label or writing a file. The parent
  command still closes the menu at `0x1878E`.
- Enter accepts a name if its first byte is nonzero. Empty Enter redraws.
- A signed key value of at least 32 appends its low byte if the length
  is below 10, followed by NUL. This preserves German CP437 characters.
- Backspace removes one byte from a nonempty name. Other nonzero keys,
  including negative extended keys, redraw with the text unchanged.

On acceptance the editor copies the name through the NUL into the selected
label row. Bytes after the NUL retain their old values. `0x13748` writes
the 189 699-byte save body. The separate index write takes all 110 label
bytes. The caller checks neither write result before closing.

## Cursors and nested returns

Hover at `0x18554..0x1856B` adds four to the cursor over an active
hotspot. Menu entry at `0x12A50..0x12A5F` saves that value. The save
routine at `0x1377E..0x13798` uses the saved cursor if it is nonnegative.
Moving the pointer between a load and a save can therefore change the
cursor in the file.

A successful load restores the saved fields and writes both the active
cursor and the menu's saved cursor at `0x13513..0x1353A`. Absolute
deadlines keep their saved values and clocks outside the save keep
running. The ordinary room-entry fades finish before the command sets
exit and returns to the cursor and display part of the menu loop.

Menu teardown restores the cursor from `D[32F90]` and writes `-1` there.
The inventory has its own saved cursor but shares the exit DWORD
`D[69734]`. When the menu returns to the inventory, the inventory closes
at `0x1313B` and restores its own cursor. Returning from the help page
instead resumes the menu.

## See also

- [Departures](../departures.md#files) — a failed write is reported
- [Save format](../formats/saves.md) — the body and the separate index
- [Saving and loading](saving.md) — the fields restored on room entry
- [Inventory](inventory.md) — the other caller and its cursor
- [Quitting](quitting.md) — the sequence behind command 101

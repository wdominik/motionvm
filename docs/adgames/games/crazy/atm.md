[← Documentation index](../../README.md)

# Location 45 — the ATM

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

Using the EC card (cursor `0x2B`) on hotspot 4 in the bank calls the
ATM through `0x1C6D0`. Location 45 handles the keypad and the account.
The ordinary evidence board uses location 47.

| Range, end exclusive | Contents |
|---|---|
| `0x38F38..0x39140` | Entry and cursor and slot dispatch |
| `0x39140..0x391D0` | Jump tables of four-byte code object offsets |
| `0x391D0..0x397D4` | PIN and account operations |
| `0x397D4..0x39924` | Welcome and button release timers |

| State | Field |
|---|---|
| Complete PIN submissions | Byte `[0x68EF2]`, flag `0x22` |
| Screen phase | Byte `[0x68EF3]`, flag `0x23` |
| Input buffer | `[0x69298]`, including the `/0` prefix |
| Account balance | Signed dword `[0x69110]` |
| Carried cash | Dword `[0x69114]` |
| Cash item enabled | Byte `[0x69839]`, item `0x4D` |
| Cash chapter | Byte `[0x68EF8]`, flag `0x28` |
| Button release | Dword `[0x6977E]`, room timer 1 |
| Welcome transition | Dword `[0x69782]`, room timer 2 |

The [foreign currency test](foreign-currency.md) reads the same item
byte as the ATM. A bank deposit clears it at `0x1CF2A`.

## Entry and input

Entry at `0x38F44..0x38FCB` hides `0x50..0x5B`, shows `0x60`, sets the
welcome deadline to `ticks + 100`, resets the input and submission count,
sets phase 0 and selects cursor 6. The grant test at `0x38FA8` compares
6 with `D[69710]`, which `0x3FFE4` initializes to 10. All 107 inventory
bytes keep their values, including `I[06]`.

A mouse click requires cursor 6 and a slot from 0 through 11. There is
no walk or busy check. The handler shows pressed key `0x50 + slot` and
calls `0x391D0(slot)`, which sets the shared release deadline to
`ticks + 5`. Slot zero takes the jump from `0x38FE6` to the call at
`0x39139`.

The keyboard routine at `0x17FFE..0x1814B` (digit 7 at `0x17E7D`) sends
ASCII digits, Enter and Escape to the same handler with cursor 6.
Keyboard entry still works when a withdrawal selects the cash item.
Backspace has no editing function here.

## How the PIN is set

The opening calls the PIN writer `0x1A5A0` at `0x1ADB1`. The bank calls
it at `0x1CFC2` when the condition on `D[68EF4]` requests disclosure.
The time helper `0x46633` calls DOS `INT 21h/AH=2Ch` and stores hour,
minute, second and centisecond in bytes 0–3. The writer takes the second
from byte 2 of the first call at `0x1A5C8` and the minute from byte 1 of
the second call at `0x1A5D6`. It joins the two zero-padded decimal pairs,
**seconds first**. The debug branch at `0x1A530` shows the four stored
bytes with `sprintf("%c%c%c%c")` and the line routine `0x128E4`.

## PIN entry in phase 0

The string at data displacement `0x52474` is literally `"/0"`. Those
two bytes start the input buffer. The comparison uses the next four
bytes, `[0x6929A..0x6929D]`, against `[0x6910A..0x6910D]`.

Each of the first four ASCII digits hides `0x60`, `0x61` and all four
masked displays `0x5C..0x5F`. The previous digit count selects one
whole display to show (`0x396D2..0x39751`). Further digits still light
the key and reset its timer but leave the input alone. A digit does
not explicitly hide error sprite `0x66`.

Enter with fewer than four digits plays sound 7 at `0x39589` without
counting a submission. A match sets phase 1, hides the PIN display and
shows `0x62`. A mismatch plays sound 5, hides the welcome prompts and
shows `0x66`. Both branches reset the buffer to `/0` and increment the
count at `0x39691`. **The third complete submission returns to location 0
even if the PIN matches.** Escape returns there immediately.

## Account operations

The main menu table at `0x3916C` and the withdrawal table at `0x39140`
both use `slot - 1` as the index.

| Phase | Slot | Result |
|---|---|---|
| 1, main menu | 1 | Set phase 2, hide `0x62` and show balance panel `0x64`. |
| 1 | 2 | Set phase 3, hide `0x62` and show withdrawal panel `0x63`. |
| 1 | 3 or 11 | Return to location 0. |
| 1 | Other | Play sound 7 and stay in the menu. |
| 2, balance | 11 | Set phase 1, show `0x62`, hide `0x64` and clear channel 1. |
| 2 | Other | Play sound 7 and leave the balance on screen. |
| 3, withdrawal | 1, 2, 3 | Request 50, 100 or 200 respectively. |
| 3 | 11 | Set phase 1, show `0x62` and hide `0x63`. |
| 3 | Other | Play sound 7 and stay in the withdrawal menu. |

**Balance.** The display at `0x39470..0x39510` formats the signed
balance with `%d` at data displacement `0x4A260`. Channel 1 uses color
`0xA7`, parameters `0x99/0x80`, left alignment at `(0x73,0x54)`, wrap
`0x13F` and duration `0x4650` ticks. Leaving the display sets the
channel seed to `0x48` before clearing the text. The text service at
`0x40EB6..0x40EBC` resets the countdown to the seed even for empty text.

**Withdrawal.** The branches at `0x3921A`, `0x3929F` and `0x39324` use
a signed comparison against the amount. Sufficient funds move that
amount from the account to carried cash and enable and select cursor
`0x4D`. Otherwise sound 5 plays and both balances stay put. Either
outcome copies the current chapter to `[0x68EF8]` and returns to phase
1. Canceling with slot 11 skips the chapter write.

## Timers

The frame at `0x397D4` takes a nonzero deadline only when
`deadline < ticks`. The welcome timer hides `0x60` and shows `0x61`.
Neither typing digits nor entering the correct PIN cancels it. The
release timer hides all twelve keys `0x50..0x5B` together. Rapid input
can leave several keys lit until the shared deadline passes.

## See also

- [Foreign currency](foreign-currency.md) — the shared cash item byte
- [Location 0](locations/loc-00.md) — bank entry and deposits
- [Inventory](../../engine/inventory.md) — the EC card and item cursors

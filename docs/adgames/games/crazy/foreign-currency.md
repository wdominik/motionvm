[← Documentation index](../../README.md)

# Foreign currency in the inventory

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../README.md#addresses)).*

The ATM and the room entry routine share one byte. Inventory item 77 at
`D[697EC + 0x4D]` is also the cash-possession flag `D[69839]`. The
[save file](../../formats/saves.md) preserves the byte even when its value
is neither 0 nor 1.

## Withdrawal

The 50-unit branch of the [ATM](atm.md) at `0x3921A..0x3929F` subtracts
the amount from `D[69110]` and adds it to `D[69114]`. It enables the item
at `0x39247` and selects cursor `0x4D`. The 100- and 200-unit branches
use the same inventory mechanism.

## Return to the room

Entry at `0x1C822..0x1C850` tests for `D[69839] == 1`. If the chapter
differs from the chapter of the last withdrawal, it sets
`D[6978A] = ticks + 50`. The pending amount plays no part in this test.
The ordinary walk-in follows.

The frame routine at `0x1CE49..0x1CF4A` acts only on a nonzero deadline
strictly less than the signed current tick. It restores the default actor,
adjusts Cash's sprites, transfers the pending amount to the account and
zeros that amount. It clears `D[69839]` at `0x1CF2A`, selects cursor 0,
rebuilds the inventory list and starts scene `0x8F`. The byte recording
the withdrawal chapter stays unchanged.

## See also

- [ATM](atm.md) — withdrawals and account balances
- [Inventory](../../engine/inventory.md) — item bytes and cursors
- [Save files](../../formats/saves.md) — storage shared by flags and items

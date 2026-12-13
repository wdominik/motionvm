[← Documentation index](../README.md)

# The AIL interrupt clock

*Crazy Circus (1995) — `CRAZY.EXE`, `a32sbfm.dll` and `a32sbdg.dll`, read from the disassembly and driver headers ([conventions](../README.md#addresses)).*

With the drivers in the shipped `SOUND.INI`, the FM driver asks AIL for
**120 callbacks per second**. AIL programs the PIT for the shortest
requested period and keeps a separate accumulator for each timer.
The game's own counter runs on the old interrupt chain, once every six
or seven fast interrupts.

## The driver's request

`SOUND.INI` selects MIDI driver 9 and digital driver 8. The name table at
`D[369D0 + index * 24]` names two size-prefixed payloads in `FILES.RSC`.

| Driver | NDX record offset | RSC size header offset | Payload in bytes |
|---|---|---|---:|
| `a32sbfm.dll` | `0x420` | `0x3B692` | 19 280 |
| `a32sbdg.dll` | `0xB10` | `0x3957E` | 8 464 |

Each DLL has its own LX image with preferred object base `0x10000`.
In the FM driver, service 100 starts at `0x125C2`. At `0x125CA` it returns
a pointer to `0x10163`. The dword at offset `+0x20` in that structure
(payload file offset `0xF83`) is `0x78`, or 120. Service 103 in the same
export table is the timer callback at `0x130F2`.

In the digital driver, service 100 returns `0x100CB`. The field at
`+0x20` is `0xFFFFFFFF` and there is no service 103. This driver takes
no periodic timer during initialization.

## Installation

Boot installs the game's IRQ8 handler before calling `0x415C4`.
Audio initialization resets AIL at `0x415D3` and loads the MIDI and
digital drivers at `0x415D8` and `0x415E2`. For each selected device,
`0x41898` calls `0x43E56` at `0x4190E`.

1. `0x43E75` queries service 100 and `0x43E7F` reads the frequency.
2. Unless it reads `0xFFFFFFFF`, `0x43E8F` looks up service 103.
3. `0x43E9E` registers the callback, `0x43EBF` sets the frequency and
   `0x43F03` starts the timer.

The frequency setter `0x43CD3` divides 1 000 000 by the frequency with
integer division. The FM driver thus requests **8 333 microseconds**.

Timer registration at `0x43AA2` increments the count of allocated timers.
On the first registration only, `0x43AFC` resets the timer arrays and
`0x43B0A` hooks INT 8. At `0x43B16` reserved slot 16 gets period `0xD68D`,
**54 925 microseconds**. `0x43B20` starts it. Its callback chains to the
previous IRQ8 handler, including the game counter.

## PIT divisor and timer periods

`0x43C7C` stores the period, zeros that slot's accumulator and calls
`0x43937`. The latter finds the minimum period among slots 0–16 with
nonzero allocation status, including stopped timers in status 1. When
the minimum changes, `0x43982..0x439AB` writes `D[36C82]`, programs
the PIT and zeros all 17 accumulators.

For periods of at least 54 925 microseconds `0x43904` writes a divisor of
zero. For shorter periods the divisor is

```text
floor(period_us * 10_000 / 0x20BC)
  = floor(8_333 * 10_000 / 8_380)
  = 9_943
```

`0x438D4` records the divisor in `D[36C98]`, writes `0x36` to port `0x43`
for PIT mode 3, then writes the low and high bytes to port `0x40`.
At a PIT input of 1 193 182 Hz, the hardware interval is
`9943 / 1193182` seconds. The accumulators advance by the requested
8 333 microseconds each time.

The interrupt service routine at `0x436DF` runs timers in status 2.
At `0x43751..0x4376D` it adds `D[36C82]`, compares the result with
the period unsigned and, if due, subtracts the period **once** before
calling the callback. Slot 16 thus runs as follows.

```text
accumulator += 8_333
if accumulator >= 54_925:
    accumulator -= 54_925
    chain_previous_irq8()
```

Starting at a reset, successive intervals contain `7,7,6,7,6,7,7,6,…`
fast interrupts. The mean is about 54.926184 ms. The standard BIOS
interval with divisor 65536 is about 54.925401 ms. Both the alternation
and the difference in means follow from the two integer divisions.

## Sound off and shutdown

The S/s handler at `0x174DC` changes `D[68ED2]` and stops or restarts
samples and music. Music cleanup at `0x41D6C` calls services `0xAB` and
`0x98`. The FM timer stays allocated with its 120 Hz request even when
sound is off. Stopping an allocated timer also leaves it in the scan
for the minimum period.

Device removal or replacement and final audio shutdown at `0x41618`
use driver teardown `0x43F1D`, which releases the timer through
`0x43B54`. On release of the last ordinary timer, `0x43B84` writes
PIT divisor zero and `0x43B8C` restores the saved IRQ8 vector.

## Child programs and the BIOS clock

The child interrupt chain still uses the 8 333 and 54 925 microsecond
values while the hardware divisor is 16384. When the launcher writes
the PIT count, `0x1B1FC..0x1B216` obtains the high byte by signed
division by **255**. A shift would give a different result.

In DOSBox-X, a mode 3 control write samples the previous output.
Completing the count write resets the phase and raises the output.
A low previous output gives a rising edge at the PIC and a pending
request. An input that stays high gives no edge.

The DOSBox-X BIOS INT 8 handler increments the tick dword. At or above
`0x1800B0` it resets the count to zero and increments the midnight byte.
INT 1Ah, AH=00 returns and clears that byte. The minigames read a byte
directly at physical address `0x46C` and leave the midnight byte alone.
The BIOS also has a time override for `sync_time && cmos_sync_flag`.

## Open questions

What is not yet known about the timer's startup phase and other drivers is recorded in the
[open questions](../open-questions.md#timing).

## See also

- [Departures](../departures.md#timing) — the program's own work takes no time
- [Audio](../formats/audio.md) — driver selection and storage
- [XMI music](music.md) — the FM driver's timer callback
- [Hardware and time](hardware-time.md) — clocks used by the game
- [Child launcher](../games/crazy/children/launcher.md) — PIT changes

[← Documentation index](../../../README.md)

# Location 0 — inside the Sparkasse

*Crazy Circus (1995) — `CRAZY.EXE`, read from its disassembly and tables ([conventions](../../../README.md#addresses)).*

Location 0 (`[0x6971C]==0`) is the bank interior with Cash, the door to
the [street](loc-01-sparkasse.md) and the [ATM](../atm.md). The room
uses palette 1, `loc01.pal`, background 0 in `CIRCUS.BMS` and music
`ZOFF02.XMI`. The handler at `0x01C6D0` spans 1 672 bytes. The ATM
path continues at `0x01CD58`.

## Entry

With `EAX == -1` the handler hides `0x53`, `0x54` and `0x55`, clears
`[0x68EF7]` and calls `0x17A60` for music. It then tests `[0x68EE0]`.

| Value | Action |
|---|---|
| 2 | Call `0x13320(0x54)` |
| 3 | Call `0x13320(0x55)` |
| 5 with `[0x68F6E]==10` | Use `0x17B60` to place `0x26` at `(117,55)` and 9 and 2 at `(137,75)`. Show 2 and `0x26`, write the walk position and return without `0x19458`. |
| Otherwise | If `[0x69839]==1` and `[0x68EE0]!=[0x68EF8]`, set `[0x6978A]=ticks+0x32`. Call `0x19458` for the walk-in. |

## Clicks

At `0x1C850..0x1C877` the busy list contains only `-1`, count 1.
Movement, arrival and pickup deadlines reject input before the handler
sets the channel colors to `(0xE0,0x99,0x80)`.

| Slot | Cursor | Action |
|---:|---:|---|
| 4 | 6 | Play the ATM line with voice and text at `0x4A3C4` and `0x4A3D0` |
| 4 | 5 | Call `0x193A8` |
| 4 | 7 | `SP104.VOC`, `ein ec-geldautomat` |
| 4 | `0x2B` | Call `0x11FA0(0x2D)` to enter room 45 |
| 5 | 4 | Walk through the open door with `0x195F4` |
| 5 | 5 | Call `0x193A8` |
| 5 | 6 | Toggle `[0x68EF7]` and object `0x53` with sounds 2 and 3 |
| 5 | 7 | `SP105.VOC`, `da geht's nach draußen!` |
| 6 | 5 | Call `0x193A8` |
| 6 | 6 | `SP106.VOC` |
| 6 | 7 | `SP107.VOC`, `auf jeden fall lesenswert!` |
| 7 | 5 | Call `0x193A8` |
| 7 | 4 | `SP108.VOC`, `nicht so stürmisch!` |
| 7 | 7 | `SP109.VOC` |
| 7 | 6 | Call `0x19400` |
| 8 | 5 | Hide `0x56..0x5B`, show `0x57` and call `0x13E78` to talk to Cash. `[0x68EE0]` selects item 4, ESI or 2. |
| 8 | 7 | `SP110.VOC`, `der sieht aber nett aus!` |
| 8 | 6 | `SP111.VOC`, `da ziehst du den kürzeren!` |
| 8 | `0x2B` | Call `0x13E78(3)` |

Walking and closing require door byte `D[68EF7]` to equal 1 at
`0x1C8EA` and `0x1C96A`. Other nonzero values take the opening branch
on Use. For `[0x68EE0]-1` in the range 0–4 the walk destinations in
order are 1, `0x23`, `0x25`, `0x27` and `0x29`. The first is the street
when `[0x68EE0]==1`. The others serve the later cities.

## ATM and cash

The mouse poll at `0x1C8AC` precedes ATM entry. At `0x1CF15..0x1CF24`
the program reads pending cash, clears its dword and adds the amount to
the balance with 32-bit wrapping. It then removes item `0x4D`, selects
cursor 0 and starts scene `0x8F`, in that order. After item `0x8F`,
the path at `0x01CD58` reaches PIN writer `0x1A5A0` if `[0x68EF4]`
is set.

## Open questions

What is not yet known about the bank is recorded in the
[open questions](../../../open-questions.md#the-program).

## See also

- [Sparkasse street](loc-01-sparkasse.md) — the first door destination
- [ATM](../atm.md) — room 45 and the PIN
- [Flags](../flags.md) — bank and story state

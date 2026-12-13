[← Documentation index](../../README.md)

# Chapter cards

*Crazy Circus (1995), read from the disassembly and tables of `CRAZY.EXE` ([conventions](../../README.md#addresses)).*

The interlude at `0x3E2C0` calls `0x3BC0C..0x3C1C9` to show an animated
card before it loads the return room. The card changes which objects the
room draws. It leaves the chapter state and the animation frames in place.

## The first image

At `0x3BC17..0x3BC28` the phase byte starts at zero and the active flag
in EDI at one. Both the deadline in ESI and the local channel clock take
the current DWORD tick count from `D[69964]`.

The loop at `0x3BC2A..0x3BC44` clears the drawn words of objects 0 through
99 in the current location, DWORD `D[6971C]`. It increments the index
before using `D[2D29A]`, four bytes short of the drawn-word base
`D[2D29E]`. Objects 100 through 109 keep their drawn words.

At `0x3BC46..0x3BC7D` the program composes the scene, selects the alternate
display page, waits for vertical retrace, displays the page and restores
the page selection. Only then does `0x3BC80..0x3BC99` load the 768 bytes
of `LOC17.PAL` (`D[52BB0]`) into the palette buffer and call the blocking
fade-in at `0x11528`.

After the fade, `0x3BC9E..0x3BCE1` sends `...in der nacht...` from
`D[52BBC]` to channel 2 through `0x3C3E0`. The color is `0xE0`, the other
parameters `0x99/0x80`, the position (0, 180) and the wrap limit 319.
Centering is 1 and the initial countdown is 100. The call to `0x13320`
shows the chapter title.

## The display loop

Each iteration starts with the global frame service `0x18590` at
`0x3BCEE`. Repeated calls to `0x41070` advance the local channel clock
while its signed DWORD value is less than the game counter. The phase
advances only for a nonzero deadline strictly earlier than the counter
in a signed comparison. The first deadline still holds the tick from
before the fade, so the first phase can already be due.

The compositor at `0x3C1CC..0x3C2DC` copies the 64 000-byte background
and draws the current location's objects from 109 down to 0. An object
needs a nonnegative type and a drawn word of exactly one. `0x41004` draws
the subtitle channels last. The cursor is absent.

The program displays the image before testing EDI, even on the iteration
that clears it. If EDI is set, the next iteration starts with `0x18590`.
Otherwise `0x3C17E..0x3C1C9` hides titles `0x46`, `0x4B`, `0x51` and
`0x5A` and returns. There is no channel clear, fade-out, further display
or restoration of hidden objects.

The loop never polls the keyboard or mouse. Escape cannot skip the card
as it can the interlude. Queued keys remain for subsequent callers.

## Phases by chapter

The byte at `D[68EE0]` (flag `0x10`) selects the chapter. In location 48
objects `0x41..0x5A` correspond to consecutive type records 854 through
879. Each delay below adds to the current tick count with DWORD wrap.
Only phase 3 of chapter 2 uses 1 tick in place of 30. A final phase clears
EDI without incrementing the phase byte. An invalid chapter keeps the
display loop running without selecting a branch.

| Chapter | Title | Phase | Sprite changes | Next deadline |
|---:|---|---:|---|---:|
| 2 | `0x46` | 0 | Show `0x41`, `0x45` | +30 |
| 2 | `0x46` | 1 | Hide `0x41`, then show `0x42` | +30 |
| 2 | `0x46` | 2 | Hide `0x42`, then show `0x43` | +30 |
| 2 | `0x46` | 3 | Hide `0x43` | +1 |
| 2 | `0x46` | 4 | Show `0x44` | +30 |
| 2 | `0x46` | 5 | Hide `0x44`, `0x45`, then finish | None |
| 3 | `0x4B` | 0 | Show `0x47` | +30 |
| 3 | `0x4B` | 1 | Hide `0x47`, then show `0x49` | +30 |
| 3 | `0x4B` | 2 | Hide `0x49`, then finish | None |
| 4 | `0x51` | 0 | Show `0x4D`, `0x50` | +30 |
| 4 | `0x51` | 1 | Show `0x4C` | +30 |
| 4 | `0x51` | 2 | Hide `0x4C`, `0x4D` | +30 |
| 4 | `0x51` | 3 | Show `0x4E` | +30 |
| 4 | `0x51` | 4 | Hide `0x4E`, `0x50`, then show `0x4F` | +30 |
| 4 | `0x51` | 5 | Finish with `0x4F` drawn | None |
| 5 | `0x5A` | 0 | Show `0x59` and protagonist pose `0x52`/`0x55` | +30 |
| 5 | `0x5A` | 1 | Hide `0x52`, `0x55`, then show `0x53`/`0x56` | +30 |
| 5 | `0x5A` | 2 | Hide `0x53`, `0x56`, then show `0x54`/`0x57` | +30 |
| 5 | `0x5A` | 3 | Hide `0x54`, `0x57` | +30 |
| 5 | `0x5A` | 4 | Show `0x58` | +30 |
| 5 | `0x5A` | 5 | Hide `0x58`, `0x59`, then finish | None |

The last jump-table entry for chapter 4 points to `0x3C134`. Object
`0x4F` stays drawn even after title cleanup. Chapter 5 tests the entire
protagonist DWORD at `D[69102]`. Zero selects the first pose in each pair
and any other value selects the second. Every change hides both variants
of the outgoing pose.

## See also

- [Chapter interlude](chapter-interlude.md) — the caller and the return room
- [Fades](../../engine/fades.md) — palette changes and blocking waits
- [Text and speech](../../engine/text-and-speech.md) — subtitle channels

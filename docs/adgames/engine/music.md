[← Documentation index](../README.md)

# XMI music and the Sound Blaster FM driver

*Crazy Circus (1995) — `CRAZY.EXE` and `a32sbfm.dll`, read from their disassembly, with measurements over the shipped music files and the intro under DOSBox-X. `CRAZY.EXE` addresses are preferred LE addresses ([conventions](../README.md#addresses)).*

The [35 tracks in `FILES.RSC`](../formats/audio.md) all start with
`FORM … XDIRINFO`. Their names follow the pattern `zoff*.xmi` with
`zoff21.xmi` absent.

A sequence has 32 slots for pending note-offs, the Sound Blaster FM
driver has 16 logical voices and the chip has nine physical channels.
Each set has its own allocation order.

## Chunks and events

Offsets in a track count from the start of its resource payload. These
are the chunks in `zoff01.xmi` (3 022 bytes).

| Offset | Chunk | Size in bytes | Contents |
|---:|---|---:|---|
| 0 | `FORM` | 14 | Type `XDIR` |
| 12 | `INFO` | 2 | Little-endian `u16` track count, 1 |
| 22 | `CAT` | 2 992 | Type `XMID` |
| 34 | `FORM` | 2 980 | Type `XMID` |
| 46 | `TIMB` | 14 | AIL timbre list |
| 68 | `EVNT` | 2 946 | Packed MIDI events |

In `EVNT`, bytes below `0x80` are delays in XMIDI ticks. The MIDI event
that follows includes its status byte. XMIDI events include notes,
program changes, controllers, pitch bends and `FOR`/`NEXT` loops. The
usual AIL mapping of 60 pulses per quarter note at 120 beats per minute
gives **120 ticks per second**. The file contains no field for this rate.

The Sound Blaster FM driver `a32sbfm.dll` has SHA-256
`618e4200dab19ed492035c0a21a1af1be70ba7bed91378164603b350c523ab11`.
Its LX object starts at preferred address `0x10000` and file offset
`0xE00`. For the driver addresses below, subtract `0xF200` to get the file
offset. The timer callback starts at `0x130F2`.

## Waits and note durations

The callback takes one delay byte at a time. At `0x13244` it loads the
byte with `movzx eax, byte [edi]` and tests it with `cmp eax, 80h`.
`0x13238` stores the delay in the word at `[esi+22h]`. Later callbacks
count it down with `dec word [esi+22h]` and `jng` at `0x1317F`. Each
byte takes at least one callback. Successive delays add up without
wrapping a running sum.

A note-on carries a variable-length duration. `0x12EE7`–`0x12EF3`
shift seven bits per byte into a 32-bit register, so longer values wrap
during decoding. `0x12F30` subtracts 1 from `EAX` and `0x12F44` stores
the result at `[esi+ebx*4+198h]`. Each callback subtracts 1 from that
dword at `0x131EA`. The `jnl` at `0x131F2` keeps the note while the
result is nonnegative. Durations 0 and 1 therefore both sound until
the next callback. `zoff27.xmi` has seven notes of duration 0.

## The 32 pending notes

`0x12EB0` reads the channel, key, velocity and duration. Unless bit 7 of
`[0x1282F+channel]` is set (`0x12F04`–`0x12F0B`), `REPNE SCASB` looks for
a free channel byte (`FFh`) in the 32 bytes at `[sequence+158h]`. The
search starts at slot 0 and goes up (`0x12F0D`–`0x12F1A`).

On a match, `0x12F20` increments the active count, a word at
`[sequence+24h]`, and `0x12F24`–`0x12F2E` compute the slot index. If the
search fails, `EAX` equals `EDI` and `0x12F2A` selects slot 0. The count
stays the same. The new note overwrites slot 0 without a note-off for
the displaced note.

`0x12F36`–`0x12F44` store channel, key and countdown in parallel arrays
at `+158h`, `+178h` and `+198h`. `0x12F56` increments the mapped channel's
byte count of notes. `0x12F66` then calls `0x123D7` to send the note-on.
Velocity zero reserves a slot too, though `0x12428` treats the message
as a note-off.

### Expiry order

A nonzero active count takes the callback into `0x131CC`. `REPE SCASB`
skips free slots in increasing index order (`0x131DF`–`0x131E9`). For
each expired timer, `0x131F7` exchanges the channel byte with `FFh`,
`0x1320D` decrements the mapped channel's byte count and `0x1321A` sends
the note-off immediately. Only then does `0x13229` decrement the active
word count and continue the scan.

`0x1322F` returns to the stream wait decrement at `0x1317F`. Due events
follow at `0x13241` in byte order. When two notes expire together, a
reused low slot sends its note-off before an older high slot. Both
precede any new note-ons in the stream on that tick.

### When the scan reaches slot 31

Slot 31 leaves `ECX` zero. The `REPE SCASB` at `0x131E1` then preserves
`ZF`. A nonnegative timer repeats `0x131EA` until zero sets `ZF`. If
slot 31 expires with a nonzero active count remaining, `0x1322D` visits
the freed entry again. The channel remap at `0x13208` reads the freed
channel byte itself (`+78h+FFh = +177h`). The repeated messages carry
status `FFh`, which the driver ignores.

Repeated decrements exhaust the count unless signed overflow leaves a
positive timer, which counts down to zero. At `0x13178` the stored count
decides whether to scan on the next callback even if it differs from
the number of occupied slots. This path follows from the instruction
flags. A separate measurement under DOSBox-X confirms that a zero-count
`SCAS` preserves the flags. It covers that instruction alone.

## FM channels and voices

The timbres are in `sample.ad` and the pitch and velocity tables are in
the driver. The initialization loop `0x1347A..0x134B0` pairs controller
numbers at `0x12616` with values at `0x1261F`. Channel volume (CC7)
starts at **127**. Tracks such as `zoff14.xmi` leave some channel
volumes at their defaults before the first note.

`0x1241E..0x12426` accepts note-ons only on zero-based MIDI channels
**1 through 9**. The sequence allocates duration slots for channel 0
and channels 10 through 15 too, but these leave the logical voices and
the physical channel cursor untouched.

`0x122F0`–`0x12304` take the first free logical slot and reject the
note if all 16 are occupied. The search for a physical channel at
`0x11A40` rotates through nine channels, skipping busy ones at
`0x11A4B`–`0x11A6F`. Note-offs search the logical slots
(`0x1221A`–`0x12237`). Stream order, free slots and duplicate keys all
affect the resulting register writes.

If every physical channel is busy, `0x11FC0`–`0x120ED` compute the
scores once. For the shipped 14-byte timbres, the starting score at
`0x1211D` is `7FFFh`, or `FFFFh` when controller 112 is at least 64.
The driver subtracts the channel's assigned voice count. The waiting
voice with the highest score takes the physical channel of the assigned
voice with the lowest score if the waiting score is nonzero and at least
as high as the assigned one. Ties favor the last logical slot
(`0x12060`, `0x1207D`). The displaced voice's note-off at `0x1209F`
precedes the new voice's register writes at `0x120DC`.

## Stopping a sequence

The stop routine at `0x137BF` calls `0x12A3F` through `0x137E6`.
`0x12A4D..0x12A8F` scans all 32 slots from low to high, frees each
occupied slot and sends its note-off at `0x12A81` regardless of the
remaining duration. `0x12A91` clears the active count. Controller
cleanup follows at `0x12A9C`.

Stopping pending notes leaves the FM chip, register shadow, channel
cursor and ordinary channel volume and program settings in place across
a change of sequence. The release envelopes can continue to sound.

## The four tracks in the intro

The portion of the intro measured under DOSBox-X (revision `e522642`)
contains **6 022 register writes** across four tracks, including three
stops. Write indices count from zero after the first live key-off and
exclude 78 preceding writes from the initial register cache. The last
measured write is `(B4,0E)` at 42 332 ms.

The switches follow the jump table at `0x3C448` in `CRAZY.EXE`.
Case 2 calls music at `0x3C625` with `ZOFF14.XMI`, case 9 at `0x3C837`
with `ZOFF13.XMI` and case 14 at `0x3CB70` with `ZOFF01.XMI`. The music
routine `0x1273C` releases the old sequence at `0x12753`, loads the
resource and starts its replacement at `0x127C2`.

| Track | Last complete callback | Stop interval in track ticks | Writes during play | Stop writes | Stop time |
|---|---:|---|---|---|---|
| `zoff02` | 931 | After 931, before 944 | 0–324 | 325–326 | 7 859–7 860 ms |
| `zoff14` | 1163 | After 1163, before 1169 | 327–1907 | 1908–1909 | 17 600 ms |
| `zoff13` | 2669 | After 2669, before 2684 | 1910–5886 | 5887–5889 | 39 874 ms |
| `zoff01` | 294 | End of measurement | 5890–6021 | None | — |

The intervals bound the stops because no intervening register write
locates them more precisely. They give no exact deadlines for the intro
clock. The measurement includes every register number and value in
order across these segments, without masking or rounding. It excludes
delay pairs and does not measure the audio waveform or playback of all
35 tracks.

### The first stop, writes 325 and 326

The first 325 writes cover uninterrupted playback of `zoff02.xmi`.
Two notes start on callback tick 929. Resource offsets count from the
payload start and event indices count channel events from zero, excluding
meta events.

| Offset / event | MIDI channel / key / velocity / duration | Pending slot | Logical voice | OPL channel | Expiry if uninterrupted |
|---|---|---:|---:|---:|---:|
| `0x12F` / 44 | 1 / 86 / 98 / 23 | 1 | 1 | 4 | 952 |
| `0x133` / 45 | 2 / 89 / 69 / 15 | 2 | 2 | 5 | 944 |

Slot 0 holds channel 1, key 87, from `0x126` at tick 899 with duration
32. It expires at tick 931, giving write 324, `(B2,17)`. The two remaining
timers then read 20 and 12. Left to expire, they give `(B5,17)` at 944
and `(B4,17)` at 952. There is no explicit note-off or voice stealing
at this point.

Under DOSBox-X, write 325 is `(B4,17)` at 7 859 ms and write 326 is
`(B5,17)` at 7 860 ms. At 7 866 ms the driver programs the first drum
of `zoff14.xmi`, MIDI channel 9, key 76. The early note-offs, the change
of instrument and the intro call at `0x3C625` identify a sequence change.
The stop scan at `0x12A3F` reaches slot 1 before slot 2.

### Volume, channel selection and later stops

| Write | What determines it |
|---:|---|
| 330 | The first `zoff14` drum gives `(53,08)` with the initial CC7 of 127 at `0x1261F`. A value of 90 would give `(53,18)`. |
| 1532 | At `zoff14` tick 901 the physical channel search at `0x11A40..0x11A6F` skips an occupied channel, giving `(30,01)`. Taking the busy channel would give `(29,01)`. |
| 1909 | The stop at the switch to `zoff13` begins at 1908. Its first note-off also matches the next scheduled expiry. The second distinguishes the stop at `0x137BF` through `0x12A3F`. |
| 2026 | `0x1241E..0x12426` rejects channel 12, key 72, in `zoff13`. The next audible note is channel 9, key 38. |
| 5890 | The three stop writes at 5887–5889 match three later expiries in value and order. The first write of `zoff01` distinguishes the switch at `0x3CB70` in `CRAZY.EXE`. |

The driver skips busy physical channels twice during the measurement.
The highest logical slot in use is 6 and the driver steals no voices.
The 16-slot limit, rejection when full and priority rule for stealing
follow from the driver disassembly.
The intro measurement also leaves sustain, channel remapping, locking
and other controller cleanup paths outside its scope.

## See also

- [Audio files](../formats/audio.md) — driver IDs, sample banks and XMI names
- [Timers](timers.md) — AIL callbacks and the game clock
- [Intro](../games/crazy/intro.md) — the sequence that changes the music

[← Documentation index](../README.md)

# Audio files and drivers

*Crazy Circus (1995) — `CRAZY.EXE` and the audio resources, measured over the shipped files. File offsets are explicit. Program addresses are preferred LE addresses ([conventions](../README.md#addresses)).*

`SETUP.EXE` writes `SOUND.INI`. `CRAZY.EXE` reads `c:\crazy-cd\sound.ini`
and contains the strings `[Midi]`, `[Digi]`, `Sound` and `Speech`. The
copy of `SOUND.INI` examined here selects Sound Blaster FM for music and
Sound Blaster Digi for digital audio.

```ini
[Midi]
Driver=9
Port=220
DMA=1
IRQ=7
DRQ=1

[Digi]
Driver=8
Port=220
DMA=1
IRQ=7
DRQ=1

[Noise]
Speech=2
Sound=2
```

`READ.ME` describes these settings and the driver IDs. It gives `s` as
the toggle for music and sound effects and `d` as the toggle for speech.

## Drivers in `FILES.RSC`

The 15 driver names occupy consecutive 12-byte fields in `CRAZY.EXE` in
the order of IDs 0 through 14 in `READ.ME`. Each name also has a record
in `FILES.NDX`. The DLLs are 32-bit MZ + LX images identified as OS/2
DLLs for the i80386.

| ID | `READ.ME` label | DLL | Payload in bytes |
|---:|---|---|---:|
| 0 | AdLib | `a32adlib.dll` | 19 230 |
| 1 | AdLib Gold FM | `a32algfm.dll` | 21 325 |
| 2 | AdLib Gold Digi | `a32algdg.dll` | 9 085 |
| 3 | Roland MT32 | `a32mt32.dll` | 12 450 |
| 4 | Roland MT32S | `a32mt32s.dll` | 13 136 |
| 5 | Pro Audio Spectrum Digi | `a32pasdg.dll` | 8 440 |
| 6 | Pro Audio Spectrum FM | `a32pasfm.dll` | 19 920 |
| 7 | Pro Audio Spectrum OPL3 | `a32pasop.dll` | 21 526 |
| 8 | SoundBlaster Digi | `a32sbdg.dll` | 8 464 |
| 9 | SoundBlaster FM | `a32sbfm.dll` | 19 280 |
| 10 | SoundBlaster Pro Digi | `a32sbpdg.dll` | 8 738 |
| 11 | SoundBlaster Pro FM 1 | `a32sp1fm.dll` | 19 749 |
| 12 | SoundBlaster Pro FM 2 | `a32sp2fm.dll` | 21 429 |
| 13 | Internal Speaker (ONLY .XMI) | `a32spkr.dll` | 11 313 |
| 14 | Tandy 3-Voice | `a32tandy.dll` | 11 578 |

`FILES.RSC` also holds `sample.opl` (3 242 bytes), `sample.ad`
(3 622 bytes) and `sample.mt` (65 026 bytes).

## XMI music

The 35 tracks run from `zoff01.xmi` through `zoff36.xmi`, with
**`zoff21.xmi` absent**. The smallest is `zoff29.xmi` at 266 bytes and
the largest is `zoff11.xmi` at 32 714 bytes. `CRAZY.EXE` contains the
matching `ZOFF##.XMI` names. Each payload opens with an IFF `FORM` of
type `XDIR` followed by `INFO`.

```text
46 4f 52 4d  ..  58 44 49 52 49 4e 46 4f
FORM         ..  X D I R I N F O
```

## VOC samples

Every payload in `DIALOG` and `SPEECH` and 62 payloads in `FILES` open
with the signature `Creative Voice File` followed by `1Ah`. The header
size is 26 bytes and the version is 266 (`0x010A`, version 1.10).

The first block is type 1, sound data, with `pack = 0` for 8-bit PCM.
Its time constant `tc` gives a sample rate of `1_000_000 / (256 - tc)` Hz.

| Archive | Files | Files by `tc` in the first type-1 block | Approximate rate in Hz |
|---|---:|---|---|
| `DIALOG` | 1643 | 1636 × 211, 7 × 233 | 22222, 43478 |
| `SPEECH` | 830 | 830 × 211 | 22222 |
| `FILES` (VOC) | 62 | 58 × 166, 3 × 211, 1 × 165 (`polaroid.voc`) | 11111, 22222, 10989 |

In the `DIALOG` file examined, type-2 continuation blocks of 4 096 bytes
follow the type-1 block. Reading only the first block gives about 10 ms
of audio at 22 kHz. A type-3 block encodes silence. Type 9 can carry
8-bit mono samples.

### Dialogue names

The 1643 `DIALOG` files typically take the form
`{letters}{number}_{number}.voc`. `CRAZY.EXE` contains the format
strings `fr%d_%d.voc` and `je%d_%d.voc`. The prefix `fr` accounts for
552 files and `je` for 543. Other prefixes, including `ca`, `se`, `al`,
`vl`, `sa` and `va`, appear as filenames only. The names alone give no
character assignments.

### Speech names

`CRAZY.EXE` contains the format string `sp%d.voc`. Of the 830 `SPEECH`
names, 812 match `sp<digits>.voc`. Seven add a letter after the digits,
as in `sp799j.voc`, and seven consist of digits followed by `.voc`.
The other four are `guitar.voc`, `spppp.voc`, `spje441.voc` and
`spfr441.voc`.

## See also

- [Departures](../departures.md#sound) — the sound is mixed in software, and `SOUND.INI`'s driver sections are not read
- [Resource archives](archives.md) — the index records and payloads
- [Music](../engine/music.md) — XMI events and the Sound Blaster FM driver
- [Text and speech](../engine/text-and-speech.md) — voice playback and subtitles

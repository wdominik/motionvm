[← Documentation index](../README.md)

# Resource archives — `NDX`, `TOC` and `RSC`

*Crazy Circus (1995) — `CRAZY.EXE` resource archives, measured over the shipped files ([conventions](../README.md#addresses)).*

Each of the three archives has a payload file (`.RSC`), a name index
(`.NDX`) and a table of contents (`.TOC`). All 2 638 records in the
shipped files agree with the hash, bucket and size rules below.

| Archive | Records | RSC bytes | Occupied buckets | Contents |
|---|---:|---:|---:|---|
| `FILES` | 165 | 1 740 058 | 95 | Palettes, VOC, XMI, `a32*.dll`, `sample.opl` / `.ad` / `.mt` |
| `DIALOG` | 1643 | 121 453 616 | 248 | VOC only |
| `SPEECH` | 830 | 37 690 098 | 98 | VOC only |

`BITMAPS.RSC` has neither index nor table of contents. Its images have
their own [offset tables in the `.BMS` files](graphics.md).

## Payloads

An RSC file starts with its first record. Each record opens with a
little-endian `uint32` size `N` at offset 0, followed at offset 4 by
`N` bytes of payload. The next record starts `4 + N` bytes from the start
of this one. In all three archives the last record ends at EOF.

`DIALOG.RSC` holds 121 MB of VOC samples. In `FILES.RSC`, `pal01.pal` has
an empty payload (`N = 0`). Every other `*.pal` in that archive has
`N = 768`.

## Name index

The NDX file is exactly 24 bytes per record. Records appear in bucket
order and, within a bucket, in insertion order. Integers are little-endian.

| Offset | Field | Meaning |
|---:|---|---|
| 0 | 12 bytes | NUL-padded 8.3 name, which can include bytes with the high bit set |
| 12 | `uint32` | Byte offset of the size prefix in the RSC file |
| 16 | `uint32` | Name hash `h` |
| 20 | `uint32` | Bucket `h % 257` in the range 0 to 256 |

Starting with `h = 0`, each name byte `b` before the first NUL gives
`h = (h << 1) + b`, with 32-bit wraparound. The multiplier of 2 lets
different names give the same hash. The entries for `loc02.pal` and
`loc10.pal` have the same hash and sit side by side in the same bucket.

## Table of contents and lookup

Each TOC file holds 257 little-endian `uint32` values in 1 028 bytes.
Entry `b` gives the **byte offset in the NDX file** of the first record
in bucket `b`, or `0xFFFFFFFF` if the bucket is empty. Bucket 256 is
empty in `FILES.TOC` and `SPEECH.TOC`. In `DIALOG.TOC` the entry is
`0x98d0`, the first index record with `hash % 257 == 256`.

The tables suggest a lookup that hashes the filename, takes
`b = hash % 257` and reads `p = TOC[b]`. A value of `0xFFFFFFFF` ends
the search with a miss. Otherwise the search can compare names or hashes
from NDX offset `p` for as long as the records belong to bucket `b`.

## See also

- [Graphics](graphics.md) — the separate bitmap tables and palettes
- [Audio](audio.md) — VOC samples and XMI music
- [Game logic](../engine/logic.md) — how the program forms resource names

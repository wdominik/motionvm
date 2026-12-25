//! What the mixer of `DMABLAST.DRV` carries in its file, read out of the
//! shipped driver.
//!
//! Read rather than embedded, as [`Driver`](crate::Driver) reads
//! `MUSADL.DRV`: the file is part of every install that plays through it,
//! and the bytes stay the original's. File offsets in this module are
//! `DMABLAST.DRV`'s, which are also its code-segment offsets — the entry
//! table at `+0x18` holds code-segment offsets that point into the file.

use crate::error::{Error, Result};

/// The trailer offsets of the two `DMABLAST.DRV` builds that are read.
const TRAILER: u16 = 0x2656;
const EARLIER_TRAILER: u16 = 0x258a;

/// Which build's mixer code a driver carries (the module docs of the mixer
/// have the differences).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MixerCode {
    /// The 9632-byte build.
    Earlier,
    /// The 9840-byte build.
    Later,
}

impl MixerCode {
    /// What a channel's count of bytes left starts at for a sample of
    /// `length` bytes: the earlier build adds one (`0x200b`, `0x2423`,
    /// `0x19ac`, `0x19cd`).
    pub(crate) fn remaining(self, length: usize) -> u16 {
        let n = u16::try_from(length).unwrap_or(u16::MAX);
        n.wrapping_add(u16::from(self == Self::Earlier))
    }
}

/// The tables and settings the mixer of `DMABLAST.DRV` reads, checked out of
/// the file.
#[derive(Debug, Clone)]
pub struct DmaDriver {
    /// The build, which decides how the mixer counts and stops.
    pub(crate) code: MixerCode,
    /// The DSP's time constant for the mixer's output (`0x4a0`): `0xd0` in
    /// the file, so a byte every `256 − 0xd0` = 48 microseconds. The
    /// percentage entry (24, `0x0ffd`) that would set another is not built;
    /// a host that never calls it plays at the file's.
    pub time_constant: u8,
    /// The mixer's period in PIT cycles, 16.16 (`0x49e`:`0x49c`):
    /// `0x0039:0x4120` in the file, 48 µs at 1.1928 cycles each, the
    /// arithmetic `0x0530` does for a time constant of `0xd0`. A sample's
    /// period is stepped against it (`0x196b`).
    pub period: u32,
    /// The default volume (`0x1888`) a sample whose header says `0x0100`
    /// plays at, until entry 22 sets another; `0x40` in the file.
    pub volume: u16,
    /// The scale shift (`0x284`): every volume entry 22 takes, and every
    /// volume a digital voice gets, is shifted left by it. 0 in the file,
    /// and no code of the driver writes it.
    pub shift: u8,
    /// The channel the first play tries (`0x1180`, a word index): 2 in the
    /// file, channel 1.
    pub cursor: u16,
    /// The curve a digital song's volume runs through below `0x100`
    /// (`0x2212`, 256 bytes rising from 0 to `0xff`, `0x240d`).
    pub curve: [u8; 256],
}

impl DmaDriver {
    /// Reads the mixer's tables out of `DMABLAST.DRV`, verifying the header
    /// the way a host's driver manager does before it installs the file:
    /// the `DMA\0` tag, version 1.02, 25 entries and 4 imports, and the `NS`
    /// trailer at the offset the header names.
    ///
    /// The four `DMA*.DRV` drivers share that header, and the trailer's
    /// offset tells them apart: `0x2656` is `DMABLAST.DRV` in its 9840-byte
    /// build, `0x258a` the 9632-byte one before it, whose mixer's cells sit
    /// `0xc0` earlier. The other three drivers — and the further builds of
    /// two of them — are refused, because their mixers sit at other offsets
    /// and are not read.
    pub fn parse(file: &[u8]) -> Result<Self> {
        let word = |at: usize| {
            file.get(at..at + 2)
                .map(|w| u16::from_le_bytes([w[0], w[1]]))
                .unwrap_or(0)
        };
        let head_ok = file.starts_with(b"DMA\0")
            && file.get(4..10) == Some([0x02, 0x01, 0x19, 0x00, 0x04, 0x00].as_ref());
        if !head_ok {
            return Err(Error::Psm(
                "not a DMA 1.02 driver with 25 entries and 4 imports",
            ));
        }
        // How far the mixer's cells sit below the later build's.
        let (code, below) = match word(0x0a) {
            TRAILER => (MixerCode::Later, 0),
            EARLIER_TRAILER => (MixerCode::Earlier, 0xc0),
            _ => {
                return Err(Error::Psm(
                    "a DMA driver that is not read: its trailer is at neither 0x2656 nor 0x258a",
                ));
            }
        };
        let trailer = usize::from(word(0x0a));
        if file.get(trailer..trailer + 2) != Some(b"NS".as_ref()) {
            return Err(Error::Psm("the NS trailer is not where the header says"));
        }
        let mut curve = [0u8; 256];
        curve.copy_from_slice(&file[0x2212 - below..0x2312 - below]);
        Ok(Self {
            code,
            time_constant: file[0x4a0],
            period: (u32::from(word(0x49e)) << 16) | u32::from(word(0x49c)),
            volume: word(0x1888 - below),
            shift: file[0x284],
            cursor: word(0x1180 - below),
            curve,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A driver file with the header and trailer of the build that is read,
    /// and the file's values where the mixer reads them; the curve is the
    /// identity.
    pub(crate) fn file() -> Vec<u8> {
        let mut f = vec![0u8; 9840];
        f[..4].copy_from_slice(b"DMA\0");
        f[4..10].copy_from_slice(&[0x02, 0x01, 0x19, 0x00, 0x04, 0x00]);
        f[0x0a..0x0c].copy_from_slice(&TRAILER.to_le_bytes());
        f[0x2656..0x2658].copy_from_slice(b"NS");
        f[0x49c..0x4a1].copy_from_slice(&[0x20, 0x41, 0x39, 0x00, 0xd0]);
        f[0x1180..0x1182].copy_from_slice(&2u16.to_le_bytes());
        f[0x1888..0x188a].copy_from_slice(&0x40u16.to_le_bytes());
        for (i, b) in f[0x2212..0x2312].iter_mut().enumerate() {
            *b = u8::try_from(i).unwrap_or(u8::MAX);
        }
        f
    }

    /// The same for the earlier build, its mixer's cells `0xc0` lower.
    pub(crate) fn earlier_file() -> Vec<u8> {
        let mut f = file();
        f.copy_within(0x1180..0x2658, 0x10c0);
        f.truncate(9632);
        f[0x0a..0x0c].copy_from_slice(&EARLIER_TRAILER.to_le_bytes());
        f[0x258a..0x258c].copy_from_slice(b"NS");
        f
    }

    #[test]
    fn the_builds_that_are_read_parse() {
        for (file, code) in [
            (file(), MixerCode::Later),
            (earlier_file(), MixerCode::Earlier),
        ] {
            let d = DmaDriver::parse(&file).expect("the driver");
            assert_eq!(d.code, code);
            assert_eq!(d.time_constant, 0xd0);
            assert_eq!(d.period, 0x0039_4120);
            assert_eq!(d.volume, 0x40);
            assert_eq!(d.cursor, 2);
            assert_eq!(d.curve[0x80], 0x80);
        }
    }

    /// The same header with another trailer is another driver's mixer.
    #[test]
    fn another_build_is_refused() {
        let mut f = file();
        f[0x0a..0x0c].copy_from_slice(&0x2776u16.to_le_bytes());
        let e = DmaDriver::parse(&f).unwrap_err();
        assert!(e.to_string().contains("not read"), "{e}");
        assert!(DmaDriver::parse(b"MUS\0").is_err());
    }
}

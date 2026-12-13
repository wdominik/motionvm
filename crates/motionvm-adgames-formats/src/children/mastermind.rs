//! Shipping MMIND.EXE executable tables and seed relocation validation.
//! Shipping executable SHA-256:
//! `fc8619c1b6d13ecbabaa659bb8d5b9d93351a2fdf11cc7b1fa33d3c427582b41`.

use crate::le::LeImage;
use crate::{Error, Result};

/// Initial digit tables at `0x20010` and `0x20020` in `MMIND.EXE`.
#[derive(Debug)]
pub struct Tables {
    /// Initial four-digit guess at `0x20010`, required to contain zeros.
    pub guess: [i32; 4],
    /// Digit-selection pool at `0x20020`, required to contain digits zero through nine in order.
    pub pool: [i32; 10],
}

impl Tables {
    /// Verifies the shipping layout and BIOS seed relocation before decoding.
    pub fn read(exe: &LeImage) -> Result<Self> {
        super::verify_build(
            exe,
            "MMIND.EXE",
            36_002,
            &[
                (0x115AC, b"\x53\x51\x52\x56\x57\x55\x89\xe5\x83\xec\x08"),
                (0x11DE1, b"\x30\xc0\xee\xb0\x40\xee"),
                (0x12608, b"\xeb\x78"),
                (0x2046C, b"vga.pal\0"),
            ],
        )?;
        super::verify_seed_relocation(&exe.bytes, "MMIND.EXE", 0x5b8, 0x754, [0x6c, 0x04])?;
        let guess = super::integers(exe, 0x10)?;
        let pool = super::integers(exe, 0x20)?;
        if guess != [0; 4] || pool != [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] {
            return Err(Error::format("unsupported MMIND initial digit tables"));
        }
        Ok(Self { guess, pool })
    }
}

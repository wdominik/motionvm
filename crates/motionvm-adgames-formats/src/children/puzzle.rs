//! Shipping PUZZLE.EXE executable tables and seed relocation validation.
//! Shipping executable SHA-256:
//! `3d091fcda24f0e1ac3d5a79b9bb4947827c2f91efd872bf35f0cf4de7119158c`.

use crate::Result;
use crate::le::LeImage;

/// Reads the five original boards at `0x20010`, retaining relocation checks.
pub fn read_boards(exe: &LeImage) -> Result<[[u8; 16]; 5]> {
    super::verify_build(
        exe,
        "PUZZLE.EXE",
        36_406,
        &[
            (0x112E8, b"\x53\x51\x56\x57\x55\x89\xe5\x83\xec\x08"),
            (0x11951, b"\x30\xc0\xee\xb0\x40\xee"),
            (0x1248C, b"\xeb\x78"),
            (0x204C0, b"vga.pal\0"),
        ],
    )?;
    super::verify_seed_relocation(&exe.bytes, "PUZZLE.EXE", 0x2f5, 0x53a, [0xc0, 0x04])?;
    Ok(*exe.va_table::<16, 5>(0x20010)?)
}

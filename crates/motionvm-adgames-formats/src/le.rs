//! Watcom Linear Executable mapping so overlay tables can be sliced at load VAs.
//!
//! `CRAZY.EXE`: object 1, the code, is preferred at `0x10000` and its
//! initialized bytes start at file offset `0x24000`; object 2, the data, at
//! `0x50000` and file offset `0x5E000`.

use crate::error::{Error, Result};
use crate::read;

mod header;
#[cfg(test)]
mod text_tests;

pub use header::{LeInfo, LeObject};

/// Owned Watcom executable bytes with mappings from preferred load addresses to file offsets.
#[derive(Debug, Clone)]
pub struct LeImage {
    /// Complete executable file, including its MZ stub and LE tables.
    pub bytes: Vec<u8>,
    page_size: u32,
    data_pages_offset: u32,
    /// Object descriptors in the file's one-based object-number order.
    pub objects: Vec<LeObject>,
}

impl LeImage {
    /// Reads an owned executable image from caller-supplied bytes.
    pub fn parse(data: &[u8]) -> Result<Self> {
        let bytes = data.to_vec();
        // The image reader keeps its short signature diagnostic; tools attach the offset.
        let header = LeInfo::parse(&bytes).map_err(|error| match error {
            Error::LeSignature { .. } => Error::format("no LE signature"),
            _ => error,
        })?;
        let LeInfo {
            page_size,
            data_pages_offset,
            objects,
            ..
        } = header;
        Ok(Self {
            bytes,
            page_size,
            data_pages_offset,
            objects,
        })
    }

    fn object_file_start(&self, object: u32) -> Option<u32> {
        object_file_start(
            &self.objects,
            self.data_pages_offset,
            self.page_size,
            object,
        )
    }

    fn object_for_va(&self, va: u32) -> Option<(u32, &LeObject)> {
        (1u32..).zip(&self.objects).find(|(_, obj)| {
            let end = obj.reloc_base.saturating_add(
                obj.virtual_size
                    .max(obj.page_count.saturating_mul(self.page_size)),
            );
            va >= obj.reloc_base && va < end
        })
    }

    /// Map a preferred load address to an initialized file byte, excluding unbacked object space.
    pub fn va_to_file(&self, va: u32) -> Option<u32> {
        let (id, obj) = self.object_for_va(va)?;
        let rel = va.checked_sub(obj.reloc_base)?;
        let init_len = obj.page_count.saturating_mul(self.page_size);
        if rel >= init_len {
            return None;
        }
        self.object_file_start(id)?.checked_add(rel)
    }

    /// Initialized bytes at load VA. The on-disk image already holds the
    /// absolute pointers read here as tables with their fixups applied.
    pub fn va_slice(&self, va: u32, len: usize) -> Result<&[u8]> {
        let file = self
            .va_to_file(va)
            .ok_or_else(|| Error::format(format!("VA {va:#x} not in initialized image")))?;
        let s = usize::try_from(file)
            .map_err(|_| Error::format("file offset or length exceeds the host address space"))?;
        let e = s
            .checked_add(len)
            .ok_or_else(|| Error::format("VA slice overflow"))?;
        self.bytes
            .get(s..e)
            .ok_or_else(|| Error::format(format!("VA {va:#x} overruns file")))
    }

    /// `N` initialized bytes at load VA.
    pub fn va_array<const N: usize>(&self, va: u32) -> Result<&[u8; N]> {
        let bytes = self.va_slice(va, N)?;
        bytes
            .first_chunk()
            .ok_or_else(|| read::past_end(bytes, 0, N))
    }

    /// `count` records of `N` bytes each, back to back from load VA.
    pub fn va_records<const N: usize>(&self, va: u32, count: usize) -> Result<&[[u8; N]]> {
        let len = count
            .checked_mul(N)
            .ok_or_else(|| Error::format("VA table size overflow"))?;
        read::records(self.va_slice(va, len)?, 0, count)
    }

    /// A table of `COUNT` records of `N` bytes each at load VA.
    pub fn va_table<const N: usize, const COUNT: usize>(
        &self,
        va: u32,
    ) -> Result<&[[u8; N]; COUNT]> {
        let records = self.va_records::<N>(va, COUNT)?;
        records
            .try_into()
            .map_err(|_| read::past_end(records.as_flattened(), 0, COUNT.saturating_mul(N)))
    }

    /// `N` signed little-endian DWORDs at load VA.
    pub fn va_dwords<const N: usize>(&self, va: u32) -> Result<[i32; N]> {
        Ok(self.va_table::<4, N>(va)?.map(i32::from_le_bytes))
    }

    /// One initialized byte at load VA.
    pub fn va_byte(&self, va: u32) -> Result<u8> {
        let [byte] = *self.va_array(va)?;
        Ok(byte)
    }

    /// Read byte-valued characters through NUL; without NUL, retain at most 256 bytes.
    pub fn c_string(&self, va: u32) -> Result<String> {
        let file = self
            .va_to_file(va)
            .ok_or_else(|| Error::format(format!("string VA {va:#x} not mapped")))?;
        let bytes = read::tail(&self.bytes, read::wide(file))?;
        let n = bytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or_else(|| bytes.len().min(256));
        Ok(bytes.iter().take(n).map(|&b| char::from(b)).collect())
    }

    /// A string at a displacement into object 2, as the code's immediates
    /// below `0x50000` give one.
    pub fn data_disp_string(&self, disp: u32) -> Result<String> {
        self.c_string(disp.wrapping_add(0x50000))
    }

    /// Decode CP437 through NUL within `capacity` bytes of the same initialized
    /// LE object. The capacity includes the terminator; missing NUL is an error.
    pub fn cp437_string(&self, va: u32, capacity: usize) -> Result<String> {
        let (_, object) = self
            .object_for_va(va)
            .ok_or_else(|| Error::format(format!("text VA {va:#x} is not mapped")))?;
        let available = object
            .virtual_size
            .min(object.page_count.saturating_mul(self.page_size))
            .checked_sub(va.saturating_sub(object.reloc_base))
            .ok_or_else(|| Error::format(format!("text VA {va:#x} is not initialized")))?;
        let limit = capacity.min(
            usize::try_from(available)
                .map_err(|_| Error::format("text extent exceeds host address space"))?,
        );
        let mut text = String::new();
        for offset in 0..limit {
            let address = va
                .checked_add(
                    u32::try_from(offset)
                        .map_err(|_| Error::format("text offset exceeds LE address space"))?,
                )
                .ok_or_else(|| Error::format("text VA overflow"))?;
            let byte = self.va_byte(address)?;
            if byte == 0 {
                return Ok(text);
            }
            text.push(crate::text::decode_byte(byte));
        }
        Err(Error::format(format!(
            "text VA {va:#x} has no NUL within {capacity} bytes of its initialized object"
        )))
    }

    /// Decode bounded CP437 at a CRAZY object-2 displacement (base `0x50000`).
    pub fn data_disp_cp437(&self, displacement: u32, capacity: usize) -> Result<String> {
        let va = 0x50000_u32
            .checked_add(displacement)
            .ok_or_else(|| Error::format("text data displacement overflow"))?;
        self.cp437_string(va, capacity)
    }
}

/// Both readers use the shipping contiguous initialized-object layout.
fn object_file_start(
    objects: &[LeObject],
    data_pages_offset: u32,
    page_size: u32,
    object: u32,
) -> Option<u32> {
    let index = usize::try_from(object).ok()?.checked_sub(1)?;
    let obj = objects.get(index)?;
    data_pages_offset.checked_add(obj.page_map_index.checked_sub(1)?.checked_mul(page_size)?)
}

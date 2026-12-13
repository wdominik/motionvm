//! Linear Executable headers and initialized object mapping for Watcom binaries.

use crate::error::{Error, Result};
use crate::read::{self, Record};

use super::object_file_start;

/// One 24-byte LE object descriptor with its preferred base and page-map extent.
#[derive(Debug, Clone)]
pub struct LeObject {
    /// Virtual object size at descriptor offset `+0`.
    pub virtual_size: u32,
    /// Preferred load base at descriptor offset `+4`.
    pub reloc_base: u32,
    /// Raw object attributes at descriptor offset `+8`.
    pub flags: u32,
    /// One-based first page-map entry at descriptor offset `+12`.
    pub page_map_index: u32,
    /// Number of initialized pages at descriptor offset `+16`.
    pub page_count: u32,
}

/// LE header fields and object descriptors used for executable inspection and address mapping.
#[derive(Debug, Clone)]
pub struct LeInfo {
    /// MZ `e_lfanew` value at file offset `0x3C`, pointing to the LE header.
    pub mz_lfanew: u32,
    /// Target CPU identifier at LE header offset `+8`.
    pub cpu: u16,
    /// Target operating-system identifier at LE header offset `+10`.
    pub os: u16,
    /// Raw module flags at LE header offset `+16`.
    pub flags: u32,
    /// Total module page count at LE header offset `+20`.
    pub page_count: u32,
    /// Bytes per page at LE header offset `+40`.
    pub page_size: u32,
    /// Stored final-page byte count at LE header offset `+44`.
    pub last_page_bytes: u32,
    /// One-based entry-point object number at LE header offset `+24`.
    pub eip_object: u32,
    /// Initial instruction offset within the entry object, at LE header `+28`.
    pub eip: u32,
    /// One-based initial stack object number at LE header offset `+32`.
    pub esp_object: u32,
    /// Initial stack offset within its object, at LE header `+36`.
    pub esp: u32,
    /// Absolute file offset of initialized data pages, from LE header `+128`.
    pub data_pages_offset: u32,
    /// Decoded object descriptors in their stored order.
    pub objects: Vec<LeObject>,
    /// Absolute file offset of the LE signature, equal to the MZ header pointer.
    pub le_offset: u32,
    /// Fixup page-table offset relative to the LE header, from `+104`.
    pub fixup_page_table_off: u32,
    /// Fixup record-table offset relative to the LE header, from `+108`.
    pub fixup_record_off: u32,
}

impl LeInfo {
    /// Validate the MZ/LE signatures and read the header and complete object table.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 0x40 || !data.starts_with(b"MZ") {
            return Err(Error::format("not an MZ executable"));
        }
        let lfanew = read::u32le(data, 0x3C)?;
        let le = read::wide(lfanew);
        let header = read::bytes::<0xA0>(data, le)
            .ok()
            .filter(|header| header.starts_with(b"LE"))
            .map(Record)
            .ok_or(Error::LeSignature { offset: lfanew })?;
        let cpu = header.u16::<8>();
        let os = header.u16::<10>();
        let flags = header.u32::<16>();
        let page_count = header.u32::<20>();
        let eip_object = header.u32::<24>();
        let eip = header.u32::<28>();
        let esp_object = header.u32::<32>();
        let esp = header.u32::<36>();
        let page_size = header.u32::<40>();
        let last_page_bytes = header.u32::<44>();
        let obj_table_off = header.u32::<64>();
        let object_count = header.u32::<68>();
        let fixup_page_table_off = header.u32::<104>();
        let fixup_record_off = header.u32::<108>();
        let data_pages_offset = header.u32::<128>();

        let table = le.saturating_add(read::wide(obj_table_off));
        let objects = read::records::<24>(data, table, read::wide(object_count))
            .map_err(|_| Error::format("object table truncated"))?
            .iter()
            .map(|descriptor| {
                let descriptor = Record(descriptor);
                LeObject {
                    virtual_size: descriptor.u32::<0>(),
                    reloc_base: descriptor.u32::<4>(),
                    flags: descriptor.u32::<8>(),
                    page_map_index: descriptor.u32::<12>(),
                    page_count: descriptor.u32::<16>(),
                }
            })
            .collect();

        Ok(Self {
            mz_lfanew: lfanew,
            cpu,
            os,
            flags,
            page_count,
            page_size,
            last_page_bytes,
            eip_object,
            eip,
            esp_object,
            esp,
            data_pages_offset,
            objects,
            le_offset: lfanew,
            fixup_page_table_off,
            fixup_record_off,
        })
    }

    /// File offset of the first initialized byte of `object` (1-based).
    pub fn object_file_start(&self, object: u32) -> Option<u32> {
        object_file_start(
            &self.objects,
            self.data_pages_offset,
            self.page_size,
            object,
        )
    }
}

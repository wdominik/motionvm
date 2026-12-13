//! `.NDX` / `.TOC` / `.RSC` archives (`FILES`, `DIALOGUE`, `SPEECH`).

use crate::error::{Error, Result};
use crate::hash::{name_hash, toc_bucket};
use crate::read::{self, Record};

pub(crate) const NDX_RECORD_SIZE: usize = 24;
const NAME_LEN: usize = 12;
pub(crate) const TOC_SLOTS: usize = 257;
/// TOC sentinel for a hash bucket with no NDX records.
pub const TOC_EMPTY: u32 = 0xFFFF_FFFF;

/// One NDX record (24 bytes).
#[derive(Debug, Clone)]
pub struct NdxRecord {
    /// Resource name decoded through its first NUL in the 12-byte name field.
    pub name: String,
    /// Unmodified name bytes at record offset `+0`, including padding.
    pub name_raw: [u8; NAME_LEN],
    /// Byte offset of the size-prefixed payload in the matching RSC, at `+12`.
    pub offset: u32,
    /// Stored resource-name hash at record offset `+16`.
    pub hash: u32,
    /// Stored TOC bucket number at record offset `+20`.
    pub bucket: u32,
    /// Byte offset of this 24-byte record within the NDX file.
    pub ndx_offset: u32,
}

impl NdxRecord {
    fn parse(bytes: &[u8; NDX_RECORD_SIZE], ndx_offset: u32) -> Self {
        let record = Record(bytes);
        let name_raw = record.bytes::<0, NAME_LEN>();
        let name = name_raw
            .split(|&b| b == 0)
            .next()
            .unwrap_or_default()
            .iter()
            .map(|&b| char::from(b))
            .collect();
        Self {
            name,
            name_raw,
            offset: record.u32::<12>(),
            hash: record.u32::<16>(),
            bucket: record.u32::<20>(),
            ndx_offset,
        }
    }
}

/// NDX + TOC for one archive.
#[derive(Debug)]
pub struct Catalog {
    /// Decoded records in their original NDX order.
    pub records: Vec<NdxRecord>,
    toc: Vec<u32>,
}

impl Catalog {
    /// Parses NDX records after validating TOC size, preserving rejection order.
    pub fn parse(ndx: &[u8], toc_bytes: &[u8]) -> Result<Self> {
        if toc_bytes.len() != TOC_SLOTS * 4 {
            return Err(Error::TocSize {
                size: toc_bytes.len(),
            });
        }
        if !ndx.len().is_multiple_of(NDX_RECORD_SIZE) {
            return Err(Error::NdxSize { size: ndx.len() });
        }
        let records = ndx
            .as_chunks::<NDX_RECORD_SIZE>()
            .0
            .iter()
            .zip((0u32..).step_by(NDX_RECORD_SIZE))
            .map(|(chunk, at)| NdxRecord::parse(chunk, at))
            .collect();
        let toc = toc_bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        Ok(Self { records, toc })
    }

    /// Stored bucket offsets for catalog validation and reporting.
    pub fn toc(&self) -> &[u32] {
        &self.toc
    }

    /// Lookup by 8.3-ish name. NDX stores lowercase; EXE `PlayLines` are
    /// `SP22.VOC`. Hash buckets use the requested bytes, so a case mismatch
    /// must fall through to a linear `eq_ignore_ascii_case` scan.
    pub fn find(&self, name: &str) -> Option<&NdxRecord> {
        let raw: Vec<u8> = name.bytes().take_while(|&b| b != 0).collect();
        let h = name_hash(&raw);
        let bucket = toc_bucket(h);
        if let Some(&start) = self.toc.get(usize::try_from(bucket).ok()?)
            && start != TOC_EMPTY
        {
            let first = read::wide(start) / NDX_RECORD_SIZE;
            let found = self
                .records
                .iter()
                .skip(first)
                .take_while(|rec| rec.bucket == bucket)
                .find(|rec| rec_name_eq(rec, name));
            if found.is_some() {
                return found;
            }
        }
        self.records.iter().find(|r| rec_name_eq(r, name))
    }
}

fn rec_name_eq(rec: &NdxRecord, name: &str) -> bool {
    rec.name.eq_ignore_ascii_case(name)
}

/// Size-prefixed RSC payload at `offset`.
pub fn rsc_payload(rsc: &[u8], offset: u32) -> Result<&[u8]> {
    let mut at = read::Cursor::new(rsc, read::wide(offset));
    let size = at.u32()?;
    at.take(read::wide(size))
}

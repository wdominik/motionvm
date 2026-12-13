//! Format failures without filesystem paths or engine state.

use std::fmt;

use crate::archive::{NDX_RECORD_SIZE, TOC_SLOTS};

/// A byte reader's rejection, preserving its diagnostic text.
///
/// Structured variants retain context for caller-specific diagnostics; size
/// variants let loading wrappers attach the corresponding path. Other failures
/// carry the decoder's own message. This type contains no I/O errors; callers own I/O failures and
/// fallback policy. Permissive readers continue to accept their original inputs.
#[derive(Debug)]
pub enum Error {
    /// A decoder-specific format or UTF-8 failure.
    Format {
        /// Decoder-specific explanation of the rejected bytes.
        what: String,
    },
    /// The MZ header points outside an LE header or at a different signature.
    LeSignature {
        /// LE header file offset supplied by the MZ header.
        offset: u32,
    },
    /// A bitmap's declared pixels extend beyond the supplied archive.
    ImageOverrun {
        /// Declared image width in pixels.
        width: u16,
        /// Declared image height in pixels.
        height: u16,
        /// Byte offset of the image header in the RSC file.
        offset: u32,
        /// Exclusive byte offset implied by the dimensions and header.
        end: usize,
        /// Number of bytes available in the supplied RSC file.
        size: usize,
    },
    /// A font's glyph bytes differ from the widths and height in its header.
    FontPayload {
        /// Number of glyph payload bytes supplied after the font header.
        size: usize,
        /// Payload size implied by the width table and column storage height.
        expected: usize,
        /// Declared glyph height in pixels.
        height: u16,
        /// Bytes required to store one column of glyph bits.
        col_bytes: usize,
    },
    /// A BMS offset table has a partial four-byte entry.
    BmsSize {
        /// Actual byte length of the supplied BMS table.
        size: usize,
    },
    /// An NDX table has a partial 24-byte record.
    NdxSize {
        /// Actual byte length of the supplied NDX table.
        size: usize,
    },
    /// A TOC table does not contain exactly 257 four-byte slots.
    TocSize {
        /// Actual byte length of the supplied TOC table.
        size: usize,
    },
    /// A read past the end of the bytes it was handed.
    Truncated {
        /// Where the read started.
        off: usize,
        /// How many bytes it wanted.
        need: usize,
        /// How many bytes there were.
        have: usize,
    },
}

impl Error {
    pub(crate) fn format(what: impl Into<String>) -> Self {
        Self::Format { what: what.into() }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format { what } => formatter.write_str(what),
            Self::LeSignature { .. } => formatter.write_str("no LE signature"),
            Self::ImageOverrun {
                width,
                height,
                offset,
                ..
            } => {
                write!(formatter, "image {width}x{height} at {offset} overruns RSC")
            }
            Self::FontPayload {
                size,
                expected,
                height,
                ..
            } => {
                write!(
                    formatter,
                    "glyph payload {size} bytes, expected {expected} (height {height})"
                )
            }
            Self::BmsSize { size } => write!(formatter, "size {size} is not a multiple of 4"),
            Self::NdxSize { size } => write!(
                formatter,
                "size {size} is not a multiple of {NDX_RECORD_SIZE}"
            ),
            Self::TocSize { size } => {
                write!(formatter, "expected {} bytes, got {size}", TOC_SLOTS * 4)
            }
            Self::Truncated { off, need, have } => write!(
                formatter,
                "read of {need} bytes at {off:#x} past the end of {have} bytes"
            ),
        }
    }
}

impl std::error::Error for Error {}

/// A decoded value or the reader's format failure.
pub type Result<T> = std::result::Result<T, Error>;

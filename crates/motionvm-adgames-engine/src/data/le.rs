//! Executable file loading for engine resources and original-data consumers.

use std::fs;
use std::path::Path;

use motionvm_adgames_formats::le::LeImage;

use crate::{Error, Result};

/// Loads an LE image while retaining path-bearing I/O errors.
pub(crate) fn load_le(path: &Path) -> Result<LeImage> {
    let bytes = fs::read(path).map_err(|error| Error::io(path, error))?;
    LeImage::parse(&bytes).map_err(|error| Error::in_file(path, error))
}

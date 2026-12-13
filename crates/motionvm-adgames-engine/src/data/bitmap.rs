//! BMS table loading and path-bearing size diagnostics.

use std::fs;
use std::path::Path;

use crate::{Error, Result};

pub(crate) fn read_bms(path: &Path) -> Result<Vec<u32>> {
    let bytes = fs::read(path).map_err(|error| Error::io(path, error))?;
    motionvm_adgames_formats::bitmap::read_bms(&bytes).map_err(|error| Error::in_file(path, error))
}

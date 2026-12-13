//! Archive catalog loading with the original read and error ordering.

use std::fs;
use std::path::Path;

use motionvm_adgames_formats::archive::Catalog;

use crate::{Error, Result};

pub(crate) fn load_catalog(ndx_path: &Path, toc_path: &Path) -> Result<Catalog> {
    let ndx = fs::read(ndx_path).map_err(|error| Error::io(ndx_path, error))?;
    let toc_bytes = fs::read(toc_path).map_err(|error| Error::io(toc_path, error))?;
    Catalog::parse(&ndx, &toc_bytes).map_err(|error| match error {
        motionvm_adgames_formats::Error::TocSize { .. } => Error::in_file(toc_path, error),
        _ => Error::in_file(ndx_path, error),
    })
}

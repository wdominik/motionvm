//! Errors from loading shipping files or running the game.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Failure while reading Crazy Circus data or running the game.
#[derive(Debug)]
pub enum Error {
    /// Filesystem failure with an optional resource path.
    Io {
        /// Resource path associated with the failed operation, when known.
        path: Option<PathBuf>,
        /// Underlying filesystem error.
        source: io::Error,
    },
    /// A shipped file that would not read as what it has to be.
    ///
    /// The path is carried where it is known, because the reader's own
    /// message does not have it.
    Data {
        /// The file the reader was handed, when known.
        path: Option<PathBuf>,
        /// What the reader said.
        source: motionvm_adgames_formats::Error,
    },
    /// Malformed resource bytes or invalid input.
    Format {
        /// Diagnostic describing the invalid resource or input.
        what: String,
    },
    /// Required named file or archive record is absent.
    Missing {
        /// Name of the missing resource.
        name: String,
    },
}

impl Error {
    /// Construct a diagnostic for invalid resource bytes or input.
    pub(crate) fn format(what: impl Into<String>) -> Self {
        Self::Format { what: what.into() }
    }

    pub(crate) fn missing(name: impl Into<String>) -> Self {
        Self::Missing { name: name.into() }
    }

    /// A reader's refusal of the file at `path`, which the reader itself
    /// does not know.
    pub(crate) fn in_file(path: &Path, source: motionvm_adgames_formats::Error) -> Self {
        Self::Data {
            path: Some(path.to_owned()),
            source,
        }
    }

    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: Some(path.into()),
            source,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => match path {
                Some(p) => write!(f, "{}: {source}", p.display()),
                None => write!(f, "{source}"),
            },
            Self::Data { path, source } => match path {
                Some(p) => write!(f, "{}: {source}", p.display()),
                None => write!(f, "{source}"),
            },
            Self::Format { what } => write!(f, "{what}"),
            Self::Missing { name } => write!(f, "required file or record not found: {name}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Data { source, .. } => Some(source),
            Self::Format { .. } | Self::Missing { .. } => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(source: io::Error) -> Self {
        Self::Io { path: None, source }
    }
}

impl From<motionvm_adgames_formats::Error> for Error {
    fn from(source: motionvm_adgames_formats::Error) -> Self {
        Self::Data { path: None, source }
    }
}

/// Engine result retaining resource and runtime diagnostics.
pub type Result<T> = std::result::Result<T, Error>;

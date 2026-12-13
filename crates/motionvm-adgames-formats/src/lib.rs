//! Byte formats from the shipping Crazy Circus resources and executables.
//!
//! Readers preserve each format's integer, malformed-input, and text policies.
//! The caller supplies bytes and owns loading, resource selection, and runtime
//! state. LE and archive names retain numeric byte-to-character conversion;
//! dialogue characters use the separate CP437 table in [`text`].

#![cfg_attr(
    not(test),
    deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)
)]

pub mod archive;
pub mod bitmap;
pub mod children;
mod error;
pub mod executable;
pub mod font;
pub mod gtl;
pub mod hash;
pub mod le;
pub mod palette;
mod read;
pub mod save;
pub mod sound_ini;
pub mod text;
pub mod voc;
pub mod xmi;

pub use error::{Error, Result};

//! Engine-facing MPLAY record names and resource variant selection.

pub(super) use motionvm_adgames_formats::children::mplay::{
    BELT_ITEM, Belt, CAPACITY, Descriptor, Layout, PEG_ITEM, Program, WIRE_ITEM, Wire,
};

#[cfg(test)]
pub(super) use motionvm_adgames_formats::children::mplay::{ComponentProgram, Configuration};

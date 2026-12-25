//! The parsec1993 generation: the library *Das Telekommando kehrt zurück*
//! is linked against, a year before the one `parsec1994` reads.
//!
//! What is here is the boundary the game's logic is written against
//! ([`Api`]), the shape a room's logic has ([`Logic`]), the runner that
//! holds that logic to traces of the original routines (`trace`), and the
//! runtime behind the boundary ([`runtime`]) with the program that drives
//! it ([`program`]). A routine the runtime has not got reports itself. The
//! title program runs on the same runtime ([`title`]), and [`install`] is
//! the two as a host plays them. No part of `parsec1994` is assumed to hold
//! for this program.

pub(crate) mod api;
pub(crate) mod install;
pub(crate) mod logic;
pub(crate) mod notice;
pub(crate) mod program;
pub(crate) mod runtime;
pub(crate) mod title;
#[cfg(test)]
pub(crate) mod trace;

pub(crate) use api::{Api, Far};
pub(crate) use logic::{Logic, Sequence, Turn};

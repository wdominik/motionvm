//! A trace case and its outcome: the lines of a case file and the text a
//! case's digest is taken over.
//!
//! A case is one entry point of a title's logic and one set of inputs,
//! written as a head line in the crate's `tests/`; an outcome is what the
//! logic did when it ran against a stand-in engine. Both are the same for
//! every generation, so that a digest of our run can be held against one of
//! the original routine's whichever library the program is linked against:
//! what a head's keys mean to the stand-in, and which entries there are, is
//! each generation's runner (`parsec1993::trace`, `parsec1994::trace`).

use std::collections::BTreeMap;

/// One case: its entry and its inputs.
#[derive(Debug, Clone)]
pub(crate) struct Case {
    pub(crate) entry: String,
    /// The inputs as the head writes them, after the entry and its
    /// address.
    inputs: String,
    /// The inputs by key: `frames`, `set`, `wset`, `ret` and the rest.
    pub(crate) params: BTreeMap<String, String>,
}

impl Case {
    /// The case's name in the digest table: the entry and eight hex digits
    /// of an FNV-1a 64 over its inputs, so that two cases of one entry
    /// have two names and a name does not depend on where in the file its
    /// case stands.
    pub(crate) fn name(&self) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in self.inputs.as_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{}.{:08x}", self.entry, h & 0xFFFF_FFFF)
    }
}

/// What a case did: the calls in order, the bytes changed, the end.
pub(crate) struct Outcome {
    /// The calls in order, each `seg:off(words)`.
    pub(crate) calls: Vec<String>,
    /// The bytes changed, as the stand-in's `diff` writes them.
    pub(crate) diff: String,
    /// How the case ended.
    pub(crate) end: String,
}

impl Outcome {
    /// The text the digest is taken over: a line per call, then `diff`
    /// and `end`, as in the module's example.
    pub(crate) fn text(&self) -> String {
        let mut t = String::new();
        for c in &self.calls {
            t.push_str("call ");
            t.push_str(c);
            t.push('\n');
        }
        t.push_str("diff ");
        t.push_str(&self.diff);
        t.push('\n');
        t.push_str("end ");
        t.push_str(&self.end);
        t.push('\n');
        t
    }
}

/// Reads the head lines of a case file; everything else is ignored.
pub(crate) fn parse(text: &str) -> Vec<Case> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("case "))
        .map(|rest| {
            let mut w = rest.splitn(3, ' ');
            let entry = w.next().unwrap_or_default().to_string();
            let _at = w.next();
            let inputs = w.next().unwrap_or_default().trim().to_string();
            let params = inputs
                .split_whitespace()
                .filter_map(|kv| kv.split_once('='))
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            Case {
                entry,
                inputs,
                params,
            }
        })
        .collect()
}

/// A hexadecimal word of a head, with or without `0x`; 0 for what is
/// none.
pub(crate) fn hex(s: &str) -> u16 {
    u16::from_str_radix(s.trim_start_matches("0x"), 16).unwrap_or(0)
}

//! Runtime decoding of the eight CRAZY content blocks and room busy lists.
//! Addresses name initialized data, not operands of the routines that read it.

use crate::le::LeImage;
use crate::read;
use crate::{Error, Result};

/// The eight main content blocks, plus the 40 lists passed to `0x17BC8`.
#[derive(Debug)]
pub struct Content {
    /// `0x10E10`: 44 object-2 pointers, archive names normalized to lowercase.
    pub music: Vec<String>,
    /// `0x10EC0`: 21 object-2 pointers, archive names normalized to lowercase.
    pub sounds: Vec<String>,
    /// `0x11118`: eight CP437 strings in fixed 80-byte slots.
    pub prompts: Vec<String>,
    /// `0x11398`: nine manual pages by eight prompts, signed DWORD answers.
    pub answers: [i32; 72],
    /// `0x110D8`: idle selector 2, five signed DWORD offsets.
    pub idle_a: [i32; 5],
    /// `0x110EC`: other idle selectors, five signed DWORD offsets.
    pub idle_b: [i32; 5],
    /// `0x11100`: six signed DWORD bank scenery offsets.
    pub bank_scenery: [i32; 6],
    /// `0x114F4`: nine object-2 pointers to CP437 credits.
    pub credits: Vec<String>,
    /// Per-room lists, including the original -1 sentinels. Rooms 5–8 share
    /// handler 4 and therefore its list; all other populated slots have their
    /// own verified callsite. Relative object IDs keep their original meaning.
    pub busy: [Vec<i32>; 44],
}

impl Content {
    /// Decode original initialized bytes, propagating malformed strings/blocks.
    pub fn read(exe: &LeImage) -> Result<Self> {
        let mut busy = std::array::from_fn(|_| Vec::new());
        // Handler room, list VA, count VA (the two intervening temporaries are excluded).
        for (room, start, count) in [
            (0, 0x865AC, 0x865B0),
            (1, 0x865B4, 0x865B8),
            (2, 0x865BC, 0x865C0),
            (3, 0x865C4, 0x865CC),
            (4, 0x865D0, 0x865D4),
            (9, 0x865D8, 0x865E8),
            (10, 0x865EC, 0x865F0),
            (11, 0x865F8, 0x865FC),
            (12, 0x86600, 0x86604),
            (13, 0x86608, 0x8660C),
            (14, 0x86610, 0x86614),
            (15, 0x86618, 0x86620),
            (16, 0x86624, 0x86628),
            (17, 0x8662C, 0x86630),
            (18, 0x86634, 0x86638),
            (19, 0x8663C, 0x86640),
            (20, 0x86644, 0x86648),
            (21, 0x8664C, 0x86654),
            (22, 0x86658, 0x86660),
            (23, 0x86664, 0x86668),
            (24, 0x8666C, 0x86678),
            (25, 0x8667C, 0x86684),
            (26, 0x86688, 0x866A0),
            (27, 0x866A4, 0x866A8),
            (28, 0x866AC, 0x866C4),
            (29, 0x866C8, 0x866E0),
            (30, 0x866E8, 0x866F0),
            (31, 0x866F4, 0x86704),
            (32, 0x86708, 0x8670C),
            (33, 0x86710, 0x86714),
            (34, 0x86718, 0x86724),
            (35, 0x86728, 0x8672C),
            (36, 0x86730, 0x86734),
            (37, 0x86738, 0x8673C),
            (38, 0x86740, 0x86744),
            (39, 0x86748, 0x8674C),
            (40, 0x86750, 0x86754),
            (41, 0x86758, 0x8675C),
            (42, 0x86760, 0x86764),
            (43, 0x86768, 0x86770),
        ] {
            if let Some(list) = busy.get_mut(room) {
                *list = read_busy(exe, start, count)?;
            }
        }
        let handler_4 = busy.get(4).cloned().unwrap_or_default();
        for list in busy.iter_mut().take(9).skip(5) {
            list.clone_from(&handler_4);
        }
        Ok(Self {
            music: pointer_strings(exe, 0x10E10, 44)?
                .into_iter()
                .map(|s| s.to_ascii_lowercase())
                .collect(),
            sounds: pointer_strings(exe, 0x10EC0, 21)?
                .into_iter()
                .map(|s| s.to_ascii_lowercase())
                .collect(),
            prompts: (0x11118..)
                .step_by(80)
                .take(8)
                .map(|va| exe.cp437_string(va, 80))
                .collect::<Result<_>>()?,
            answers: words(exe, 0x11398)?,
            idle_a: words(exe, 0x110D8)?,
            idle_b: words(exe, 0x110EC)?,
            bank_scenery: words(exe, 0x11100)?,
            credits: pointer_strings(exe, 0x114F4, 9)?,
            busy,
        })
    }
}

fn words<const N: usize>(exe: &LeImage, va: u32) -> Result<[i32; N]> {
    let mut out = [0; N];
    for (word, bytes) in out.iter_mut().zip(exe.va_records::<4>(va, N)?) {
        *word = i32::from_le_bytes(*bytes);
    }
    Ok(out)
}

fn pointer_strings(exe: &LeImage, va: u32, count: usize) -> Result<Vec<String>> {
    exe.va_records::<4>(va, count)?
        .iter()
        .map(|word| {
            let displacement = u32::from_le_bytes(*word);
            exe.data_disp_cp437(displacement, 256)
        })
        .collect()
}

/// Decode a list and its trailing signed DWORD count. The verified count address
/// bounds the list independently of its stored count; negative/oversized counts
/// fail before allocation. `-1` entries remain sentinels, not object indices.
pub fn read_busy(exe: &LeImage, start: u32, count_va: u32) -> Result<Vec<i32>> {
    let extent = count_va
        .checked_sub(start)
        .filter(|n| n % 4 == 0)
        .ok_or_else(|| Error::format("invalid busy list/count addresses"))?;
    let [count] = words::<1>(exe, count_va)?;
    if u32::try_from(count).ok() != Some(extent / 4) {
        return Err(Error::format(format!(
            "busy list {start:#x} count does not match its bounded extent"
        )));
    }
    Ok(exe
        .va_records::<4>(start, read::wide(extent / 4))?
        .iter()
        .map(|word| i32::from_le_bytes(*word))
        .collect())
}

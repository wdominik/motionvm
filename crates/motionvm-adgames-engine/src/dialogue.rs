//! Conversation/cutscene system: start `0x13E78(id)` → per-frame dispatch
//! `0x1B250` (id → speaker prefix + script table) → runner `0x19BD4` →
//! teardown `0x16DD0`.
//!
//! A conversation is a linear, fully automatic line script. Script records
//! are **10 bytes in the EXE data object**: `{u32 voc_nr, u8 speaker(1=NPC),
//! u8 pad, u32 text_ptr}` (text at ptr+0x50000, cp437); voc 99 is a
//! subtitle-only continuation line (no VOC file exists). The line **count**
//! is not in the table — it comes from the `0x13E78` leaf (`[0x6975E]`).
//! Content is read from `CRAZY.EXE` at runtime, so lines and text are 1:1
//! by construction; only counts, sprite sets and prefixes are written here.

pub(crate) use motionvm_adgames_formats::executable::dialogue_records::read_cstr;
pub(crate) use motionvm_adgames_formats::executable::dialogue_records::{
    Line, read_script, read_speaker_byte,
};

mod definitions;
mod dispatch;
use dispatch::DIALOGUE_DEFS;

pub(crate) use definitions::{ITEM_SETUPS, ItemSetup, SpriteOrigin};

pub(crate) fn item_setup(id: u32) -> Option<&'static ItemSetup> {
    ITEM_SETUPS.iter().find(|s| s.id == id)
}

/// State-dependent leaves: scene 2F's twin heads (`0x1514A`), scene 49's
/// NPC fallback (`0x15A74`), and scene 53's protagonist heads (`0x15F36`).
pub(crate) fn item_setup_for_state(
    id: u32,
    player_base: i32,
    speaker_choice: u8,
) -> Option<ItemSetup> {
    let mut setup = *item_setup(id)?;
    if id == 0x49 {
        let (listening, talking) = match speaker_choice {
            0 => (0x61, 0x60),
            1 => (0x5F, 0x5E),
            _ => (0x63, 0x62),
        };
        setup.npc_idle_b = listening;
        setup.npc_listen_b = listening;
        setup.npc_talk_b = talking;
    }
    // `0x1514A..0x15221`: the other twin uses an adjacent absolute
    // head set, not an object-base-relative pair.
    if id == 0x2F && player_base != 0 {
        setup.npc_idle_a = 0x52;
        setup.npc_talk_a = 0x54;
        setup.npc_talk_b = 0x56;
        setup.npc_listen_a = 0x52;
    }
    if id == 0x53 && player_base != 0 {
        setup.player_talk_offset = 0x68;
        setup.player_listen_offset = 0x67;
    }
    if id == 0x85 && player_base != 0 {
        setup.npc_idle_a = 0x56;
        setup.npc_talk_a = 0x55;
        setup.npc_listen_a = 0x56;
    }
    if matches!(id, 0x94 | 0x95) && player_base != 0 {
        setup.actor_override = Some((SpriteOrigin::Absolute, 0x5C));
        setup.player_talk_offset = 0x5D;
        setup.player_listen_offset = 0x5C;
    }
    Some(setup)
}

pub(crate) fn dialogue_def(id: u32, player_base: i32) -> Option<(&'static str, u32)> {
    // 0x1C565: the same six-line scene has distinct protagonist text tables.
    if id == 0x8E && player_base != 0 {
        return Some(("fr", 0x86078));
    }
    // 0x1BCBB / 0x1BD00 / 0x1BD2D choose the corresponding twin's voice.
    if player_base != 0 {
        match id {
            0x83 => return Some(("pa", 0x85DF0)),
            0x85 => return Some(("fr", 0x85EB0)),
            0x2F => return Some(("fr", 0x83B78)),
            0x35 => return Some(("fr", 0x83E28)),
            0x37 => return Some(("fr", 0x83EE0)),
            0x22D => return Some(("je", 0x83FD4)),
            _ => {}
        }
    }
    DIALOGUE_DEFS.iter().find(|d| d.0 == id).map(|d| (d.1, d.2))
}

/// Text-only pacing (`[0x68ED6] == 0`), table at code VA `0x19BC4`,
/// indexed by text speed `[0x68EDE]` − 1: (line hold, mouth tail) ticks.
pub(crate) const TEXT_SPEED: [(u32, u32); 4] = [(0x0F, 0x0A), (0x32, 0x28), (0x64, 0x46), (3, 2)];

/// The dispatcher may reuse voice assets under a different scene number.
/// 0x1C59E passes ebx=0x92 even for logical scene 0xA1.
pub(crate) fn voice_id(scene: u32) -> u32 {
    match scene {
        0xEA => 0x69,
        0x1BC => 0x29A,
        0x92..=0x96 => scene + 1,
        0x99 => 0x9A,
        0x9A => 0x9B,
        0x9D => 0x9C,
        0xA1 => 0x92,
        0x22B => 0x1BC,
        0x22C => 0x22B,
        0x22D => 0x8C,
        _ => scene,
    }
}

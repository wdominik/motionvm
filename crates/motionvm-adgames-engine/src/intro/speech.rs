//! Intro narration and dialogue helpers at `0x3C388` / `0x3C3E0`.

use super::tables::DIALOGUE;
use crate::flags;
use crate::game::Game;

/// Narration cases 16/17/18/21: `0x12840(voc)` (speech-gated), pending flag
/// when `[0x68ED6] == 2`, else `0x3C3E0` channel-2 text.
pub(super) fn narration(game: &mut Game, voc: &str, text: &str, x: i32, y: i32, seed: u32) {
    game.play_narration_sample(voc);
    if game.flags[flags::SPEECH_MODE] == 2 {
        game.boot.intro.pending_line = true;
    }
    if game.flags[flags::SPEECH_MODE] < 2 {
        game.subtitles.intro_status_line(text, 0xE0, x, y, seed);
    }
}

/// Debug-only stage directions (cases 22/23/27), `[0x68EDF] == 1` paths.
pub(super) fn stage_direction(game: &mut Game, text: &str, x: i32, y: i32, seed: u32) {
    game.subtitles.intro_status_line(text, 0xE0, x, y, seed);
}

/// Dialogue cases 29..=42: wait `ticks + [ebp-0x10] + 0x19`; debug flag swaps
/// the line and skips the VOC (cases 29..38), `0x127D0(voc)` otherwise with
/// the subtitle when `[0x68ED6] < 2` (`0x3C388`).
pub(super) fn dialogue_case(game: &mut Game, idx: usize) {
    let d = &DIALOGUE[idx];
    let base = game.boot.intro.dialogue_duration;
    game.boot.intro.wait_kind = 0x63;
    game.boot.intro.deadline = game.clock.ticks.wrapping_add(base).wrapping_add(0x19);
    let debug = game.flags[flags::DEBUG_ENABLED] != 0;
    if debug && d.debug_text_va != 0 {
        game.subtitles
            .intro_subtitle(&game.data.text(d.debug_text_va), d.color, base);
        return;
    }
    game.play_dialogue_sample(d.voc); // `0x127D0`
    if game.flags[flags::SPEECH_MODE] == 2 {
        game.boot.intro.pending_line = true;
    }
    if game.flags[flags::SPEECH_MODE] < 2 {
        game.subtitles
            .intro_subtitle(&game.data.text(d.text_va), d.color, base);
    }
}

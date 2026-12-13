//! Host input delivery in callback order; no family-specific interpretation.

use motionvm_playable::{Key, KeyPress, Playable, PointerPosition};

/// A press precedes its typed text exactly once. Control keys without platform
/// text still have their ordinary typed character; releases never type.
pub(crate) fn key(game: &mut dyn Playable, press: &KeyPress, down: bool, text: Option<&str>) {
    if !down {
        game.key_up(press);
        return;
    }
    game.key_down(press);
    let text = text.or(match press.key {
        Key::Escape => Some("\u{1b}"),
        Key::Enter => Some("\r"),
        Key::Backspace => Some("\u{8}"),
        Key::Space => Some(" "),
        _ => None,
    });
    if let Some(text) = text {
        game.text(text, Some(press));
    }
}

/// Called only after current input is drained. Taking a request does not
/// synthesize input or restore button levels. Cache changes require a
/// successful OS effect; a failure is returned for the host's diagnostic.
pub(crate) fn finish_pointer(
    game: &mut dyn Playable,
    cursor: &mut (i32, i32),
    warp: impl FnOnce(PointerPosition) -> Result<(), String>,
) -> Result<(), String> {
    if let Some(target) = game.take_pointer_request() {
        warp(target)?;
        *cursor = (target.x, target.y);
    }
    Ok(())
}

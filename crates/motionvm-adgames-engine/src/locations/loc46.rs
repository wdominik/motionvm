//! Board-success scene entry: dispatcher `0x3FCC5`, helper `0x39924`.
//! The byte gate applies to every call, irrespective of cursor or slot.

use crate::flags;
use crate::{Game, Result};

pub(crate) fn handle(game: &mut Game, _cursor: i32, _slot: i32) -> Result<()> {
    if game.flags[flags::CHAPTER_TRANSITION_ACTIVE] != 0 {
        let music = game.data.exe.data_disp_string(0x52498)?;
        game.play_xmi_named(&music);
        game.scene.show_object(0x20);
    }
    Ok(())
}

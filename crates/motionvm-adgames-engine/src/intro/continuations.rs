//! Return points after blocking palette calls in the `0x3C528` intro.

use super::speech::{dialogue_case, narration};
use crate::error::{Error, Result};
use crate::game::Game;
use crate::subtitles;

/// Resume only the instructions following a blocking palette call.
/// Deadlines use the game clock at return, not the clock at case entry.
pub(crate) fn resume_case(game: &mut Game, case: u32) -> Result<()> {
    match case {
        3 => {
            // 0x3C68A..0x3C6A7.
            game.boot.intro.wait_sprite = 0x1F;
            game.scene.show_object(0x1F);
            game.boot.intro.wait_kind = 0x1C;
            game.scene.show_object(0x21);
        }
        10 => {
            // 0x3C8C2..0x3C8D2.
            game.scene.show_object(game.boot.intro.wait_sprite);
            game.boot.intro.wait_kind = 0x63;
            game.boot.intro.deadline = game.clock.ticks.wrapping_add(0x1E);
        }
        14 => {} // 0x3CBD9 jumps directly to the common wait tail.
        16 => {
            // 0x3CC01..0x3CC40.
            narration(game, "SP22.VOC", &game.data.text(0xA2C2C), 0xA0, 0x64, 0x6E);
            game.boot.intro.deadline = game.clock.ticks.wrapping_add(0x6E);
            game.boot.intro.wait_kind = 0x63;
        }
        19 => {
            // 0x3CCD2..0x3CD16, then 0x3DE04.
            game.scene.hide_object(game.boot.intro.wait_sprite);
            game.scene.hide_object(0x40);
            game.subtitles.channel_clear(subtitles::STATUS);
            game.subtitles.channels[subtitles::STATUS].countdown =
                game.subtitles.channels[subtitles::STATUS].seed; // Empty 0x40E7C write.
            game.compose_intro()?; // 0x3CD11, before the fresh clock read.
            game.boot.intro.wait_kind = 0x63;
            game.boot.intro.deadline = game.clock.ticks.wrapping_add(0x0A);
        }
        21 => {
            // 0x3CD5A..0x3CDC3.
            game.boot.intro.wait_sprite = 0x2A;
            game.play_xmi_named("zoff18.xmi");
            game.scene.show_object(0x2A);
            game.scene.show_object(0x2B);
            game.scene.show_object(0x29);
            narration(game, "SP25.VOC", &game.data.text(0xA2D2C), 0, 0xB4, 0x78);
            game.boot.intro.deadline = game.clock.ticks.wrapping_add(0x64);
            game.boot.intro.wait_kind = 0x63;
        }
        28 => {
            // 0x3D0E4..0x3D1B7.
            game.scene.hide_object(0x2D);
            game.scene.hide_object(0x33);
            game.scene.hide_object(0x40);
            game.scene.hide_object(game.boot.intro.wait_sprite);
            game.subtitles.channel_clear(subtitles::STATUS);
            game.subtitles.channels[subtitles::STATUS].countdown =
                game.subtitles.channels[subtitles::STATUS].seed; // Empty 0x40E7C write.
            game.compose_intro()?; // 0x3D155, before the fresh clock read.
            game.boot.intro.wait_kind = 0x63;
            game.boot.intro.deadline = game.clock.ticks.wrapping_add(5);
            game.play_sample("pui.voc");
        }
        29 => {
            // 0x3D1F6..0x3D289. Reuse the normal dialogue setup after the fade.
            game.play_xmi_named("zoff30.xmi");
            game.scene.show_object(0x3D);
            game.scene.show_object(0x3B);
            game.scene.show_object(0x39);
            game.scene.show_object(0x34);
            game.boot.intro.wait_sprite = 0x34;
            dialogue_case(game, 0);
        }
        _ => {
            return Err(Error::format(format!(
                "intro case {case} has no fade continuation"
            )));
        }
    }
    Ok(())
}

//! The `0x3C528` intro switch retains its original case ordering.

use super::speech::{dialogue_case, narration, stage_direction};
use super::tables::CREDIT_CASES;
use crate::error::Result;
use crate::flags;
use crate::game::{Continuation, Game};

/// `0x3C528`: kidnapping first object slot `0x28`.
const KIDNAPPING_FIRST_OBJECT: usize = 0x28;

/// `0x3C528`: kidnapping second object slot `0x40`.
const KIDNAPPING_SECOND_OBJECT: usize = 0x40;

/// Sprite show/hide pairs per animation phase are written inline in
/// `run_case`. Cache-load loops (`show; hide` in the EXE preloader idiom)
/// reduce to `frame = 0` + stay hidden and are dropped here: bitmaps are
/// loaded when first drawn, so there is no cache to warm.
/// Mirrors the intro case dispatch at `0x3C528`, branch for branch.
#[expect(
    clippy::too_many_lines,
    reason = "mirrors intro case dispatch at 0x3C528, branch for branch"
)]
pub(crate) fn run_case(game: &mut Game, case: u32) -> Result<()> {
    let ticks = game.clock.ticks;
    let debug = game.flags[flags::DEBUG_ENABLED] != 0; // [0x68EDF]
    macro_rules! st {
        () => {
            game.boot.intro
        };
    }
    st!().case = case;
    st!().pending_line = false;
    match case {
        0 => {
            st!().wait_sprite = 0x1D;
            st!().wait_kind = 0x1D;
            game.scene.show_object(0x1D);
        }
        1 => {
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x1E);
        }
        2 => {
            game.play_sfx(12); // PROPF.VOC
            game.play_xmi_named("zoff14.xmi");
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0A);
        }
        3 => {
            // Cache loop show/hide 0x1E..0x23 (preloader idiom).
            for id in 0x1E..=0x23 {
                if let Some(f) = usize::try_from(id)
                    .ok()
                    .and_then(|index| game.scene.frame.get_mut(index))
                {
                    *f = 0;
                }
            }
            game.apply_palette_file("bombe.pal");
            game.fade_in_then(Continuation::IntroCase(case));
        }
        4 => {
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            st!().wait_sprite = 0x20;
            st!().wait_kind = 0x0E;
            game.scene.show_object(0x20);
        }
        5 => {
            game.scene.hide_object(0x21);
            game.scene.show_object(0x23);
            game.play_sample("drimcras.voc");
            st!().wait_kind = 0x12;
        }
        6 => {
            st!().wait_kind = 0x14;
            game.scene.show_object(0x23);
        }
        7 => {
            game.play_sample("sliddown.voc");
            st!().wait_kind = 0x18;
        }
        8 => {
            // `c` pressed during this case sets `[0x68EDF] = 1`.
            st!().wait_sprite = 0x22;
            st!().wait_kind = 0x16;
            game.scene.show_object(0x22);
        }
        9 => {
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.hide_object(0x20);
            game.scene.hide_object(0x23);
            st!().wait_sprite = 0x1E;
            game.scene.show_object(0x1E);
            game.play_xmi_named("zoff13.xmi");
            game.play_sample("ballon.voc");
            st!().wait_kind = 7;
        }
        10 => {
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.compose_intro()?; // 0x3C89D: offscreen, without the cursor.
            st!().wait_sprite = 0x27; // 0x3C8B1, before the blocking call.
            game.apply_palette_file("titelpal.pal");
            game.fade_in_then(Continuation::IntroCase(case));
        }
        11 => {
            st!().wait_sprite = 0x26;
            game.scene.show_object(0x26);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x1E);
            game.play_sample("hupe1.voc");
        }
        12 => {
            st!().wait_sprite = 0x25;
            game.scene.show_object(0x25);
            // Enable the two easter-egg quads + the skip area on loc 48.
            game.scene.enable_slot(0);
            game.scene.enable_slot(1);
            game.scene.enable_slot(2);
            game.play_sample("hupe2.voc");
            st!().wait_kind = 0x6F;
            st!().deadline = ticks.wrapping_add(0x12C);
            game.input.cursor = 0x55;
        }
        13 => {
            for id in 0x24..=0x27 {
                game.scene.hide_object(id);
            }
            game.scene.disable_slot(0);
            game.scene.disable_slot(1);
            game.scene.disable_slot(2);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0A);
            game.input.cursor = 0x54;
        }
        14 => {
            game.play_xmi_named("zoff01.xmi");
            // Cache loop 0x28 / 0x40.
            game.scene.frame[KIDNAPPING_FIRST_OBJECT] = 0;
            game.scene.frame[KIDNAPPING_SECOND_OBJECT] = 0;
            game.apply_palette_file("loc04.pal");
            game.fade_in_then(Continuation::IntroCase(case));
        }
        15 => {
            game.scene.show_object(0x40);
            st!().wait_sprite = 0x28;
            game.scene.show_object(0x28);
        }
        16 => {
            game.fade_in_then(Continuation::IntroCase(case));
        }
        17 => {
            narration(game, "SP23.VOC", &game.data.text(0xA2C74), 0xA0, 0x64, 0x64);
            st!().deadline = ticks.wrapping_add(0x64);
            st!().wait_kind = 0x63;
        }
        18 => {
            narration(game, "SP24.VOC", &game.data.text(0xA2CD4), 0xA0, 0x64, 0x64);
            st!().deadline = ticks.wrapping_add(0x5A);
            st!().wait_kind = 0x63;
        }
        19 => {
            game.fade_out_then(Continuation::IntroCase(case));
        }
        20 => {
            // Cache loop 0x2C..0x33.
            for id in 0x2C..=0x33 {
                if let Some(f) = usize::try_from(id)
                    .ok()
                    .and_then(|index| game.scene.frame.get_mut(index))
                {
                    *f = 0;
                }
            }
            game.scene.show_object(0x40);
        }
        21 => {
            game.fade_in_then(Continuation::IntroCase(case));
        }
        22 => {
            game.play_xmi_named("zoff04.xmi");
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.hide_object(0x2B);
            game.scene.hide_object(0x29);
            st!().wait_sprite = 0x2C;
            game.scene.show_object(0x2C);
            if debug {
                stage_direction(game, &game.data.text(0xA2D54), 0, 0xAA, 0x78);
            }
            st!().deadline = ticks.wrapping_add(0x28);
            st!().wait_kind = 0x63;
        }
        23 => {
            game.play_xmi_named("zoff18.xmi");
            st!().wait_sprite = 0x31;
            game.scene.show_object(0x31);
            if debug {
                stage_direction(game, &game.data.text(0xA2D84), 0, 0xAA, 0x64);
            }
            st!().wait_kind = 9;
            game.play_sample("breaks2.voc");
        }
        24 => {
            game.scene.show_object(0x30);
            game.scene.hide_object(0x2C);
            st!().wait_sprite = 0x2E;
            st!().wait_kind = 0x1D;
            game.scene.show_object(0x2E);
            game.play_sample("sngarab.voc");
        }
        25 => {
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            st!().wait_sprite = 0x2F;
            st!().wait_kind = 1;
            game.scene.show_object(0x2D);
            game.scene.show_object(0x2F);
            game.play_sample("fxfeder.voc");
        }
        26 => {
            game.scene.hide_object(0x30);
            st!().wait_kind = 0x15;
        }
        27 => {
            game.scene.hide_object(0x31);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            st!().wait_sprite = 0x32;
            game.scene.show_object(0x33);
            game.scene.show_object(0x32);
            if debug {
                stage_direction(game, &game.data.text(0xA2DE4), 0, 0xAA, 0x64);
            }
            st!().wait_kind = 0x0E;
            game.play_sample("fxhub.voc");
        }
        28 => {
            game.fade_out_then(Continuation::IntroCase(case));
        }
        29 => {
            // Cache loop 0x34..0x3E.
            for id in 0x34..=0x3E {
                if let Some(f) = usize::try_from(id)
                    .ok()
                    .and_then(|index| game.scene.frame.get_mut(index))
                {
                    *f = 0;
                }
            }
            game.scene.show_object(0x40);
            game.fade_in_then(Continuation::IntroCase(case));
        }
        30 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x36);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 1);
        }
        31 => {
            game.scene.hide_object(0x39);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x3B);
            st!().wait_sprite = 0x37;
            game.scene.show_object(0x37);
            dialogue_case(game, 2);
        }
        32 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x39);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 3);
        }
        33 => {
            game.scene.hide_object(0x36);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x3B);
            st!().wait_sprite = 0x34;
            game.scene.show_object(0x34);
            dialogue_case(game, 4);
        }
        34 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x36);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 5);
        }
        35 => {
            game.scene.hide_object(0x39);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x3B);
            st!().wait_sprite = 0x37;
            game.scene.show_object(0x37);
            dialogue_case(game, 6);
        }
        36 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x39);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 7);
        }
        37 => {
            game.scene.hide_object(0x36);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x3B);
            st!().wait_sprite = 0x34;
            game.scene.show_object(0x34);
            dialogue_case(game, 8);
        }
        38 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x36);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 9);
        }
        39 => {
            game.scene.hide_object(0x39);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x3B);
            st!().wait_sprite = 0x37;
            game.scene.show_object(0x37);
            dialogue_case(game, 10);
        }
        40 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x39);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 11);
        }
        41 => {
            game.scene.hide_object(0x36);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x3B);
            st!().wait_sprite = 0x34;
            game.scene.show_object(0x34);
            dialogue_case(game, 12);
        }
        42 => {
            game.scene.hide_object(0x3B);
            let s = st!().wait_sprite;
            game.scene.hide_object(s);
            game.scene.show_object(0x36);
            st!().wait_sprite = 0x3C;
            game.scene.show_object(0x3C);
            dialogue_case(game, 13);
        }
        43 => {
            game.scene.hide_object(0x3B);
            game.scene.hide_object(0x3C);
            game.scene.hide_object(0x3D);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0F);
            game.play_sample("boingz3.voc");
        }
        44 => {
            game.scene.hide_object(0x39);
            game.scene.hide_object(0x37);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0F);
            game.play_sample("pui.voc");
        }
        45 => {
            game.scene.hide_object(0x36);
            game.scene.hide_object(0x34);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0F);
            game.play_sample("boin17a.voc");
        }
        46 => {
            game.play_xmi_named("zoff13.xmi");
            game.scene.show_object(0x40);
            game.scene.show_object(0x28);
            st!().wait_sprite = 0x28;
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0A);
        }
        47..=54 => {
            let (voc, color, idx) = CREDIT_CASES[crate::num::wide(case - 47)];
            let dur = st!().credits_duration;
            game.play_sample(voc);
            game.subtitles
                .credit_line(&game.data.content.credits[idx], color, dur);
            if case == 52 {
                // `0x3C3E0(0xEF, 0xA0, 0x82, guitar solo, credits_dur)`.
                let dur = st!().credits_duration;
                game.subtitles
                    .intro_status_line(&game.data.text(0x998E8), 0xEF, 0xA0, 0x82, dur);
            }
            if case == 54 {
                game.scene.show_object(0x3F);
            }
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(st!().credits_duration);
        }
        55 => {
            game.play_sample("boingz3.voc");
            game.scene.hide_object(0x3F);
            game.scene.hide_object(0x40);
            game.scene.hide_object(0x28);
            st!().wait_kind = 0x63;
            st!().deadline = ticks.wrapping_add(0x0A);
        }
        _ => {
            st!().wait_kind = 0x63;
            st!().deadline = ticks;
        }
    }
    Ok(())
}

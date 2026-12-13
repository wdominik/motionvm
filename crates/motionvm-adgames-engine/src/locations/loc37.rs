//! Chapter-three street and key maker: `0x366BC`, frame `0x36A4C`.

use crate::Result;
use crate::dialogue;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// `D[6977E]`: Key transaction deadline slot.
const KEY_TRANSACTION_TIMER: usize = 1;

/// `D[68F57]`: Key-maker conversation/transaction stage.
const KEY_MAKER_STAGE: usize = 0x87;

/// `D[68F58]`: Bank-door state toggled by room-37 Use and tested by Walk.
const BANK_DOOR_OPEN: usize = 0x88;

pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        game.flags[BANK_DOOR_OPEN] = 0;
        game.scene.hide_object(0x54);
        game.play_location_music();
        game.walk_in();
        return Ok(());
    }
    if game.room_busy(37) {
        return Ok(());
    }
    game.subtitles.channels[subtitles::NARRATION].color = 0xE0;
    game.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
    game.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
    match (slot, cursor) {
        (0, 5) => match game.flags[KEY_MAKER_STAGE] {
            0 => {
                game.start_item(0x76);
                game.flags[KEY_MAKER_STAGE] = 1;
            }
            1 if game.items.cursors[items::KEY_IMPRESSION] != 0 => {
                game.start_item(0x77);
                game.flags[KEY_MAKER_STAGE] = 2;
                game.room.deadlines[KEY_TRANSACTION_TIMER] = game.clock.ticks.wrapping_add(20);
            }
            1 => play_line(game, 0x5126C, 0x51260),
            _ => play_line(game, 0x512A8, 0x51260),
        },
        (1 | 2 | 4..=7, 5) => game.default_talk(),
        (0 | 1 | 3 | 4 | 6, 6) => game.default_use(),
        (0, 7) => play_line(game, 0x512F0, 0x512E4),
        (0, 0x37) => play_line(game, 0x5132C, 0x51320),
        (1, 7) => play_line(game, 0x5135C, 0x51350),
        (2, 7) => play_line(game, 0x514F4, 0x5149C),
        (3, 4) => play_line(game, 0x51380, 0x51374),
        (3, 7) => play_line(game, 0x513B4, 0x513A8),
        (4, 7) => play_line(game, 0x513EC, 0x513E0),
        (5, 4 | 6) => game.walk_to(38, 1),
        (5, 7) => play_line(game, 0x51428, 0x5141C),
        (6, 4) => game.walk_to(6, 1),
        (6, 7) => play_line(game, 0x51478, 0x5146C),
        (7, 6) => play_line(game, 0x514D8, 0x514CC),
        (7, 7) => play_line(game, 0x514A8, 0x5149C),
        (2, 4) if game.flag(BANK_DOOR_OPEN) => game.walk_to(0, 1),
        (2, 6) if game.flag(BANK_DOOR_OPEN) => {
            game.play_sfx(2);
            game.flags[BANK_DOOR_OPEN] = 0;
            game.scene.hide_object(0x54);
        }
        (2, 6) => {
            game.play_sfx(3);
            game.scene.show_object(0x54);
            game.flags[BANK_DOOR_OPEN] = 1;
        }
        _ => {}
    }
    Ok(())
}

pub(crate) fn frame(game: &mut Game) -> Result<()> {
    if game.room.deadlines[KEY_TRANSACTION_TIMER] == 0
        || !signed_tick_before(game.room.deadlines[KEY_TRANSACTION_TIMER], game.clock.ticks)
    {
        return Ok(());
    }
    game.room.deadlines[KEY_TRANSACTION_TIMER] = 0;
    if game.flags[flags::WITHDRAWAL_CHAPTER] != game.flags[flags::CHAPTER] {
        game.start_item(0x79);
    } else if game.account.money_pending < 25 {
        play_line(game, 0x51524, 0x51518);
    } else {
        game.account.money_pending = game.account.money_pending.wrapping_sub(25);
        game.start_item(0x78);
        game.items.cursors[items::KEY_IMPRESSION] = 0;
        game.input.cursor = 0;
        // `0x36ACF..0x36ADF` preserves an already enabled raw inventory byte.
        if game.items.cursors[items::KEY] == 0 {
            game.items.cursors[items::KEY] = 1;
        }
        game.input.cursor = 0x1B;
        game.play_sfx(1);
    }
    Ok(())
}

fn play_line(game: &mut Game, text: u32, voice: u32) {
    let text = dialogue::read_cstr(&game.data.exe, text + 0x50000);
    let voice = dialogue::read_cstr(&game.data.exe, voice + 0x50000);
    game.play_line(&voice, &text);
}

#[cfg(test)]
#[path = "loc37_tests.rs"]
mod tests;

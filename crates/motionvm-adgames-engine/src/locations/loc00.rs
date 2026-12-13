//! Location index 0 — Sparkasse interior. Handler `0x1C6D0`, frame routine
//! `0x1CD58` (via the `0x3FDB4` table). Palette `loc01.pal`, music
//! `ZOFF02.XMI`.
//!
//! Objects: 0x51 PIN slip, 0x53 open door, 0x54/0x55 chapter dressing,
//! 0x56..0x5B Cash the clerk (0x57 idle, 0x58 talking), scenery cycle
//! 0x50+ via the `0x19760` tail.

use crate::Result;
use crate::flags;
use crate::game::Game;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// Account fields shared by opening `0x1A6E8` and the bank/ATM handler
/// `0x38F38`. Their raw saved aliases remain in the `[0x68ED0]` block.
pub(crate) struct AccountState {
    /// `[0x69110]`: signed account balance.
    pub(crate) money: i32,
    /// `[0x69114]`: signed pending deposit / withdrawn cash amount.
    pub(crate) money_pending: i32,
    /// `[0x6910A..=0x6910D]` the EC-card PIN as four ASCII digits.
    pub(crate) pin: [u8; 4],
    /// `[0x69298]` ATM PIN/amount entry buffer (`0x38F38`).
    pub(crate) atm_input: String,
    /// `[0x690B2]` the account holder name typed during the opening.
    pub(crate) name: String,
}

impl Default for AccountState {
    fn default() -> Self {
        Self {
            money: 0x3E8, // `0x1896D`
            money_pending: 0,
            pin: [b'0'; 4],
            atm_input: String::new(),
            name: String::new(),
        }
    }
}

/// `D[68EF4]`: Pin reveal state used by loc00.
const PIN_REVEAL: usize = 0x24;

/// `D[68EF7]`: Door state used by loc00.
const DOOR: usize = 0x27;

/// `game.room.deadlines` slots: `[0x6977E]`, `[0x69786]`, `[0x6978A]`, `[0x6978E]`.
/// `D[6977E]`: Idle rearm deadline slot.
const IDLE_REARM_TIMER: usize = 1;
/// `D[69786]`: Ending deadline slot.
const ENDING_TIMER: usize = 3;
/// `D[6978A]`: Deposit deadline slot.
const DEPOSIT_TIMER: usize = 4;
/// `D[6978E]`: Auto talk deadline slot.
const AUTO_TALK_TIMER: usize = 5;

/// Door exit per chapter (`0x1C6A8` jump table): `0x195F4(dest, 2)`.
const DOOR_DEST: [u32; 5] = [1, 0x23, 0x25, 0x27, 0x29];

/// Cash talk item per chapter (`0x1C6BC` jump table).
const CASH_ITEM: [u32; 5] = [2, 4, 5, 2, 2];

/// Mirrors the Sparkasse handler at `0x1C6D0`, branch for branch.
#[expect(
    clippy::too_many_lines,
    reason = "mirrors Sparkasse handler at 0x1C6D0, branch for branch"
)]
pub(crate) fn handle(game: &mut Game, cursor: i32, slot: i32) -> Result<()> {
    if cursor == -1 {
        enter(game);
        return Ok(());
    }
    if game.room_busy(0) {
        return Ok(());
    }
    // `0x1C868..0x1C877` follows the movement/pickup busy predicate.
    let channel = &mut game.subtitles.channels[subtitles::NARRATION];
    channel.color = 0xE0;
    channel.cardinal_outline = 0x99;
    channel.diagonal_outline = 0x80;
    match slot {
        // EC-Geldautomat.
        4 => match cursor {
            5 => game.default_talk(),
            6 => game.play_line("SP103.VOC", &game.data.text(0x9A3D0)),
            7 => game.play_line("SP104.VOC", &game.data.text(0x9A414)),
            0x2B => {
                // EC-Karte on the ATM → keypad screen, location 45.
                game.enter_location(0x2D)?;
            }
            _ => {}
        },
        // Door to the street.
        5 => match cursor {
            4 => {
                if game.flags[DOOR] == 1 {
                    let ch = usize::from(game.flags[flags::CHAPTER]);
                    if (1..=5).contains(&ch) {
                        game.walk_to(DOOR_DEST[ch - 1], 2);
                    }
                }
            }
            5 => game.default_talk(),
            6 => {
                if game.flags[DOOR] == 1 {
                    game.play_sfx(2);
                    game.scene.hide_object(0x53);
                    game.flag_set(DOOR, false);
                } else {
                    game.play_sfx(3);
                    game.scene.show_object(0x53);
                    game.flag_set(DOOR, true);
                }
            }
            7 => game.play_line("SP105.VOC", &game.data.text(0x9A434)),
            _ => {}
        },
        // Brochure rack.
        6 => match cursor {
            5 => game.default_talk(),
            6 => game.play_line("SP106.VOC", &game.data.text(0x9A458)),
            7 => game.play_line("SP107.VOC", &game.data.text(0x9A488)),
            _ => {}
        },
        // Counter.
        7 => match cursor {
            5 => game.default_talk(),
            4 => {
                game.play_sample("boing3.voc");
                game.play_line("SP108.VOC", &game.data.text(0x9A4BC));
            }
            7 => game.play_line("SP109.VOC", &game.data.text(0x9A4DC)),
            6 => game.default_use(),
            _ => {}
        },
        // Cash the clerk.
        8 => match cursor {
            5 => {
                for id in 0x56..=0x5B {
                    game.scene.hide_object(id);
                }
                game.scene.show_object(0x57);
                let ch = usize::from(game.flags[flags::CHAPTER]);
                if (1..=5).contains(&ch) {
                    game.start_item(CASH_ITEM[ch - 1]);
                }
            }
            7 => game.play_line("SP110.VOC", &game.data.text(0x9A518)),
            6 => game.play_line("SP111.VOC", &game.data.text(0x9A540)),
            0x2B => {
                // Handing the EC card to Cash: "echt peinlich, ich habe die
                // geheimzahl vergessen!" → PIN reveal (`0x1CC9E`).
                for id in 0x56..=0x5B {
                    game.scene.hide_object(id);
                }
                game.scene.show_object(0x57);
                game.input.cursor = 2;
                game.start_item(3);
                game.flag_set(PIN_REVEAL, true);
            }
            _ => {}
        },
        // The PIN slip shown on screen.
        9 if cursor == 6 => {
            let actor = game
                .actors
                .walk
                .get(game.scene.location_index())
                .map(|w| w.cur_actor)
                .unwrap_or(0);
            game.scene.show_object(actor);
            game.room.deadlines[IDLE_REARM_TIMER] = 0;
            game.actors.idle_deadline = game.clock.ticks.wrapping_add(0x96);
            game.scene.disable_slot(9);
            game.scene.hide_object(0x51);
            // Erase the PIN text (channel 1).
            let c = &mut game.subtitles.channels[subtitles::DIALOGUE];
            c.x = 0;
            c.y = 0;
            c.wrap = 0x13F;
            c.seed = 0x48;
            game.subtitles.channel_clear(subtitles::DIALOGUE);
        }
        _ => {}
    }
    Ok(())
}

fn enter(game: &mut Game) {
    game.scene.hide_object(0x53);
    game.scene.hide_object(0x54);
    game.scene.hide_object(0x55);
    game.flag_set(DOOR, false);
    game.play_location_music(); // `0x1C736`, before the chapter branch.
    match game.flags[flags::CHAPTER] {
        2 => game.scene.show_object(0x54),
        3 => game.scene.show_object(0x55),
        5 if game.flags[flags::FINAL_CHAPTER_STAGE] == 0x0A => {
            // Chapter-5 entry scene: both twins stand at the counter and
            // Cash starts the final talk (item 6) at once.
            game.scene.place_xy(0x26, 0x75, 0x37);
            game.scene.place_xy(0x09, 0x89, 0x4B);
            game.scene.place_xy(0x02, 0x89, 0x4B);
            game.scene.show_object(0x02);
            game.scene.show_object(0x26);
            let base = game.actors.player_object_base;
            let loc = game.scene.location_index();
            if let Some(rec) = game.actors.walk.get_mut(loc) {
                rec.cur_actor = 2 + base;
                if base != 0 {
                    rec.cur_x = 0x75;
                    rec.cur_y = 0x37;
                } else {
                    rec.cur_x = 0x89;
                    rec.cur_y = 0x4B;
                }
            }
            // `0x1C812`: the literal constant 10 — long past the tick
            // counter, so it fires on the very next frame.
            game.room.deadlines[AUTO_TALK_TIMER] = 10;
            return;
        }
        _ => {}
    }
    if game.items.carrying_foreign_money()
        && game.flags[flags::CHAPTER] != game.flags[flags::WITHDRAWAL_CHAPTER]
    {
        game.room.deadlines[DEPOSIT_TIMER] = game.clock.ticks.wrapping_add(0x32);
    }
    game.walk_in();
}

/// `0x1CD58`: auto conversations, PIN reveal, idle re-arm.
pub(crate) fn frame(game: &mut Game) -> Result<()> {
    let now = game.clock.ticks;
    // (1) `[0x6978E]`: chapter-5 entry talk (item 6).
    if game.room.deadlines[AUTO_TALK_TIMER] != 0
        && signed_tick_before(game.room.deadlines[AUTO_TALK_TIMER], now)
    {
        game.room.deadlines[AUTO_TALK_TIMER] = 0;
        for id in 0x56..=0x5B {
            game.scene.hide_object(id);
        }
        game.scene.show_object(0x57);
        game.start_item(6);
        game.room.deadlines[ENDING_TIMER] = now.wrapping_add(0x14);
    }
    // (2) `[0x69786]`: 20 ticks later the game ends (`0x3ECD0(1)`).
    if game.room.deadlines[ENDING_TIMER] != 0
        && signed_tick_before(game.room.deadlines[ENDING_TIMER], now)
    {
        game.room.deadlines[ENDING_TIMER] = 0;
        return game.start_quit(1, crate::game::Continuation::LocationZeroAfterQuit);
    }
    frame_after_quit(game);
    Ok(())
}

/// Resume at1CE49 after the blocking 3ECD0 helper; current room may be48.
pub(crate) fn frame_after_quit(game: &mut Game) {
    let now = game.clock.ticks;
    // (3) `[0x6978A]`: deposit yesterday's foreign money (item 0x8F).
    if game.room.deadlines[DEPOSIT_TIMER] != 0
        && signed_tick_before(game.room.deadlines[DEPOSIT_TIMER], now)
    {
        game.room.deadlines[DEPOSIT_TIMER] = 0;
        let loc = game.scene.location_index();
        if let Some(w) = game.actors.walk.get(loc).copied() {
            game.scene.hide_object(w.cur_actor);
            if let Some(rec) = game.actors.walk.get_mut(loc) {
                rec.cur_actor = w.actor;
            }
            game.scene.show_object(w.actor);
        }
        game.scene.hide_object(0x56);
        game.scene.show_object(0x57);
        for id in 0x58..=0x5B {
            game.scene.hide_object(id);
        }
        // `0x1CF15..0x1CF24`: read, clear, then add with DWORD wrap.
        let pending = std::mem::take(&mut game.account.money_pending);
        game.account.money = game.account.money.wrapping_add(pending);
        game.items.cursors[items::CASH] = 0; // `0x1CF2A`: the same byte tested on entry.
        game.input.cursor = 0;
        game.start_item(0x8F);
    }
    // (4) `[0x68EF4]`: reveal the PIN after handing the card to Cash.
    if game.flag(PIN_REVEAL) {
        game.flag_set(PIN_REVEAL, false);
        game.scene.enable_slot(9);
        game.scene.show_object(0x51);
        let actor = game
            .actors
            .walk
            .get(game.scene.location_index())
            .map(|w| w.cur_actor)
            .unwrap_or(0);
        game.scene.hide_object(actor);
        game.room.deadlines[IDLE_REARM_TIMER] = now.wrapping_add(0x0A);
        game.reveal_pin(); // `0x1A5A0`
        game.actors.idle_deadline = now.wrapping_add(0x96);
    }
    // (5) `[0x6977E]`: re-arm idle chatter.
    if game.room.deadlines[IDLE_REARM_TIMER] != 0
        && signed_tick_before(game.room.deadlines[IDLE_REARM_TIMER], now)
    {
        game.room.deadlines[IDLE_REARM_TIMER] = 0;
        game.actors.idle_deadline = now.wrapping_add(0x96);
    }
}

//! `D[69839]` is both the foreign-currency possession and inventory byte
//! `0x4D`.

use crate::Game;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::game::Phase;
use crate::inventory::Inventory;
use crate::locations::{loc00, loc45};
use std::sync::{Arc, Mutex};

fn fixture(actor: i32) -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).expect("original game files");
    let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 45, true).unwrap();
    game.boot_state_pre();
    game.boot_state_post();
    game.boot.phase = Phase::Play;
    game.scene.location = 45;
    game.actors.player_object_base = actor;
    game.actors.other_player_object_base = 0x24 - actor;
    game.flags[2] = 0;
    game.flags[6] = 0;
    game.flags[0x10] = 1;
    game.account.pin = *b"0123";
    game.clock.ticks = 1000;
    Some(game)
}

fn finish_entry(game: &mut Game) {
    for _ in 0..100 {
        if !game.is_blocked() {
            return;
        }
        game.tick().unwrap();
    }
    panic!("room-entry fade did not finish");
}

fn inventory_contains_currency(game: &Game) -> bool {
    let mut cursor = game.input.cursor;
    Inventory::open(
        &game.data,
        &game.presentation.framebuffer,
        &game.items.cursors,
        &mut cursor,
    )
    .unwrap()
    .items()
    .contains(&0x4D)
}

#[test]
fn withdrawal_and_later_deposit_share_the_inventory_byte_for_both_protagonists() {
    for actor in [0, 0x24] {
        let Some(mut game) = fixture(actor) else {
            return;
        };
        loc45::handle(&mut game, -1, -1).unwrap();
        for slot in [0, 1, 2, 3, 10, 2, 2] {
            loc45::handle(&mut game, 6, slot).unwrap();
        }
        assert_eq!((game.account.money, game.account.money_pending), (900, 100));
        assert!(game.items.carrying_foreign_money());
        assert!(inventory_contains_currency(&game));
        assert_eq!(game.flags[0x28], 1);

        // The same chapter retains the cash and does not schedule a deposit.
        loc45::handle(&mut game, 6, 3).unwrap();
        finish_entry(&mut game);
        assert_eq!(game.scene.location, 0);
        assert_eq!(game.room.deadlines[4], 0);
        assert!(game.items.carrying_foreign_money());

        game.flags[0x10] = 2;
        let entry_tick = game.clock.ticks;
        game.enter_location(0).unwrap();
        assert_eq!(game.room.deadlines[4], entry_tick.wrapping_add(50));
        finish_entry(&mut game);
        let due = game.room.deadlines[4];
        assert_ne!(due, 0);
        game.clock.ticks = due;
        loc00::frame(&mut game).unwrap();
        assert_eq!((game.account.money, game.account.money_pending), (900, 100));
        assert!(inventory_contains_currency(&game));

        game.clock.ticks = due.wrapping_add(1);
        loc00::frame(&mut game).unwrap();
        assert_eq!((game.account.money, game.account.money_pending), (1000, 0));
        assert_eq!(game.room.deadlines[4], 0);
        assert!(!game.items.carrying_foreign_money());
        assert!(!inventory_contains_currency(&game));
        assert_eq!(game.input.cursor, 0);
        assert_eq!(game.dialogue.item, 0x8F);
        assert_eq!(game.actors.walk[0].cur_actor, game.actors.walk[0].actor);
        assert!(game.scene.object_drawn(game.actors.walk[0].cur_actor));
        assert_eq!(
            game.flags[0x28], 1,
            "deposit does not change the cash chapter"
        );
    }
}

#[test]
fn bank_entry_uses_the_single_item_byte_and_original_chapter_comparison() {
    let Some(mut game) = fixture(0) else { return };
    game.scene.location = 0;
    // Operands at 0x1C822, 0x1CF2A, and 0x39247 identify one byte.
    for (site, opcode, value) in [(0x1C822, 0x80, 1), (0x1CF2A, 0xC6, 0), (0x39247, 0xC6, 1)] {
        let bytes = game.data.exe.va_slice(site, 7).unwrap();
        assert_eq!(bytes[0], opcode);
        assert_eq!(&bytes[2..6], &0x69839_u32.to_le_bytes());
        assert_eq!(bytes[6], value);
    }
    assert_eq!(0x69839 - 0x697EC, 0x4D);
    for carrying in [false, true] {
        for chapter in [1, 2] {
            for cash_chapter in [1, 2] {
                game.items.cursors[0x4D] = u8::from(carrying);
                game.flags[0x10] = chapter;
                game.flags[0x28] = cash_chapter;
                game.room.deadlines[4] = 0;
                // Possession is the source gate; pending balance is not tested.
                game.account.money_pending = if carrying { 0 } else { 100 };
                loc00::handle(&mut game, -1, -1).unwrap();
                assert_eq!(
                    game.room.deadlines[4],
                    if carrying && chapter != cash_chapter {
                        game.clock.ticks.wrapping_add(50)
                    } else {
                        0
                    }
                );
            }
        }
    }
}

use super::*;
use crate::audio::Mixer;
use crate::data::GameData;
use crate::save::SaveImage;
use crate::save_storage::MemoryStorage;
use std::sync::{Arc, Mutex};

fn fixture() -> Option<Game> {
    let root = motionvm_adgames_testutil::game_data()?;
    let data = GameData::load(&root).unwrap();
    let mixer = Arc::new(Mutex::new(Mixer::new(22_050)));
    let mut game = Game::new(data, mixer, 45, true).unwrap();
    game.boot.phase = Phase::Play;
    game.flags[2..10].fill(0);
    game.boot_state_post();
    game.room.scheduled_scene_deadline = 0;
    game.enter_location(45).unwrap();
    for _ in 0..133 {
        game.retrace().unwrap();
    }
    assert!(!game.is_blocked());
    Some(game)
}

fn open(game: &mut Game) {
    game.queue_save_menu();
    game.retrace().unwrap();
    assert!(game.persistence.menu.is_some());
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::SaveMenu));
}

fn click(game: &mut Game, x: i32, y: i32) {
    game.input.mouse_x = x;
    game.input.mouse_y = y;
    game.input.set_mouse_button(1, true);
    game.retrace().unwrap();
    game.input.set_mouse_button(1, false);
    game.retrace().unwrap();
}

fn name_key(game: &mut Game, key: char) {
    game.queue_key(key);
    game.run_cpu().unwrap();
    game.retrace().unwrap();
}

#[test]
fn f5_saves_the_body_and_index_after_a_keyboard_only_name_wait() {
    let Some(mut game) = fixture() else { return };
    game.input.cursor = 0x2B;
    game.account.money = 123456;
    game.items.cursors[106] = 0xA5;
    open(&mut game);
    click(&mut game, 210, 58);
    click(&mut game, 195, 118);
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::SaveName));
    game.retrace().unwrap();
    assert_eq!(game.caller.stage, CallerStage::SaveNameWait);
    let pixels = game.presentation.displayed_framebuffer.pixels;
    let frames = game.scene.frame;
    let ticks = game.clock.ticks;
    game.subtitles.channels[0].countdown = 123;
    game.advance_hardware(crate::timing::TIME_UNITS_PER_SECOND, |_, _| {})
        .unwrap();
    assert!(
        game.clock.ticks > ticks,
        "hardware continues during input wait"
    );
    assert_eq!(
        game.scene.frame, frames,
        "name entry does not run room frames"
    );
    assert_eq!(
        game.presentation.displayed_framebuffer.pixels, pixels,
        "input wait does not republish"
    );
    assert_eq!(
        game.subtitles.channels[0].countdown, 123,
        "input wait does not catch up channels"
    );
    for key in "player01234".chars() {
        name_key(&mut game, key);
    }
    name_key(&mut game, '\u{8}');
    name_key(&mut game, 'x');
    name_key(&mut game, '\r');
    assert!(game.persistence.menu.is_none());
    assert_eq!(game.input.cursor, 0x2B);
    let bytes = game.persistence.storage.read("crazy0.sav").unwrap();
    let image = SaveImage::decode(&bytes).unwrap();
    assert_eq!(bytes.len(), crate::save::BODY_LEN);
    assert_eq!(image.cursor(), 0x2B);
    assert_eq!(image.item(106).unwrap(), 0xA5);
    assert_eq!(image.flags()[0x240..0x244], 123456_i32.to_le_bytes());
    let labels = game.persistence.storage.read("saved.fil").unwrap();
    assert_eq!(labels.len(), 110);
    assert_eq!(&labels[..11], b"player012x\0");
    assert!(game.take_save_errors().is_empty());
}

#[test]
fn loaded_cursor_and_room_entry_return_before_the_menu_release_tail() {
    let Some(mut game) = fixture() else { return };
    game.input.cursor = 0x2B;
    game.account.money = 789;
    let bytes = crate::persistence::snapshot(&game, -1)
        .unwrap()
        .body()
        .to_vec();
    let mut storage = MemoryStorage::default();
    storage.files.insert("crazy0.sav".into(), bytes);
    game.set_save_storage(Box::new(storage));
    game.input.cursor = 7;
    game.account.money = -123;
    open(&mut game);
    click(&mut game, 210, 58);
    click(&mut game, 225, 118);
    assert!(game.is_blocked());
    assert!(game.save_menu_state().unwrap().active);
    assert_eq!(game.save_menu_state().unwrap().saved_cursor, 0x2B);
    assert_eq!(game.account.money, 789);
    for _ in 0..133 {
        game.retrace().unwrap();
    }
    assert!(!game.is_blocked());
    assert!(!game.save_menu_state().unwrap().active);
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::SaveMenu));
    game.retrace().unwrap();
    assert!(game.persistence.menu.is_none());
    assert_eq!(game.input.cursor, 0x2B);
    assert!(game.take_save_errors().is_empty());
}

#[test]
fn missing_load_and_canceled_name_close_without_creating_files() {
    let Some(mut game) = fixture() else { return };
    open(&mut game);
    click(&mut game, 210, 58);
    click(&mut game, 225, 118);
    game.retrace().unwrap();
    assert!(game.persistence.menu.is_none());
    assert_eq!(game.take_save_errors().len(), 1);
    open(&mut game);
    click(&mut game, 210, 58);
    click(&mut game, 195, 118);
    game.retrace().unwrap();
    name_key(&mut game, '\u{1b}');
    assert!(game.persistence.menu.is_none());
    assert!(game.persistence.storage.read("crazy0.sav").is_err());
    assert!(game.persistence.storage.read("saved.fil").is_err());
}

#[test]
fn nested_inventory_menu_sound_and_help_return_to_the_suspended_caller() {
    let Some(mut game) = fixture() else { return };
    game.open_inventory().unwrap();
    game.run_cpu().unwrap();
    game.caller.running_cpu = true;
    game.start_save_menu().unwrap();
    game.caller.running_cpu = false;
    game.run_cpu().unwrap();
    click(&mut game, 250, 118); // Sound, not an inventory key dispatch.
    assert_eq!(u32::from_le_bytes(game.flags[2..6].try_into().unwrap()), 1);
    assert!(game.items.modal.is_some());
    click(&mut game, 260, 76); // Nested help page.
    assert_eq!(game.modal_page_index(), Some(0));
    game.queue_key('\u{1b}');
    game.retrace().unwrap();
    assert!(game.modals.page.is_none());
    assert!(game.persistence.menu.is_some());
    assert!(game.items.modal.is_some());
    game.queue_key('\u{1b}');
    game.retrace().unwrap();
    assert!(game.persistence.menu.is_none());
    assert!(
        game.items.modal.is_none(),
        "shared menu/inventory exit DWORD"
    );
}
#[test]
fn nested_menu_exit_retains_its_last_mouse_sample_and_consumes_inventory_return() {
    let Some(mut game) = fixture() else { return };
    game.subtitles.channel_ticks = 123;
    game.open_inventory().unwrap();
    game.run_cpu().unwrap();
    click(&mut game, 180, 130);
    assert!(game.persistence.menu.is_some());
    assert!(game.items.modal.is_some());
    game.input.set_mouse_button(1, true);
    game.queue_key('\u{1b}');
    game.retrace().unwrap();
    assert!(game.persistence.menu.is_none());
    assert!(game.items.modal.is_none());
    assert!(game.items.return_state.is_none());
    assert_eq!(
        game.input.previous_buttons, 1,
        "1313B precedes stale release-mask store"
    );
    assert_eq!(game.caller.stage, CallerStage::Publish(LoopOwner::World));
}

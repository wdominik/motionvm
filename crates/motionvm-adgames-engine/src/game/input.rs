//! Input buffering, sampling, and caller routing.

use super::state::Pending as _;
use super::{BufferedKey, CallerStage, Continuation, Game, LoopOwner, save_call};
use crate::error::Result;
use crate::flags;
use crate::items;

/// Cursor `[0x32F8C]`, INT 33h mouse state, and BIOS keyboard queue. Separate
/// button latches preserve the world, opening `0x1A6E8`, and manual-check
/// `0x1A118` polling boundaries. Position requests are engine bookkeeping.
pub(crate) struct InputState {
    /// `[0x32F8C]` signed cursor DWORD; normal verbs are 0..7.
    pub(crate) cursor: i32,
    pub(crate) mouse_x: i32,
    pub(crate) mouse_y: i32,
    pub(super) mouse_buttons: u8,
    pub(super) mouse_position_request: Option<(i32, i32)>,
    pub(super) previous_buttons: u8,
    pub(super) keyboard: std::collections::VecDeque<BufferedKey>,
    pub(super) opening_buttons: u8,
    pub(super) manual_buttons: u8,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            cursor: 0,
            mouse_x: 160,
            mouse_y: 100,
            mouse_buttons: 0,
            mouse_position_request: None,
            previous_buttons: 0,
            keyboard: std::collections::VecDeque::new(),
            opening_buttons: 0,
            manual_buttons: 0,
        }
    }
}

impl Game {
    /// BIOS keyboard buffering continues while a call blocks.
    pub(crate) fn queue_key(&mut self, key: char) {
        if !self.child_character(key) {
            self.input.keyboard.push_back(BufferedKey::Character(key));
        }
    }

    pub(crate) fn queue_inventory(&mut self) {
        if self.active_child().is_none() {
            self.input.keyboard.push_back(BufferedKey::Inventory);
        }
    }

    pub(crate) fn queue_quit(&mut self) {
        if self.active_child().is_none() {
            self.input.keyboard.push_back(BufferedKey::Quit);
        }
    }

    pub(crate) fn queue_save_menu(&mut self) {
        if self.active_child().is_none() {
            self.input.keyboard.push_back(BufferedKey::SaveMenu);
        }
    }

    pub(crate) fn queue_help(&mut self) {
        if self.active_child().is_none() {
            self.input.keyboard.push_back(BufferedKey::Help);
        }
    }

    /// A driver reset changes the physical input origin as well as the
    /// software cursor. Absolute-coordinate frontends must move their pointer
    /// here; headless adapters already observe the updated driver state.
    pub fn take_mouse_position_request(&mut self) -> Option<(i32, i32)> {
        self.input.take_mouse_position_request()
    }

    pub(super) fn poll_mouse(&mut self, owner: LoopOwner) -> Result<()> {
        let buttons = self.input.mouse_buttons;
        if owner == LoopOwner::Inventory {
            if buttons & 2 != 0 && self.input.previous_buttons & 2 == 0 {
                self.right_click();
            } else if buttons & 1 != 0 && self.input.previous_buttons & 1 == 0 {
                self.left_click()?;
            } else if buttons & 1 == 0 && self.input.previous_buttons & 1 != 0 {
                self.left_release()?;
            }
        } else {
            let previous = match owner {
                LoopOwner::Opening => self.input.opening_buttons,
                LoopOwner::ManualCheck => self.input.manual_buttons,
                _ => self.input.previous_buttons,
            };
            if buttons == 0 || previous != 0 {
                return Ok(());
            }
            if owner == LoopOwner::World && buttons & 2 != 0 {
                self.right_click();
            } else if buttons & 1 != 0 {
                self.left_click()?;
            }
        }
        Ok(())
    }

    pub(super) fn poll_keyboard(&mut self, owner: LoopOwner) -> Result<()> {
        let stage = CallerStage::Keyboard(owner);
        while !self.is_blocked() && self.caller.stage == stage {
            let Some(key) = self.input.keyboard.pop_front() else {
                break;
            };
            if owner == LoopOwner::Quit {
                let code = save_call::key_code(key);
                let mut call = self.exit.quit_call.take().pending("quit keyboard")?;
                let finished = call.state.key(self, code);
                self.exit.quit_call = Some(call);
                if finished {
                    self.finish_quit_call()?;
                }
                continue;
            }
            if owner == LoopOwner::SaveMenu {
                self.persistence.menu_key(key)?;
                continue;
            }
            if owner == LoopOwner::Ending {
                if let BufferedKey::Character(key) = key {
                    let mut call = self.modals.ending.take().pending("ending keyboard")?;
                    let finished = call.animation.key(self, key);
                    self.modals.ending = Some(call);
                    if finished {
                        self.caller.stage = CallerStage::LoopHead;
                        break;
                    }
                }
                continue;
            }
            if owner == LoopOwner::FinalBoard {
                if matches!(key, BufferedKey::Character('\u{1b}')) {
                    let mut call = self
                        .modals
                        .final_board
                        .take()
                        .pending("final board keyboard")?;
                    call.state
                        .as_mut()
                        .pending("active final board")?
                        .escape(self);
                    self.modals.final_board = Some(call);
                }
                continue;
            }
            if owner == LoopOwner::ModalPage {
                // `0x17409..0x17433`: drain every key; only Escape closes.
                if matches!(key, BufferedKey::Character('\u{1b}'))
                    && let Some(call) = &mut self.modals.page
                {
                    call.page.active = false;
                }
                continue;
            }
            if owner == LoopOwner::Chapter {
                // `0x3EADC..0x3EB20`: discard other keys; Escape exits
                // movement, but still runs the unskippable chapter card.
                if matches!(key, BufferedKey::Character('\u{1b}')) {
                    for object in 0..100 {
                        self.scene.hide_object(object);
                    }
                    self.start_chapter_card()?;
                }
                continue;
            }
            // Inventory closes at its next loop head, after its own keyboard
            // drain. Do not feed remaining modal keys to the world caller.
            if owner == LoopOwner::Inventory && self.items.modal.is_none() {
                continue;
            }
            if owner == LoopOwner::Opening && self.boot.opening == 4 {
                continue; // `0x1AE4E..0x1AE52`: PIN form discards keys.
            }
            match key {
                BufferedKey::Character(key) => {
                    // `0x3E0D6..0x3E13A`: the intro accepts Escape/C here.
                    if owner != LoopOwner::Intro || matches!(key, '\u{1b}' | 'c' | 'C') {
                        self.key(key)?;
                    }
                }
                BufferedKey::Inventory if owner == LoopOwner::World => self.open_inventory()?,
                BufferedKey::Inventory => {}
                BufferedKey::Help
                    if owner == LoopOwner::World && self.flags[flags::DIALOGUE_ACTIVE] == 0 =>
                {
                    self.start_modal_page_then(0, Continuation::None)?;
                }
                BufferedKey::Help => {}
                BufferedKey::SaveMenu if owner == LoopOwner::World => self.open_save_menu()?,
                BufferedKey::SaveMenu => {}
                BufferedKey::Quit if owner == LoopOwner::World => {
                    if self.flags[flags::DIALOGUE_ACTIVE] != 0 {
                        self.end_dialogue();
                    }
                    if self.items.cursors[items::SEQUENCE_CURSOR] == 0 {
                        self.items.cursors[items::SEQUENCE_CURSOR] = 1;
                    }
                    self.input.cursor = 0x54;
                    self.start_quit(13, Continuation::None)?;
                }
                BufferedKey::Quit => {}
            }
        }
        Ok(())
    }
}

impl InputState {
    /// INT 33h exposes the current button mask, not a deferred click queue.
    pub(crate) fn set_mouse_button(&mut self, mask: u8, pressed: bool) {
        if pressed {
            self.mouse_buttons |= mask;
        } else {
            self.mouse_buttons &= !mask;
        }
    }

    /// Apply a new driver position, as an explicit INT 33h/04h sets one.
    /// A later movement supersedes an unconsumed frontend positioning request.
    pub(crate) fn set_mouse_position(&mut self, x: i32, y: i32) {
        self.mouse_x = x;
        self.mouse_y = y;
        self.mouse_position_request = None;
    }

    /// A driver reset changes the physical input origin as well as the
    /// software cursor. Absolute-coordinate frontends must move their pointer
    /// here; headless adapters already observe the updated driver state.
    pub(super) fn take_mouse_position_request(&mut self) -> Option<(i32, i32)> {
        self.mouse_position_request.take()
    }
}

//! Caller-owned F5 loop, nested name-input wait, and file effects.
//! Source boundaries: 12A14, 12D91, 13998, 134C8, and 13748.

use super::state::Pending as _;
use super::{BufferedKey, CallerStage, Continuation, Game, LoopOwner, Phase};
use crate::flags;
use crate::save_menu::{Assets, EditorAction, Effect, SlotLabels, State};
use crate::save_storage::SaveStorage;
use crate::subtitles;
use crate::{Error, Result};
use motionvm_adgames_formats::{font::Font, text::encode_char};

/// F5 caller `0x12A14`, slot labels loaded by `0x12364`, and file effects
/// of save `0x13748` and load `0x134C8`. Storage and error reporting are
/// the front door's; serialization order remains in `crate::persistence`.
pub(super) struct Persistence {
    pub(super) menu: Option<SaveMenuCall>,
    pub(super) storage: Box<dyn SaveStorage>,
    pub(super) labels: SlotLabels,
    pub(super) errors: Vec<String>,
}

pub(super) struct SaveMenuCall {
    pub(crate) state: State,
    return_stage: CallerStage,
    channel_ticks: u32,
}

pub(super) fn key_code(key: BufferedKey) -> i32 {
    match key {
        BufferedKey::Character(character) => i32::from(encode_char(character)),
        BufferedKey::Help => -59,
        BufferedKey::Inventory => -62,
        BufferedKey::SaveMenu => -63,
        BufferedKey::Quit => -16,
    }
}

impl Game {
    /// Install the front door's storage before save, load, or puzzle-file
    /// operations.
    pub fn set_save_storage(&mut self, storage: Box<dyn SaveStorage>) {
        self.persistence.set_save_storage(storage);
    }

    /// The original caller closes after failed I/O as well. Front doors report
    /// these diagnostics separately instead of changing that control flow.
    pub fn take_save_errors(&mut self) -> Vec<String> {
        self.persistence.take_save_errors()
    }

    #[cfg(test)]
    pub(crate) fn save_menu_state(&self) -> Option<&State> {
        self.persistence.save_menu_state()
    }

    /// F5 key gate 17FDC. Inventory calls 12A14 directly through 192EB.
    pub(crate) fn open_save_menu(&mut self) -> Result<()> {
        if self.boot.phase != Phase::Play
            || self.boot.opening != 0
            || self.flags[flags::DIALOGUE_ACTIVE] != 0
        {
            return Ok(());
        }
        self.play_line("", "");
        self.start_save_menu()
    }

    pub(super) fn start_save_menu(&mut self) -> Result<()> {
        if self.persistence.menu.is_some() {
            return Err(Error::format("save menus cannot be nested"));
        }
        let ticks = self.clock.ticks; // 12A43 precedes all resource reads.
        // 12364 copies partial index reads into the existing global table.
        match self.persistence.storage.read("saved.fil") {
            Ok(bytes) => {
                let mut labels = *self.persistence.labels.as_bytes();
                let count = bytes.len().min(labels.len());
                labels[..count].copy_from_slice(&bytes[..count]);
                self.persistence.labels = SlotLabels::decode(&labels)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => self
                .persistence
                .errors
                .push(format!("read saved.fil: {error}")),
        }
        let read = |name: &str| {
            let path = self.data.root.join(name);
            std::fs::read(&path).map_err(|error| Error::io(path, error))
        };
        let assets = Assets::parse(
            &self.data.exe,
            &read("MENU.BMS")?,
            &read("MENU.BTN")?,
            &self.data.bitmaps_rsc,
        )?;
        // 11DD0 includes channels but not the cursor, even from inventory.
        self.compose_scene();
        self.compose_channels();
        let state = State::new(
            assets,
            &self.presentation.framebuffer,
            self.persistence.labels.clone(),
            self.input.cursor,
            ticks,
        );
        self.input.cursor = 2;
        self.persistence.menu = Some(SaveMenuCall {
            state,
            return_stage: if self.caller.running_cpu {
                self.caller.stage
            } else {
                CallerStage::LoopHead
            },
            channel_ticks: self.subtitles.channel_ticks,
        });
        self.subtitles.channel_ticks = ticks;
        self.caller.stage = CallerStage::LoopHead;
        Ok(())
    }

    pub(super) fn prepare_save_menu(&mut self) -> Result<()> {
        let call = self.persistence.menu.as_mut().pending("save-menu loop")?;
        call.state.poll_mouse(
            self.input.mouse_x,
            self.input.mouse_y,
            self.input.mouse_buttons,
            self.input.previous_buttons,
        );
        self.input.previous_buttons = self.input.mouse_buttons;
        // Mouse polling precedes this exit check at 12C97.
        if call.state.active {
            self.caller.stage = CallerStage::Compose(LoopOwner::SaveMenu);
        } else {
            let call = self.persistence.menu.take().pending("save-menu return")?;
            self.input.cursor = call.state.saved_cursor;
            self.persistence.labels = call.state.labels;
            self.subtitles.channel_ticks = call.channel_ticks;
            self.caller.stage = call.return_stage;
            // Menu and inventory share exit DWORD D[69734]; 1313B exits
            // the outer inventory after the nested menu returns at192EB.
            if let Some(inventory) = self.items.modal.take() {
                inventory.close(&mut self.input.cursor);
                self.return_from_inventory();
            }
        }
        Ok(())
    }

    pub(super) fn compose_save_menu(&mut self) -> Result<()> {
        let call = self
            .persistence
            .menu
            .as_mut()
            .pending("save-menu composition")?;
        call.state.channel_ticks = self.subtitles.channel_ticks;
        call.state
            .restore_background(&mut self.presentation.framebuffer);
        self.compose_channels();
        let call = self
            .persistence
            .menu
            .as_mut()
            .pending("save-menu controls")?;
        call.state.draw_controls(
            &self.subtitles.fonts[3].font,
            &mut self.presentation.framebuffer,
            self.input.mouse_buttons,
        );
        let effect = call.state.release(self.input.mouse_buttons);
        self.caller.stage = CallerStage::SaveMenuRelease;
        self.apply_save_effect(effect)
    }

    pub(super) fn finish_save_menu_release(&mut self) -> Result<()> {
        self.persistence
            .menu
            .as_mut()
            .pending("save-menu command return")?
            .state
            .finish_release();
        self.compose_cursor();
        self.caller.stage = CallerStage::Publish(LoopOwner::SaveMenu);
        Ok(())
    }

    fn draw_save_name(&mut self) -> Result<()> {
        self.persistence
            .menu
            .as_ref()
            .pending("save-name caller")?
            .state
            .editor
            .as_ref()
            .pending("save-name editor")?
            .draw(
                &self.subtitles.fonts[3].font,
                &mut self.presentation.framebuffer,
            );
        self.caller.stage = CallerStage::Publish(LoopOwner::SaveName);
        Ok(())
    }

    pub(super) fn poll_save_name(&mut self) -> Result<bool> {
        let Some(key) = self.input.keyboard.pop_front() else {
            return Ok(false);
        };
        let action = self
            .persistence
            .menu
            .as_mut()
            .pending("save-name input")?
            .state
            .editor_key(key_code(key));
        match action {
            EditorAction::Wait => return Ok(false),
            EditorAction::Redraw => self.draw_save_name()?,
            EditorAction::Accept(_) => {
                let effect = self
                    .persistence
                    .menu
                    .as_ref()
                    .pending("save-name accept")?
                    .state
                    .editor_save_effect();
                self.apply_save_effect(effect)?;
                self.finish_save_name()?;
            }
            EditorAction::Cancel => self.finish_save_name()?,
        }
        Ok(true)
    }

    fn finish_save_name(&mut self) -> Result<()> {
        self.persistence
            .menu
            .as_mut()
            .pending("save-name return")?
            .state
            .finish_editor();
        self.caller.stage = CallerStage::SaveMenuRelease;
        Ok(())
    }

    fn save_filename(&self, slot: usize) -> Result<String> {
        if slot >= crate::save_menu::SLOT_COUNT {
            return Err(Error::format("save slot is outside 0..10"));
        }
        let bytes = self
            .data
            .exe
            .va_slice(0x82EE6 + u32::try_from(slot * 16).unwrap_or(u32::MAX), 16)?;
        let end = bytes
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(bytes.len());
        Ok(bytes[..end].iter().map(|&byte| char::from(byte)).collect())
    }

    fn apply_save_effect(&mut self, effect: Effect) -> Result<()> {
        match effect {
            Effect::None => {}
            Effect::BeginName => self.draw_save_name()?,
            Effect::Save(slot) => {
                let name = self.save_filename(slot)?;
                let state = &self
                    .persistence
                    .menu
                    .as_ref()
                    .pending("save command")?
                    .state;
                let image = crate::persistence::snapshot(self, state.saved_cursor)?;
                if let Err(error) = self.persistence.storage.write(&name, image.body()) {
                    self.persistence
                        .errors
                        .push(format!("write {name}: {error}"));
                }
                let labels = self
                    .persistence
                    .menu
                    .as_ref()
                    .pending("save index")?
                    .state
                    .labels
                    .as_bytes();
                if let Err(error) = self.persistence.storage.write("saved.fil", labels) {
                    self.persistence
                        .errors
                        .push(format!("write saved.fil: {error}"));
                }
            }
            Effect::Load(slot) => self.load_save_slot(slot)?,
            Effect::Sound => {
                self.cycle_sound_mode()?;
            }
            Effect::Speech => {
                self.cycle_speech_mode()?;
            }
            Effect::Help => {
                self.subtitles.channels[subtitles::NARRATION].color = 0xE0;
                self.subtitles.channels[subtitles::NARRATION].cardinal_outline = 0x99;
                self.subtitles.channels[subtitles::NARRATION].diagonal_outline = 0x80;
                self.start_modal_page_then(0, Continuation::None)?;
            }
            Effect::Quit => self.start_quit(13, Continuation::None)?,
        }
        Ok(())
    }

    fn load_save_slot(&mut self, slot: usize) -> Result<()> {
        let name = self.save_filename(slot)?;
        let bytes = match self.persistence.storage.read(&name) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.persistence
                    .errors
                    .push(format!("read {name}: {error}"));
                self.persistence
                    .menu
                    .as_mut()
                    .pending("failed load caller")?
                    .state
                    .finish_load();
                return Ok(());
            }
        };
        let mut saved_cursor = self
            .persistence
            .menu
            .as_ref()
            .pending("load caller")?
            .state
            .saved_cursor;
        let root = self.data.root.clone();
        let report = crate::persistence::restore(self, &bytes, &mut saved_cursor, |_, slot| {
            let end = slot
                .filename
                .iter()
                .position(|&byte| byte == 0)
                .unwrap_or(slot.filename.len());
            let filename: String = slot.filename[..end]
                .iter()
                .map(|&byte| char::from(byte))
                .collect();
            let path = root.join(filename.to_ascii_uppercase());
            let bytes = std::fs::read(&path).map_err(|error| Error::io(path, error))?;
            slot.font = Font::parse(&bytes)?;
            Ok(())
        })?;
        self.persistence
            .menu
            .as_mut()
            .pending("loaded cursor alias")?
            .state
            .saved_cursor = saved_cursor;
        for failure in report.font_failures {
            self.persistence
                .errors
                .push(format!("reload font {}: {}", failure.slot, failure.error));
        }
        if report.complete {
            self.enter_location_then(self.scene.location, Continuation::SaveMenuLoaded)?;
        } else {
            self.persistence
                .errors
                .push(format!("read {name}: incomplete save body"));
            self.persistence
                .menu
                .as_mut()
                .pending("short load caller")?
                .state
                .finish_load();
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "save_call_tests.rs"]
mod tests;

impl Persistence {
    /// Deliver a buffered key to the F5 caller at `0x12A14`.
    pub(super) fn menu_key(&mut self, key: BufferedKey) -> Result<()> {
        let code = key_code(key);
        self.menu
            .as_mut()
            .pending("save-menu keyboard")?
            .state
            .key(code);
        Ok(())
    }

    pub(super) fn new(labels: SlotLabels) -> Self {
        Self {
            menu: None,
            storage: Box::<crate::save_storage::MemoryStorage>::default(),
            labels,
            errors: Vec::new(),
        }
    }

    /// Install the front door's storage before save, load, or puzzle-file
    /// operations.
    pub(super) fn set_save_storage(&mut self, storage: Box<dyn SaveStorage>) {
        self.storage = storage;
    }

    /// The original caller closes after failed I/O as well. Front doors report
    /// these diagnostics separately instead of changing that control flow.
    pub(super) fn take_save_errors(&mut self) -> Vec<String> {
        std::mem::take(&mut self.errors)
    }

    #[cfg(test)]
    pub(super) fn save_menu_state(&self) -> Option<&State> {
        self.menu.as_ref().map(|call| &call.state)
    }
}

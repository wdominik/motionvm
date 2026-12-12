//! Polling and dispatch of the library's input record, separate from IRQ input.

use super::{Adventure, MenuKey, title::Event};

impl Adventure {
    /// BF XP01 `0x18340`, DS1 `0x17B90`, CZ `0x16570`: mouse first,
    /// then at most one key if its event permits it. Only a later dispatcher
    /// acts on the result; entry's two polls merely replace this record.
    pub(super) fn poll_input(&mut self) {
        self.pointer_poll();
        let buttons = std::mem::take(&mut self.input_buttons);
        let mouse = if buttons == 0 { 0 } else { 4 | buttons };
        self.input_event = self
            .keys
            .poll(mouse)
            .map(Event::Key)
            .or_else(|| (mouse != 0).then_some(Event::Button(mouse)));
        if let Some(Event::Key(key)) = self.input_event {
            self.input_key = key;
        }
    }

    /// DS1 `0x0FB85` queries the task with the poll's event before the
    /// mode step. The task's text/menu gets first refusal (`0x0DFDD`,
    /// `0x0E0B6`); the ordinary key arm then honors the script's lock.
    pub(super) fn dispatch_input(&mut self) {
        match self.input_event {
            Some(Event::Button(button)) => {
                self.button = button;
                self.click();
            }
            Some(Event::Key(code)) if self.menu.up => {
                let key = match code {
                    0x20 | 0x101 => MenuKey::Select,
                    0x105 => MenuKey::Down,
                    0x106 => MenuKey::Up,
                    _ => return,
                };
                self.menu_key(key);
            }
            Some(Event::Key(code)) => self.key_event(code),
            None => {}
        }
    }
}

#[cfg(test)]
#[path = "input_poll_tests.rs"]
mod tests;

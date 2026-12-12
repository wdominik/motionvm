//! The keyboard IRQ's private ring, shared by XP00 and XP01.
//!
//! Bi-Fi 2 XP01 `0x188EF`–`0x1892A`, Dunkle Schatten XP01 `0x17EBF`–
//! `0x17EFA`, Captain Zins XP01 `0x16B1F`–`0x16B5A`; XP00 counterparts
//! `0x08F1F`, `0x0927F`, `0x09D9F`. Byte indices wrap with `3Eh`:
//! 32 words, one reserved. Values retain the host adapter's key encoding.

/// The private indices and storage, independent of the host's frame clock.
#[derive(Debug, Default, Clone)]
pub(crate) struct KeyRing {
    words: [u16; 32],
    head: usize,
    tail: usize,
}

impl KeyRing {
    /// One chained BIOS interrupt's words. `0x18900` writes before the
    /// full check; `0x1890F` skips only the stored tail. SI keeps advancing
    /// across the BIOS drain, so a batch crossing full can overwrite the
    /// head and expose a shorter queue. Keep that local cursor distinct.
    pub(crate) fn interrupt(&mut self, words: impl IntoIterator<Item = u16>) {
        let mut next = self.tail;
        for word in words {
            self.words[next] = word;
            next = (next + 1) & 31;
            if next != self.head {
                self.tail = next;
            }
        }
    }

    /// `0x18951`/`0x18955`: both indices zero, storage untouched.
    pub(crate) fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    /// BF XP01 `0x18353`–`0x18365`: only zero or low-byte 8..11
    /// permits the single getter. A consumed zero does not become an event.
    pub(crate) fn poll(&mut self, mouse_event: u16) -> Option<u16> {
        if mouse_event != 0 && mouse_event & 0xFC != 8 || self.is_empty() {
            return None;
        }
        let word = self.words[self.head];
        self.head = (self.head + 1) & 31;
        (word != 0).then_some(word)
    }
}

#[cfg(test)]
#[path = "key_ring_tests.rs"]
mod tests;

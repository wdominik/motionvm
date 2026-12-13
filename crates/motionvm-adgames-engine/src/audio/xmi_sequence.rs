//! Dispatch XMIDI streams around the shipped FM driver's 32 pending-note slots.
//!
//! `a32sbfm.dll` SHA-256
//! `618e4200dab19ed492035c0a21a1af1be70ba7bed91378164603b350c523ab11`:
//! allocation is `0x12EB0`, callback entry is `0x130F2`.

use motionvm_adgames_formats::xmi::{MidiEvent, XmiSong};

/// `[sequence+0x158]` channel bytes, `[+0x178]` keys, `[+0x198]` DWORD timers.
/// Channel `0xFF` marks a free slot; its key and timer remain stored.
#[derive(Clone, Copy)]
struct PendingNote {
    channel: u8,
    key: u8,
    countdown: i32,
}

pub(super) struct XmiSequence {
    song: XmiSong,
    event_index: usize,
    /// `0x13234`/`0x1317F`: successive word waits impose no DWORD total limit.
    wait: u64,
    elapsed_fraction: f64,
    started: bool,
    notes: [PendingNote; 32],
    active_notes: u16,
    loop_start: Option<usize>,
}

impl XmiSequence {
    pub(super) fn new(song: XmiSong) -> Self {
        Self {
            wait: song.events.first().map_or(0, |event| event.delay),
            song,
            event_index: 0,
            elapsed_fraction: 0.0,
            started: false,
            notes: [PendingNote {
                channel: 0xFF,
                key: 0,
                countdown: 0,
            }; 32],
            active_notes: 0,
            loop_start: None,
        }
    }

    /// Keep whole waits out of the fractional sample phase, including beyond 2^53.
    pub(super) fn advance(&mut self, elapsed: f64, send: &mut impl FnMut(MidiEvent)) {
        if !self.started {
            self.started = true;
            self.dispatch(send);
        }
        self.elapsed_fraction += elapsed;
        while self.elapsed_fraction >= 1.0 {
            self.elapsed_fraction -= 1.0;
            self.expire_notes(send);
            self.wait = self.wait.saturating_sub(1);
            self.dispatch(send);
        }
    }

    /// `0x137E6` calls `0x12A3F`: stop every occupied slot in index order,
    /// irrespective of its remaining duration, then clear the active count.
    pub(super) fn stop(&mut self, send: &mut impl FnMut(MidiEvent)) {
        for note in &mut self.notes {
            if note.channel != 0xFF {
                let channel = std::mem::replace(&mut note.channel, 0xFF);
                send(MidiEvent {
                    delay: 0,
                    status: 0x80 | channel,
                    data1: note.key,
                    data2: 0,
                    duration: 0,
                });
            }
        }
        self.active_notes = 0;
    }

    /// `0x12F0D..0x12F44`: first free slot, or slot zero when all 32 are busy.
    /// A full table neither sends the displaced note off nor rejects the new on.
    fn insert_note(&mut self, event: MidiEvent) {
        let index = self.notes.iter().position(|note| note.channel == 0xFF);
        if index.is_some() {
            // `0x12F20` increments only for a free slot, never for replacement.
            self.active_notes += 1;
        }
        self.notes[index.unwrap_or(0)] = PendingNote {
            channel: event.status & 0x0F,
            key: event.data1,
            countdown: event.duration.wrapping_sub(1).cast_signed(),
        };
    }

    /// `0x131CC..0x1322F`: free and send each expiry before examining the next slot.
    /// Stream dispatch follows the whole scan, through `0x1317F`/`0x13241`.
    fn expire_notes(&mut self, send: &mut impl FnMut(MidiEvent)) {
        if self.active_notes == 0 {
            return;
        }
        for index in 0..self.notes.len() {
            if self.notes[index].channel == 0xFF {
                continue;
            }
            if !self.expire_slot(index, send) {
                if index == self.notes.len() - 1 {
                    // At ECX=0, REPE SCASB (`0x131E1`) preserves SUB's ZF.
                    // A positive final timer repeats SUB until zero sets ZF.
                    self.notes[index].countdown = 0;
                }
                continue;
            }
            if self.active_notes == 0 {
                return;
            }
            if index == self.notes.len() - 1 {
                self.finish_exhausted_scan(send);
            }
        }
    }

    /// SUB/JNL (`0x131EA`/`0x131F2`) tests SF == OF, including `INT_MIN` overflow.
    fn expire_slot(&mut self, index: usize, send: &mut impl FnMut(MidiEvent)) -> bool {
        let note = &mut self.notes[index];
        let expires = note.countdown < 1;
        note.countdown = note.countdown.wrapping_sub(1);
        if expires {
            let channel = std::mem::replace(&mut note.channel, 0xFF);
            // `0x131F7` frees the slot before `0x1321A` sends its off.
            // A repeated free tail maps through `[esi+0x78+0xFF]`, which
            // aliases that tail's channel byte, and sends ignored status FF.
            send(MidiEvent {
                delay: 0,
                status: 0x80 | channel,
                data1: note.key,
                data2: 0,
                duration: 0,
            });
            // `0x13229` decrements after the send, then tests for zero.
            self.active_notes -= 1;
        }
        expires
    }

    /// `0x1322D` re-enters with ECX=0 and ZF clear while the count is nonzero.
    /// It revisits the freed tail until the count or a positive timer reaches zero.
    fn finish_exhausted_scan(&mut self, send: &mut impl FnMut(MidiEvent)) {
        let index = self.notes.len() - 1;
        while self.active_notes != 0 {
            if !self.expire_slot(index, send) {
                self.notes[index].countdown = 0;
                break;
            }
        }
    }

    fn dispatch(&mut self, send: &mut impl FnMut(MidiEvent)) {
        while self.wait == 0 {
            let Some(&event) = self.song.events.get(self.event_index) else {
                break;
            };
            match (event.status & 0xF0, event.data1) {
                (0x90, _) => {
                    // `0x12F36..0x12F66` stores the slot before sending,
                    // including velocity zero (`0x12428` treats that as off).
                    self.insert_note(event);
                    send(event);
                }
                (0xB0, 116) => self.loop_start = Some(self.event_index + 1),
                (0xB0, 117) => {
                    if let Some(start) = self.loop_start
                        && start > 0
                        && start < self.song.events.len()
                    {
                        self.event_index = start - 1;
                    }
                }
                _ => send(event),
            }
            self.event_index += 1;
            if let Some(next) = self.song.events.get(self.event_index) {
                self.wait = next.delay;
            }
        }
    }
}

#[cfg(test)]
#[path = "xmi_sequence_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "xmi_corpus_tests.rs"]
mod corpus_tests;

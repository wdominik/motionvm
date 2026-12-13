//! Schedule XMIDI events, FOR/NEXT loops, and OPL resampling per output frame.

use motionvm_adgames_formats::gtl::{FmTables, Gtl};
use motionvm_adgames_formats::xmi::{MidiEvent, XmiSong};

use super::ail_fm::{AilFm, OPL_RATE};
use super::xmi_sequence::XmiSequence;

pub(super) struct PlayingXmi {
    sequence: Option<XmiSequence>,
    pub(super) fm: AilFm,
    opl_phase: f64,
}

impl PlayingXmi {
    pub(super) fn new(song: XmiSong, bank: Gtl, tables: FmTables) -> Self {
        Self {
            sequence: Some(XmiSequence::new(song)),
            fm: AilFm::new(bank, tables),
            opl_phase: 0.0,
        }
    }

    /// `0x13763` stops the sequence before starting another; the FM driver,
    /// rotating channel cursor, controller values, and register shadow survive.
    pub(super) fn replace_song(&mut self, song: XmiSong) {
        self.stop();
        self.sequence = Some(XmiSequence::new(song));
    }

    /// `0x137BF` stops pending notes without resetting the OPL chip.
    pub(super) fn stop(&mut self) {
        if let Some(mut sequence) = self.sequence.take() {
            sequence.stop(&mut |event| send(&mut self.fm, event));
        }
    }

    #[cfg(test)]
    pub(super) fn is_playing(&self) -> bool {
        self.sequence.is_some()
    }

    /// Advances the song by one sample at `sr` and adds the chip's output for
    /// that sample to `s`.
    pub(super) fn mix_sample(&mut self, sr: f64, s: &mut f32) {
        let m = self;
        if let Some(sequence) = m.sequence.as_mut() {
            sequence.advance(120.0 / sr, &mut |event| send(&mut m.fm, event));
        }
        // The chip's frames that fall into this sample, averaged.
        m.opl_phase += f64::from(OPL_RATE) / sr;
        let mut acc = 0i32;
        let mut n = 0u32;
        while m.opl_phase >= 1.0 {
            m.opl_phase -= 1.0;
            let mut buf = [0i16; 2];
            m.fm.generate(&mut buf);
            acc += i32::from(buf[0]) + i32::from(buf[1]);
            n += 2;
        }
        if n > 0 {
            *s += (super::num::sample_sum(acc) / super::num::sample_count(n)) / 32768.0 * 0.8;
        }
    }
}

fn send(fm: &mut AilFm, event: MidiEvent) {
    let channel = event.status & 0x0F;
    match event.status & 0xF0 {
        0xC0 => fm.program(channel, event.data1),
        0x90 if event.data2 > 0 => fm.note_on(channel, event.data1, event.data2),
        0x80 | 0x90 => fm.note_off(channel, event.data1),
        0xE0 => {
            let value = (u16::from(event.data1) & 0x7F) | ((u16::from(event.data2) & 0x7F) << 7);
            fm.bend(channel, value);
        }
        0xB0 => fm.control(channel, event.data1, event.data2),
        _ => {}
    }
}

#[cfg(test)]
#[path = "xmi_player_tests.rs"]
mod xmi_player_tests;

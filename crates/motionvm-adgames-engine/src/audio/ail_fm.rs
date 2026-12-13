//! AIL FM voice allocation, pitch, volume, and ordered OPL register writes.
//!
//! `a32sbfm.dll` (SOUND.INI Driver=9): the model writes the intro's four-song
//! register stream as the original driver does, write for write (see
//! `intro_registers_tests`).
//! Timbres come from `sample.ad`; pitch and velocity tables come from the driver.

use motionvm_adgames_formats::gtl::{FmTables, Gtl, Timbre};
use motionvm_opl::{Chip, Write};

pub(super) const OPL_RATE: u32 = Chip::NATIVE_RATE;

/// One of 16 logical notes (`0x122F0`), optionally owning a physical OPL channel.
#[derive(Clone, Copy, Default)]
struct FmVoice {
    active: bool,
    physical: Option<u16>,
    timbre: Option<Timbre>,
    velocity: u8,
    midi_ch: u8,
    key: u8,
    /// Last `0xB0` value; key-off rewrites it with bit 5 cleared.
    b0: u8,
    /// Note number after transpose, for pitch-bend retuning.
    n: i32,
}

/// `a32sbfm.dll` register model. All chip writes go through a shadow that
/// suppresses unchanged values — the original driver writes no unchanged
/// value either.
pub(crate) struct AilFm {
    chip: Chip,
    shadow: [i16; 256],
    /// Optional register log (after the shadow), for comparison with the
    /// original driver's writes.
    pub(crate) log: Option<Vec<(u16, u8)>>,
    voices: [FmVoice; 16],
    /// Next candidate in the free-channel scan (`0x11A4B..0x11A6F`).
    next_voice: u16,
    programs: [u8; 16],
    cc7: [u8; 16],
    cc11: [u8; 16],
    cc1: [u8; 16],
    priority: [u8; 16],
    bend: [u16; 16],
    bank: Gtl,
    tables: FmTables,
}

/// Modulator operator register offset per OPL channel; carrier = mod + 3.
const MOD_OP: [u16; 9] = [0, 1, 2, 8, 9, 10, 16, 17, 18];

impl AilFm {
    pub(crate) fn new(bank: Gtl, tables: FmTables) -> Self {
        let mut fm = Self {
            chip: Chip::new(OPL_RATE),
            shadow: [-1; 256],
            log: None,
            voices: [FmVoice::default(); 16],
            next_voice: 0,
            programs: [0; 16],
            // `0x1347A..0x134B0` sends the controller defaults at `0x1261F`;
            // controller 7 is 127, including tracks without an opening CC7.
            cc7: [127; 16],
            cc11: [0x7F; 16],
            cc1: [0; 16],
            priority: [0; 16],
            bend: [0x2000; 16],
            bank,
            tables,
        };
        fm.reset();
        fm
    }

    fn write(&mut self, reg: u16, val: u8) {
        if self.shadow[usize::from(reg)] == i16::from(val) {
            return;
        }
        self.shadow[usize::from(reg)] = i16::from(val);
        if let Some(log) = self.log.as_mut() {
            log.push((reg, val));
        }
        let [low, bank] = reg.to_le_bytes();
        self.chip.write_now(Write {
            bank,
            reg: low,
            value: val,
        });
    }

    /// Driver reset image (`a32sbfm` init, regs 0x01..0xF5).
    fn reset(&mut self) {
        for reg in 0x01..=0xF5u16 {
            let val = match reg {
                0x01 => 0x20,
                0x04 => 0x60,
                0x20..=0x35 => 0x01,
                0x40..=0x55 => 0x3F,
                0x60..=0x75 => 0xFF,
                0x80..=0x95 => 0x0F,
                0xBD => 0xC0,
                _ => 0x00,
            };
            self.write(reg, val);
        }
    }

    /// `(fnum, block)` via the driver's tables (`0x11E9D..0x11F6B`).
    fn pitch(&self, n: i32, bend14: u16) -> (u16, u8) {
        let bend12 = ((i32::from(bend14) - 8192) >> 5) * 12;
        let mut pitch = (n * 256 + bend12 + 8) >> 4;
        pitch = pitch.clamp(0, 0x5FF);
        let pitch = crate::num::index(pitch);
        let ni = pitch >> 4;
        let mut ax =
            i32::from(self.tables.fnum[usize::from(self.tables.note[ni]) * 16 + (pitch & 0x0F)]);
        let mut blk = i32::from(self.tables.oct[ni]) - 1;
        if ax < 0 {
            blk += 1;
        }
        if blk < 0 {
            blk += 1;
            ax >>= 1; // low-note quirk, arithmetic shift
        }
        // Ten bits of frequency, and the block as the byte the driver writes.
        (
            u16::try_from(ax & 0x3FF).unwrap_or_default(),
            crate::num::low_byte(blk),
        )
    }

    /// `0x12288` allocates the first free logical note; `0x11E9D` folds its pitch.
    pub(crate) fn note_on(&mut self, ch: u8, key: u8, vel: u8) {
        // `0x1241E..0x12426` accepts note-ons only on MIDI channels 1..=9.
        if !(1..=9).contains(&ch) {
            return;
        }
        let (bank, patch) = if ch == 9 {
            (127u8, key)
        } else {
            (0u8, self.programs[usize::from(ch)])
        };
        let Some(t) = self.bank.get(bank, patch).copied() else {
            return;
        };
        // `0x11E9D`: n = (drums ? transpose : key + transpose) − 12, folded
        // into 0..0x5F.
        let base = if ch == 9 {
            i32::from(t.transpose)
        } else {
            i32::from(key) + i32::from(t.transpose)
        };
        let mut n = base - 12;
        while n < 0 {
            n += 12;
        }
        while n > 0x5F {
            n -= 12;
        }
        // `0x122F0..0x12304` rejects a seventeenth logical note.
        let Some(index) = self.voices.iter().position(|voice| !voice.active) else {
            return;
        };
        self.voices[index] = FmVoice {
            active: true,
            physical: None,
            timbre: Some(t),
            velocity: vel,
            midi_ch: ch,
            key,
            b0: 0,
            n,
        };
        self.allocate_channel(index);
    }

    /// `0x11A40`: inspect at most nine channels in rotating order, skipping busy ones.
    fn allocate_channel(&mut self, index: usize) {
        for _ in 0..9 {
            let slot = self.next_voice;
            self.next_voice = (slot + 1) % 9;
            if !self.voices.iter().any(|voice| voice.physical == Some(slot)) {
                self.voices[index].physical = Some(slot);
                self.write_voice(index);
                return;
            }
        }
        self.steal_channels();
    }

    /// `0x11FC0..0x120ED` for the shipped 14-byte GTL timbres: snapshot priorities,
    /// then transfer channels from the lowest assigned score to the highest waiting
    /// score. Equal scores choose the last logical slot (`0x12060`, `0x1207D`).
    fn steal_channels(&mut self) {
        let mut channel_counts = [0u16; 16];
        for voice in &self.voices {
            if voice.physical.is_some() {
                channel_counts[usize::from(voice.midi_ch)] += 1;
            }
        }
        let scores: [u16; 16] = std::array::from_fn(|index| {
            let channel = usize::from(self.voices[index].midi_ch);
            let priority: u16 = if self.priority[channel].cast_signed() >= 0x40 {
                0xFFFF
            } else {
                0x7FFF
            };
            priority.saturating_sub(channel_counts[channel])
        });
        for _ in 0..self.voices.iter().filter(|voice| voice.active).count() {
            let mut waiting = None;
            let mut assigned = None;
            for (index, voice) in self.voices.iter().enumerate() {
                if !voice.active {
                    continue;
                }
                if voice.physical.is_none() {
                    if waiting.is_none_or(|other| scores[index] >= scores[other]) {
                        waiting = Some(index);
                    }
                } else if assigned.is_none_or(|other| scores[index] <= scores[other]) {
                    assigned = Some(index);
                }
            }
            let (Some(waiting), Some(assigned)) = (waiting, assigned) else {
                break;
            };
            if scores[waiting] == 0 || scores[waiting] < scores[assigned] {
                break;
            }
            let physical = self.voices[assigned].physical;
            self.release_voice(assigned);
            self.voices[waiting].physical = physical;
            self.write_voice(waiting);
        }
    }

    /// `0x11B26` dirty-flag order for a newly assigned 14-byte GTL timbre.
    fn write_voice(&mut self, index: usize) {
        let voice = self.voices[index];
        let (Some(slot), Some(t)) = (voice.physical, voice.timbre) else {
            return;
        };
        let ch = voice.midi_ch;
        let vel = voice.velocity;
        let m = MOD_OP[usize::from(slot)];
        let c = m + 3;
        // Volume chain (`0x11B48` / veltab at velocity>>3).
        let cc7 = u32::from(self.cc7[usize::from(ch)]);
        let cc11 = u32::from(self.cc11[usize::from(ch)]);
        let mut t1 = (cc7 * cc11) >> 7;
        if t1 != 0 {
            t1 += 1;
        }
        let mut v = (t1 * u32::from(self.tables.veltab[usize::from(vel >> 3)])) >> 7;
        if v != 0 {
            v += 1;
        }
        let vib = if self.cc1[usize::from(ch)] >= 0x40 {
            0x40
        } else {
            0
        };
        let cnt_scaled = t.data[5] & 1 == 1; // modulator scaled iff CNT==1
        let tl = |patch_byte: u8, scaled: bool| -> u8 {
            let mut l = (!patch_byte) & 0x3F;
            if scaled {
                l = super::num::level_byte((u32::from(l) * v) / 127);
            }
            ((!l) & 0x3F) | (patch_byte & 0xC0)
        };
        // `0x11B26` dirty-flag order writes E0 carrier before modulator.
        self.write(0x20 + m, t.data[0] | vib);
        self.write(0x20 + c, t.data[6] | vib);
        self.write(0x40 + m, tl(t.data[1], cnt_scaled));
        self.write(0x40 + c, tl(t.data[7], true));
        self.write(0x60 + m, t.data[2]);
        self.write(0x60 + c, t.data[8]);
        self.write(0x80 + m, t.data[3]);
        self.write(0x80 + c, t.data[9]);
        self.write(0xE0 + c, t.data[10]);
        self.write(0xE0 + m, t.data[4]);
        self.write(0xC0 + slot, t.data[5] & 0x0F);
        let (fnum, blk) = self.pitch(voice.n, self.bend[usize::from(ch)]);
        let [low, high] = fnum.to_le_bytes();
        let b0 = 0x20 | (blk << 2) | high;
        self.write(0xA0 + slot, low);
        self.write(0xB0 + slot, b0);
        self.voices[index].b0 = b0;
    }

    /// `0x11AAA..0x11B1A`: key-off precedes freeing a physical channel and note.
    fn release_voice(&mut self, index: usize) {
        let voice = self.voices[index];
        if let Some(slot) = voice.physical {
            self.write(0xB0 + slot, voice.b0 & 0xDF);
        }
        self.voices[index].physical = None;
        self.voices[index].active = false;
    }

    /// `0x12209..0x12283`: scan logical notes upward, including duplicate keys.
    pub(crate) fn note_off(&mut self, ch: u8, key: u8) {
        for index in 0..self.voices.len() {
            let voice = self.voices[index];
            if voice.active && voice.midi_ch == ch && voice.key == key {
                self.release_voice(index);
            }
        }
    }

    pub(crate) fn program(&mut self, ch: u8, prog: u8) {
        self.programs[usize::from(ch)] = prog;
    }

    pub(crate) fn control(&mut self, ch: u8, cc: u8, val: u8) {
        match cc {
            1 => self.cc1[usize::from(ch)] = val,
            7 => self.cc7[usize::from(ch)] = val,
            11 => self.cc11[usize::from(ch)] = val,
            112 => self.priority[usize::from(ch)] = val,
            _ => {}
        }
    }

    /// Pitch bend retunes the channel's active voices.
    pub(crate) fn bend(&mut self, ch: u8, value14: u16) {
        self.bend[usize::from(ch)] = value14;
        for index in 0..self.voices.len() {
            let vc = self.voices[index];
            if vc.active
                && vc.midi_ch == ch
                && let Some(slot) = vc.physical
            {
                let (fnum, blk) = self.pitch(vc.n, value14);
                let [low, high] = fnum.to_le_bytes();
                let b0 = 0x20 | (blk << 2) | high;
                self.write(0xA0 + slot, low);
                self.write(0xB0 + slot, b0);
                self.voices[index].b0 = b0;
            }
        }
    }

    pub(crate) fn generate(&mut self, buf: &mut [i16; 2]) {
        *buf = self.chip.native_frame();
    }
}

#[cfg(test)]
#[path = "ail_fm_tests.rs"]
mod ail_fm_tests;

#[cfg(test)]
#[path = "intro_registers_tests.rs"]
mod intro_registers_tests;

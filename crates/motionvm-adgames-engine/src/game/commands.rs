//! Keyboard commands and sound/speech modes.

use super::{Game, Phase};
use crate::error::Result;
use crate::flags;
use crate::locations;

impl Game {
    pub(crate) fn key(&mut self, ch: char) -> Result<bool> {
        if let Some(inventory) = &mut self.items.modal {
            let action = inventory.key(
                ch,
                self.flags[flags::DEBUG_ENABLED] != 0,
                &mut self.input.cursor,
                &mut self.items.cursors,
            );
            self.inventory_action(action)?;
            return Ok(false);
        }
        // Opening phase 2: every key goes to the name entry (`0x1AE4E`).
        if self.boot.opening == 2 && self.flags[flags::DIALOGUE_ACTIVE] == 0 && ch != '\u{1b}' {
            self.opening_name_key(ch);
            return Ok(false);
        }
        // `0x17FFE..0x1814B`: ATM keys call the room handler with cursor 6.
        if self.boot.phase == Phase::Play
            && self.scene.location == 45
            && let Some(slot) = locations::loc45::key_slot(ch)
        {
            locations::loc45::handle(self, 6, slot)?;
            return Ok(false);
        }
        match ch {
            '\u{1b}' => {
                // `0x1A8B1` / `0x1ACB0`: Esc skips a running opening
                // dialogue; skipping item 1 still hands over the EC card.
                if self.boot.opening != 0 && self.flags[flags::DIALOGUE_ACTIVE] != 0 {
                    let grants_card = self.dialogue.item == 1;
                    // `0x1A8B6` / `0x1ACB5`: stop the sample before
                    // teardown; `0x1ACFD` grants the card after it returns.
                    self.play_sample("");
                    self.end_dialogue();
                    if grants_card {
                        if let Some(c) = self.items.cursors.get_mut(0x2B)
                            && *c == 0
                        {
                            *c = 1;
                        }
                        self.input.cursor = 0x2B;
                    }
                    return Ok(false);
                }
                if self.boot.phase == Phase::Play && self.flags[flags::DIALOGUE_ACTIVE] != 0 {
                    // `0x18154..0x181A4`: the world Escape branch stops the
                    // digital sample, attempts the empty D[0x4995C] filename,
                    // then calls the same `0x16DD0` dialogue teardown.
                    self.play_sample("");
                    self.end_dialogue();
                    return Ok(false);
                }
                if self.boot.phase == Phase::Intro {
                    // `0x3E0DB`: hide sprites, clear channels, leave the intro.
                    self.hide_intro_sprites();
                    for ch in 0..3 {
                        self.subtitles.channel_clear(ch);
                    }
                    self.boot.phase = Phase::CursorSelect;
                    self.enter_select()?;
                }
                Ok(false)
            }
            // `0x3E129`: `c` during case 8 sets the intro debug flag `[0x68EDF]`.
            'c' | 'C' if self.boot.phase == Phase::Intro => {
                if self.boot.intro.case == 8 {
                    self.flags[flags::DEBUG_ENABLED] = 1;
                }
                Ok(false)
            }
            // `0x174DC`: cycle `[0x68ED2]` 2→0→1→2.
            's' | 'S' => self.cycle_sound_mode(),
            // `0x1762C`: cycle `[0x68ED6]` 2→0→1→2.
            'd' | 'D' => self.cycle_speech_mode(),
            // `0x17730`: only in subtitle mode; cycle `[0x68EDE]` 1..4.
            't' | 'T' => {
                if self.flags[flags::SPEECH_MODE] != 0 {
                    return Ok(false);
                }
                self.flags[flags::TEXT_SPEED] = if self.flags[flags::TEXT_SPEED] >= 4 {
                    1
                } else {
                    self.flags[flags::TEXT_SPEED] + 1
                };
                let msg = match self.flags[flags::TEXT_SPEED] {
                    1 => &self.data.text(0x9A088),
                    2 => &self.data.text(0x9A0A8),
                    3 => &self.data.text(0x9A0C8),
                    _ => &self.data.text(0x9A0E8),
                };
                self.subtitles.status_line(msg);
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    pub(super) fn cycle_sound_mode(&mut self) -> Result<bool> {
        if self.flags[flags::DIALOGUE_ACTIVE] != 0 {
            self.subtitles.wait_line(&self.data.text(0x9A018));
            return Ok(false);
        }
        match flags::dword(&self.flags, flags::SOUND_MODE) {
            2 => {
                self.subtitles.status_line(&self.data.text(0x99FB4));
                flags::set_dword(&mut self.flags, flags::SOUND_MODE, 0_u32);
                if let Ok(mut m) = self.mixer.lock() {
                    // `0x1755E..0x17592` frees the XMI sequence and
                    // its allocation, not the digital sample handle.
                    m.music_enabled = false;
                    m.stop_xmi();
                }
            }
            0 => {
                self.subtitles.status_line(&self.data.text(0x99FD0));
                flags::set_dword(&mut self.flags, flags::SOUND_MODE, 1_u32);
                self.play_enabled_sample("SP820.VOC");
            }
            1 => {
                self.subtitles.status_line(&self.data.text(0x99FF4));
                flags::set_dword(&mut self.flags, flags::SOUND_MODE, 2_u32);
                if let Ok(mut m) = self.mixer.lock() {
                    m.music_enabled = true;
                }
                self.play_location_music();
                // `0x175F1..0x17611`: only an idle digital channel
                // plays D[0x4A00C] through speech-gated `0x12840`.
                let busy = self.mixer.lock().map(|m| m.voc_playing()).unwrap_or(false);
                if !busy {
                    self.play_enabled_sample("SPPPP.VOC");
                }
            }
            _ => {}
        }
        Ok(false)
    }

    pub(super) fn cycle_speech_mode(&mut self) -> Result<bool> {
        if self.flags[flags::DIALOGUE_ACTIVE] != 0 {
            self.subtitles.wait_line(&self.data.text(0x9A060));
            return Ok(false);
        }
        match flags::dword(&self.flags, flags::SPEECH_MODE) {
            2 => {
                self.subtitles.status_line(&self.data.text(0x992DC));
                self.play_enabled_sample("SP8.VOC");
                flags::set_dword(&mut self.flags, flags::SPEECH_MODE, 0_u32);
            }
            0 => {
                self.subtitles.status_line(&self.data.text(0x99FD0));
                flags::set_dword(&mut self.flags, flags::SPEECH_MODE, 1_u32);
                self.play_enabled_sample("SP820.VOC");
            }
            _ => {
                self.subtitles.status_line(&self.data.text(0x9A040));
                flags::set_dword(&mut self.flags, flags::SPEECH_MODE, 2_u32);
                self.play_enabled_sample("SP435.VOC");
            }
        }
        if let Ok(mut m) = self.mixer.lock() {
            m.speech_enabled = self.flags[flags::SPEECH_MODE] != 0;
        }
        Ok(false)
    }

    /// `0x12840(voc)`: stop the running sample, play if `[0x68ED6] != 0`.
    pub(super) fn play_enabled_sample(&self, voc: &str) {
        if let Ok(mut m) = self.mixer.lock() {
            m.stop_voc();
        }
        if flags::dword(&self.flags, flags::SPEECH_MODE) != 0 {
            self.play_voc_named(voc);
        }
    }
}

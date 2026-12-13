//! Quit dialogue and credits, `0x3ECD0..0x3F770`.
//!
//! The game loop captures this state before entering room 48, loads LOC04.PAL,
//! completes the explicit fade, calls `start`, and composes once. It then calls
//! `advance` before keys and each frame. `Finished` resumes the caller; the
//! game loop writes the quit flag and preserves that caller's remaining work.

use crate::flags;
use crate::items;
use crate::subtitles;
use crate::timing::signed_tick_before;
use crate::{Game, Result};

/// `0x3ECD0`: credits animation object slot `0x0`.
const CREDITS_ANIMATION_OBJECT: usize = 0x0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    /// Drain keys, service the global frame and signed local channel clock,
    /// compose the intro page, then publish and return to `advance`.
    Frame,
    /// Local cleanup is complete; write the quit flag and resume the caller.
    Finished,
}

#[derive(Debug)]
pub(crate) struct State {
    /// Captured at `0x3ECEA`, before room entry and both loading fades.
    pub(crate) channel_ticks: u32,
    pub(crate) phase: i32,
    /// ESI: 99 is a deadline/voice wait; 74 is the post-voice tail.
    pub(crate) wait_kind: i32,
    pub(crate) deadline: u32,
    pub(crate) active: bool,
    dispatch_pending: bool,
}

impl State {
    pub(crate) fn new(first_case: i32, ticks: u32) -> Self {
        Self {
            channel_ticks: ticks,
            phase: first_case,
            wait_kind: 0,
            deadline: ticks,
            active: true,
            dispatch_pending: true,
        }
    }

    /// `0x3ED1B..0x3EDAD`, after room 48 entry and the LOC04.PAL fade. The
    /// first composition precedes case dispatch and belongs to the game loop.
    pub(crate) fn start(&self, game: &mut Game) -> Result<()> {
        // The first-inventory-item gate is 10; cursor 84 passes it.
        if game.items.cursors[items::SEQUENCE_CURSOR] == 0 {
            game.items.cursors[items::SEQUENCE_CURSOR] = 1;
        }
        game.input.cursor = 0x54;
        game.play_xmi_named(&original_string(game, 0x53604)?);
        flags::set_dword(&mut game.flags, flags::SPEECH_MODE, 1_u32);
        for object in 0..=94 {
            game.scene.hide_object(object);
        }
        for object in [95, 96] {
            game.scene.show_object(object);
            game.scene.hide_object(object);
        }
        game.scene.show_object(97);
        game.scene.show_object(96);
        Ok(())
    }

    pub(crate) fn advance(&mut self, game: &mut Game) -> Result<Action> {
        if !self.active {
            return Ok(Action::Finished);
        }
        loop {
            if self.dispatch_pending {
                if self.phase >= 42 {
                    self.finish(game);
                    return Ok(Action::Finished);
                }
                self.dispatch(game)?;
                self.dispatch_pending = false;
            }
            let advance = match self.wait_kind {
                74 => {
                    if signed_tick_before(self.deadline, game.clock.ticks) {
                        self.wait_kind = 99;
                        true
                    } else {
                        false
                    }
                }
                99 if (14..40).contains(&self.phase) => {
                    if !game.mixer.lock().map(|m| m.voc_playing()).unwrap_or(false) {
                        self.deadline = game.clock.ticks.wrapping_add(20);
                        self.wait_kind = 74;
                    }
                    false
                }
                99 => signed_tick_before(self.deadline, game.clock.ticks),
                threshold => {
                    i32::from(crate::num::signed_word(
                        game.scene.frame[CREDITS_ANIMATION_OBJECT],
                    )) >= threshold
                }
            };
            if !advance {
                return Ok(Action::Frame);
            }
            self.phase = self.phase.wrapping_add(1);
            self.dispatch_pending = true;
        }
    }

    /// `0x3F664..0x3F6B0`: ignore other keys, including negative DOS scans.
    /// Escape cleans up before global frame work or publication.
    pub(crate) fn key(&mut self, game: &mut Game, key: i32) -> bool {
        if self.active && key == 27 {
            self.finish(game);
            true
        } else {
            false
        }
    }

    fn dispatch(&mut self, game: &mut Game) -> Result<()> {
        match self.phase {
            1 => self.arm(game, 10),
            2..=12 => {
                let (color, text, voice, hold, seed) = match self.phase {
                    2 => (0xD7, 0x53608, 0x53638, 100, 100),
                    3 => (0xA7, 0x53644, 0x5367C, 100, 100),
                    4 => (0xD7, 0x53688, 0x536B0, 100, 100),
                    5 => (0xA7, 0x536BC, 0x536E8, 100, 100),
                    6 => (0xD7, 0x536F4, 0x53728, 100, 100),
                    7 => (0xA7, 0x53734, 0x5376C, 100, 100),
                    8 => (0xD7, 0x53778, 0x53780, 40, 40),
                    9 => (0xA7, 0x5378C, 0x537A8, 70, 70),
                    10 => (0xD7, 0x537B4, 0x537D0, 70, 70),
                    11 => (0xA7, 0x537DC, 0x537EC, 50, 50),
                    // The deadline and channel seed deliberately differ.
                    12 => (0xD7, 0x537F8, 0x53808, 30, 70),
                    _ => unreachable!(),
                };
                self.arm(game, hold);
                game.subtitles
                    .intro_subtitle(&original_string(game, text)?, color, seed);
                game.play_dialogue_sample(&original_string(game, voice)?);
            }
            13 => {
                game.play_xmi_named(&original_string(game, 0x4DF30)?);
                self.arm(game, 30);
            }
            14 => {
                let title = original_string(game, 0x53814)?;
                let channel = &mut game.subtitles.channels[subtitles::NARRATION];
                channel.color = 0xE0;
                channel.cardinal_outline = 0x99;
                channel.diagonal_outline = 0x80;
                channel.seed = 0x8235;
                channel.x = 160;
                channel.y = 100;
                channel.wrap = 299;
                channel.centered = 1;
                channel.set_text(&title);
                self.credit(game, 0xEF, 0x53820, 0x53838)?;
                self.wait_kind = 99;
            }
            15..=39 => {
                let (color, text, voice) = match self.phase {
                    15 => (0xD7, 0x53844, 0x5385C),
                    16 => (0xEF, 0x5386C, 0x53884),
                    17 => (0xD7, 0x53890, 0x538A8),
                    18 => (0xD2, 0x538B4, 0x538D0),
                    19 => (0xD0, 0x538DC, 0x538F4),
                    20 => (0xEF, 0x53900, 0x53918),
                    21 => (0xC2, 0x53924, 0x5393C),
                    22 => (0xAC, 0x53948, 0x53960),
                    23 => (0xEF, 0x5396C, 0x53988),
                    24 => (0xD7, 0x53994, 0x539AC),
                    25 => (0xD0, 0x539B8, 0x539D4),
                    26 => (0xD2, 0x539E0, 0x539F8),
                    27 => (0xD7, 0x53A04, 0x53A20),
                    28 => (0xD0, 0x53A2C, 0x53A4C),
                    29 => (0xEF, 0x53A5C, 0x53A78),
                    30 => (0xC2, 0x53A84, 0x53AA4),
                    31 => (0xAC, 0x53AB0, 0x53ACC),
                    32 => (0xEF, 0x53AD8, 0x53AF4),
                    33 => (0xD7, 0x53B00, 0x53B24),
                    34 => (0xD0, 0x53B30, 0x53B4C),
                    35 => (0xEF, 0x53B58, 0x53B7C),
                    36 => (0xC2, 0x53B88, 0x53BA4),
                    37 => (0xAC, 0x53BB0, 0x53BC8),
                    38 => (0xE0, 0x53BD4, 0x53BF8),
                    39 => (0xE0, 0x53C08, 0x53C34),
                    _ => unreachable!(),
                };
                // No ESI write: direct entry here retains the prior wait kind.
                self.credit(game, color, text, voice)?;
            }
            40 => {
                let empty = original_string(game, 0x4995C)?;
                game.play_line(&empty, &empty);
                game.play_xmi_named(&original_string(game, 0x52498)?);
                game.subtitles.intro_status_line(
                    &original_string(game, 0x53C40)?,
                    0xA7,
                    160,
                    120,
                    200,
                );
                game.play_sample(&original_string(game, 0x53574)?);
                self.arm(game, 150);
            }
            41 => {
                game.subtitles.intro_status_line(
                    &original_string(game, 0x53C68)?,
                    0xA7,
                    160,
                    120,
                    5000,
                );
                game.play_sample(&original_string(game, 0x53574)?);
                self.arm(game, 5000);
            }
            _ => {} // Unsigned jump-table bounds reject zero and negatives.
        }
        Ok(())
    }

    fn arm(&mut self, game: &Game, ticks: u32) {
        self.deadline = game.clock.ticks.wrapping_add(ticks);
        self.wait_kind = 99;
    }

    fn credit(&self, game: &mut Game, color: u8, text: u32, voice: u32) -> Result<()> {
        game.subtitles
            .intro_status_line(&original_string(game, text)?, color, 160, 130, 250);
        let voice = original_string(game, voice)?;
        if self.phase == 39 {
            game.play_narration_sample(&voice); // `0x3F4E4`: no shared voice-state writes.
        } else {
            game.play_dialogue_sample(&voice);
        }
        Ok(())
    }

    fn finish(&mut self, game: &mut Game) {
        for object in [95, 96] {
            game.scene.hide_object(object);
        }
        for channel in 0..3 {
            game.subtitles.channel_clear(channel);
        }
        self.active = false;
    }
}

fn original_string(game: &Game, displacement: u32) -> Result<String> {
    Ok(motionvm_adgames_formats::executable::quit::read_string(
        &game.data.exe,
        displacement,
    )?)
}

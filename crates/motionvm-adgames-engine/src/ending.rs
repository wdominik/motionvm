//! The blocking animation loops at `0x233E4`, `0x3F770`, and `0x39998`.
//!
//! The game loop owns room entry, fades, frame/channel service, publication,
//! and caller returns; this module is each loop's own control flow.

use crate::Game;
use crate::Result;
use crate::flags;
use crate::items;
use crate::timing::signed_tick_before;

/// `0x233E4`: board success object slot `0x1`.
const BOARD_SUCCESS_OBJECT: usize = 0x1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    Room44,
    Finale,
    BoardSuccess,
}

/// The next blocking boundary; no animation is simulated synchronously.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    /// Run global frame service, signed local channel catch-up, compose, publish.
    Frame,
    /// Compose without publishing, then block in fade-in and resume at advance.
    FadeIn,
    /// Local teardown is complete. Resume the specific caller.
    Finished,
}

#[derive(Debug)]
pub(crate) struct State {
    pub(crate) kind: Kind,
    /// Original local channel catch-up clock, captured before any room entry.
    #[cfg(test)]
    pub(crate) channel_ticks: u32,
    pub(crate) phase: u32,
    pub(crate) object: i32,
    pub(crate) threshold: i32,
    pub(crate) deadline: u32,
    pub(crate) active: bool,
    room44_thresholds: [i32; 3],
}

impl State {
    pub(crate) fn new(kind: Kind, game: &Game) -> Result<Self> {
        let mut thresholds = [0; 3];
        if kind == Kind::Room44 {
            for (value, raw) in thresholds
                .iter_mut()
                .zip(game.data.exe.va_slice(0x114B8, 12)?.as_chunks::<4>().0)
            {
                *value = i32::from_le_bytes(*raw);
            }
        }
        Ok(Self {
            kind,
            #[cfg(test)]
            channel_ticks: game.clock.ticks,
            phase: 0,
            object: 0,
            threshold: 0,
            deadline: game.clock.ticks,
            active: true,
            room44_thresholds: thresholds,
        })
    }

    /// Room44: after entering room 44. Finale: after entering room 48 and the
    /// first LOC04.PAL fade. `BoardSuccess`: the caller already entered room 46.
    pub(crate) fn start(&mut self, game: &mut Game) -> Action {
        match self.kind {
            Kind::Room44 => {
                game.scene.show_object(0);
                self.threshold = self.room44_thresholds[0];
                Action::Frame
            }
            Kind::Finale => {
                game.items.cursors[items::SEQUENCE_CURSOR] = 1;
                game.input.cursor = 0x54;
                game.play_xmi_named("ZOFF30.XMI");
                self.finale_phase(game)
            }
            Kind::BoardSuccess => {
                game.items.cursors[items::SEQUENCE_CURSOR] = 1;
                game.input.cursor = 0x54;
                self.board_phase(game);
                Action::Frame
            }
        }
    }

    /// Called before keyboard/frame work, including immediately after start.
    /// A threshold may advance several branches before the next wait.
    pub(crate) fn advance(&mut self, game: &mut Game) -> Action {
        if !self.active {
            return Action::Finished;
        }
        loop {
            let expired = if self.threshold == 0x63 {
                signed_tick_before(self.deadline, game.clock.ticks)
            } else {
                i32::from(crate::num::signed_word(
                    game.scene.frame[crate::num::index(self.object)],
                )) >= self.threshold
            };
            if !expired {
                if self.kind == Kind::BoardSuccess
                    && self.object == 1
                    && game.scene.frame[BOARD_SUCCESS_OBJECT] == 0x12
                {
                    // Repeated for every polling pass at frame 18, before keys.
                    game.scene.hide_object(0x0F);
                    game.scene.show_object(0x10);
                }
                return Action::Frame;
            }
            self.phase += 1;
            match self.kind {
                Kind::Room44 => {
                    game.scene.hide_object(self.object);
                    game.scene.show_object(self.object + 1);
                    self.object += 1;
                    if self.phase == 3 {
                        game.flags[flags::FOURTH_SHOW_STAGE] = 3;
                        game.scene.hide_object(2);
                        self.active = false;
                        return Action::Finished;
                    }
                    self.threshold = self.room44_thresholds[crate::num::wide(self.phase)];
                }
                Kind::Finale => {
                    if self.phase == 3 {
                        for object in [0x5F, 0x5C, 0x5E, 0x5D] {
                            game.scene.hide_object(object);
                        }
                        self.active = false;
                        return Action::Finished;
                    }
                    let action = self.finale_phase(game);
                    if action == Action::FadeIn {
                        return action;
                    }
                }
                Kind::BoardSuccess => {
                    if self.phase == 22 {
                        self.finish_board(game);
                        return Action::Finished;
                    }
                    self.board_phase(game);
                }
            }
        }
    }

    /// The board helper alone drains keys; Escape returns before frame work.
    /// Room44 and Finale do not call this from their loops or consume keys.
    pub(crate) fn key(&mut self, game: &mut Game, key: char) -> bool {
        if self.active && self.kind == Kind::BoardSuccess && key == '\u{1B}' {
            self.finish_board(game);
            true
        } else {
            false
        }
    }

    fn finale_phase(&mut self, game: &mut Game) -> Action {
        self.threshold = 0x63;
        match self.phase {
            0 => {
                game.scene.show_object(0x5B);
                self.deadline = game.clock.ticks.wrapping_add(60);
                return Action::FadeIn;
            }
            1 => self.deadline = game.clock.ticks.wrapping_add(1),
            2 => {
                self.deadline = game.clock.ticks.wrapping_add(60);
                game.scene.hide_object(0x5B);
                game.scene.show_object(0x5F);
                match game.flags[flags::HELPER_VARIANT] {
                    0 => game.scene.show_object(0x5C),
                    1 => game.scene.show_object(0x5E),
                    2 => game.scene.show_object(0x5D),
                    _ => {}
                }
            }
            _ => unreachable!(),
        }
        Action::Frame
    }

    fn board_phase(&mut self, game: &mut Game) {
        match self.phase {
            0 => {
                // `0x39A09`: show then hide each object, preserving frame reset
                // and resource-load behavior; the loop covers objects 0..=30.
                for object in 0..31 {
                    game.scene.show_object(object);
                    game.scene.hide_object(object);
                }
            }
            1 => {
                self.object = 0;
                for object in [0, 5, 6, 7, 8, 9, 10, 11, 12, 27] {
                    game.scene.show_object(object);
                }
                self.threshold = 19;
            }
            2 => {
                game.scene.show_object(13);
                game.scene.hide_object(11);
                game.scene.show_object(15);
                self.threshold = 21;
            }
            3 => {
                game.scene.hide_object(13);
                game.scene.hide_object(5);
                game.scene.show_object(14);
                self.threshold = 29;
            }
            4 => self.replace(game, 1, 29),
            5 => self.replace(game, 2, 2),
            6 => {
                game.scene.show_object(17);
                self.threshold = 5;
            }
            7 => {
                game.scene.hide_object(9);
                game.scene.show_object(18);
                self.threshold = 8;
            }
            8 => {
                game.scene.hide_object(6);
                game.scene.hide_object(27);
                game.scene.show_object(19);
                game.scene.show_object(20);
                self.threshold = 18;
            }
            9 => self.threshold = 23,
            10 => {
                self.threshold = 25;
                game.scene.hide_object(7);
            }
            11 => {
                game.scene.show_object(21);
                self.threshold = 29;
            }
            12 => self.replace(game, 3, 1),
            13 => {
                game.scene.hide_object(8);
                game.scene.hide_object(12);
                game.scene.show_object(22);
                self.threshold = 2;
            }
            14 => {
                game.scene.hide_object(10);
                game.scene.show_object(23);
                game.scene.show_object(24);
                self.threshold = 5;
            }
            15 => {
                game.scene.hide_object(22);
                self.threshold = 7;
                game.scene.hide_object(24);
            }
            16 => {
                game.scene.show_object(26);
                self.threshold = 8;
            }
            17 => {
                self.threshold = 16;
                game.scene.hide_object(26);
            }
            18 => {
                game.scene.show_object(25);
                self.threshold = 20;
            }
            19 => {
                self.threshold = 29;
                game.scene.hide_object(25);
            }
            20 => {
                game.scene.hide_object(18);
                self.replace(game, 4, 4);
                game.scene.show_object(9);
            }
            21 => {
                self.deadline = game.clock.ticks.wrapping_add(50);
                self.threshold = 0x63;
            }
            _ => unreachable!(),
        }
    }

    fn replace(&mut self, game: &mut Game, object: i32, threshold: i32) {
        game.scene.hide_object(self.object);
        self.object = object;
        self.threshold = threshold;
        game.scene.show_object(object);
    }

    fn finish_board(&mut self, game: &mut Game) {
        for object in 0..33 {
            game.scene.hide_object(object);
        }
        for channel in &mut game.subtitles.channels[..3] {
            channel.set_text("");
        }
        self.active = false;
    }
}

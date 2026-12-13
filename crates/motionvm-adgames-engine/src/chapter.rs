//! Moving-circus interlude, `0x3E2C0..0x3EC2A`.
//! The game loop retains its caller and owns blocking room/fade/card returns.

use crate::game::Game;
use crate::timing::signed_tick_before;

/// `0x3E2C0`: mid sequence object slot `0xC`.
const MID_SEQUENCE_OBJECT: usize = 0xC;

/// `0x3E2C0`: late sequence object slot `0x1A`.
const LATE_SEQUENCE_OBJECT: usize = 0x1A;

/// Locals retained across VGA waits in the 35-case routine.
#[derive(Debug, Default)]
pub(crate) struct State {
    pub(crate) chapter: u32,
    pub(crate) case: u32,
    pub(crate) object: i32,
    pub(crate) threshold: i32,
    pub(crate) deadline: u32,
}

impl State {
    pub(crate) fn new(chapter: u32, ticks: u32) -> Self {
        Self {
            chapter,
            deadline: ticks,
            ..Self::default()
        }
    }

    /// `0x3E341..0x3E3AA`, after the extra palette fade returns.
    pub(crate) fn start(&mut self, game: &mut Game) {
        for object in 0..0x1C {
            game.scene.hide_object(object);
        }
        game.scene.show_object(0x1C);
        game.play_sample("BREAKS2.VOC");
        self.run_case(game);
    }

    /// `0x3E3EB`: expiration and side samples precede keyboard/frame work.
    /// True means case 34 reached the blocking chapter-card call.
    pub(crate) fn advance(&mut self, game: &mut Game) -> bool {
        loop {
            let expired = if self.threshold == 0x63 {
                signed_tick_before(self.deadline, game.clock.ticks)
            } else {
                let object = crate::num::index(self.object);
                if self.case == 21 && game.scene.frame[object] == 7 {
                    // Repeated on every polling pass while this WORD is 7.
                    game.play_sample("CRASH4.VOC");
                }
                if self.case == 29 && game.scene.frame[LATE_SEQUENCE_OBJECT] == 3 {
                    game.play_sample("ABSTURZ.VOC");
                }
                i32::from(crate::num::signed_word(game.scene.frame[object])) >= self.threshold
            };
            if !expired {
                return false;
            }
            self.case += 1;
            if self.run_case(game) {
                return true;
            }
        }
    }

    fn replace_object(&mut self, game: &mut Game, object: i32, threshold: i32) {
        game.scene.hide_object(self.object);
        self.object = object;
        self.threshold = threshold;
        game.scene.show_object(object);
    }

    fn show_until(&mut self, game: &mut Game, object: i32, threshold: i32) {
        game.scene.show_object(object);
        self.threshold = threshold;
    }

    fn hide_until(&mut self, game: &mut Game, object: i32, threshold: i32) {
        game.scene.hide_object(object);
        self.threshold = threshold;
    }

    /// Each case follows the program's instructions.
    fn run_case(&mut self, game: &mut Game) -> bool {
        match self.case {
            0 => {
                self.object = 4;
                self.show_until(game, 4, 13);
            }
            1 => self.show_until(game, 5, 14),
            2 => self.hide_until(game, 5, 25),
            3 => self.show_until(game, 6, 26),
            4 => self.hide_until(game, 6, 29),
            5 => self.replace_object(game, 7, 1),
            6 => self.show_until(game, 8, 2),
            7 => self.hide_until(game, 8, 8),
            8 => {
                self.show_until(game, 9, 16);
                game.play_sample("BREAKS2.VOC");
            }
            9 => self.hide_until(game, 9, 27),
            10 => self.show_until(game, 10, 28),
            11 => self.show_until(game, 11, 29),
            12 => {
                game.scene.hide_object(10);
                game.scene.hide_object(11);
                self.replace_object(game, 12, 4);
                game.play_sample("BREAKS2.VOC");
            }
            13 => self.show_until(game, 13, 11),
            14 => self.hide_until(game, 13, 14),
            15 => {
                self.replace_object(game, 14, 0x63);
                self.deadline = game.clock.ticks.wrapping_add(5);
            }
            16 => {
                self.replace_object(game, 12, 17);
                game.scene.frame[MID_SEQUENCE_OBJECT] = 15; // `0x3E6AC`, after show/reset.
            }
            17 => self.show_until(game, 15, 19),
            18 => self.hide_until(game, 15, 24),
            19 => self.replace_object(game, 16, 28),
            20 => {
                self.replace_object(game, 17, 1);
                game.scene.show_object(18);
            }
            21 => self.hide_until(game, 18, 29),
            22 => {
                self.replace_object(game, 19, 12);
                game.play_sample("BREAKS2.VOC");
            }
            23 => {
                // `0x3E7E8` does not hide the preceding tracked object19.
                self.object = 20;
                self.show_until(game, 20, 3);
            }
            24 => self.show_until(game, 21, 4),
            25 => self.hide_until(game, 21, 17),
            26 => self.hide_until(game, 19, 22),
            27 => {
                self.replace_object(game, 22, 1);
                game.scene.show_object(23);
            }
            28 => self.hide_until(game, 23, 28),
            29 => self.show_until(game, 26, 29),
            30 => {
                game.scene.show_object(25);
                self.replace_object(game, 24, 18);
            }
            31 => self.hide_until(game, 25, 23),
            32 => {
                game.scene.hide_object(26);
                game.scene.show_object(27);
                game.play_sample("BOIN17A.VOC");
                let object = match self.chapter {
                    2 => Some(1),
                    3 => Some(3),
                    4 => Some(0),
                    5 => Some(2),
                    _ => None,
                };
                if let Some(object) = object {
                    game.scene.show_object(object);
                }
                self.threshold = 27;
            }
            33 => {
                self.replace_object(game, 27, 0x63);
                self.deadline = game.clock.ticks.wrapping_add(30);
            }
            34 => {
                game.scene.hide_object(self.object);
                for object in [1, 0, 3, 2, 28] {
                    game.scene.hide_object(object);
                }
                return true;
            }
            _ => unreachable!("case 34 returns before the counter can advance"),
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Mixer;
    use crate::data::GameData;
    use std::sync::{Arc, Mutex};

    fn fixture() -> Option<Game> {
        let root = motionvm_adgames_testutil::game_data()?;
        let data = GameData::load(&root).expect("original game files");
        let mut game = Game::new(data, Arc::new(Mutex::new(Mixer::new(22_050))), 48, true).unwrap();
        game.scene.location = 48;
        game.flags[2..6].fill(0);
        Some(game)
    }

    #[test]
    fn original_jump_tables_and_resource_names_bound_the_cases() {
        let Some(game) = fixture() else { return };
        let targets: Vec<_> = game
            .data
            .exe
            .va_slice(0x3E224, 35 * 4)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b) + 0x10000)
            .collect();
        assert_eq!(
            targets,
            [
                0x3E3DA, 0x3E408, 0x3E419, 0x3E439, 0x3E44A, 0x3E46A, 0x3E494, 0x3E4A8, 0x3E4C8,
                0x3E527, 0x3E54A, 0x3E55E, 0x3E572, 0x3E619, 0x3E62D, 0x3E650, 0x3E687, 0x3E6BB,
                0x3E6CF, 0x3E6F2, 0x3E71C, 0x3E750, 0x3E773, 0x3E7E8, 0x3E7FE, 0x3E812, 0x3E828,
                0x3E83E, 0x3E867, 0x3E87D, 0x3E891, 0x3E8C5, 0x3E8DB, 0x3E96D, 0x3E997
            ]
        );
        assert_eq!(game.data.exe.va_slice(0x3EC2A, 1).unwrap(), &[0xC3]);
        for (displacement, name) in [
            (0x535EC, "ZOFF11.XMI"),
            (0x535F8, "umzug.pal"),
            (0x52DC0, "BREAKS2.VOC"),
            (0x53574, "BOIN17A.VOC"),
            (0x4FE7C, "CRASH4.VOC"),
            (0x4B324, "ABSTURZ.VOC"),
        ] {
            assert_eq!(game.data.exe.data_disp_string(displacement).unwrap(), name);
            assert!(!game.data.files_bytes(name).unwrap().is_empty());
        }
    }

    #[test]
    fn frame_waits_are_signed_and_tick_waits_are_strict_even_when_wrapping() {
        let Some(mut game) = fixture() else { return };
        let mut state = State::new(2, 100);
        state.start(&mut game);
        game.scene.frame[4] = 0x8000;
        assert!(!state.advance(&mut game));
        assert_eq!(state.case, 0);
        game.scene.frame[4] = 13;
        assert!(!state.advance(&mut game));
        assert_eq!((state.case, state.threshold), (1, 14));
        state.case = 15;
        state.run_case(&mut game);
        game.clock.ticks = state.deadline;
        assert!(!state.advance(&mut game));
        assert_eq!(state.case, 15);
        game.clock.ticks += 1;
        assert!(!state.advance(&mut game));
        assert_eq!(
            (state.case, state.object, game.scene.frame[12]),
            (16, 12, 15)
        );
        state.case = 15;
        state.threshold = 0x63;
        state.deadline = 0x7FFF_FFFF;
        game.clock.ticks = 0x8000_0000;
        assert!(!state.advance(&mut game));
        assert_eq!(state.case, 15);
    }

    #[test]
    fn later_cases_retain_distinct_tracked_objects_and_already_visible_frames() {
        let Some(mut game) = fixture() else { return };
        let mut state = State::new(2, 100);
        state.object = 19;
        game.scene.show_object(19);
        state.case = 23;
        state.run_case(&mut game);
        assert_eq!(state.object, 20);
        assert!(game.scene.object_drawn(19));
        for (chapter, object) in [(2, 1), (3, 3), (4, 0), (5, 2)] {
            state.chapter = chapter;
            state.object = 24;
            state.case = 32;
            state.run_case(&mut game);
            assert_eq!(state.object, 24, "case32 waits on24, not27");
            assert!(game.scene.object_drawn(object));
        }
        game.scene.frame[27] = 9;
        state.case = 33;
        state.run_case(&mut game);
        assert_eq!((state.object, game.scene.frame[27]), (27, 9));
        state.case = 34;
        assert!(state.run_case(&mut game));
        for object in [0, 1, 2, 3, 27, 28] {
            assert!(!game.scene.object_drawn(object));
        }
    }
}

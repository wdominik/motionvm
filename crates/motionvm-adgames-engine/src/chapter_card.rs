//! Chapter cards, `0x3BC0C..0x3C1C9`.
//!
//! The game loop owns composition, publication, the blocking fade, and global
//! frame service. These are the original's phase branches, not a script format.

use crate::Game;
use crate::Result;
use crate::flags;
use crate::timing::signed_tick_before;

/// Stack locals and registers preserved across the original blocking loop.
#[derive(Debug, Clone, Copy)]
pub(crate) struct State {
    /// Original byte `[ebp-4]`.
    pub(crate) phase: u8,
    /// Original ESI; zero disables the strict signed deadline.
    pub(crate) deadline: u32,
    /// Original DWORD `[ebp-8]`, independent of the enclosing loop's clock.
    pub(crate) channel_ticks: u32,
    /// Original EDI loop flag.
    pub(crate) active: bool,
}

impl State {
    /// `0x3BC17..0x3BC44`, before the first composition and publication.
    pub(crate) fn begin(game: &mut Game) -> Self {
        let state = Self {
            phase: 0,
            deadline: game.clock.ticks,
            channel_ticks: game.clock.ticks,
            active: true,
        };
        // The preincremented index uses displacement 0x2D29A, four bytes
        // before the drawn-word base. The actual objects are 0 through 99.
        for id in 0..100 {
            game.scene.hide_object(id);
        }
        state
    }

    /// `0x3BC9E..0x3BCE1`, after loading LOC17.PAL and returning from fade-in.
    pub(crate) fn after_fade(game: &mut Game) -> Result<()> {
        let text = game.data.exe.data_disp_string(0x52BBC)?;
        game.subtitles.intro_status_line(&text, 0xE0, 0, 0xB4, 0x64);
        if let Some(object) = match game.flags[flags::CHAPTER] {
            2 => Some(0x46),
            3 => Some(0x4B),
            4 => Some(0x51),
            5 => Some(0x5A),
            _ => None,
        } {
            game.scene.show_object(object);
        }
        Ok(())
    }

    /// One phase dispatch after `0x18590` and local `0x41070` catch-up.
    /// The caller must compose and publish even when this clears `active`.
    pub(crate) fn step(&mut self, game: &mut Game) {
        let chapter = game.flags[flags::CHAPTER];
        if !self.active
            || !(2..=5).contains(&chapter)
            || self.deadline == 0
            || !signed_tick_before(self.deadline, game.clock.ticks)
        {
            return;
        }
        self.deadline = 0;
        match chapter {
            2 => self.chapter_two(game),
            3 => self.chapter_three(game),
            4 => self.chapter_four(game),
            5 => self.chapter_five(game),
            _ => unreachable!(),
        }
    }

    /// `0x3C17E..0x3C1C9`, after publishing the terminal phase.
    /// No channel clear, fade-out, or additional publication occurs here.
    pub(crate) fn finish(game: &mut Game) {
        for id in [0x46, 0x4B, 0x51, 0x5A] {
            game.scene.hide_object(id);
        }
    }

    fn advance(&mut self, ticks: u32, interval: u32) {
        self.phase = self.phase.wrapping_add(1);
        self.deadline = ticks.wrapping_add(interval);
    }

    /// `0x3BD22..0x3BE2D`; table at code analysis VA `0x3BBC4`.
    fn chapter_two(&mut self, game: &mut Game) {
        match self.phase {
            0 => {
                game.scene.show_object(0x41);
                game.scene.show_object(0x45);
            }
            1 => {
                game.scene.hide_object(0x41);
                game.scene.show_object(0x42);
            }
            2 => {
                game.scene.hide_object(0x42);
                game.scene.show_object(0x43);
            }
            3 => {
                game.scene.hide_object(0x43);
                self.advance(game.clock.ticks, 1);
                return;
            }
            4 => game.scene.show_object(0x44),
            5 => {
                game.scene.hide_object(0x44);
                game.scene.hide_object(0x45);
                self.active = false;
                return;
            }
            _ => return,
        }
        self.advance(game.clock.ticks, 30);
    }

    /// `0x3BE32..0x3BECE`; three direct phase branches.
    fn chapter_three(&mut self, game: &mut Game) {
        match self.phase {
            0 => game.scene.show_object(0x47),
            1 => {
                game.scene.hide_object(0x47);
                game.scene.show_object(0x49);
            }
            2 => {
                game.scene.hide_object(0x49);
                self.active = false;
                return;
            }
            _ => return,
        }
        self.advance(game.clock.ticks, 30);
    }

    /// `0x3BED3..0x3BFCE`; table at code analysis VA `0x3BBDC`.
    fn chapter_four(&mut self, game: &mut Game) {
        match self.phase {
            0 => {
                game.scene.show_object(0x4D);
                game.scene.show_object(0x50);
            }
            1 => game.scene.show_object(0x4C),
            2 => {
                game.scene.hide_object(0x4C);
                game.scene.hide_object(0x4D);
            }
            3 => game.scene.show_object(0x4E),
            4 => {
                game.scene.hide_object(0x4E);
                game.scene.hide_object(0x50);
                game.scene.show_object(0x4F);
            }
            5 => {
                // This table entry targets 0x3C134 directly. Object 0x4F
                // survives both this step and the title-only final cleanup.
                self.active = false;
                return;
            }
            _ => return,
        }
        self.advance(game.clock.ticks, 30);
    }

    /// `0x3BFD3..0x3C12F`; table at code analysis VA `0x3BBF4`.
    fn chapter_five(&mut self, game: &mut Game) {
        let female = game.actors.player_object_base != 0; // DWORD D[69102], not a byte.
        match self.phase {
            0 => {
                game.scene.show_object(0x59);
                game.scene.show_object(if female { 0x55 } else { 0x52 });
            }
            1 => {
                game.scene.hide_object(0x52);
                game.scene.hide_object(0x55);
                game.scene.show_object(if female { 0x56 } else { 0x53 });
            }
            2 => {
                game.scene.hide_object(0x53);
                game.scene.hide_object(0x56);
                game.scene.show_object(if female { 0x57 } else { 0x54 });
            }
            3 => {
                game.scene.hide_object(0x54);
                game.scene.hide_object(0x57);
            }
            4 => game.scene.show_object(0x58),
            5 => {
                game.scene.hide_object(0x58);
                game.scene.hide_object(0x59);
                self.active = false;
                return;
            }
            _ => return,
        }
        self.advance(game.clock.ticks, 30);
    }
}

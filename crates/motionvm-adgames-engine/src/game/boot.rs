//! Boot, opening form, PIN, intro entry, and manual check.

use super::{CallerStage, Continuation, Game, Phase};
use crate::error::Result;
use crate::flags;
use crate::items;
use crate::subtitles;

/// The intro's first song, which the prologue starts at `0x1273C`
/// (`eax = 0x484B4`).
const INTRO_FIRST_XMI: &str = "zoff02.xmi";

/// Startup callers: intro `0x3C528`, manual check `0x1A118`, and account
/// opening `0x1A6E8`. Phase and return values encode the program's control flow;
/// they are not additional saved globals.
pub(crate) struct BootState {
    pub(crate) phase: Phase,
    /// `[0x3295C]` (`WAHNSINN`) bypasses the manual check, not the intro.
    pub(crate) skip_manual_check: bool,
    /// After cursor-select. Original `0x1A118` uses 0. `--start-location` may override.
    pub(crate) after_select: u32,
    /// `0x3C528` locals.
    pub(crate) intro: crate::intro::IntroState,
    /// `0x1A118` roll: prompt row 0..7 and page number 0..11.
    pub(crate) select_prompt: usize,
    pub(crate) select_number: u32,
    /// Opening scene `0x1A6E8` (boot, after the manual check): 0 = inactive,
    /// 1 = item 0 (account opening) running, 2 = name entry + character
    /// choice, 3 = item 1 (card handover) running, 4 = memorize the PIN.
    pub(crate) opening: u8,
    pub(super) manual_result: Option<bool>,
    pub(super) opening_exit: bool,
}

impl BootState {
    pub(super) fn new(after_select: u32, skip_intro: bool) -> Self {
        Self {
            phase: if skip_intro {
                Phase::CursorSelect
            } else {
                Phase::Intro
            },
            skip_manual_check: false,
            after_select,
            intro: Default::default(),
            select_prompt: 0,
            select_number: 0,
            opening: 0,
            manual_result: None,
            opening_exit: false,
        }
    }
}

impl Game {
    /// Start the boot flow using the configured clocks, options, and storage.
    pub fn boot(&mut self) -> Result<()> {
        match self.boot.phase {
            Phase::Intro => self.enter_intro()?,
            Phase::CursorSelect => self.enter_select()?,
            Phase::Play => {
                // The `WAHNSINN` path still runs the post-check boot code,
                // including the opening scene (`0x1A6E8`).
                self.enter_location_then(self.boot.after_select, Continuation::Boot)?;
            }
        }
        Ok(())
    }

    /// Boot `0x188CF..0x189FF`: game-state init after a passed check.
    pub(crate) fn boot_state_pre(&mut self) {
        // 0x188CF clears the intro item; 0x188E0..0x18902 grants the
        // instant camera (cursor 0x35, enabled byte [0x69821]).
        self.items.cursors[items::SEQUENCE_CURSOR] = 0;
        self.items.cursors[items::CAMERA] = 1;
        self.input.cursor = 0x35; // 0x18981; the opening then selects cursor 2.
        self.flags[flags::TEXT_SPEED] = 3; // `0x189D6`
        self.flags[flags::CHAPTER] = 1; // `0x189DD` chapter 1
        self.account.money = 0x3E8; // `0x1896D`
        self.account.money_pending = 0;
        self.account.pin = [0; 4]; // `0x1894A` zeroes [0x6910A..E]
        self.account.name.clear(); // `0x1892F` zeroes [0x690B2]
        self.set_scheduled_scene(0); // `0x18DDE`, the same raw flags DWORD.
        flags::set_dword(&mut self.flags, flags::FLAG_68F88, 0_u32); // 18DE8
        self.room.bank_scenery_step = 0; // 0x18EF3, [0x6976F]
        self.room.bank_scenery_deadline = 0; // 0x18FA1, [0x697B2]
        self.actors.companion_idle_deadline = 0; // 0x18FB5, [0x697BA]
    }

    /// Boot tail `0x191EE..0x19231`, after the opening scene ended.
    pub(crate) fn boot_state_post(&mut self) {
        // `0x19238`: every location's default walk actor becomes the
        // player's standing pose — obj_base+2 for selector 2, else +1.
        // (The on-disk table holds 0; this runtime fill is why the
        // protagonist is visible from game start.)
        for rec in self.actors.walk.iter_mut().take(0x31) {
            rec.actor = self.actors.player_object_base + if rec.selector == 2 { 2 } else { 1 };
        }
        // `0x191EE`: schedule the street scene (item 0xA1) — consumed by
        // the loc-1 enter path and shared helper.
        self.set_scheduled_scene(0xA1);
        flags::set_dword(&mut self.flags, flags::FLAG_68F88, 1_u32); // 191FB
        self.room.scheduled_scene_deadline = self.clock.ticks.wrapping_add(0x0A);
        self.input.cursor = 0;
    }

    /// `0x1A6E8` head: both twins at the counter, start the account
    /// opening (item 0). The original runs this as a modal loop between
    /// the two `0x11FA0(0)` entries; here it lives in the normal tick.
    pub(crate) fn start_opening(&mut self) {
        self.boot.opening = 1;
        self.input.opening_buttons = 0; // `0x1A70B`: local EDI, not [0x69730].
        self.boot.opening_exit = false;
        self.caller.stage = CallerStage::LoopHead;
        self.subtitles.channel_ticks = self.clock.ticks; // `0x1A705`: modal subtitle local.
        self.input.cursor = 2;
        self.scene.hide_object(0x52);
        self.scene.hide_object(0x50);
        self.scene.hide_object(0);
        self.scene.place_xy(0x26, 0x75, 0x37);
        self.scene.place_xy(0x09, 0x89, 0x4B);
        self.scene.place_xy(0x02, 0x89, 0x4B);
        self.scene.show_object(0x02);
        self.scene.show_object(0x26);
        if let Some(rec) = self.actors.walk.get_mut(0) {
            rec.cur_x = 0x89;
            rec.cur_y = 0x4B;
        }
        self.start_item(0);
        // `0x1A7A9..0x1A7CA`: discard already-buffered keys before the
        // first modal conversation iteration, after the scene setup.
        self.input.keyboard.clear();
    }

    /// Opening state transitions once the running item ended.
    pub(super) fn opening_advance(&mut self) {
        if self.flags[flags::DIALOGUE_ACTIVE] != 0 {
            return;
        }
        match self.boot.opening {
            1 => {
                // `0x1A903`: scenery back, name entry + choice hotspots.
                self.scene.hide_object(0);
                self.scene.hide_object(2);
                self.scene.hide_object(0x26);
                self.scene.show_object(0x52);
                self.scene.show_object(0x50);
                for s in 0..=3 {
                    self.scene.enable_slot(s);
                }
                let c = &mut self.subtitles.channels[subtitles::DIALOGUE];
                c.color = 0xE0;
                c.cardinal_outline = 0x99;
                c.diagonal_outline = 0x80;
                self.boot.opening = 2;
            }
            3 => {
                // `0x1AD2A`: card received — PIN slip + number appear.
                self.scene.hide_object(0);
                self.scene.hide_object(2);
                self.scene.hide_object(0x26);
                self.scene.enable_slot(9);
                self.scene.show_object(0x51);
                // 1AD88 skips the grant: cursor6 is below FIRST_ITEM10.
                self.input.cursor = 6;
                self.reveal_pin(); // `0x1A5A0`
                self.boot.opening = 4;
            }
            _ => {}
        }
    }

    /// Opening clicks (`0x122BC` → jump table `0x1A6C0`).
    pub(super) fn opening_click(&mut self) {
        let slot = self.hit_test();
        match (self.boot.opening, slot) {
            (2, 1) => {
                // Left twin: play as Jenny (`0x1AA0A`).
                self.scene.place_xy(0x50, 0x40, 0x73);
                self.actors.player_object_base = 0x24;
                self.actors.other_player_object_base = 0;
            }
            (2, 2) => {
                // Right twin: play as Frank (`0x1AA3E`).
                self.scene.place_xy(0x50, 0x82, 0x73);
                self.actors.player_object_base = 0;
                self.actors.other_player_object_base = 0x24;
            }
            (2, 3) => {
                // Cash: card handover, item 1 (`0x1AA72`).
                for id in 0x56..=0x5B {
                    self.scene.hide_object(id);
                }
                for s in 0..=3 {
                    self.scene.disable_slot(s);
                }
                self.scene.hide_object(0x52);
                self.scene.hide_object(0x50);
                self.subtitles.channels[subtitles::DIALOGUE].seed = 0x46;
                self.subtitles.channel_clear(subtitles::DIALOGUE);
                self.scene.place_xy(0x26, 0x75, 0x37);
                self.scene.place_xy(0x09, 0x89, 0x4B);
                self.scene.place_xy(0x02, 0x89, 0x4B);
                self.scene.show_object(0x02);
                self.scene.show_object(0x26);
                self.start_item(1);
                self.boot.opening = 3;
            }
            (4, 9) => {
                // `0x1A9F6`: set the local exit flag, then complete this
                // frame and its keyboard drain before `0x1A9A0` exits.
                self.boot.opening_exit = true;
            }
            _ => {}
        }
    }

    /// `0x1AE5B` and the boot tail, reached at the next form loop head.
    pub(super) fn finish_opening(&mut self) -> Result<()> {
        self.scene.disable_slot(9);
        for object in [0x51, 0x52, 0x50] {
            self.scene.hide_object(object);
        }
        for slot in 0..=3 {
            self.scene.disable_slot(slot);
        }
        let channel = &mut self.subtitles.channels[subtitles::DIALOGUE];
        channel.x = 0;
        channel.y = 0;
        channel.wrap = 0x13F;
        channel.seed = 0x48;
        self.subtitles.channel_clear(subtitles::DIALOGUE);
        self.play_line("", "");
        self.boot.opening = 0;
        self.boot.opening_exit = false;
        self.boot_state_post();
        self.enter_location_then(0, Continuation::WorldStart)
    }

    /// `0x1A410`: name entry during opening phase 2 — letters (folded to
    /// lower case), digits, umlauts, space; max 15 chars; backspace pops.
    /// Rendered left-aligned on channel 1 at (0x42, 0x46).
    pub(super) fn opening_name_key(&mut self, ch: char) {
        if ch == '\u{8}' {
            self.account.name.pop();
        } else {
            let ok = ch.is_ascii_alphanumeric()
                || ch == ' '
                || matches!(ch, 'ä' | 'ö' | 'ü' | 'Ä' | 'Ö' | 'Ü' | 'ß');
            if ok && self.account.name.chars().count() < 15 {
                self.account.name.extend(ch.to_lowercase());
            } else if !ok {
                return;
            }
        }
        let name = self.account.name.clone();
        let c = &mut self.subtitles.channels[subtitles::DIALOGUE];
        c.centered = 0;
        c.x = 0x42;
        c.y = 0x46;
        c.wrap = 0x13F;
        c.seed = 0x4650;
        self.subtitles.channel_text(subtitles::DIALOGUE, &name);
    }

    /// `0x1A5A0`: roll a 4-digit PIN into `[0x6910A..D]` and print it on
    /// channel 1 (x 0x46, y 0x67, wrap 0xA0, color 1, seed 0x4650 — it
    /// stays until the slip hotspot clears it).
    pub(crate) fn reveal_pin(&mut self) {
        // 0x46633 stores hour,minute,second,centisecond at offsets0..3.
        // 0x1A5CD reads offset2 of the first call; 0x1A5DB reads offset1
        // of a second call. This is not a centisecond-based random seed.
        let first = self.clock.dos_clock.read(self.clock.elapsed_units);
        let second = self.clock.dos_clock.read(self.clock.elapsed_units);
        self.account.pin = crate::dos_clock::account_pin(first, second);
        let txt = String::from_utf8_lossy(&self.account.pin).into_owned();
        // `0x1A5A0` sets flag/box/seed only (0x40FBC/0x40EF0/0x40F40) —
        // the color is inherited from the last dialogue speaker.
        let c = &mut self.subtitles.channels[subtitles::DIALOGUE];
        c.centered = 1;
        c.x = 0x46;
        c.y = 0x67;
        c.wrap = 0xA0;
        c.seed = 0x4650;
        self.subtitles.channel_text(subtitles::DIALOGUE, &txt);
    }

    /// Intro prologue `0x3C528`: `ZOFF02.XMI`, cursor `0x54`, `0x11FA0(0x30)`.
    fn enter_intro(&mut self) -> Result<()> {
        self.boot.phase = Phase::Intro;
        self.input.cursor = 0x54;
        self.boot.intro = Default::default();
        self.subtitles.channel_ticks = self.clock.ticks; // `0x3C56D`, before both entry ramps.
        self.play_xmi_named(INTRO_FIRST_XMI);
        self.enter_location_then(48, Continuation::IntroPalette)?;
        Ok(())
    }

    /// `0x1A118` manual check ("Abfrage"): the violet box on `abfrage.pal`
    /// asks `"welche farbe hat <item> auf seite <n>?"`; the six paper stacks
    /// are hotspot slots 0..5, the expected slot comes from the 72-dword
    /// table at code `0x1398` indexed `number*8 + prompt`. A wrong click
    /// plays `STAN.VOC` and ends the game (`[0x69724] = 1`).
    pub(super) fn enter_select(&mut self) -> Result<()> {
        self.subtitles.channel_ticks = self.clock.ticks; // `0x1A13F..0x1A15B`, before entry.
        self.input.manual_buttons = 0;
        self.boot.manual_result = None;
        // `0x188B2` always runs the intro. Only `0x1A160` checks WAHNSINN.
        if self.boot.skip_manual_check {
            self.boot.phase = Phase::Play;
            self.enter_location_then(self.boot.after_select, Continuation::Boot)?;
            return Ok(());
        }
        self.boot.phase = Phase::CursorSelect;
        self.play_xmi_named("zoff19.xmi");
        self.input.cursor = 2;
        for ch in &mut self.subtitles.channels {
            ch.countdown = 0;
        }
        self.enter_location_then(46, Continuation::ManualCheck)?;
        Ok(())
    }

    /// `0x1A1B1`: the question is initialized only after room entry returns.
    pub(super) fn setup_manual_check(&mut self) {
        for ch in [1, 2] {
            let c = &mut self.subtitles.channels[ch];
            c.color = 0xEE;
            c.cardinal_outline = 0x99;
            c.diagonal_outline = 0x80;
        }
        // `0x46633`: (hour, minute, second, centisecond). `0x1A210` stores
        // the idiv QUOTIENT: prompt = sec/8 (0..7), page = centi/12 (0..8)
        // — the manual has exactly nine pages.
        let time = self.clock.dos_clock.read(self.clock.elapsed_units);
        let (sec, centi) = (time.second, time.centisecond);
        self.boot.select_prompt = usize::from((sec / 8).min(7));
        self.boot.select_number = u32::from((centi / 12).min(8));
        {
            // `0x1A118` sets box + seed only — no `0x40FBC` call; the
            // centered flag is whatever earlier code (intro credits) left.
            let c = &mut self.subtitles.channels[subtitles::DIALOGUE];
            c.x = 1;
            c.y = 0x56;
            c.wrap = 0x135;
            c.seed = 0x4650;
        }
        let prompt = &self.data.content.prompts[self.boot.select_prompt];
        self.subtitles.channel_text(subtitles::DIALOGUE, prompt);
        {
            let c = &mut self.subtitles.channels[subtitles::STATUS];
            c.x = 0xAB;
            c.y = 0x65;
            c.wrap = 0xBD;
            c.seed = 0x4650;
        }
        let num = format!("{}", self.boot.select_number + 1);
        self.subtitles.channel_text(subtitles::STATUS, &num);
    }

    /// One click resolves the check (`0x1A2CE`).
    pub(super) fn select_click(&mut self) -> Result<()> {
        let slot = self.hit_test();
        let idx = crate::num::wide(self.boot.select_number) * 8 + self.boot.select_prompt;
        let expected = self.data.content.answers.get(idx).copied().unwrap_or(-2);
        let correct = slot == expected;
        // `0x1A2D3` resolves the attempt, but `0x1A302..0x1A376` still
        // renders/publishes this iteration before the next loop head exits.
        self.boot.manual_result = Some(correct);
        if correct {
            self.play_sfx(4); // APPLAUS.VOC
        } else if slot >= 0 {
            self.play_sfx(5); // STAN.VOC
        }
        Ok(())
    }

    pub(super) fn finish_manual_check(&mut self, correct: bool) -> Result<()> {
        // `0x1A385`: both outcomes clear channels after the final display.
        for ch in [1, 2] {
            self.subtitles.channels[ch].seed = 0x48;
            self.subtitles.channel_clear(ch);
        }
        self.play_line("", "");
        if correct {
            self.boot.phase = Phase::Play;
            self.enter_location_then(self.boot.after_select, Continuation::Boot)?;
        } else {
            self.exit.quit = true; // `0x188C0`: boot handles the returned failure.
        }
        Ok(())
    }
}

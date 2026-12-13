//! Dialogue setup, runner, and teardown.

use super::Game;
use crate::dialogue;
use crate::flags;
use crate::subtitles;
use crate::timing::signed_tick_before;

/// Conversation state (`0x19BD4` block). The click lock `[0x68EE1]` stays
/// in `flags[0x11]`; everything else lives here.
#[derive(Debug, Clone, Default)]
pub(crate) struct DialogueState {
    /// `[0x68EE2]` current item id.
    pub(crate) item: u32,
    /// `[0x68EE6]` index of the line about to be played.
    pub(crate) line_cursor: usize,
    /// `[0x6975E]` line count from the `0x13E78` leaf.
    pub(crate) line_count: usize,
    /// `[0x68EEA]` voc number of the current line (99 = text-only).
    pub(crate) current_voc: u32,
    /// `[0x68EDA]` a VOC is really playing.
    pub(crate) voc_started: u32,
    /// `[0x697A2]`: absolute dialogue-line deadline (0 = passed).
    pub(crate) line_deadline: u32,
    /// `[0x697A6]`: absolute mouth-animation deadline; failed speech writes literal 25.
    pub(crate) mouth_deadline: u32,
    /// `[0x69738]`: whether dialogue hides/restores the current walking actor.
    pub(crate) walker_visible: bool,
    /// `[0x69739]`: preserve the walking actor during dialogue setup.
    pub(crate) keep_walker: bool,
    /// `[0x6973A]` saved walk actor, restored on teardown.
    pub(crate) actor: i32,
    /// `[0x6973E]/[0x69742]` NPC idle, `[0x6974A]/[0x6974E]` NPC talking,
    /// `[0x69756]/[0x6975A]` NPC listening sprites.
    pub(crate) npc_idle_a: i32,
    pub(crate) npc_idle_b: i32,
    pub(crate) npc_talk_a: i32,
    pub(crate) npc_talk_b: i32,
    pub(crate) npc_listen_a: i32,
    pub(crate) npc_listen_b: i32,
    /// `[0x69746]` / `[0x69752]` player talking/listening heads.
    pub(crate) player_talk: i32,
    pub(crate) player_listen: i32,
    /// `[0x69762]` / `[0x69766]` subtitle colors.
    pub(crate) player_color: u8,
    pub(crate) npc_color: u8,
    /// Script lines, read from the EXE at start.
    pub(crate) lines: Vec<dialogue::Line>,
    /// Original byte at `script + line_count * 10 + 4`, read by mouth-close
    /// before the line-count check. It is not an additional line.
    pub(crate) trailing_speaker: u8,
    pub(crate) prefix: &'static str,
}

impl Game {
    /// `0x13E78` proper: arm the lock, pre-place the player heads
    /// (`0x13C90`), run the leaf setup (`0x16D24` + sprite set + count),
    /// load the script from the EXE.
    pub(crate) fn start_item(&mut self, id: u32) {
        let (Some(setup), Some((prefix, table_va))) = (
            dialogue::item_setup_for_state(
                id,
                self.actors.player_object_base,
                self.flags[flags::HELPER_VARIANT],
            ),
            dialogue::dialogue_def(id, self.actors.player_object_base),
        ) else {
            // A selector `0x1B250` has no leaf for: the original sets nothing up.
            return;
        };
        let (Ok(lines), Ok(trailing_speaker)) = (
            dialogue::read_script(&self.data.exe, table_va, setup.lines),
            dialogue::read_speaker_byte(&self.data.exe, table_va, setup.lines),
        ) else {
            return;
        };
        // `0x13E78` clears line/deadline state, but does not reset the
        // shared voice-in-progress DWORD `D[0x68EDA]`.
        self.dialogue = DialogueState {
            voc_started: self.dialogue.voc_started,
            ..DialogueState::default()
        };
        self.flags[flags::DIALOGUE_ACTIVE] = 1; // [0x68EE1]
        self.dialogue.item = id;
        // `0x13C90`: pre-place the talking-head sprites at the walk spot.
        if self.scene.location != 0x2F {
            let loc = self.scene.location_index();
            if let Some(w) = self.actors.walk.get(loc).copied() {
                for k in [3, 7, 8, 9, 0xA] {
                    self.scene
                        .place_xy(self.actors.player_object_base + k, w.cur_x, w.cur_y);
                }
            }
        }
        // `0x16D24`: release music in speech mode, then save the actor.
        // The existing VOC survives setup; `0x127D0` replaces it when the
        // runner starts a line, not when the scene is merely initialized.
        if flags::signed(&self.flags, flags::SPEECH_MODE) != 0
            && let Ok(mut m) = self.mixer.lock()
        {
            m.stop_xmi();
        }
        self.dialogue.walker_visible = true;
        self.dialogue.keep_walker = setup.keep_walker;
        let loc = self.scene.location_index();
        self.dialogue.actor = setup.actor_override.map_or_else(
            || self.actors.walk.get(loc).map(|w| w.cur_actor).unwrap_or(0),
            |(origin, offset)| {
                origin.resolve(
                    offset,
                    self.actors.player_object_base,
                    self.actors.other_player_object_base,
                )
            },
        );
        self.dialogue.player_talk = setup.player_origin.resolve(
            setup.player_talk_offset,
            self.actors.player_object_base,
            self.actors.other_player_object_base,
        );
        self.dialogue.player_listen = setup.player_origin.resolve(
            setup.player_listen_offset,
            self.actors.player_object_base,
            self.actors.other_player_object_base,
        );
        self.dialogue.player_color = setup.player_color;
        let npc = |offset| {
            if offset == 0 {
                0
            } else {
                setup.npc_origin.resolve(
                    offset,
                    self.actors.player_object_base,
                    self.actors.other_player_object_base,
                )
            }
        };
        self.dialogue.npc_idle_a = npc(setup.npc_idle_a);
        self.dialogue.npc_idle_b = npc(setup.npc_idle_b);
        self.dialogue.npc_talk_a = npc(setup.npc_talk_a);
        self.dialogue.npc_talk_b = npc(setup.npc_talk_b);
        self.dialogue.npc_listen_a = npc(setup.npc_listen_a);
        self.dialogue.npc_listen_b = npc(setup.npc_listen_b);
        self.dialogue.npc_color = setup.npc_color;
        self.dialogue.line_count = setup.lines;
        self.dialogue.lines = lines;
        self.dialogue.trailing_speaker = trailing_speaker;
        self.dialogue.prefix = prefix;
    }

    /// `0x1B250` → `0x19BD4`: advance the running conversation one frame.
    pub(crate) fn advance_dialogue(&mut self) {
        // `0x1BF0A`: scene 49 selects its speaker on every dispatch. Unlike
        // its setup leaf, the runner has no fallback for invalid choices.
        if self.dialogue.item == 0x49 {
            self.dialogue.prefix = match self.flags[flags::HELPER_VARIANT] {
                0 => "ge",
                1 => "al",
                2 => "vl",
                _ => return,
            };
        }
        self.advance_dialogue_line();
    }

    /// Mirrors the dialogue runner at `0x19BD4`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors dialogue runner at 0x19BD4, branch for branch"
    )]
    fn advance_dialogue_line(&mut self) {
        let now = self.clock.ticks;
        // Comparisons use the complete DWORD, including signed JGE
        // for the subtitle gate at `0x1A00E`.
        let speech_mode = flags::signed(&self.flags, flags::SPEECH_MODE);
        // (A) First frame: retire the walking sprite.
        if !self.dialogue.keep_walker && self.dialogue.walker_visible {
            self.dialogue.walker_visible = false;
            let loc = self.scene.location_index();
            if let Some(w) = self.actors.walk.get(loc).copied() {
                self.scene.hide_object(w.cur_actor);
            }
        }
        // (B) Voice-driven pacing.
        if speech_mode != 0 && self.dialogue.voc_started != 0 {
            let playing = self.mixer.lock().map(|m| m.voc_playing()).unwrap_or(false);
            if playing {
                self.dialogue.mouth_deadline = now.wrapping_add(0x19);
                self.dialogue.line_deadline = now.wrapping_add(0x19);
            } else {
                self.dialogue.mouth_deadline = 0;
                self.dialogue.voc_started = 0;
                self.dialogue.line_deadline = now.wrapping_add(6);
            }
        }
        // (C) Mouth-close: swap the current speaker to the listening pose.
        // The cursor points at the next line. At the line count, preserve
        // the adjacent EXE byte read by `0x19CA6` before the end check below.
        if signed_tick_before(self.dialogue.mouth_deadline, now) {
            let next_is_npc = if self.dialogue.line_cursor == self.dialogue.line_count {
                self.dialogue.trailing_speaker == 1
            } else {
                self.dialogue.lines[self.dialogue.line_cursor].npc
            };
            if next_is_npc {
                if self.dialogue.player_talk != 0 {
                    self.scene.hide_object(self.dialogue.player_talk);
                }
                if self.dialogue.player_listen != 0 {
                    self.scene.show_object(self.dialogue.player_listen);
                } else if self.dialogue.actor != 0 {
                    self.scene.show_object(self.dialogue.actor);
                }
            } else {
                if self.dialogue.npc_talk_a != 0 {
                    self.scene.hide_object(self.dialogue.npc_talk_a);
                }
                if self.dialogue.npc_talk_b != 0 {
                    self.scene.hide_object(self.dialogue.npc_talk_b);
                }
                let a = if self.dialogue.npc_listen_a != 0 {
                    self.dialogue.npc_listen_a
                } else {
                    self.dialogue.npc_idle_a
                };
                if a != 0 {
                    self.scene.show_object(a);
                }
                let b = if self.dialogue.npc_listen_b != 0 {
                    self.dialogue.npc_listen_b
                } else {
                    self.dialogue.npc_idle_b
                };
                if b != 0 {
                    self.scene.show_object(b);
                }
            }
        }
        // (D) Still speaking?
        if !signed_tick_before(self.dialogue.line_deadline, now) {
            return;
        }
        // (E) End of script.
        if self.dialogue.line_cursor >= self.dialogue.line_count {
            self.end_dialogue();
            return;
        }
        // (F) Start the next line.
        let line = self.dialogue.lines[self.dialogue.line_cursor].clone();
        self.dialogue.current_voc = line.voc_no;
        let name;
        if line.npc {
            // `"%s%d_%d.voc"` (0x4A230).
            name = format!(
                "{}{}_{}.voc",
                self.dialogue.prefix,
                dialogue::voice_id(self.dialogue.item),
                line.voc_no
            );
            self.subtitles.channels[subtitles::DIALOGUE].color = u32::from(self.dialogue.npc_color);
            self.subtitles.channels[subtitles::DIALOGUE].cardinal_outline = 0x99;
            self.subtitles.channels[subtitles::DIALOGUE].diagonal_outline = 0x80;
            for id in [
                self.dialogue.npc_idle_a,
                self.dialogue.npc_idle_b,
                self.dialogue.npc_listen_a,
                self.dialogue.npc_listen_b,
            ] {
                if id != 0 {
                    self.scene.hide_object(id);
                }
            }
            for id in [self.dialogue.npc_talk_a, self.dialogue.npc_talk_b] {
                if id != 0 {
                    self.scene.show_object(id);
                }
            }
            if self.dialogue.item == 0x69 && self.dialogue.line_cursor == 0x0C {
                self.flags[flags::DIALOGUE_STATEMENT] = 1; // [0x6912B]
                self.scene.show_object(0x50);
            }
        } else {
            // Player line: id 1 always Frank; 0x32/0x22D inverted (the twin).
            let frank = if self.dialogue.item == 1 {
                true
            } else if self.dialogue.item == 0x32 || self.dialogue.item == 0x22D {
                self.actors.player_object_base != 0
            } else {
                self.actors.player_object_base == 0
            };
            name = format!(
                "{}{}_{}.voc",
                if frank { "fr" } else { "je" },
                dialogue::voice_id(self.dialogue.item),
                line.voc_no
            );
            self.subtitles.channels[subtitles::DIALOGUE].color =
                u32::from(self.dialogue.player_color);
            self.subtitles.channels[subtitles::DIALOGUE].cardinal_outline = 0x99;
            self.subtitles.channels[subtitles::DIALOGUE].diagonal_outline = 0x80;
            if self.dialogue.actor != 0 {
                self.scene.hide_object(self.dialogue.actor);
            }
            if self.dialogue.player_listen != 0 {
                self.scene.hide_object(self.dialogue.player_listen);
            }
            if self.dialogue.player_talk != 0 {
                self.scene.show_object(self.dialogue.player_talk);
            }
            if self.dialogue.item == 1 && self.dialogue.line_cursor == 2 {
                // Cash hands over the EC card: it becomes the held cursor.
                if let Some(c) = self.items.cursors.get_mut(0x2B)
                    && *c == 0
                {
                    *c = 1;
                }
                self.input.cursor = 0x2B;
            }
        }
        {
            // `0x19FD9` reads the live shared byte for every new line.
            let wrap = if self.flag(flags::NARROW_DIALOGUE) {
                0xE7
            } else {
                0x12B
            };
            let c = &mut self.subtitles.channels[subtitles::DIALOGUE];
            c.x = 0x14;
            c.y = 0x19;
            c.wrap = wrap;
            c.centered = 1;
        }
        if speech_mode < 2 {
            // `0x40E7C` runs before the new seed — the countdown is armed
            // with the previous seed, exactly like the original.
            self.subtitles.channel_text(subtitles::DIALOGUE, &line.text);
        }
        let (hold, tail) = if speech_mode == 0 {
            // `0x1A037..0x1A045`: DEC AL / unsigned JA leaves the two
            // zero-initialized amounts unchanged outside speed bytes1..4.
            dialogue::TEXT_SPEED
                .get(usize::from(self.flags[flags::TEXT_SPEED].wrapping_sub(1)))
                .copied()
                .unwrap_or((0, 0))
        } else {
            (0x8235, 0x8235)
        };
        self.subtitles.channels[subtitles::DIALOGUE].seed = hold;
        self.dialogue.line_deadline = now.wrapping_add(hold);
        self.dialogue.mouth_deadline = now.wrapping_add(tail);
        if speech_mode != 0 && line.voc_no == 99 {
            // Continuation subtitle without an audio file.
            self.dialogue.mouth_deadline = 0;
            self.dialogue.line_deadline = if speech_mode == 1 {
                now.wrapping_add(0x19)
            } else {
                0
            };
        }
        self.dialogue.line_cursor += 1;
        self.play_line("", ""); // `0x1A0FD` increments before `0x128E4`.
        self.play_dialogue_sample(&name); // Shared `0x127D0` side effects.
    }

    /// `0x16DD0`: end the conversation, restore sprites, restart music.
    pub(crate) fn end_dialogue(&mut self) {
        self.subtitles.channel_clear(subtitles::DIALOGUE);
        self.actors.idle_deadline = self.clock.ticks.wrapping_add(0x96);
        self.dialogue.line_cursor = 0;
        self.dialogue.item = 0;
        self.flags[flags::DIALOGUE_ACTIVE] = 0;
        self.flags[flags::NARROW_DIALOGUE] = 0; // [0x68F82]
        self.dialogue.voc_started = 0;
        // `0x16E2E` and `0x16E52` are unconditional raw WORD stores,
        // including object0 when a scene has no corresponding head.
        self.scene.hide_object(self.dialogue.player_talk);
        self.dialogue.line_deadline = 0;
        self.dialogue.mouth_deadline = 0;
        self.scene.hide_object(self.dialogue.npc_talk_a);
        if self.dialogue.npc_talk_b != 0 {
            self.scene.hide_object(self.dialogue.npc_talk_b);
        }
        if self.dialogue.npc_listen_a != 0 {
            self.scene.hide_object(self.dialogue.npc_listen_a);
            self.scene.set_object_drawn(self.dialogue.npc_idle_a, 1);
        }
        if self.dialogue.npc_listen_b != 0 {
            self.scene.hide_object(self.dialogue.npc_listen_b);
        }
        if self.dialogue.player_listen != 0 {
            self.scene.hide_object(self.dialogue.player_listen);
        }
        if self.dialogue.actor != 0 {
            let loc = self.scene.location_index();
            let actor = self.dialogue.actor;
            if let Some(rec) = self.actors.walk.get_mut(loc) {
                rec.cur_actor = actor;
            }
            self.scene.set_object_drawn(actor, 1);
        }
        if self.dialogue.npc_idle_b != 0 {
            self.scene.set_object_drawn(self.dialogue.npc_idle_b, 1);
        }
        self.dialogue.actor = 0;
        self.dialogue.npc_idle_a = 0;
        self.dialogue.npc_idle_b = 0;
        self.dialogue.player_talk = 0;
        self.dialogue.npc_talk_a = 0;
        self.dialogue.npc_talk_b = 0;
        self.dialogue.player_listen = 0;
        self.dialogue.npc_listen_a = 0;
        self.dialogue.npc_listen_b = 0;
        self.dialogue.walker_visible = false;
        self.dialogue.keep_walker = false;
        if flags::signed(&self.flags, flags::SPEECH_MODE) != 0 {
            // `0x17A60` restart of the location track.
            if (self.scene.location_index()) < self.data.content.music.len() {
                if let Ok(mut m) = self.mixer.lock() {
                    m.music_enabled = flags::signed(&self.flags, flags::SOUND_MODE) >= 2;
                }
                let name = self.data.content.music[self.scene.location_index()].to_string();
                self.play_xmi_named(&name);
            }
        }
    }
}

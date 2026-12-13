//! `SUB3/MEMORY.EXE`. Call once per VGA retrace with the independent
//! wrapping IRQ counter; blocking fades and result waits freeze the image.

use super::{Child, Input, KeyState};
use crate::video::Framebuffer;
use crate::{Error, Result};
use assets::{Assets, Transfer};
use std::path::Path;

/// `[0x2040C]`: initial begin control byte.
const BEGIN: usize = 0;

/// `[0x2040E]`: initial question active control byte.
const QUESTION_ACTIVE: usize = 2;

/// `[0x2040F]`: initial swap forward control byte.
const SWAP_FORWARD: usize = 3;

/// `[0x20410]`: initial swap backward control byte.
const SWAP_BACKWARD: usize = 4;

/// `[0x20411]`: initial fade first control byte.
const FADE_FIRST: usize = 5;

mod assets;
mod frame;
mod render;

pub(crate) use motionvm_adgames_formats::children::memory::MemoryObject;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Observable phases of the child polling and return loops.
pub(crate) enum MemoryPhase {
    /// The interactive loop owns execution.
    Running,
    /// The entry palette fade owns execution.
    FadeIn,
    /// The exit palette fade owns execution.
    FadeOut,
    /// The result delay owns execution before the return fade.
    ResultDelay,
    /// The child returns the contained exit code.
    Finished(u8),
    /// Indexing reaches outside the modeled memory; execution stops for diagnosis.
    InvalidMemoryAccess,
}

#[derive(Clone, Copy)]
enum Phase {
    Running,
    FadeIn { level: u8, waits: u8 },
    FadeOut { level: u8, waits: u8, result: u8 },
    ResultDelay { started: u32, result: u8 },
    Finished(u8),
    InvalidMemoryAccess,
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// The state a child program's `Debug` output shows.
pub(crate) struct MemoryState {
    pub(crate) objects: [MemoryObject; 9],
    pub(crate) door_states: [i32; 9],
    /// Number of questions still eligible for selection.
    pub remaining_questions: usize,
    /// Currently selected question index, when a question is active.
    pub question: Option<usize>,
    /// Wrong-answer count.
    pub wrong_answers: i32,
    pub(crate) learning_time: i32,
    pub(crate) question_time: i32,
    pub(crate) visible_objects: usize,
    pub(crate) doors_closed: usize,
    pub(crate) begin: bool,
    pub(crate) answer: i32,
    pub(crate) selected_door: usize,
    pub(crate) question_active: bool,
    pub(crate) swap_forward: bool,
    pub(crate) swap_backward: bool,
    pub(crate) swap_segment: usize,
    pub(crate) swap_frame: usize,
    pub(crate) eligible_transfers: usize,
    pub(crate) random_seed: u32,
    pub(crate) hard: bool,
    /// Current polling, animation, or return phase.
    pub phase: MemoryPhase,
}

/// Memory runtime with its original input, frame, and return boundaries.
pub(crate) struct Memory {
    assets: Assets,
    framebuffer: Framebuffer,
    palette: [u8; 768],
    phase: Phase,
    permanent_keys: KeyState,
    previous_buttons: u16,
    objects: [MemoryObject; 9],
    door_states: [i32; 9],
    questions: [usize; 9],
    remaining_questions: usize,
    question_index: usize,
    transfers: [Transfer; 14],
    eligible_transfers: usize,
    selected_transfer: usize,
    hard: bool,
    random_seed: u32,
    begin: bool,
    question_active: bool,
    swap_forward: bool,
    swap_backward: bool,
    fade_first: bool,
    visible_objects: usize,
    doors_closed: usize,
    selected_door: usize,
    learning_time: i32,
    question_time: i32,
    learning_counter: i32,
    question_counter: i32,
    wrong_answers: i32,
    answer: i32,
    mouth: usize,
    swap_segment: usize,
    swap_frame: usize,
    old_time: u32,
    old_door_time: u32,
    old_question_time: u32,
    old_animation_time: u32,
    question_elapsed: i32,
}

impl Memory {
    /// `variant` is the original atoi result truncated to a byte: zero keeps
    /// identities stationary; every nonzero byte enables transfers. The seed
    /// is the actual BIOS timer byte read at 0000:046C by main at 0x124C2.
    pub(crate) fn load(root: &Path, variant: u8, bios_ticks_low: u8) -> Result<Self> {
        let assets = Assets::load(root)?;
        let initial = assets.initial;
        let flags = assets.flags;
        let response = assets.response;
        let mut game = Self {
            objects: assets.objects,
            door_states: assets.door_states,
            questions: assets.questions,
            transfers: assets.transfers,
            assets,
            framebuffer: Framebuffer::new(),
            palette: [0; 768],
            phase: Phase::Running,
            permanent_keys: KeyState::default(),
            previous_buttons: 0,
            remaining_questions: usize::try_from(initial[1])
                .map_err(|_| Error::format("MEMORY question count is negative"))?,
            question_index: 0,
            eligible_transfers: usize::try_from(response[4])
                .map_err(|_| Error::format("MEMORY transfer count is negative"))?,
            selected_transfer: 0,
            hard: variant != 0,
            random_seed: u32::from(bios_ticks_low),
            begin: flags[BEGIN] != 0,
            question_active: flags[QUESTION_ACTIVE] != 0,
            swap_forward: flags[SWAP_FORWARD] != 0,
            swap_backward: flags[SWAP_BACKWARD] != 0,
            fade_first: flags[FADE_FIRST] != 0,
            visible_objects: crate::num::sign_extended_index(initial[6]),
            doors_closed: crate::num::sign_extended_index(initial[8]),
            selected_door: crate::num::sign_extended_index(initial[9]),
            learning_time: initial[7],
            question_time: initial[10],
            learning_counter: initial[2],
            question_counter: initial[3],
            wrong_answers: response[3],
            answer: response[0],
            mouth: 0,
            swap_segment: crate::num::sign_extended_index(response[1]),
            swap_frame: crate::num::sign_extended_index(response[2]),
            old_time: 0,
            old_door_time: 0,
            old_question_time: crate::num::unsigned_dword(initial[0]),
            old_animation_time: 0,
            question_elapsed: 0,
        };
        game.shuffle();
        game.question_index = game.random_index() % game.remaining_questions;
        Ok(game)
    }

    /// A copy of the state its `Debug` output shows.
    pub(crate) fn state(&self) -> MemoryState {
        MemoryState {
            objects: self.objects,
            door_states: self.door_states,
            remaining_questions: self.remaining_questions,
            question: (self.remaining_questions != 0)
                .then_some(self.questions[self.question_index]),
            wrong_answers: self.wrong_answers,
            learning_time: self.learning_time,
            question_time: self.question_time,
            visible_objects: self.visible_objects,
            doors_closed: self.doors_closed,
            begin: self.begin,
            answer: self.answer,
            selected_door: self.selected_door,
            question_active: self.question_active,
            swap_forward: self.swap_forward,
            swap_backward: self.swap_backward,
            swap_segment: self.swap_segment,
            swap_frame: self.swap_frame,
            eligible_transfers: self.eligible_transfers,
            random_seed: self.random_seed,
            hard: self.hard,
            phase: match self.phase {
                Phase::Running => MemoryPhase::Running,
                Phase::FadeIn { .. } => MemoryPhase::FadeIn,
                Phase::FadeOut { .. } => MemoryPhase::FadeOut,
                Phase::ResultDelay { .. } => MemoryPhase::ResultDelay,
                Phase::Finished(result) => MemoryPhase::Finished(result),
                Phase::InvalidMemoryAccess => MemoryPhase::InvalidMemoryAccess,
            },
        }
    }

    fn random_index(&mut self) -> usize {
        self.random_seed = self
            .random_seed
            .wrapping_mul(0x41c6_4e6d)
            .wrapping_add(0x3039);
        crate::num::wide((self.random_seed >> 16) & 0x7fff)
    }

    fn shuffle(&mut self) {
        // 0x10FAF: thirty swaps of x/y/door, deliberately excluding identity.
        for _ in 0..30 {
            let a = self.random_index() % 9;
            let b = self.random_index() % 9;
            let first = self.objects[a];
            let second = self.objects[b];
            self.objects[a].x = second.x;
            self.objects[a].y = second.y;
            self.objects[a].door = second.door;
            self.objects[b].x = first.x;
            self.objects[b].y = first.y;
            self.objects[b].door = first.door;
        }
        // 0x11037: another thirty swaps, now only of object identity.
        for _ in 0..30 {
            let a = self.random_index() % 9;
            let b = self.random_index() % 9;
            let identity = self.objects[a].identity;
            self.objects[a].identity = self.objects[b].identity;
            self.objects[b].identity = identity;
        }
    }

    fn accept_answer(&mut self, now: u32, input: Input) {
        if self.answer != 0
            || self.question_time <= 0
            || !self.question_active
            || input.buttons != 1
            || self.previous_buttons != 0
            || self.swap_forward
            || self.swap_backward
        {
            return;
        }
        // Strict source bounds, in the original ordered cascade 0x12779..
        // 0x12B72. The low/high boundaries themselves do not select a door.
        const BOXES: [[i32; 4]; 9] = [
            [72, 96, 54, 74],
            [127, 151, 53, 71],
            [179, 202, 41, 59],
            [69, 92, 101, 118],
            [150, 173, 103, 121],
            [199, 220, 92, 110],
            [79, 97, 146, 165],
            [135, 155, 149, 168],
            [190, 210, 138, 156],
        ];
        if let Some(door) = BOXES.iter().position(|&[left, right, top, bottom]| {
            input.mouse_x > left
                && input.mouse_x < right
                && input.mouse_y > top
                && input.mouse_y < bottom
        }) && let Some(object) = self.objects.iter().find(|object| object.door == door)
        {
            self.answer = if object.identity == self.questions[self.question_index] {
                1
            } else {
                2
            };
            self.selected_door = object.door;
        }
        self.question_active = false;
        if self.answer == 1 {
            self.remaining_questions -= 1;
            self.door_states[self.selected_door] = 0;
            self.questions[self.question_index] = self.questions[self.remaining_questions];
        } else if self.answer == 2 {
            self.wrong_answers = self.wrong_answers.wrapping_add(1);
        }
        if (self.answer == 1 || self.answer == 2) && self.remaining_questions != 0 {
            self.question_index = self.random_index() % self.remaining_questions;
        } else {
            // 0x12C1A writes lTime2, not the response animation's old time.
            // Its next consumer overwrites it before reading; no delay reset.
            let _ = now;
        }
    }
}

fn elapsed(now: u32, before: u32) -> i32 {
    crate::num::signed_dword(now.wrapping_sub(before))
}

#[cfg(test)]
#[path = "memory_tests.rs"]
mod tests;

impl Child for Memory {
    fn retrace(&mut self, ticks: u32, input: Input) -> Result<Option<u8>> {
        Ok(self.frame(ticks, input))
    }

    fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    fn palette(&self) -> &[u8; 768] {
        &self.palette
    }

    fn fault(&self) -> Option<&'static str> {
        matches!(self.phase, Phase::InvalidMemoryAccess)
            .then_some("MEMORY would access an invalid sprite or transfer record")
    }
}

impl std::fmt::Debug for Memory {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Memory")
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

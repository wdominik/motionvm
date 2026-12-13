//! Hardware advancement and completed-frame capture at PIT and VGA boundaries.
//!
//! Each elapsed segment advances audio before IRQ handling and then VGA events.
//! The game ISR `0x401B0` advances `[0x69964]` through AIL's legacy timer;
//! `0x4022C` installs INT 8 without reprogramming the PIT. The shipping FM driver
//! causes six or seven divisor-9943 PIT interrupts per game tick. CPU work runs
//! to its next wait before hardware advancement; capture observes the completed
//! source frame after the legacy IRQ and its injected input.

use super::{CallerStage, Game};
use crate::error::Result;
use crate::timing::VgaEvent;

/// A boundary in the hardware run that the caller sees. All time before this
/// boundary has already been mixed; resuming never mixes that segment again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HardwareBoundary {
    /// ISR `0x401B0` has run through AIL `0x43791`; apply legacy IRQ input
    /// now, before the next child poll or VGA event.
    LegacyInput,
    /// Retrace wait `0x10010` and its resumed caller have completed.
    Retrace,
    /// The VGA has finished scanning out the frame's last visible line, the
    /// moment a capture of the original under DOSBox takes its picture.
    FrameComplete,
    /// The requested duration and its zero-time scheduler tail are complete.
    TimeLimit,
    /// The caller's pause limit is spent between two hardware events. Nothing
    /// ran at this instant: resuming continues the same stretch as if it had
    /// never stopped, which is how a front door hands out the sound of a long
    /// stretch in pieces.
    Pause,
}

/// Result of one resume. Time uses `timing::TIME_UNITS_PER_SECOND` exactly,
/// without floating-point conversion. Coincident boundaries can consume zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct HardwareYield {
    /// The boundary reached, with its preceding work already consumed.
    pub boundary: HardwareBoundary,
    /// Time advanced by this resume, not the cumulative duration of the run.
    pub elapsed_units: u64,
}

/// Saved execution cursor, not an original DOS global or save-file field.
///
/// Create one per requested duration, resume it on the same `Game` until
/// `TimeLimit`, and only then start another.
/// Between yields, inspect output and apply input at `LegacyInput`; do not
/// advance the game through another cursor. A completed run is idempotent.
/// CPU work, both IRQ/poll phases, and pending VGA events remain ordered around
/// `0x10010`, `0x401B0`, and launcher restore `0x1B217`.
#[derive(Debug)]
pub(crate) struct HardwareRun {
    remaining: u64,
    phase: HardwarePhase,
    pending_vga: Option<VgaEvent>,
    #[cfg(test)]
    trace: Vec<(&'static str, u128)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HardwarePhase {
    Cpu,
    LoopIrq,
    LoopPoll,
    Restore,
    Advance,
    SegmentIrq,
    SegmentPoll,
    Vga,
    Complete,
}

impl HardwareRun {
    /// Start a hardware run with an exact rational time budget.
    pub(crate) fn new(elapsed_units: u64) -> Self {
        Self {
            remaining: elapsed_units,
            phase: HardwarePhase::Cpu,
            pending_vga: None,
            #[cfg(test)]
            trace: Vec::new(),
        }
    }

    /// Unconsumed physical duration; zero can still have pending input, VGA,
    /// or restore work. Only `TimeLimit` signifies a finished run.
    pub(crate) fn remaining_units(&self) -> u64 {
        self.remaining
    }

    #[cfg(test)]
    fn trace(&mut self, operation: &'static str, time: u128) {
        self.trace.push((operation, time));
    }

    #[cfg(not(test))]
    #[inline]
    fn trace(&self, _operation: &'static str, _time: u128) {}
}

/// The replay schedule's ticks, resumable: hardware runs to the game's next
/// legacy IRQ, where input is applied, and on to the first VGA frame
/// completed after it, where the headless replay captures — DOSBox-X queues
/// a screenshot until that frame. [`Game::resume_tick`] with no limit runs
/// one tick whole; a front door that hands out sound in pieces resumes the
/// schedule with a limit, and a pause changes nothing the game sees. After a
/// capture the same value goes on with the next tick.
///
/// The schedule is always inside a stretch whose length is known — what a front
/// door reports as its next wait — and a stretch that has ended is followed at
/// once by the next, computed from the hardware's state at that instant.
#[derive(Debug)]
pub struct TickRun {
    stage: TickStage,
    /// The legacy tick count the tick began at.
    from: u32,
    /// The stretch under way.
    run: HardwareRun,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TickStage {
    ToIrq,
    ToCapture,
}

impl TickRun {
    /// What is left of the stretch under way; zero for one that is only work
    /// at this instant.
    pub fn stretch_remaining(&self) -> u64 {
        self.run.remaining_units()
    }
}

/// Where [`Game::resume_tick`] stopped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TickYield {
    /// The legacy IRQ has run: apply input now, before the game polls.
    Input,
    /// The first frame after the IRQ is complete; the next tick begins.
    Captured,
    /// The limit is spent; resuming goes on from this instant.
    Paused,
}

/// Hardware clocks: game IRQ counter `[0x69964]`, ISR `0x401B0`, INT 8 setup
/// `0x4022C`, retrace wait `0x10010`, and DOS civil-time queries. Physical
/// elapsed units are engine bookkeeping, not an additional original global.
pub(crate) struct Clocks {
    pub(crate) ticks: u32,
    pub(crate) dos_clock: crate::dos_clock::DosClock,
    pub(super) vga_clock: crate::timing::VgaClock,
    pub(super) ail_clock: crate::timing::AilClock,
    pub(super) pit_clock: crate::timing::PitMode3,
    pub(super) bios_clock: crate::timing::BiosClock,
    pub(super) elapsed_units: u128,
}

impl Default for Clocks {
    fn default() -> Self {
        Self {
            ticks: 0,
            dos_clock: Default::default(),
            vga_clock: crate::timing::VgaClock::default(),
            ail_clock: crate::timing::AilClock::default(),
            pit_clock: crate::timing::PitMode3::default(),
            bios_clock: crate::timing::BiosClock::new(0),
            elapsed_units: 0,
        }
    }
}

impl Game {
    /// Advance through one legacy IRQ and its next completed source frame.
    /// The interrupt itself never dispatches rooms or subtitle timers.
    #[cfg(test)]
    pub(crate) fn tick(&mut self) -> Result<()> {
        self.tick_with_capture(|_| {})
    }

    /// Duration to the next legacy IRQ if the current timer regime continues.
    /// A child launch/return can change it before that deadline. This neither
    /// consumes the timer nor establishes an original DOS startup phase.
    #[cfg(test)]
    pub(crate) fn next_tick_units(&self) -> u64 {
        let mut ail = self.clock.ail_clock;
        let mut services = 1_u64;
        while !ail.service_irq() {
            services += 1;
        }
        let irqs = if let Some(call) = self
            .child
            .call
            .as_ref()
            .filter(|call| call.session.is_some())
        {
            services * 4 - u64::from(call.chain_counter)
        } else {
            services
        };
        let first = if self.clock.pit_clock.irq_pending() {
            0
        } else {
            self.clock
                .pit_clock
                .next_period_units()
                .expect("programmed PIT")
        };
        first
            + (irqs - 1)
                * u64::from(self.clock.pit_clock.divisor())
                * crate::timing::VGA_DOT_CLOCK_HZ
    }

    /// Physical time since the modeled AIL reset, including partial intervals.
    /// Its phase relative to the original DOS startup remains unmeasured.
    pub(crate) fn elapsed_time_units(&self) -> u128 {
        self.clock.elapsed_time_units()
    }

    /// Observe the next completed VGA frame after this IRQ, matching a
    /// queued DOSBox screenshot request. Return at that hardware boundary;
    /// the next call continues toward the following IRQ.
    #[cfg(test)]
    pub(crate) fn tick_with_capture(&mut self, capture: impl FnOnce(&Self)) -> Result<()> {
        self.tick_with_clock(capture, |_, _| {})
    }

    /// [`Self::tick_with_capture`], handing each exact stretch of hardware
    /// time to `advance_audio` before the game can observe its end.
    #[cfg(test)]
    pub(crate) fn tick_with_clock(
        &mut self,
        capture: impl FnOnce(&Self),
        advance_audio: impl FnMut(&Self, u64),
    ) -> Result<()> {
        self.tick_with_input(|_| Ok(()), capture, advance_audio)
    }

    /// Apply replay input in the next IRQ, then observe its first completed
    /// source frame. The input lands in the chained interrupt, before the game
    /// resumes its polling loop. This call advances exactly one legacy IRQ.
    #[cfg(test)]
    pub(crate) fn tick_with_input(
        &mut self,
        input: impl FnOnce(&mut Self) -> Result<()>,
        capture: impl FnOnce(&Self),
        mut advance_audio: impl FnMut(&Self, u64),
    ) -> Result<()> {
        let old_ticks = self.clock.ticks;
        let mut input = Some(input);
        let mut tick = self.begin_tick();
        let mut unlimited = u64::MAX;
        loop {
            match self.resume_tick(&mut tick, &mut unlimited, &mut advance_audio)? {
                TickYield::Input => {
                    if let Some(input) = input.take() {
                        input(self)?;
                    }
                }
                TickYield::Captured => break,
                TickYield::Paused => unreachable!("an unlimited tick never pauses"),
            }
        }
        debug_assert_eq!(
            self.clock.ticks,
            old_ticks.wrapping_add(1),
            "one legacy tick advances the game clock exactly once"
        );
        capture(self);
        Ok(())
    }

    /// The replay schedule from this instant: a tick that begins now.
    pub fn begin_tick(&self) -> TickRun {
        let mut tick = TickRun {
            stage: TickStage::ToIrq,
            from: self.clock.ticks,
            run: HardwareRun::new(0),
        };
        tick.run = self.next_stretch(&mut tick);
        tick
    }

    /// Resume `tick` through its next input, capture or pause, spending the
    /// hardware time it runs from `limit` — see [`TickRun`].
    pub fn resume_tick(
        &mut self,
        tick: &mut TickRun,
        limit: &mut u64,
        mut advance_audio: impl FnMut(&Self, u64),
    ) -> Result<TickYield> {
        loop {
            let yielded = self.resume_hardware_within(&mut tick.run, *limit, &mut advance_audio)?;
            *limit -= yielded.elapsed_units;
            match yielded.boundary {
                HardwareBoundary::LegacyInput => return Ok(TickYield::Input),
                HardwareBoundary::Pause => return Ok(TickYield::Paused),
                HardwareBoundary::Retrace | HardwareBoundary::FrameComplete => {}
                HardwareBoundary::TimeLimit => {
                    let captured = tick.stage == TickStage::ToCapture;
                    tick.run = self.next_stretch(tick);
                    if captured {
                        return Ok(TickYield::Captured);
                    }
                }
            }
        }
    }

    /// The stretch that follows the one `tick` has ended. Up to the legacy
    /// IRQ the hardware runs one PIT period or VGA event at a time — a child
    /// can change the IRQ cadence inside, so no deadline is predicted across
    /// a launch or return — and from the IRQ to the first completed frame in
    /// one stretch, after which the next tick begins.
    fn next_stretch(&self, tick: &mut TickRun) -> HardwareRun {
        let ticks = self.clock.ticks;
        match tick.stage {
            TickStage::ToCapture => {
                tick.stage = TickStage::ToIrq;
                tick.from = ticks;
            }
            TickStage::ToIrq if ticks != tick.from => {
                tick.stage = TickStage::ToCapture;
                return HardwareRun::new(self.clock.vga_clock.frame_complete_at_or_after(0));
            }
            TickStage::ToIrq => {}
        }
        HardwareRun::new(if self.clock.pit_clock.irq_pending() {
            0
        } else {
            self.clock
                .pit_clock
                .next_period_units()
                .unwrap_or(u64::MAX)
                .min(self.clock.vga_clock.next_event().0)
        })
    }

    /// Advance physical time, interleaving the legacy IRQ with VGA boundaries.
    /// Audio receives each exact elapsed segment before the CPU can observe
    /// that boundary.
    #[cfg(test)]
    pub(crate) fn advance_hardware(
        &mut self,
        elapsed_units: u64,
        advance_audio: impl FnMut(&Self, u64),
    ) -> Result<()> {
        self.advance_hardware_with_irqs(elapsed_units, |_| Ok(()), advance_audio)
    }

    #[cfg(test)]
    fn advance_hardware_with_irqs(
        &mut self,
        elapsed_units: u64,
        mut on_irq: impl FnMut(&mut Self) -> Result<()>,
        mut advance_audio: impl FnMut(&Self, u64),
    ) -> Result<()> {
        let mut run = HardwareRun::new(elapsed_units);
        loop {
            match self.resume_hardware(&mut run, &mut advance_audio)?.boundary {
                HardwareBoundary::LegacyInput => on_irq(self)?,
                HardwareBoundary::TimeLimit => return Ok(()),
                HardwareBoundary::Retrace
                | HardwareBoundary::FrameComplete
                | HardwareBoundary::Pause => {}
            }
        }
    }

    /// [`Self::resume_hardware_within`] with no limit.
    #[cfg(test)]
    pub(crate) fn resume_hardware(
        &mut self,
        run: &mut HardwareRun,
        advance_audio: impl FnMut(&Self, u64),
    ) -> Result<HardwareYield> {
        self.resume_hardware_within(run, u64::MAX, advance_audio)
    }

    /// Resume through the next input, VGA, time-limit or pause boundary.
    ///
    /// The audio callback must consume each supplied duration before
    /// returning: `voc_playing` is observed by gameplay. It runs before clocks,
    /// IRQ service, input, and VGA work, exactly as in the uninterrupted run.
    /// At `LegacyInput`, apply input before calling this method again. At a VGA
    /// yield, the event is already consumed, including the retrace caller tail.
    /// A coincident IRQ yields first; its pending VGA event survives even if a
    /// child poll resets the VGA clock. Zero-duration runs still execute their
    /// initial CPU/IRQ/poll/restore work once. On error, discard the run.
    ///
    /// It yields [`HardwareBoundary::Pause`] once `limit` units of this run
    /// have passed. A pause falls only between hardware events, so it runs no
    /// IRQ, poll or CPU work of its own and the run's later yields are those
    /// of an unpaused run.
    pub(crate) fn resume_hardware_within(
        &mut self,
        run: &mut HardwareRun,
        mut limit: u64,
        mut advance_audio: impl FnMut(&Self, u64),
    ) -> Result<HardwareYield> {
        let before = run.remaining;
        let boundary = loop {
            match run.phase {
                HardwarePhase::Cpu => {
                    run.trace("cpu", self.clock.elapsed_units);
                    self.run_cpu()?;
                    run.phase = HardwarePhase::LoopIrq;
                }
                HardwarePhase::LoopIrq | HardwarePhase::SegmentIrq => {
                    let loop_head = run.phase == HardwarePhase::LoopIrq;
                    run.trace("irq", self.clock.elapsed_units);
                    let legacy = self.service_pit_irq();
                    run.phase = if loop_head {
                        HardwarePhase::LoopPoll
                    } else {
                        HardwarePhase::SegmentPoll
                    };
                    if legacy {
                        run.trace("input", self.clock.elapsed_units);
                        break HardwareBoundary::LegacyInput;
                    }
                }
                HardwarePhase::LoopPoll | HardwarePhase::SegmentPoll => {
                    let loop_head = run.phase == HardwarePhase::LoopPoll;
                    run.trace("poll", self.clock.elapsed_units);
                    self.poll_child()?;
                    run.phase = if loop_head {
                        HardwarePhase::Restore
                    } else {
                        HardwarePhase::Vga
                    };
                }
                HardwarePhase::Restore => {
                    if self.caller.stage == CallerStage::ChildRestore {
                        run.trace("cpu", self.clock.elapsed_units);
                        self.run_cpu()?;
                    }
                    run.phase = HardwarePhase::Advance;
                }
                HardwarePhase::Advance => {
                    if run.remaining == 0 {
                        run.phase = HardwarePhase::Complete;
                        break HardwareBoundary::TimeLimit;
                    }
                    if limit == 0 {
                        break HardwareBoundary::Pause;
                    }
                    let (until_vga, _) = self.clock.vga_clock.next_event();
                    let event = run
                        .remaining
                        .min(self.clock.pit_clock.next_period_units().unwrap_or(u64::MAX))
                        .min(until_vga);
                    let step = event.min(limit);
                    run.trace("audio", self.clock.elapsed_units);
                    advance_audio(self, step);
                    self.clock.elapsed_units += u128::from(step);
                    run.remaining -= step;
                    limit -= step;
                    self.clock.pit_clock.advance_units(step);
                    let events = self.clock.vga_clock.events_for(step);
                    debug_assert!(events.len() <= 1, "step ends at the first VGA event");
                    run.pending_vga = events.first().map(|&(_, event)| event);
                    // Cut short by the limit, the stretch reached no event:
                    // there is nothing to service before the rest of it.
                    if step == event {
                        run.phase = HardwarePhase::SegmentIrq;
                    }
                }
                HardwarePhase::Vga => {
                    run.phase = HardwarePhase::LoopIrq;
                    if let Some(event) = run.pending_vga.take() {
                        match event {
                            VgaEvent::Retrace => {
                                run.trace("retrace", self.clock.elapsed_units);
                                self.retrace()?;
                                break HardwareBoundary::Retrace;
                            }
                            VgaEvent::FrameComplete => {
                                run.trace("frame_complete", self.clock.elapsed_units);
                                break HardwareBoundary::FrameComplete;
                            }
                        }
                    }
                }
                HardwarePhase::Complete => break HardwareBoundary::TimeLimit,
            }
        };
        Ok(HardwareYield {
            boundary,
            elapsed_units: before - run.remaining,
        })
    }

    pub(super) fn service_pit_irq(&mut self) -> bool {
        if !self.clock.pit_clock.take_pending_irq() {
            return false;
        }
        let service_parent = if let Some(call) = self
            .child
            .call
            .as_mut()
            .filter(|call| call.session.is_some())
        {
            call.child_ticks = call.child_ticks.wrapping_add(1);
            call.chain_counter = (call.chain_counter + 1) & 3;
            call.chain_counter == 0
        } else {
            true
        };
        if service_parent && self.clock.ail_clock.service_irq() {
            self.clock.ticks = self.clock.ticks.wrapping_add(1);
            self.clock.bios_clock.advance_irq();
            true
        } else {
            false
        }
    }
}

impl Clocks {
    /// Physical time since the modeled AIL reset, including partial intervals.
    /// Its phase relative to the original DOS startup remains unmeasured.
    pub(super) fn elapsed_time_units(&self) -> u128 {
        self.elapsed_units
    }

    /// Sets the BIOS tick count explicitly, to repeat a run of the original
    /// whose count is known. Without it the count follows the start time; this
    /// claims no equality with any particular BIOS's own clock.
    pub(super) fn set_bios_ticks(&mut self, ticks: u32) {
        self.bios_clock.set_origin(ticks);
    }

    pub(super) fn bios_ticks(&self) -> u32 {
        self.bios_clock.ticks()
    }
}

#[cfg(test)]
#[path = "hardware_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "hardware_reference_tests.rs"]
mod reference;

//! The hardware schedule written as one uninterrupted loop, the shape of the
//! original's own interrupt path, kept for the tests alone.
//!
//! The scheduler the game runs on can stop anywhere and resume, which the
//! window needs and the original never did. This loop cannot stop; holding
//! the resumable one to it, event for event, is what shows that stopping
//! changes nothing. Its only additions to the loop are the observations it
//! records.

use super::{CallerStage, Game, VgaEvent};
use crate::Result;

impl Game {
    pub(super) fn advance_uninterrupted(
        &mut self,
        mut remaining: u64,
        trace: &mut Vec<(&'static str, u128)>,
        mut on_irq: impl FnMut(&mut Self) -> Result<()>,
        mut advance_audio: impl FnMut(&Self, u64),
    ) -> Result<()> {
        // Initial CPU work precedes its first wait. Subsequent calls normally
        // find an already prepared frame or an outstanding blocking wait.
        trace.push(("cpu", self.clock.elapsed_units));
        self.run_cpu()?;
        loop {
            trace.push(("irq", self.clock.elapsed_units));
            if self.service_pit_irq() {
                trace.push(("input", self.clock.elapsed_units));
                on_irq(self)?;
            }
            trace.push(("poll", self.clock.elapsed_units));
            self.poll_child()?;
            if self.caller.stage == CallerStage::ChildRestore {
                trace.push(("cpu", self.clock.elapsed_units));
                self.run_cpu()?;
            }
            if remaining == 0 {
                break;
            }
            let (until_vga, _) = self.clock.vga_clock.next_event();
            let step = remaining
                .min(
                    self.clock
                        .pit_clock
                        .next_period_units()
                        .expect("programmed PIT"),
                )
                .min(until_vga);
            trace.push(("audio", self.clock.elapsed_units));
            advance_audio(self, step);
            self.clock.elapsed_units += u128::from(step);
            remaining -= step;
            self.clock.pit_clock.advance_units(step);
            let events = self.clock.vga_clock.events_for(step);
            trace.push(("irq", self.clock.elapsed_units));
            if self.service_pit_irq() {
                trace.push(("input", self.clock.elapsed_units));
                on_irq(self)?;
            }
            trace.push(("poll", self.clock.elapsed_units));
            self.poll_child()?;
            for (_, event) in events {
                trace.push((
                    if event == VgaEvent::Retrace {
                        "retrace"
                    } else {
                        "frame_complete"
                    },
                    self.clock.elapsed_units,
                ));
                if event == VgaEvent::Retrace {
                    self.retrace()?;
                }
            }
        }
        Ok(())
    }
}

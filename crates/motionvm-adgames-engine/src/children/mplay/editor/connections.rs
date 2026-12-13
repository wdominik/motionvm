//! MPLAY wire and belt endpoint selection, completion, and pickup.

use super::{Editor, near};
use crate::children::mplay::data::{Belt, Wire};
use crate::children::mplay::render::{self, Endpoint};
use crate::children::mplay::vm::Machine;
use crate::{Error, Result};

impl Editor {
    fn connector(machine: &Machine, mouse: [i32; 2], belt: bool) -> Result<Option<(i16, i8)>> {
        for (component, _) in (0_i16..).zip(&machine.layout.positions) {
            for connector in 0..4 {
                if let Endpoint::Point(point) =
                    render::endpoint(machine, component, connector, belt)?
                    && near(mouse, point, if belt { 4 } else { 1 })
                {
                    return Ok(Some((component, connector)));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn start_connection(
        &mut self,
        machine: &mut Machine,
        mouse: [i32; 2],
        belt: bool,
    ) -> Result<()> {
        let mouse = if belt {
            mouse.map(|value| value.wrapping_add(5))
        } else {
            mouse
        };
        if let Some((component, connector)) = Self::connector(machine, mouse, belt)? {
            if belt {
                if machine.layout.belts.len() >= 1024 {
                    return Err(Error::format("MPLAY belt table overflow"));
                }
                let mut record = Belt::from_bytes([255; 8]);
                record.crossed = 0;
                record.fixed = 0;
                record.components[0] = component;
                record.connectors[0] = connector;
                machine.layout.belts.push(record);
                self.belt_active = 1;
            } else {
                if machine.layout.wires.len() >= 1024 {
                    return Err(Error::format("MPLAY wire table overflow"));
                }
                let mut record = Wire::from_bytes([255; 16]);
                record.fixed = 0;
                record.components[0] = component;
                record.connectors[0] = connector;
                machine.layout.wires.push(record);
                self.wire_active = 1;
            }
            self.held = -1;
        }
        Ok(())
    }

    pub(super) fn complete_wire(&mut self, machine: &mut Machine, mouse: [i32; 2]) -> Result<()> {
        let Some(wire) = machine.layout.wires.last_mut() else {
            return Ok(());
        };
        for &peg in &self.pegs {
            if mouse.map(|value| value / 10) == peg.map(i32::from) {
                let peg = peg.map(crate::num::signed_byte);
                if wire.waypoints.contains(&peg) {
                    return Ok(());
                }
                if let Some(point) = wire
                    .waypoints
                    .iter_mut()
                    .find(|point| point[0] < 0 && point[1] < 0)
                {
                    *point = peg;
                }
                return Ok(());
            }
        }
        if let Some((component, connector)) = Self::connector(machine, mouse, false)?
            && let Some(wire) = machine.layout.wires.last_mut()
            && component != wire.components[1]
        {
            wire.components[1] = component;
            wire.connectors[1] = connector;
            self.wire_active = 0;
        }
        Ok(())
    }

    pub(super) fn complete_belt(&mut self, machine: &mut Machine, mouse: [i32; 2]) -> Result<()> {
        if machine.layout.belts.is_empty() {
            return Ok(());
        }
        if let Some((component, connector)) = Self::connector(machine, mouse, true)?
            && let Some(belt) = machine.layout.belts.last_mut()
            && component != belt.components[1]
        {
            belt.components[1] = component;
            belt.connectors[1] = connector;
            self.belt_active = 0;
        }
        Ok(())
    }

    pub(super) fn pick_connection(
        &mut self,
        machine: &mut Machine,
        mouse: [i32; 2],
        belt: bool,
    ) -> Result<()> {
        let count = if belt {
            machine.layout.belts.len()
        } else {
            machine.layout.wires.len()
        };
        for index in 0..count {
            let (fixed, components, connectors) = if belt {
                let record = machine.layout.belts[index];
                (record.fixed, record.components, record.connectors)
            } else {
                let record = machine.layout.wires[index];
                (record.fixed, record.components, record.connectors)
            };
            if fixed != 0 {
                continue;
            }
            let Endpoint::Point(second) =
                render::endpoint(machine, components[1], connectors[1], belt)?
            else {
                continue;
            };
            let reverse = if near(mouse, second, if belt { 4 } else { 1 }) {
                false
            } else {
                let Endpoint::Point(first) =
                    render::endpoint(machine, components[0], connectors[0], belt)?
                else {
                    continue;
                };
                if !near(mouse, first, if belt { 4 } else { 1 }) {
                    continue;
                }
                true
            };
            if belt {
                let record = &mut machine.layout.belts[index];
                if reverse {
                    record.components.swap(0, 1);
                    record.connectors.swap(0, 1);
                }
                record.components[1] = -1;
                record.connectors[1] = -1;
                machine.layout.belts.swap(index, count - 1);
                self.belt_active = 1;
            } else {
                let record = &mut machine.layout.wires[index];
                if reverse {
                    record.components.swap(0, 1);
                    record.connectors.swap(0, 1);
                    record.waypoints.reverse();
                }
                record.components[1] = -1;
                record.connectors[1] = -1;
                machine.layout.wires.swap(index, count - 1);
                self.wire_active = 1;
            }
            break;
        }
        Ok(())
    }
}

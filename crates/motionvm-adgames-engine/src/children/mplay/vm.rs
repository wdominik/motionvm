//! TOK interpreter: statement dispatch 0x13264, conditions 0x124BC,
//! ascending component scheduling 0x1377C. No puzzle rules are reauthored here.

use super::data::{BELT_ITEM, CAPACITY, Descriptor, Layout, PEG_ITEM, Program, WIRE_ITEM};
use crate::{Error, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Effect {
    Draw {
        component: usize,
        bitmap: i32,
        position: [i32; 2],
    },
    /// Zero stops the speaker; the other choices are 500..=2000 Hz.
    Speaker(u16),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Machine {
    pub(crate) descriptors: Vec<Descriptor>,
    pub(crate) positions: Vec<[i32; 2]>,
    pub(crate) program_counters: Vec<i32>,
    pub(crate) fixed_components: Vec<u8>,
    pub(crate) layout: Layout,
    pub(crate) success: i32,
    pub(crate) failure: i32,
    pub(crate) remaining_wires: i32,
    pub(crate) remaining_belts: i32,
}

#[derive(Clone)]
pub(super) struct Snapshot {
    descriptors: Vec<Descriptor>,
    positions: Vec<[i32; 2]>,
}

impl Machine {
    pub(super) fn new(program: &Program, mut layout: Layout) -> Result<Self> {
        let count = program.components.len();
        if count == 0 || count > usize::from(WIRE_ITEM) || layout.positions.len() != count {
            return Err(Error::format("invalid MPLAY component state size"));
        }
        let mut descriptors = vec![Descriptor::default(); CAPACITY];
        for (target, component) in descriptors.iter_mut().zip(&program.components) {
            *target = component.descriptor;
        }
        descriptors[usize::from(WIRE_ITEM)].bitmap = -1;
        descriptors[usize::from(PEG_ITEM)] = Descriptor {
            height_cells: 1,
            width_cells: 1,
            bitmap: -2,
            ..Descriptor::default()
        };
        descriptors[usize::from(BELT_ITEM)].bitmap = -3;
        let mut positions = vec![[-1; 2]; CAPACITY];
        positions[..count].copy_from_slice(&layout.positions);
        let mut program_counters = vec![-1; CAPACITY];
        program_counters[count - 1] = i32::from(program.components[count - 1].initial_pc);
        let fixed_components = positions
            .iter()
            .map(|position| u8::from(position[0] >= 0 && position[1] >= 0))
            .collect();
        for wire in &mut layout.wires {
            wire.fixed = 1;
        }
        for belt in &mut layout.belts {
            belt.fixed = 1;
        }
        Ok(Self {
            descriptors,
            positions,
            program_counters,
            fixed_components,
            success: 0,
            failure: 0,
            remaining_wires: program
                .configuration
                .maximum_wires
                .wrapping_sub(crate::num::count(layout.wires.len())),
            remaining_belts: program
                .configuration
                .maximum_belts
                .wrapping_sub(crate::num::count(layout.belts.len())),
            layout,
        })
    }

    pub(super) fn snapshot(&self, count: usize) -> Snapshot {
        Snapshot {
            descriptors: self.descriptors.clone(),
            positions: self.positions[..count].to_vec(),
        }
    }

    /// 0x136B4 restores descriptors and coordinates, resets all PCs and arms the
    /// final driver. Connection records and success/failure flags are untouched.
    pub(super) fn restore(&mut self, program: &Program, saved: &Snapshot) {
        self.positions.fill([-1; 2]);
        self.positions[..saved.positions.len()].copy_from_slice(&saved.positions);
        self.descriptors.clone_from(&saved.descriptors);
        self.program_counters.fill(-1);
        let last = program.components.len() - 1;
        self.program_counters[last] = i32::from(program.components[last].initial_pc);
    }

    /// One source simulation iteration. Every bitmap operation is retained in
    /// order: transparent drawings earlier in this iteration remain visible.
    pub(super) fn frame(&mut self, program: &Program) -> Result<Vec<Effect>> {
        let mut effects = Vec::new();
        for component in 0..program.components.len() {
            if !visible(self.positions[component]) {
                continue;
            }
            if self.program_counters[component] < 0 {
                effects.push(Effect::Draw {
                    component,
                    bitmap: self.descriptors[component].bitmap,
                    position: self.positions[component],
                });
            } else {
                while self.statement(program, component, &mut effects)? != 0 {}
            }
        }
        Ok(effects)
    }

    fn byte(&mut self, program: &Program, component: usize) -> Result<u8> {
        let pc = self.program_counters[component];
        let code = &program.components[component].code;
        let byte = usize::try_from(pc)
            .ok()
            .and_then(|pc| code.get(pc))
            .copied()
            .ok_or_else(|| {
                Error::format(format!(
                    "MPLAY component {component} reads outside TOK bytecode at {pc}"
                ))
            })?;
        self.program_counters[component] = pc.wrapping_add(1);
        Ok(byte)
    }

    fn word(&mut self, program: &Program, component: usize) -> Result<i16> {
        let low = self.byte(program, component)?;
        let high = self.byte(program, component)?;
        Ok(i16::from_le_bytes([low, high]))
    }

    fn index(value: i32) -> Result<usize> {
        usize::try_from(value)
            .ok()
            .filter(|&index| index < CAPACITY)
            .ok_or_else(|| Error::format(format!("mplay component outside the table: {value}")))
    }

    /// The raw EAX return is preserved: zero yields, every other value continues.
    /// Keeps statement cases and operand consumption ordered as `0x13264`.
    pub(super) fn statement(
        &mut self,
        program: &Program,
        component: usize,
        effects: &mut Vec<Effect>,
    ) -> Result<u8> {
        if component >= program.components.len() {
            return Err(Error::format("MPLAY statement component out of range"));
        }
        let opcode = self.byte(program, component)?;
        match opcode {
            1 => {
                let bitmap = i32::from(self.word(program, component)?);
                self.descriptors[component].bitmap = bitmap;
                if bitmap > 0 && visible(self.positions[component]) {
                    effects.push(Effect::Draw {
                        component,
                        bitmap,
                        position: self.positions[component],
                    });
                }
            }
            2 => {
                let other = Self::index(i32::from(self.word(program, component)?))?;
                if self.program_counters[other] < 0 {
                    self.program_counters[other] = program
                        .components
                        .get(other)
                        .map_or(0, |component| i32::from(component.initial_pc));
                }
            }
            3 => {
                self.program_counters[component] = -1;
                return Ok(0);
            }
            4..=9 => {
                let value = i32::from(self.word(program, component)?);
                let coordinate = &mut self.positions[component][usize::from(opcode >= 7)];
                *coordinate = match (opcode - 4) % 3 {
                    0 => coordinate.wrapping_add(value),
                    1 => coordinate.wrapping_sub(value),
                    _ => value,
                };
            }
            10 => self.success = 1,
            11 => self.failure = 1,
            12 => {
                if let choice @ 0..=4 = self.word(program, component)? {
                    effects.push(Effect::Speaker(choice.unsigned_abs() * 500));
                }
            }
            13 => {
                self.program_counters[component] = i32::from(self.word(program, component)?);
                return Ok(0);
            }
            14 => {
                let condition = self.condition(program, component)?;
                let target = i32::from(self.word(program, component)?);
                if condition {
                    self.program_counters[component] = target;
                    return Ok(0);
                }
            }
            15 | 16 => {
                let connector = usize::from(self.byte(program, component)?);
                let x = self.word(program, component)?;
                let y = self.word(program, component)?;
                let descriptor = &mut self.descriptors[component];
                let connectors = if opcode == 15 {
                    &mut descriptor.wire_connectors
                } else {
                    &mut descriptor.belt_connectors
                };
                let point = connectors
                    .get_mut(connector)
                    .ok_or_else(|| Error::format("mplay connector write exceeds the descriptor"))?;
                *point = [x, y];
            }
            _ => {}
        }
        Ok(opcode)
    }

    /// Signed comparisons and operand order follow 0x124BC..0x131C1. For
    /// coordinate conditions 17/18/21/22 the immediate is the left operand.
    pub(super) fn condition(&mut self, program: &Program, component: usize) -> Result<bool> {
        if component >= program.components.len() {
            return Err(Error::format("MPLAY condition component out of range"));
        }
        let component_count = crate::num::count(program.components.len());
        let component_id = crate::num::count(component);
        let opcode = self.byte(program, component)?;
        match opcode {
            0..=13 => {
                let other = i32::from(self.word(program, component)?);
                if other >= component_count {
                    return Ok(false);
                }
                if opcode == 2 || opcode == 5 || opcode == 8 || opcode == 11 {
                    return Ok(self.connected(opcode, component_id, other));
                }
                let active = self.program_counters[Self::index(other)?] >= 0;
                if opcode >= 12 {
                    return Ok(active == (opcode == 13));
                }
                if active != (opcode % 3 == 0) {
                    return Ok(false);
                }
                Ok(self.connected(opcode, component_id, other))
            }
            14 => {
                let x = i32::from(self.word(program, component)?);
                let y = i32::from(self.word(program, component)?);
                let other = i32::from(self.word(program, component)?);
                if other >= component_count {
                    return Ok(false);
                }
                Ok(self.positions[Self::index(other)?] == [x, y])
            }
            15..=22 => {
                let immediate = i32::from(self.word(program, component)?);
                let coordinate = self.positions[component][usize::from(opcode >= 19)];
                Ok(match (opcode - 15) % 4 {
                    0 => immediate == coordinate,
                    1 => immediate != coordinate,
                    2 => immediate > coordinate,
                    _ => immediate < coordinate,
                })
            }
            23..=30 => {
                let immediate = i32::from(self.word(program, component)?);
                let other = Self::index(i32::from(self.word(program, component)?))?;
                let axis = usize::from(opcode >= 27);
                let distance =
                    self.positions[other][axis].wrapping_sub(self.positions[component][axis]);
                Ok(match (opcode - 23) % 4 {
                    0 => distance == immediate,
                    1 => distance != immediate,
                    2 => distance < immediate,
                    _ => distance > immediate,
                })
            }
            _ => Ok(false),
        }
    }

    fn connected(&self, opcode: u8, component: i32, other: i32) -> bool {
        let endpoints = |pair: [i16; 2]| {
            (i32::from(pair[0]) == component && i32::from(pair[1]) == other)
                || (i32::from(pair[0]) == other && i32::from(pair[1]) == component)
        };
        if opcode < 3 {
            self.layout
                .wires
                .iter()
                .any(|wire| endpoints(wire.components))
        } else {
            self.layout.belts.iter().any(|belt| {
                (opcode < 6 || (belt.crossed != 0) == (opcode >= 9)) && endpoints(belt.components)
            })
        }
    }
}

pub(super) fn visible([x, y]: [i32; 2]) -> bool {
    (0..320).contains(&x) && (0..200).contains(&y)
}

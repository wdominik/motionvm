//! MPLAY construction controls, 0x11490..0x1243E and 0x13950..0x1492E.

mod connections;

use super::assets::Assets;
use super::data::{BELT_ITEM, PEG_ITEM, WIRE_ITEM};
use super::render;
use super::vm::{Machine, Snapshot, visible};
use crate::video::Framebuffer;
use crate::{Error, Result};

pub(super) struct Start {
    pub(super) snapshot: Snapshot,
    pub(super) background: Box<Framebuffer>,
}

pub(super) struct Editor {
    pub(super) held: i32,
    pub(super) wire_active: i32,
    pub(super) belt_active: i32,
    pub(super) pegs: Vec<[u8; 2]>,
    pub(super) tray_offset: i32,
    pub(super) previous_buttons: u16,
    pub(super) buttons: [i32; 3],
}

impl Editor {
    pub(super) fn new(assets: &Assets) -> Self {
        Self {
            held: -1,
            wire_active: 0,
            belt_active: 0,
            pegs: Vec::new(),
            tray_offset: 0,
            previous_buttons: 0,
            buttons: assets.toolbar,
        }
    }

    pub(super) fn cursor(
        &self,
        frame: &mut Framebuffer,
        assets: &Assets,
        mouse: [i32; 2],
    ) -> Result<()> {
        let bitmap = match self.held {
            value if value == i32::from(WIRE_ITEM) => assets.general_count - 1,
            value if value == i32::from(PEG_ITEM) => assets.general_count - 2,
            value if value == i32::from(BELT_ITEM) => assets.general_count - 3,
            _ => 0,
        };
        render::sprite(frame, assets, bitmap, mouse, [320, 200])
    }

    fn toolbar(
        &mut self,
        frame: &mut Framebuffer,
        assets: &Assets,
        mouse: [i32; 2],
        buttons: u16,
    ) -> Result<i32> {
        if buttons == 0 && self.previous_buttons != 0 {
            self.buttons = assets.toolbar;
        }
        let press = buttons != 0 && self.previous_buttons == 0;
        let config = &assets.program.configuration;
        let mut position = [config.tray_x * 10, (config.tray_y + 12) * 10];
        let mut selected = -1;
        for (index, button) in (0i32..).zip(&mut self.buttons) {
            if press && hit(mouse, position, [20, 20]) {
                selected = index;
                *button = button.wrapping_add(1);
            }
            let size = render::sprite_size(assets, *button)?;
            position[0] += (21 - size[0]) / 2;
            position[1] += (21 - size[1]) / 2;
            render::sprite(frame, assets, *button, position, [20, 20])?;
            position[0] += 20;
        }
        Ok(selected)
    }

    fn tray(
        &self,
        frame: &mut Framebuffer,
        assets: &Assets,
        machine: &Machine,
        tray: &[usize],
    ) -> Result<()> {
        let config = &assets.program.configuration;
        for (&component, row) in tray
            .iter()
            .skip(crate::num::index(self.tray_offset))
            .zip(0..4)
        {
            let position = [config.tray_x * 10 + 10, config.tray_y * 10 + row * 30];
            render::sprite(
                frame,
                assets,
                machine.descriptors[component].bitmap + assets.general_count,
                position,
                [40, 20],
            )?;
            let count = match component {
                value if value == usize::from(WIRE_ITEM) => machine.remaining_wires,
                value if value == usize::from(BELT_ITEM) => machine.remaining_belts,
                _ => 0,
            };
            if count > 1 {
                let mut count = count;
                let mut x = position[0] + 44;
                let y = position[1] + 12;
                let digits = assets
                    .sprites
                    .get(7)
                    .ok_or_else(|| Error::format("MPLAY digit bitmap missing"))?
                    .image();
                while count != 0 {
                    // The count is above 1, so this is a decimal digit.
                    let digit = u16::try_from(count % 10).unwrap_or_default();
                    for column in 0..5 {
                        for row in 0..8 {
                            let color = digits.pixel(digit * 5 + column, row);
                            if color != 0 {
                                frame.put(x + i32::from(column), y + i32::from(row), color);
                            }
                        }
                    }
                    x -= 5;
                    count /= 10;
                }
            }
        }
        Ok(())
    }

    pub(super) fn stop_button(
        &self,
        frame: &mut Framebuffer,
        assets: &Assets,
        mouse: &mut [i32; 2],
    ) -> Result<()> {
        self.wide_button(frame, assets, 9)?;
        self.center_mouse(assets, mouse);
        self.cursor(frame, assets, *mouse)
    }

    fn center_mouse(&self, assets: &Assets, mouse: &mut [i32; 2]) {
        let config = &assets.program.configuration;
        *mouse = [(config.tray_x + 3) * 10, (config.tray_y + 13) * 10];
    }

    fn wide_button(&self, frame: &mut Framebuffer, assets: &Assets, bitmap: i32) -> Result<()> {
        let config = &assets.program.configuration;
        let size = render::sprite_size(assets, bitmap)?;
        render::sprite(
            frame,
            assets,
            bitmap,
            [
                config.tray_x * 10 + (61 - size[0]) / 2,
                (config.tray_y + 12) * 10 + (21 - size[1]) / 2,
            ],
            [60, 20],
        )
    }

    fn start(
        &self,
        frame: &mut Framebuffer,
        assets: &Assets,
        machine: &Machine,
        tray: &[usize],
        mouse: &mut [i32; 2],
    ) -> Result<Start> {
        self.center_mouse(assets, mouse);
        super::background(frame, assets)?;
        self.tray(frame, assets, machine, tray)?;
        self.wide_button(frame, assets, 8)?;
        self.cursor(frame, assets, *mouse)?;
        Ok(Start {
            snapshot: machine.snapshot(assets.program.components.len()),
            background: Box::new(frame.clone()),
        })
    }

    /// The toolbar is processed before construction rendering. Starting a run
    /// snapshots state inside the click branch, before the remaining mouse tail.
    /// Mirrors the construction branches at `0x13950..0x1492E` in the original order.
    /// Mirrors the MPLAY construction loop at `0x13950`, branch for branch.
    #[expect(
        clippy::too_many_lines,
        reason = "mirrors MPLAY construction loop at 0x13950, branch for branch"
    )]
    pub(super) fn frame(
        &mut self,
        frame: &mut Framebuffer,
        assets: &Assets,
        machine: &mut Machine,
        mouse: &mut [i32; 2],
        buttons: u16,
        control: bool,
    ) -> Result<Option<Start>> {
        let component_id = |component| crate::num::count(component);
        let toolbar = self.toolbar(frame, assets, *mouse, buttons)?;
        if self.belt_active != 0
            && let Some(belt) = machine.layout.belts.last_mut()
        {
            belt.crossed = u8::from(control);
        }
        let mut tray = Vec::new();
        for component in 0..assets.program.components.len() {
            if visible(machine.positions[component]) {
                render::component(
                    frame,
                    assets,
                    machine.descriptors[component].bitmap,
                    machine.positions[component],
                )?;
            } else {
                tray.push(component);
            }
        }
        if machine.remaining_belts != 0 {
            tray.push(usize::from(BELT_ITEM));
        }
        if machine.remaining_wires != 0 {
            tray.push(usize::from(WIRE_ITEM));
        }
        render::connections(frame, assets, machine, *mouse, &self.pegs)?;
        self.tray(frame, assets, machine, &tray)?;
        let valid = self.drag(assets, machine, *mouse);
        if buttons != 0 && self.previous_buttons != 0 {
            return Ok(None);
        }
        self.previous_buttons = buttons;
        let start = match toolbar {
            0 => {
                self.tray_offset = self.tray_offset.wrapping_sub(4).max(0);
                None
            }
            1 => Some(self.start(frame, assets, machine, &tray, mouse)?),
            2 => {
                if self.tray_offset + 4 < crate::num::count(tray.len()) {
                    self.tray_offset += 4;
                }
                None
            }
            _ => None,
        };
        if buttons & 1 != 0 {
            if self.wire_active != 0 {
                self.complete_wire(machine, *mouse)?;
            } else if self.held == i32::from(WIRE_ITEM) {
                self.start_connection(machine, *mouse, false)?;
            } else if self.belt_active != 0 {
                self.complete_belt(machine, *mouse)?;
            } else if self.held == i32::from(BELT_ITEM) {
                self.start_connection(machine, *mouse, true)?;
            } else if valid {
                self.place(machine)?;
            } else if self.held >= 0 {
                let config = &assets.program.configuration;
                if hit(*mouse, [config.tray_x * 10, config.tray_y * 10], [60, 120]) {
                    self.cancel(machine);
                }
            } else {
                self.pick_connection(machine, *mouse, false)?;
                if self.wire_active != 0 {
                    return Ok(start);
                }
                self.pick_connection(machine, *mouse, true)?;
                if self.belt_active != 0 {
                    return Ok(start);
                }
                for component in 0..assets.program.components.len() {
                    if machine.fixed_components[component] != 0
                        || machine.positions[component][0] <= 0
                    {
                        continue;
                    }
                    // 0x13F63..0x13F94 indexes dimensions with the descriptor's
                    // raw bitmap, without GENERAL.BMS base. Preserve this quirk.
                    if hit(
                        *mouse,
                        machine.positions[component],
                        render::sprite_size(assets, machine.descriptors[component].bitmap)?,
                    ) {
                        self.held = component_id(component);
                        self.occupancy(machine, false)?;
                        return Ok(start);
                    }
                }
                let config = &assets.program.configuration;
                for (&component, row) in tray
                    .iter()
                    .skip(crate::num::index(self.tray_offset))
                    .zip(0..4)
                {
                    let position = [config.tray_x * 10 + 10, config.tray_y * 10 + row * 30];
                    let size = render::sprite_size(
                        assets,
                        machine.descriptors[component].bitmap + assets.general_count,
                    )?;
                    if hit(*mouse, position, [size[0].min(40), size[1].min(20)]) {
                        self.held = component_id(component);
                        break;
                    }
                }
                if self.held == i32::from(WIRE_ITEM) {
                    machine.remaining_wires = machine.remaining_wires.wrapping_sub(1);
                }
                if self.held == i32::from(BELT_ITEM) {
                    machine.remaining_belts = machine.remaining_belts.wrapping_sub(1);
                }
            }
        }
        if buttons & 2 != 0 {
            self.cancel(machine);
        }
        Ok(start)
    }

    fn drag(&self, assets: &Assets, machine: &mut Machine, mouse: [i32; 2]) -> bool {
        if self.held < 0 {
            return false;
        }
        let held = crate::num::index(self.held);
        let bias = if held == usize::from(PEG_ITEM) { 5 } else { 0 };
        let grid = mouse.map(|value| value.wrapping_add(bias) / 10);
        let config = &assets.program.configuration;
        if grid[0] < config.left
            || grid[0] >= config.right
            || grid[1] < config.top
            || grid[1] >= config.bottom
        {
            machine.positions[held] = mouse;
            return false;
        }
        machine.positions[held] = grid.map(|value| value.wrapping_mul(10));
        grid[0].wrapping_add(machine.descriptors[held].width_cells) <= config.right
            && grid[1].wrapping_add(machine.descriptors[held].height_cells) <= config.bottom
    }

    fn cells(&self, machine: &Machine) -> Result<Vec<usize>> {
        let held = crate::num::index(self.held);
        let [x, y] = machine.positions[held].map(|value| value / 10);
        let descriptor = machine.descriptors[held];
        let mut cells = Vec::new();
        for column in x..x.wrapping_add(descriptor.width_cells) {
            for row in y..y.wrapping_add(descriptor.height_cells) {
                let offset = column.wrapping_mul(20).wrapping_add(row);
                if !(0..640).contains(&offset) {
                    return Err(Error::format("mplay placement exceeds the occupancy table"));
                }
                cells.push(crate::num::index(offset));
            }
        }
        Ok(cells)
    }

    fn occupancy(&self, machine: &mut Machine, set: bool) -> Result<()> {
        for index in self.cells(machine)? {
            machine.layout.occupancy[index] = u8::from(set);
        }
        Ok(())
    }

    fn place(&mut self, machine: &mut Machine) -> Result<()> {
        if self.held == i32::from(WIRE_ITEM) || self.held == i32::from(BELT_ITEM) {
            return Ok(());
        }
        let cells = self.cells(machine)?;
        if cells
            .iter()
            .any(|&index| machine.layout.occupancy[index] != 0)
        {
            return Ok(());
        }
        for index in cells {
            machine.layout.occupancy[index] = 1;
        }
        if self.held == i32::from(PEG_ITEM) && self.pegs.len() < 1024 {
            self.pegs.push(
                machine.positions[usize::from(PEG_ITEM)]
                    .map(|value| crate::num::low_byte(value / 10)),
            );
        }
        self.held = -1;
        Ok(())
    }

    fn cancel(&mut self, machine: &mut Machine) {
        if self.belt_active != 0 {
            self.belt_active = 0;
            machine.layout.belts.pop();
            machine.remaining_belts = machine.remaining_belts.wrapping_add(1);
        }
        if self.wire_active != 0 {
            self.wire_active = 0;
            machine.layout.wires.pop();
            machine.remaining_wires = machine.remaining_wires.wrapping_add(1);
        }
        if self.held == i32::from(WIRE_ITEM) {
            machine.remaining_wires = machine.remaining_wires.wrapping_add(1);
        }
        if self.held == i32::from(BELT_ITEM) {
            machine.remaining_belts = machine.remaining_belts.wrapping_add(1);
        }
        if self.held >= 0 {
            let held = crate::num::wrap_i16(self.held);
            let old_wires = machine.layout.wires.len();
            machine
                .layout
                .wires
                .retain(|wire| !wire.components.contains(&held));
            machine.remaining_wires = machine
                .remaining_wires
                .wrapping_add(crate::num::count(old_wires - machine.layout.wires.len()));
            let old_belts = machine.layout.belts.len();
            machine
                .layout
                .belts
                .retain(|belt| !belt.components.contains(&held));
            machine.remaining_belts = machine
                .remaining_belts
                .wrapping_add(crate::num::count(old_belts - machine.layout.belts.len()));
            machine.positions[crate::num::index(self.held)] = [-1; 2];
            self.held = -1;
        }
    }
}

fn hit([x, y]: [i32; 2], [left, top]: [i32; 2], [width, height]: [i32; 2]) -> bool {
    x >= left && x < left.wrapping_add(width) && y >= top && y < top.wrapping_add(height)
}
fn near([x, y]: [i32; 2], [cx, cy]: [i32; 2], radius: i32) -> bool {
    x >= cx.wrapping_sub(radius)
        && x <= cx.wrapping_add(radius)
        && y >= cy.wrapping_sub(radius)
        && y <= cy.wrapping_add(radius)
}

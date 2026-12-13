//! MPLAY column-major blits and connection drawing, 0x10F90..0x1148E.

use super::assets::Assets;
use super::vm::{Effect, Machine};
use crate::video::Framebuffer;
use crate::{Error, Result};

pub(super) fn sprite_size(assets: &Assets, bitmap: i32) -> Result<[i32; 2]> {
    let sprite = assets
        .sprites
        .get(
            usize::try_from(bitmap)
                .map_err(|_| Error::format(format!("MPLAY bitmap out of range: {bitmap}")))?,
        )
        .ok_or_else(|| Error::format(format!("MPLAY bitmap out of range: {bitmap}")))?;
    Ok([
        i32::from(sprite.header.width),
        i32::from(sprite.header.height),
    ])
}

pub(super) fn sprite(
    frame: &mut Framebuffer,
    assets: &Assets,
    bitmap: i32,
    [x, y]: [i32; 2],
    bounds: [i32; 2],
) -> Result<()> {
    let image = assets
        .sprites
        .get(
            usize::try_from(bitmap)
                .map_err(|_| Error::format(format!("MPLAY bitmap out of range: {bitmap}")))?,
        )
        .ok_or_else(|| Error::format(format!("MPLAY bitmap out of range: {bitmap}")))?
        .image();
    let width = i32::from(image.header.width).min(bounds[0]).min(320 - x);
    let height = i32::from(image.header.height).min(bounds[1]).min(200 - y);
    for column in (0..image.header.width).take_while(|&column| i32::from(column) < width) {
        for row in (0..image.header.height).take_while(|&row| i32::from(row) < height) {
            let color = image.pixel(column, row);
            if color != 0 {
                frame.put(x + i32::from(column), y + i32::from(row), color);
            }
        }
    }
    Ok(())
}

pub(super) fn component(
    frame: &mut Framebuffer,
    assets: &Assets,
    bitmap: i32,
    position: [i32; 2],
) -> Result<()> {
    sprite(
        frame,
        assets,
        assets.general_count.wrapping_add(bitmap),
        position,
        [320, 200],
    )
}

pub(super) fn effects(frame: &mut Framebuffer, assets: &Assets, effects: &[Effect]) -> Result<()> {
    for &effect in effects {
        if let Effect::Draw {
            bitmap, position, ..
        } = effect
        {
            component(frame, assets, bitmap, position)?;
        }
    }
    Ok(())
}

/// 0x10F90 rejects out-of-screen endpoints, advances before plotting, and draws
/// exactly max(abs(dx), abs(dy)) pixels. Coincident endpoints draw nothing.
pub(super) fn line(frame: &mut Framebuffer, start: [i32; 2], end: [i32; 2], color: u8) {
    if !super::vm::visible(start) || !super::vm::visible(end) {
        return;
    }
    let delta = [end[0] - start[0], end[1] - start[1]];
    let signs = delta.map(i32::signum);
    let absolute = delta.map(i32::abs);
    let (major, minor, straight) = if absolute[0] > absolute[1] {
        (absolute[0], absolute[1], [signs[0], 0])
    } else {
        (absolute[1], absolute[0], [0, signs[1]])
    };
    let mut error = major / 2;
    let mut point = start;
    for _ in 0..major {
        error += minor;
        let step = if error < major {
            straight
        } else {
            error -= major;
            signs
        };
        point[0] += step[0];
        point[1] += step[1];
        frame.put(point[0], point[1], color);
    }
}

pub(super) enum Endpoint {
    Missing,
    Hidden,
    Point([i32; 2]),
}

pub(super) fn endpoint(
    machine: &Machine,
    component: i16,
    connector: i8,
    belt: bool,
) -> Result<Endpoint> {
    if component < 0 || !(0..4).contains(&connector) {
        return Ok(Endpoint::Missing);
    }
    let component = crate::num::index(i32::from(component));
    let [x, y] = *machine
        .positions
        .get(component)
        .ok_or_else(|| Error::format("mplay connection component outside the table"))?;
    if x < 0 || y < 0 {
        return Ok(Endpoint::Missing);
    }
    let descriptor = machine.descriptors[component];
    let [dx, dy] = if belt {
        descriptor.belt_connectors
    } else {
        descriptor.wire_connectors
    }[crate::num::index(i32::from(connector))];
    if dx < 0 || dy < 0 {
        return Ok(Endpoint::Hidden);
    }
    Ok(Endpoint::Point([
        x.wrapping_add(i32::from(dx)),
        y.wrapping_add(i32::from(dy)),
    ]))
}

pub(super) fn connections(
    frame: &mut Framebuffer,
    assets: &Assets,
    machine: &Machine,
    mouse: [i32; 2],
    pegs: &[[u8; 2]],
) -> Result<()> {
    for wire in &machine.layout.wires {
        let Endpoint::Point(mut start) =
            endpoint(machine, wire.components[0], wire.connectors[0], false)?
        else {
            continue;
        };
        let end = match endpoint(machine, wire.components[1], wire.connectors[1], false)? {
            Endpoint::Point(point) => point,
            Endpoint::Missing => mouse,
            Endpoint::Hidden => continue,
        };
        for waypoint in wire.waypoints {
            let point = waypoint.map(|value| i32::from(value) * 10 + 5);
            if point[0] >= 0 && point[1] >= 0 {
                line(frame, start, point, 0);
                start = point;
            }
        }
        line(frame, start, end, 0);
    }
    for belt in &machine.layout.belts {
        let Endpoint::Point(start) =
            endpoint(machine, belt.components[0], belt.connectors[0], true)?
        else {
            continue;
        };
        let end = match endpoint(machine, belt.components[1], belt.connectors[1], true)? {
            Endpoint::Point(point) => point,
            Endpoint::Missing => mouse,
            Endpoint::Hidden => continue,
        };
        let delta = [end[0].wrapping_sub(start[0]), end[1].wrapping_sub(start[1])];
        let absolute = delta.map(i32::wrapping_abs);
        if absolute == [0, 0] {
            continue;
        }
        if absolute.iter().any(|&value| value < 0) {
            return Err(Error::format("mplay belt slope exceeds the signed range"));
        }
        let [horizontal, vertical] = if absolute[0] >= absolute[1] {
            let index = absolute[1].wrapping_mul(16) / absolute[0];
            let [major, minor] = *assets
                .belt_offsets
                .get(
                    usize::try_from(index)
                        .map_err(|_| Error::format("MPLAY belt slope table out of range"))?,
                )
                .ok_or_else(|| Error::format("MPLAY belt slope table out of range"))?;
            [minor, major]
        } else {
            let index = absolute[0].wrapping_mul(16) / absolute[1];
            *assets
                .belt_offsets
                .get(
                    usize::try_from(index)
                        .map_err(|_| Error::format("MPLAY belt slope table out of range"))?,
                )
                .ok_or_else(|| Error::format("MPLAY belt slope table out of range"))?
        };
        let dx = -horizontal * if delta[0] < 0 { -1 } else { 1 };
        let dy = vertical * if delta[1] < 0 { -1 } else { 1 };
        let first_start = [start[0].wrapping_add(dx), start[1].wrapping_add(dy)];
        let second_start = [start[0].wrapping_sub(dx), start[1].wrapping_sub(dy)];
        let first_end = [end[0].wrapping_add(dx), end[1].wrapping_add(dy)];
        let second_end = [end[0].wrapping_sub(dx), end[1].wrapping_sub(dy)];
        if belt.crossed == 0 {
            line(frame, first_start, first_end, 0);
            line(frame, second_start, second_end, 0);
        } else {
            line(frame, first_start, second_end, 0);
            line(frame, second_start, first_end, 0);
        }
    }
    for point in pegs {
        sprite(
            frame,
            assets,
            assets.general_count - 2,
            point.map(|value| i32::from(value) * 10),
            [320, 200],
        )?;
    }
    Ok(())
}

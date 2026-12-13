//! Polygon hit testing at `0x12140`; mutable table copies live on `Game`.

pub(crate) use motionvm_adgames_formats::executable::overlay::{
    Hotspot, LocObject, OBJ_PER_LOC, Overlay, Polygon, SLOTS, SpriteType, WalkRec, load_hotspots,
    load_objects, load_types, load_walk,
};
#[cfg(test)]
pub(crate) use motionvm_adgames_formats::executable::overlay::{WALK_BASE, WALK_STRIDE};

/// Even-odd hit-test `0x12140`. Horizontal edges never hit.
/// `x_int = x_lo + (x_hi-x_lo) * (mouse_y-y_lo) / (y_hi-y_lo)` as signed 32-bit.
pub(crate) fn hit_polygon(poly: &Polygon, mx: i32, my: i32) -> bool {
    let n = poly.verts.len();
    if n < 3 {
        return false;
    }
    let mut xs = Vec::new();
    for i in 0..n {
        let (x0, y0) = poly.verts[i];
        let (x1, y1) = poly.verts[(i + 1) % n];
        let (x_lo, y_lo, x_hi, y_hi) = if y0 <= y1 {
            (i32::from(x0), i32::from(y0), i32::from(x1), i32::from(y1))
        } else {
            (i32::from(x1), i32::from(y1), i32::from(x0), i32::from(y0))
        };
        if y_lo == y_hi {
            continue;
        }
        if my < y_lo || my >= y_hi {
            continue;
        }
        let den = y_hi - y_lo;
        let x_int = x_lo + (x_hi - x_lo) * (my - y_lo) / den;
        xs.push(x_int);
    }
    xs.sort_unstable();
    let mut hit = false;
    let mut i = 0;
    while i + 1 < xs.len() {
        if xs[i] <= mx && mx <= xs[i + 1] {
            hit = !hit;
        }
        i += 2;
    }
    hit
}

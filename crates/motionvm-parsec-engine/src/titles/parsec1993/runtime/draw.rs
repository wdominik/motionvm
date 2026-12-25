//! Drawing on rows of pixels: the routines of segment `1383h`, each on
//! the pixels it is handed.
//!
//! The original's routines write through a far pointer, whose offset
//! turns over at its segment's end. Here a routine is handed the pixels
//! from the surface's first on, and what would lie past them is not
//! drawn; a place is a word counted from that first pixel, which turns
//! over as the offset does. An image is handed in alike, and what would
//! lie past its bytes reads as zero.

/// `1383h:0174h(color)` (`0x139A4`–`0x139C9`): fills the surface with the
/// low byte of `color`, as many bytes as the low word of width times
/// height says.
pub(crate) fn clear(pixels: &mut [u8], width: u16, height: u16, color: u16) {
    let count = usize::from(width.wrapping_mul(height)).min(pixels.len());
    let [color, _] = color.to_le_bytes();
    pixels[..count].fill(color);
}

/// `1383h:004Ch(x, y, image)` (`0x1387C`–`0x138B5`): copies an image to
/// a surface of `pitch` bytes a row, its corner at `x`, `y`. The image is
/// a word of width, a word of height and its rows; nothing is cut off,
/// and a zero height stands for 65,536 rows.
pub(crate) fn image(pixels: &mut [u8], pitch: u16, x: u16, y: u16, image: &[u8]) {
    let word = |at: usize| match image.get(at..at + 2) {
        Some(&[low, high]) => u16::from_le_bytes([low, high]),
        _ => 0,
    };
    let width = word(0);
    let mut rows = word(2);
    let mut to = y.wrapping_mul(pitch).wrapping_add(x); // 0x13882
    let mut from = 4u16;
    loop {
        for _ in 0..width {
            let b = image.get(usize::from(from)).copied().unwrap_or(0);
            if let Some(pixel) = pixels.get_mut(usize::from(to)) {
                *pixel = b;
            }
            (from, to) = (from.wrapping_add(1), to.wrapping_add(1));
        }
        to = to.wrapping_add(pitch.wrapping_sub(width));
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            break;
        }
    }
}

/// `1383h:0086h(x, y, image, from_x, from_y, width, height)`
/// (`0x138B6`–`0x13904`): copies a part of an image to a surface of
/// `pitch` bytes a row, its corner at `at`: `size.0` bytes of each of
/// `size.1` rows, from the image's column `from.0` and row `from.1` on,
/// to the same number of rows of the surface. The image is a word of
/// width, a word of height and its rows; nothing is cut off or held
/// against the image's size, and a zero height stands for 65,536 rows.
pub(crate) fn part(
    pixels: &mut [u8],
    pitch: u16,
    at: (u16, u16),
    image: &[u8],
    from: (u16, u16),
    size: (u16, u16),
) {
    let across = match image.get(..2) {
        Some(&[low, high]) => u16::from_le_bytes([low, high]),
        _ => 0,
    };
    let (width, mut rows) = size;
    let mut to = at.1.wrapping_mul(pitch).wrapping_add(at.0); // 0x138BD
    let mut src = 4u16
        .wrapping_add(from.0)
        .wrapping_add(from.1.wrapping_mul(across)); // 0x138D9
    loop {
        for _ in 0..width {
            let b = image.get(usize::from(src)).copied().unwrap_or(0);
            if let Some(pixel) = pixels.get_mut(usize::from(to)) {
                *pixel = b;
            }
            (src, to) = (src.wrapping_add(1), to.wrapping_add(1));
        }
        to = to.wrapping_add(pitch.wrapping_sub(width));
        src = src.wrapping_add(across.wrapping_sub(width));
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            break;
        }
    }
}

/// `1383h:00D6h(x, y, width, height, color)` (`0x13906`–`0x1393D`): fills
/// a rectangle of a surface of `pitch` bytes a row with the low byte of
/// `color`; nothing is cut off, and a zero height stands for 65,536
/// rows. Returns that byte in both halves of the word.
pub(crate) fn fill(
    pixels: &mut [u8],
    pitch: u16,
    (x, y): (u16, u16),
    (width, height): (u16, u16),
    color: u16,
) -> u16 {
    let [color, _] = color.to_le_bytes();
    let mut to = y.wrapping_mul(pitch).wrapping_add(x); // 0x1390B
    let mut rows = height;
    loop {
        for _ in 0..width {
            if let Some(pixel) = pixels.get_mut(usize::from(to)) {
                *pixel = color;
            }
            to = to.wrapping_add(1);
        }
        to = to.wrapping_add(pitch.wrapping_sub(width));
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            break;
        }
    }
    u16::from_le_bytes([color, color])
}

/// `1383h:01AAh(x, y, length, color)` (`0x139DA`–`0x13A09`): a line of
/// `length` pixels to the right from `x`, `y`, in the low byte of
/// `color`; nothing is cut off.
pub(crate) fn across(pixels: &mut [u8], pitch: u16, (x, y): (u16, u16), length: u16, color: u16) {
    let [color, _] = color.to_le_bytes();
    let mut to = y.wrapping_mul(pitch).wrapping_add(x); // 0x139DD
    for _ in 0..length {
        if let Some(pixel) = pixels.get_mut(usize::from(to)) {
            *pixel = color;
        }
        to = to.wrapping_add(1);
    }
}

/// `1383h:01DAh(x, y, length, color)` (`0x13A0A`–`0x13A33`): a line of
/// `length` pixels down from `x`, `y`, in the low byte of `color`;
/// nothing is cut off, and a zero length stands for 65,536 pixels.
pub(crate) fn down(pixels: &mut [u8], pitch: u16, (x, y): (u16, u16), length: u16, color: u16) {
    let [color, _] = color.to_le_bytes();
    let mut to = y.wrapping_mul(pitch).wrapping_add(x); // 0x13A0E
    let mut left = length;
    loop {
        if let Some(pixel) = pixels.get_mut(usize::from(to)) {
            *pixel = color;
        }
        to = to.wrapping_add(pitch);
        left = left.wrapping_sub(1);
        if left == 0 {
            break;
        }
    }
}

/// `1383h:02E2h(x, y, width, height, first, second)`
/// (`0x13B12`–`0x13B4C`): fills a rectangle with the low bytes of two
/// colors in turn. A row begins with one of them, the top row with
/// `first`, and the row below it with the other; nothing is cut off, and
/// a zero height stands for 65,536 rows.
pub(crate) fn checker(
    pixels: &mut [u8],
    pitch: u16,
    (x, y): (u16, u16),
    (width, height): (u16, u16),
    (first, second): (u16, u16),
) {
    let mut pair = [first.to_le_bytes()[0], second.to_le_bytes()[0]];
    let mut to = y.wrapping_mul(pitch).wrapping_add(x); // 0x13B17
    let mut rows = height;
    loop {
        for column in 0..width {
            if let Some(pixel) = pixels.get_mut(usize::from(to)) {
                *pixel = pair[usize::from(column & 1)];
            }
            to = to.wrapping_add(1);
        }
        to = to.wrapping_add(pitch.wrapping_sub(width));
        pair.swap(0, 1); // 0x13B45
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            break;
        }
    }
}

/// A place on a surface and the pixels written from it on.
struct Pen<'a> {
    pixels: &'a mut [u8],
    to: u16,
}

impl Pen<'_> {
    /// Stores a pixel at the place.
    fn put(&mut self, color: u8) {
        if let Some(pixel) = self.pixels.get_mut(usize::from(self.to)) {
            *pixel = color;
        }
    }

    /// Stores a pixel and moves the place by `step` (`stosb`, and what is
    /// added to `DI` after it).
    fn dot(&mut self, color: u8, step: u16) {
        self.put(color);
        self.to = self.to.wrapping_add(step);
    }

    /// `count` pixels, the place moved by `step` after each; none for a
    /// count of zero (`rep stosb`).
    fn run(&mut self, color: u8, count: u16, step: u16) {
        for _ in 0..count {
            self.dot(color, step);
        }
    }

    /// `count` pixels, the place moved by `step` after each; 65,536 for a
    /// count of zero (`loop`, `dec` and `jne`).
    fn edge(&mut self, color: u8, count: u16, step: u16) {
        let mut left = count;
        loop {
            self.dot(color, step);
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
    }
}

/// `1383h:010Eh(x, y, width, height, pattern, count)`
/// (`0x1393E`–`0x139A3`): `count` frames one inside the other, the
/// outermost with its corner at `x`, `y`. The eight bytes of `pattern`
/// are the colors of a frame's parts, clockwise: the left upper corner,
/// the upper side, the right upper corner, the right side, the right
/// lower corner, the lower side, the left lower corner and the left side.
/// Nothing is cut off; a side is two shorter than the frame, and a right
/// or left side of no length stands for 65,536 pixels, as a count of
/// zero does for as many frames.
pub(crate) fn frame(
    pixels: &mut [u8],
    pitch: u16,
    (x, y): (u16, u16),
    (width, height): (u16, u16),
    pattern: [u8; 8],
    count: u16,
) {
    let [
        corner,
        upper,
        right_upper,
        right,
        right_lower,
        lower,
        left_lower,
        left,
    ] = pattern;
    let mut pen = Pen {
        pixels,
        to: y.wrapping_mul(pitch).wrapping_add(x), // 0x13945
    };
    let (mut across, mut down) = (width, height);
    let mut frames = count;
    let back = 1u16.wrapping_neg();
    loop {
        across = across.wrapping_sub(2);
        down = down.wrapping_sub(2);
        pen.dot(corner, 1);
        pen.run(upper, across, 1);
        pen.dot(right_upper, pitch); // 0x13970
        pen.edge(right, down, pitch);
        pen.dot(right_lower, back); // 0x1397E
        pen.run(lower, across, back);
        pen.dot(left_lower, pitch.wrapping_neg()); // 0x13987
        pen.edge(left, down, pitch.wrapping_neg());
        pen.to = pen.to.wrapping_add(pitch.wrapping_add(1)); // 0x13996
        frames = frames.wrapping_sub(1);
        if frames == 0 {
            break;
        }
    }
}

/// `1383h:031Eh(x, y, width, height, color)` (`0x13B4E`–`0x13B8F`): the
/// outline of a rectangle, one pixel wide, in the low byte of `color`.
/// Nothing is cut off; the upper and the lower side are two pixels and
/// `width` less two more, and a height of two stands for 65,536 rows
/// between them.
pub(crate) fn outline(
    pixels: &mut [u8],
    pitch: u16,
    (x, y): (u16, u16),
    (width, height): (u16, u16),
    color: u16,
) {
    let [color, _] = color.to_le_bytes();
    let mut pen = Pen {
        pixels,
        to: y.wrapping_mul(pitch).wrapping_add(x), // 0x13B53
    };
    let gap = pitch.wrapping_sub(width);
    let inner = width.wrapping_sub(2);
    pen.dot(color, 1);
    pen.run(color, inner, 1);
    pen.dot(color, gap.wrapping_add(1)); // 0x13B7B
    let mut rows = height.wrapping_sub(2);
    loop {
        pen.dot(color, inner.wrapping_add(1)); // 0x13B7E
        pen.dot(color, gap.wrapping_add(1));
        rows = rows.wrapping_sub(1);
        if rows == 0 {
            break;
        }
    }
    pen.dot(color, 1); // 0x13B87
    pen.run(color, inner, 1);
    pen.put(color);
}

//! The window icon, drawn in code: a snake on a dark tile, eating an apple.

use macroquad::miniquad::conf::Icon;

use crate::view::theme::{C_BG, C_FOOD, C_HEAD, C_TAIL};

/// Points on the snake's centre line, in tile units (0 to 1).
const BODY: [(f32, f32); 3] = [(0.25, 0.75), (0.25, 0.35), (0.62, 0.35)];
const APPLE: (f32, f32) = (0.76, 0.72);

/// The three sizes Windows asks for: 16, 32 and 64 pixels.
pub fn icon() -> Icon {
    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];
    small.copy_from_slice(&render(16));
    medium.copy_from_slice(&render(32));
    big.copy_from_slice(&render(64));
    Icon { small, medium, big }
}

/// RGBA pixels, row by row from the top. Outside the rounded tile the alpha is 0.
fn render(size: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let p = (
                (x as f32 + 0.5) / size as f32,
                (y as f32 + 0.5) / size as f32,
            );
            let rgba = pixel(p);
            out.extend_from_slice(&rgba);
        }
    }
    out
}

fn pixel(p: (f32, f32)) -> [u8; 4] {
    if !in_tile(p) {
        return [0, 0, 0, 0];
    }
    let mut col = bytes(C_BG);
    if distance_to_body(p) <= 0.075 {
        let t = ((p.0 - 0.25) / 0.37).clamp(0.0, 1.0);
        col = bytes(mix(C_TAIL, C_HEAD, t));
    }
    let (ax, ay) = APPLE;
    if (p.0 - ax).hypot(p.1 - ay) <= 0.11 {
        col = bytes(C_FOOD);
    }
    [col[0], col[1], col[2], 255]
}

/// A square with its corners rounded by 0.22 of the tile.
fn in_tile(p: (f32, f32)) -> bool {
    const R: f32 = 0.22;
    let (x, y) = p;
    let cx = x.clamp(R, 1.0 - R);
    let cy = y.clamp(R, 1.0 - R);
    (x - cx).hypot(y - cy) <= R
}

fn distance_to_body(p: (f32, f32)) -> f32 {
    BODY.windows(2)
        .map(|w| distance_to_segment(p, w[0], w[1]))
        .fold(f32::MAX, f32::min)
}

fn distance_to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (abx, aby) = (b.0 - a.0, b.1 - a.1);
    let len2 = abx * abx + aby * aby;
    let t = (((p.0 - a.0) * abx + (p.1 - a.1) * aby) / len2).clamp(0.0, 1.0);
    (p.0 - (a.0 + abx * t)).hypot(p.1 - (a.1 + aby * t))
}

fn mix(
    a: macroquad::prelude::Color,
    b: macroquad::prelude::Color,
    t: f32,
) -> macroquad::prelude::Color {
    macroquad::prelude::Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}

fn bytes(c: macroquad::prelude::Color) -> [u8; 4] {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
        255,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_the_three_icons() {
        let i = icon();
        assert_eq!(i.small.len(), 16 * 16 * 4);
        assert_eq!(i.medium.len(), 32 * 32 * 4);
        assert_eq!(i.big.len(), 64 * 64 * 4);
    }

    #[test]
    fn corners_are_transparent_and_the_centre_is_opaque() {
        let px = render(32);
        assert_eq!(px[3], 0, "top-left corner");
        let centre = (16 * 32 + 16) * 4;
        assert_eq!(px[centre + 3], 255);
    }
}

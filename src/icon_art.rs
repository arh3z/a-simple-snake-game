//! The icon's drawing: a snake on a dark tile, eating an apple.
//!
//! No macroquad here: `build.rs` compiles this same file to make the `.ico` of `snake.exe`.

/// Colours as red, green and blue from 0 to 1. A test in `icon.rs` keeps them equal to the theme.
pub const BG: [f32; 3] = [0.043, 0.055, 0.071];
pub const HEAD: [f32; 3] = [0.55, 0.98, 0.68];
pub const TAIL: [f32; 3] = [0.10, 0.48, 0.29];
pub const FOOD: [f32; 3] = [0.95, 0.25, 0.29];

/// Points on the snake's centre line, in tile units (0 to 1).
const BODY: [(f32, f32); 3] = [(0.25, 0.75), (0.25, 0.35), (0.62, 0.35)];
const APPLE: (f32, f32) = (0.76, 0.72);

/// RGBA pixels, row by row from the top. Outside the rounded tile the alpha is 0.
pub fn render(size: usize) -> Vec<u8> {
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
    let mut col = bytes(BG);
    if distance_to_body(p) <= 0.075 {
        let t = ((p.0 - 0.25) / 0.37).clamp(0.0, 1.0);
        col = bytes(mix(TAIL, HEAD, t));
    }
    let (ax, ay) = APPLE;
    if (p.0 - ax).hypot(p.1 - ay) <= 0.11 {
        col = bytes(FOOD);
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

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn bytes(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v * 255.0).round() as u8)
}

//! Colours and measurements. Nothing here changes game state.

use macroquad::prelude::*;
use snake_core::Cell;

pub const GRID_W: i32 = 20;
pub const GRID_H: i32 = 20;
pub const CELL: f32 = 30.0;
pub const BOARD_X: f32 = 30.0;
pub const BOARD_Y: f32 = 100.0;
pub const WIN_W: i32 = 660;
pub const WIN_H: i32 = 760;

pub const C_BG: Color = Color {
    r: 0.043,
    g: 0.055,
    b: 0.071,
    a: 1.0,
};
pub const C_PANEL: Color = Color {
    r: 0.067,
    g: 0.086,
    b: 0.106,
    a: 1.0,
};
pub const C_PANEL_HI: Color = Color {
    r: 0.082,
    g: 0.106,
    b: 0.129,
    a: 1.0,
};
pub const C_BOARD: Color = Color {
    r: 0.052,
    g: 0.066,
    b: 0.082,
    a: 1.0,
};
pub const C_GRID: Color = Color {
    r: 0.095,
    g: 0.120,
    b: 0.148,
    a: 1.0,
};
pub const C_GRID_MAJOR: Color = Color {
    r: 0.125,
    g: 0.160,
    b: 0.195,
    a: 1.0,
};
pub const C_BORDER: Color = Color {
    r: 0.16,
    g: 0.22,
    b: 0.27,
    a: 1.0,
};
pub const C_TEXT: Color = Color {
    r: 0.91,
    g: 0.95,
    b: 0.97,
    a: 1.0,
};
pub const C_DIM: Color = Color {
    r: 0.52,
    g: 0.60,
    b: 0.67,
    a: 1.0,
};
pub const C_ACCENT: Color = Color {
    r: 0.42,
    g: 0.94,
    b: 0.60,
    a: 1.0,
};
pub const C_HEAD: Color = Color {
    r: 0.55,
    g: 0.98,
    b: 0.68,
    a: 1.0,
};
pub const C_TAIL: Color = Color {
    r: 0.10,
    g: 0.48,
    b: 0.29,
    a: 1.0,
};
pub const C_FOOD: Color = Color {
    r: 0.95,
    g: 0.25,
    b: 0.29,
    a: 1.0,
};
pub const C_FOOD_HI: Color = Color {
    r: 1.0,
    g: 0.66,
    b: 0.66,
    a: 0.85,
};
pub const C_GOLD: Color = Color {
    r: 1.0,
    g: 0.82,
    b: 0.35,
    a: 1.0,
};
pub const C_STEM: Color = Color {
    r: 0.48,
    g: 0.32,
    b: 0.17,
    a: 1.0,
};
pub const C_DARK: Color = Color {
    r: 0.015,
    g: 0.022,
    b: 0.030,
    a: 0.78,
};

/// Centre of a board cell, in screen pixels.
pub fn cell_center(c: Cell) -> Vec2 {
    vec2(
        BOARD_X + (c.x as f32 + 0.5) * CELL,
        BOARD_Y + (c.y as f32 + 0.5) * CELL,
    )
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub fn text_center(text: &str, y: f32, size: f32, color: Color) {
    let w = measure_text(text, None, size as u16, 1.0).width;
    draw_label(text, (WIN_W as f32 - w) * 0.5, y, size, color);
}

/// The camera that maps logical pixels (`WIN_W` x `WIN_H`) onto the window, whatever its size.
pub fn camera() -> Camera2D {
    Camera2D {
        target: vec2(WIN_W as f32 / 2.0, WIN_H as f32 / 2.0),
        zoom: vec2(2.0 / WIN_W as f32, 2.0 / WIN_H as f32),
        ..Default::default()
    }
}

/// Text in logical pixels. `camera_font_scale` keeps the glyphs sharp when the window is scaled.
pub fn draw_label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let (font_size, font_scale, font_scale_aspect) = camera_font_scale(size);
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font_size,
            font_scale,
            font_scale_aspect,
            color,
            ..Default::default()
        },
    );
}

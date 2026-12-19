//! The board: frame, grid, apple, particles and snake.

use macroquad::prelude::*;
use snake_core::Cell;

use super::snake;
use super::theme::*;
use crate::app::App;

pub fn draw(app: &App) {
    let bw = GRID_W as f32 * CELL;
    let bh = GRID_H as f32 * CELL;

    // Drop shadow + frame + playfield
    draw_rectangle(
        BOARD_X - 2.0,
        BOARD_Y + 2.0,
        bw + 28.0,
        bh + 28.0,
        Color::new(0.0, 0.0, 0.0, 0.30),
    );
    draw_rectangle(BOARD_X - 8.0, BOARD_Y - 8.0, bw + 16.0, bh + 16.0, C_PANEL);
    draw_rectangle(BOARD_X, BOARD_Y, bw, bh, C_BOARD);

    for x in 1..GRID_W {
        let px = BOARD_X + x as f32 * CELL;
        let col = if x % 5 == 0 { C_GRID_MAJOR } else { C_GRID };
        draw_line(px, BOARD_Y, px, BOARD_Y + bh, 1.0, col);
    }
    for y in 1..GRID_H {
        let py = BOARD_Y + y as f32 * CELL;
        let col = if y % 5 == 0 { C_GRID_MAJOR } else { C_GRID };
        draw_line(BOARD_X, py, BOARD_X + bw, py, 1.0, col);
    }
    draw_rectangle_lines(
        BOARD_X - 8.0,
        BOARD_Y - 8.0,
        bw + 16.0,
        bh + 16.0,
        2.0,
        C_BORDER,
    );

    draw_food(app);
    for p in &app.fx.particles {
        let a = (p.life / p.max_life).clamp(0.0, 1.0);
        let c = Color::new(p.color.r, p.color.g, p.color.b, p.color.a * a);
        draw_circle(p.pos.x, p.pos.y, p.radius * (0.45 + 0.55 * a), c);
    }
    snake::draw(app);
}

fn draw_food(app: &App) {
    let c = cell_center(app.world.food().unwrap_or(Cell::new(0, 0)));
    let pulse = 1.0 + 0.06 * (app.world_time * 6.0).sin();
    let r = 9.5 * pulse;
    // soft glow
    draw_circle(c.x, c.y, r + 5.0, Color::new(0.95, 0.25, 0.29, 0.10));
    // apple
    draw_circle(c.x, c.y, r, C_FOOD);
    draw_circle(c.x - r * 0.30, c.y - r * 0.30, r * 0.28, C_FOOD_HI);
    // stem + leaf
    draw_line(c.x, c.y - r + 1.0, c.x + 2.0, c.y - r - 5.0, 2.0, C_STEM);
    draw_circle(c.x + 5.0, c.y - r - 3.0, 3.2, C_ACCENT);
}

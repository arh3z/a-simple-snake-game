//! Title, pause, game-over and win screens, drawn over the dimmed board.

use macroquad::prelude::*;
use snake_core::{Death, Status};

use super::theme::*;
use crate::app::App;

/// Blinking colour for prompts. Uses the app's time, so it stops while paused.
fn blink_color(app: &App, base: Color) -> Color {
    let a = 0.45 + 0.55 * (app.time * 4.0).sin().abs();
    Color::new(base.r, base.g, base.b, base.a * a)
}

fn overlay_panel(pw: f32, ph: f32) -> (f32, f32) {
    draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, C_DARK);
    let px = (WIN_W as f32 - pw) * 0.5;
    let py = (WIN_H as f32 - ph) * 0.5;
    draw_rectangle(px + 4.0, py + 5.0, pw, ph, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(px, py, pw, ph, C_PANEL_HI);
    draw_rectangle_lines(px, py, pw, ph, 2.0, C_BORDER);
    (px, py)
}

pub fn title(app: &App) {
    draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, C_DARK);
    text_center("SNAKE", 339.0, 86.0, Color::new(0.04, 0.22, 0.12, 0.95));
    text_center("SNAKE", 334.0, 86.0, C_ACCENT);
    text_center("EAT. GROW. DON'T BITE YOURSELF.", 382.0, 17.0, C_TEXT);
    let c = blink_color(app, C_TEXT);
    text_center("PRESS ENTER OR AN ARROW KEY TO START", 474.0, 20.0, c);
    text_center("ARROWS / WASD TO STEER", 510.0, 15.0, C_DIM);
    text_center(
        "EAT THE APPLE, GROW LONGER, AVOID WALLS AND YOURSELF",
        566.0,
        14.0,
        C_DIM,
    );
}

pub fn pause(app: &App) {
    let (_, py) = overlay_panel(420.0, 220.0);
    text_center("PAUSED", py + 82.0, 48.0, C_GOLD);
    text_center(
        &format!(
            "SCORE {}   LENGTH {}",
            app.world.score(),
            app.world.snake().len()
        ),
        py + 122.0,
        18.0,
        C_TEXT,
    );
    let c = blink_color(app, C_TEXT);
    text_center("PRESS P TO RESUME", py + 170.0, 19.0, c);
}

pub fn game_over(app: &App) {
    let (_, py) = overlay_panel(440.0, 290.0);
    text_center(
        "GAME OVER",
        py + 76.0,
        50.0,
        Color::new(1.0, 0.45, 0.48, 1.0),
    );
    let reason = match app.world.status() {
        Status::Dead(Death::Wall) => "YOU HIT THE WALL",
        Status::Dead(Death::SelfBite) => "YOU BIT YOURSELF",
        _ => "",
    };
    text_center(reason, py + 112.0, 16.0, C_DIM);
    text_center(
        &format!("SCORE  {}", app.world.score()),
        py + 164.0,
        24.0,
        C_TEXT,
    );
    text_center(&format!("BEST  {}", app.best), py + 198.0, 20.0, C_ACCENT);
    let c = blink_color(app, C_TEXT);
    text_center("PRESS ANY KEY TO PLAY AGAIN", py + 252.0, 19.0, c);
}

pub fn won(app: &App) {
    let (_, py) = overlay_panel(440.0, 290.0);
    text_center("YOU WIN", py + 76.0, 52.0, C_GOLD);
    text_center("THE BOARD IS FULL", py + 112.0, 16.0, C_DIM);
    text_center(
        &format!("SCORE  {}", app.world.score()),
        py + 164.0,
        24.0,
        C_TEXT,
    );
    let c = blink_color(app, C_TEXT);
    text_center("PRESS ENTER TO PLAY AGAIN", py + 252.0, 19.0, c);
}

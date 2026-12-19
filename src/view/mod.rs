//! Drawing. Everything in `view/` reads the app and never changes it.

mod board;
mod hud;
mod panels;
mod snake;
pub mod theme;

use macroquad::prelude::*;

use crate::app::{App, Screen};
use theme::*;

/// Draws one frame, in this order: HUD, board, screen overlay, flash.
pub fn draw(app: &App) {
    set_camera(&camera());
    clear_background(C_BG);
    hud::draw(app);
    hud::footer();
    board::draw(app);
    match app.screen {
        Screen::Title => panels::title(app),
        Screen::Paused => panels::pause(app),
        Screen::GameOver => panels::game_over(app),
        Screen::Won => panels::won(app),
        Screen::Playing | Screen::Ending { .. } => {}
    }
    if let Some(f) = &app.fx.flash {
        let c = f.color;
        draw_rectangle(
            0.0,
            0.0,
            WIN_W as f32,
            WIN_H as f32,
            Color::new(c.r, c.g, c.b, f.opacity()),
        );
    }
}

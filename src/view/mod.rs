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
    clear_background(C_BG);
    hud::draw(app);
    hud::footer();
    board::draw(app);
    match app.screen {
        Screen::Title => panels::title(app),
        Screen::Paused => panels::pause(app),
        Screen::GameOver => panels::game_over(app),
        Screen::Won => panels::won(app),
        Screen::Playing => {}
    }
    if app.fx.flash > 0.0 {
        let a = (app.fx.flash / 0.35).clamp(0.0, 1.0);
        let col = if app.screen == Screen::GameOver || app.screen == Screen::Won {
            Color::new(1.0, 0.22, 0.26, 0.20 * a)
        } else {
            Color::new(0.42, 0.94, 0.60, 0.16 * a)
        };
        draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, col);
    }
}

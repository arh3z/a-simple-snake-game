//! Score, best, length and speed, and the control hints.

use macroquad::prelude::*;

use super::theme::*;
use crate::app::App;

/// The four texts on the HUD.
#[derive(Debug, PartialEq)]
pub struct Labels {
    pub score: String,
    pub best: String,
    pub length: String,
    pub speed: String,
}

pub fn labels(app: &App) -> Labels {
    Labels {
        score: format!("{}", app.world.score()),
        best: format!("{}", app.best),
        length: format!("LENGTH {}", app.world.snake().len()),
        speed: format!(
            "SPEED {:.1}x",
            app.world.rules().base_interval / app.world.step_interval()
        ),
    }
}

pub fn draw(app: &App) {
    let l = labels(app);
    let left = BOARD_X;
    let right = BOARD_X + GRID_W as f32 * CELL;
    let center = WIN_W as f32 * 0.5;

    draw_label("SCORE", left, 34.0, 14.0, C_DIM);
    draw_label(&l.score, left, 76.0, 40.0, C_TEXT);

    let label = "BEST";
    let lw = measure_text(label, None, 14, 1.0).width;
    draw_label(label, right - lw, 34.0, 14.0, C_DIM);
    let bw = measure_text(&l.best, None, 40, 1.0).width;
    draw_label(&l.best, right - bw, 76.0, 40.0, C_ACCENT);

    let len_w = measure_text(&l.length, None, 16, 1.0).width;
    draw_label(&l.length, center - len_w * 0.5, 46.0, 16.0, C_TEXT);
    let spd_w = measure_text(&l.speed, None, 14, 1.0).width;
    draw_label(&l.speed, center - spd_w * 0.5, 70.0, 14.0, C_DIM);
}

pub fn footer() {
    let hint = "ARROWS / WASD  MOVE      P  PAUSE      R  RESTART      M  SOUND";
    let w = measure_text(hint, None, 15, 1.0).width;
    draw_label(hint, (WIN_W as f32 - w) * 0.5, 736.0, 15.0, C_DIM);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Screen;
    use crate::input::Actions;
    use snake_core::{Cell, Dir, Rules, World};

    #[test]
    fn labels_after_one_apple() {
        let snake = [Cell::new(10, 10), Cell::new(9, 10), Cell::new(8, 10)];
        let world = World::with_state(
            Rules::default(),
            42,
            &snake,
            Dir::Right,
            Cell::new(11, 10),
            0,
        );
        let mut app = App::scene(world, Screen::Playing, 0);
        app.update(0.15, &Actions::default());
        assert_eq!(
            labels(&app),
            Labels {
                score: "10".into(),
                best: "10".into(),
                length: "LENGTH 4".into(),
                speed: "SPEED 1.0x".into(),
            }
        );
    }
}

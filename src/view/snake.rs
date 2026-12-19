//! The snake: a dark silhouette, two tones of body, eyes and a flicking tongue.

use macroquad::prelude::*;

use super::theme::*;
use crate::app::App;

pub fn draw(app: &App) {
    let n = app.world.snake().len();
    if n == 0 {
        return;
    }
    let denom = n.max(2) as f32 - 1.0;
    let outline = Color::new(0.02, 0.08, 0.05, 0.85);
    let radius_of = |i: usize| -> f32 {
        let t = i as f32 / denom;
        if i == 0 {
            14.0
        } else {
            12.0 - 3.2 * t
        }
    };
    let width_of = |i: usize| -> f32 {
        let t = i as f32 / denom;
        23.0 - 7.0 * t
    };

    // 1) dark silhouette under the whole body so segments read as one piece
    for i in (1..n).rev() {
        let a = cell_center(app.world.snake()[i]);
        let b = cell_center(app.world.snake()[i - 1]);
        draw_line(a.x, a.y, b.x, b.y, width_of(i) + 3.2, outline);
    }
    for i in (0..n).rev() {
        let p = cell_center(app.world.snake()[i]);
        draw_circle(p.x, p.y, radius_of(i) + 1.7, outline);
    }

    // 2) connecting tubes, tail -> head
    for i in (1..n).rev() {
        let a = cell_center(app.world.snake()[i]);
        let b = cell_center(app.world.snake()[i - 1]);
        let t = i as f32 / denom;
        let col = mix(C_HEAD, C_TAIL, t);
        draw_line(a.x, a.y, b.x, b.y, width_of(i), col);
    }

    // 3) segment knuckles, tail -> head
    for i in (0..n).rev() {
        let p = cell_center(app.world.snake()[i]);
        let t = i as f32 / denom;
        let col = mix(C_HEAD, C_TAIL, t);
        let r = radius_of(i);
        draw_circle(p.x, p.y, r, col);
        // glossy highlight on the head and first few segments
        if i <= 2 {
            draw_circle(
                p.x - r * 0.28,
                p.y - r * 0.30,
                r * 0.38,
                Color::new(1.0, 1.0, 1.0, 0.16),
            );
        }
    }
    // eyes on the head, facing the direction of travel
    let head = *app.world.snake().front().unwrap();
    let h = cell_center(head);
    let (dx, dy) = app.world.dir().delta();
    let d = vec2(dx as f32, dy as f32);
    let perp = vec2(-d.y, d.x);
    for s in [-1.0f32, 1.0] {
        let e = h + d * 5.0 + perp * (5.2 * s);
        draw_circle(e.x, e.y, 3.1, Color::new(0.02, 0.09, 0.05, 1.0));
        draw_circle(e.x - 0.8, e.y - 0.9, 1.0, Color::new(1.0, 1.0, 1.0, 0.9));
    }
    // little forked tongue flicking now and then
    if (app.world_time * 2.2).fract() < 0.22 {
        let tip = h + d * 15.0;
        let fork = h + d * 20.0;
        let tc = Color::new(1.0, 0.45, 0.55, 0.95);
        draw_line(tip.x, tip.y, fork.x, fork.y, 2.0, tc);
        draw_line(
            fork.x,
            fork.y,
            fork.x + perp.x * 3.2,
            fork.y + perp.y * 3.2,
            2.0,
            tc,
        );
        draw_line(
            fork.x,
            fork.y,
            fork.x - perp.x * 3.2,
            fork.y - perp.y * 3.2,
            2.0,
            tc,
        );
    }
}

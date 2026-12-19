//! The snake: a dark silhouette, two tones of body, eyes and a flicking tongue.

use macroquad::prelude::*;

use super::theme::*;
use crate::app::App;

/// One point of the body: where it is, and how far down the body it sits (0 = head, 1 = tail).
type Node = (Vec2, f32);

/// The body as a path from head to tail. Only the head and the tail move between cells;
/// the rest stays on its centre, so corners are not cut.
fn path(app: &App) -> Vec<Node> {
    let snake = app.world.snake();
    let n = snake.len();
    let alpha = app.alpha();
    let denom = n.max(2) as f32 - 1.0;
    let centre = |i: usize| cell_center(snake[i]);
    let mut path = Vec::with_capacity(n + 1);
    path.push((centre(1).lerp(centre(0), alpha), 0.0));
    for i in 1..n {
        path.push((centre(i), (i as f32 - 1.0 + alpha) / denom));
    }
    if let Some(cell) = app.world.vacated() {
        path.push((cell_center(cell).lerp(centre(n - 1), alpha), 1.0));
    }
    path
}

pub fn draw(app: &App) {
    if app.world.snake().is_empty() {
        return;
    }
    let path = path(app);
    let outline = Color::new(0.02, 0.08, 0.05, 0.85);
    let radius_of = |k: usize, t: f32| -> f32 {
        if k == 0 {
            14.0
        } else {
            12.0 - 3.2 * t
        }
    };
    let width_of = |t: f32| -> f32 { 23.0 - 7.0 * t };

    // 1) dark silhouette under the whole body so segments read as one piece
    for k in (1..path.len()).rev() {
        let (a, t) = path[k];
        let b = path[k - 1].0;
        draw_line(a.x, a.y, b.x, b.y, width_of(t) + 3.2, outline);
    }
    for (k, &(p, t)) in path.iter().enumerate().rev() {
        draw_circle(p.x, p.y, radius_of(k, t) + 1.7, outline);
    }

    // 2) connecting tubes, tail -> head
    for k in (1..path.len()).rev() {
        let (a, t) = path[k];
        let b = path[k - 1].0;
        let col = mix(C_HEAD, C_TAIL, t);
        draw_line(a.x, a.y, b.x, b.y, width_of(t), col);
    }

    // 3) segment knuckles, tail -> head
    for (k, &(p, t)) in path.iter().enumerate().rev() {
        let col = mix(C_HEAD, C_TAIL, t);
        let r = radius_of(k, t);
        draw_circle(p.x, p.y, r, col);
        // glossy highlight on the head and first few segments
        if k <= 2 {
            draw_circle(
                p.x - r * 0.28,
                p.y - r * 0.30,
                r * 0.38,
                Color::new(1.0, 1.0, 1.0, 0.16),
            );
        }
    }
    // eyes on the head, facing the direction of travel
    let h = path[0].0;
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

//! Snake — a classic grid-based snake game built with macroquad.
//!
//! Usage:
//!   cargo run                              play the game
//!   cargo run -- --screenshot shots/x.png  render a play frame to PNG and exit
//!   cargo run -- --self-test check.json    run scripted checks and exit

use macroquad::prelude::*;
use std::collections::VecDeque;
use std::path::Path;

// ---------- Board & window geometry ----------
const GRID_W: i32 = 20;
const GRID_H: i32 = 20;
const CELL: f32 = 30.0;
const BOARD_X: f32 = 30.0;
const BOARD_Y: f32 = 100.0;
const HUD_H: f32 = 100.0;
const WIN_W: i32 = 660;
const WIN_H: i32 = 760;

// ---------- Gameplay numbers ----------
const BASE_TICK: f32 = 0.140; // seconds per cell at the start
const TICK_STEP: f32 = 0.0035; // seconds shaved off per food eaten
const MIN_TICK: f32 = 0.065; // fastest allowed tick
const POINTS_PER_FOOD: u32 = 10;
const START_LEN: usize = 3;
const MAX_QUEUED: usize = 2;
const FIXED_DT: f32 = 1.0 / 60.0;

// ---------- Palette (procedural, no assets) ----------
const C_BG: Color = Color {
    r: 0.043,
    g: 0.055,
    b: 0.071,
    a: 1.0,
};
const C_PANEL: Color = Color {
    r: 0.067,
    g: 0.086,
    b: 0.106,
    a: 1.0,
};
const C_PANEL_HI: Color = Color {
    r: 0.082,
    g: 0.106,
    b: 0.129,
    a: 1.0,
};
const C_BOARD: Color = Color {
    r: 0.052,
    g: 0.066,
    b: 0.082,
    a: 1.0,
};
const C_GRID: Color = Color {
    r: 0.095,
    g: 0.120,
    b: 0.148,
    a: 1.0,
};
const C_GRID_MAJOR: Color = Color {
    r: 0.125,
    g: 0.160,
    b: 0.195,
    a: 1.0,
};
const C_BORDER: Color = Color {
    r: 0.16,
    g: 0.22,
    b: 0.27,
    a: 1.0,
};
const C_TEXT: Color = Color {
    r: 0.91,
    g: 0.95,
    b: 0.97,
    a: 1.0,
};
const C_DIM: Color = Color {
    r: 0.52,
    g: 0.60,
    b: 0.67,
    a: 1.0,
};
const C_ACCENT: Color = Color {
    r: 0.42,
    g: 0.94,
    b: 0.60,
    a: 1.0,
};
const C_HEAD: Color = Color {
    r: 0.55,
    g: 0.98,
    b: 0.68,
    a: 1.0,
};
const C_TAIL: Color = Color {
    r: 0.10,
    g: 0.48,
    b: 0.29,
    a: 1.0,
};
const C_FOOD: Color = Color {
    r: 0.95,
    g: 0.25,
    b: 0.29,
    a: 1.0,
};
const C_FOOD_HI: Color = Color {
    r: 1.0,
    g: 0.66,
    b: 0.66,
    a: 0.85,
};
const C_GOLD: Color = Color {
    r: 1.0,
    g: 0.82,
    b: 0.35,
    a: 1.0,
};
const C_STEM: Color = Color {
    r: 0.48,
    g: 0.32,
    b: 0.17,
    a: 1.0,
};
const C_DARK: Color = Color {
    r: 0.015,
    g: 0.022,
    b: 0.030,
    a: 0.78,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Title,
    Playing,
    Paused,
    GameOver,
    Won,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Death {
    Wall,
    SelfBite,
}

#[derive(Default, Clone, Copy)]
struct Controls {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    start: bool,
    pause: bool,
    restart: bool,
}

/// What the HUD actually drew on the last frame (used by --self-test).
#[derive(Default, Clone)]
struct HudReport {
    score: bool,
    best: bool,
    length: bool,
    speed: bool,
    hints: bool,
    score_text: String,
    best_text: String,
    length_text: String,
    speed_text: String,
    drawn: u32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    radius: f32,
    color: Color,
}

struct Game {
    state: State,
    snake: VecDeque<(i32, i32)>, // head at front
    dir: (i32, i32),
    queued: VecDeque<(i32, i32)>,
    food: (i32, i32),
    score: u32,
    best: u32,
    foods: u32,
    tick_interval: f32,
    tick_timer: f32,
    anim: f32,
    death: Option<Death>,
    particles: Vec<Particle>,
    flash: f32,
    hud: HudReport,
    rng: u64,
}

fn cell_center(x: i32, y: i32) -> Vec2 {
    vec2(
        BOARD_X + (x as f32 + 0.5) * CELL,
        BOARD_Y + (y as f32 + 0.5) * CELL,
    )
}

fn in_bounds(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < GRID_W && y < GRID_H
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn text_center(text: &str, y: f32, size: f32, color: Color) {
    let w = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, (WIN_W as f32 - w) * 0.5, y, size, color);
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            state: State::Title,
            snake: VecDeque::from([(10, 10), (9, 10), (8, 10)]),
            dir: (1, 0),
            queued: VecDeque::new(),
            food: (14, 10),
            score: 0,
            best: 0,
            foods: 0,
            tick_interval: BASE_TICK,
            tick_timer: 0.0,
            anim: 0.0,
            death: None,
            particles: Vec::new(),
            flash: 0.0,
            hud: HudReport::default(),
            rng: (seed ^ 0x9E37_79B9_7F4A_7C15) | 1,
        };
        g.spawn_food();
        g
    }

    // ---------- Random numbers (small xorshift, deterministic per seed) ----------
    fn rand_u32(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 32) as u32
    }

    fn rand_f32(&mut self) -> f32 {
        (self.rand_u32() >> 8) as f32 / 16_777_216.0
    }

    // ---------- Rules ----------
    fn start_run(&mut self) {
        self.snake.clear();
        let cy = GRID_H / 2;
        let cx = GRID_W / 2;
        for i in 0..START_LEN as i32 {
            self.snake.push_back((cx - i, cy));
        }
        self.dir = (1, 0);
        self.queued.clear();
        self.score = 0;
        self.foods = 0;
        self.tick_interval = BASE_TICK;
        self.tick_timer = 0.0;
        self.death = None;
        self.flash = 0.0;
        self.particles.clear();
        self.state = State::Playing;
        self.spawn_food();
    }

    fn spawn_food(&mut self) {
        let mut empty: Vec<(i32, i32)> = Vec::new();
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                if !self.snake.contains(&(x, y)) {
                    empty.push((x, y));
                }
            }
        }
        if empty.is_empty() {
            self.state = State::Won;
            return;
        }
        let idx = (self.rand_u32() as usize) % empty.len();
        self.food = empty[idx];
    }

    fn queue_dir(&mut self, d: (i32, i32)) {
        if self.state != State::Playing {
            return;
        }
        let last = self.queued.back().copied().unwrap_or(self.dir);
        if d == last {
            return;
        }
        if d.0 == -last.0 && d.1 == -last.1 {
            return; // no reversing into your own neck
        }
        if self.queued.len() < MAX_QUEUED {
            self.queued.push_back(d);
        }
    }

    fn tick(&mut self) {
        if let Some(d) = self.queued.pop_front() {
            self.dir = d;
        }
        let head = *self.snake.front().unwrap();
        let nx = head.0 + self.dir.0;
        let ny = head.1 + self.dir.1;
        if !in_bounds(nx, ny) {
            self.die(Death::Wall);
            return;
        }
        let growing = (nx, ny) == self.food;
        let len = self.snake.len();
        for (i, cell) in self.snake.iter().enumerate() {
            // The tail cell empties out this tick unless the snake is growing.
            if i == len - 1 && !growing {
                continue;
            }
            if *cell == (nx, ny) {
                self.die(Death::SelfBite);
                return;
            }
        }
        self.snake.push_front((nx, ny));
        if growing {
            self.score += POINTS_PER_FOOD;
            self.best = self.best.max(self.score);
            self.foods += 1;
            self.tick_interval = (BASE_TICK - TICK_STEP * self.foods as f32).max(MIN_TICK);
            self.flash = 0.12;
            self.spawn_eat_particles();
            if self.snake.len() >= (GRID_W * GRID_H) as usize {
                self.state = State::Won;
                self.best = self.best.max(self.score);
                return;
            }
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn die(&mut self, reason: Death) {
        self.state = State::GameOver;
        self.death = Some(reason);
        self.flash = 0.35;
        self.best = self.best.max(self.score);
        self.spawn_death_particles();
    }

    fn spawn_eat_particles(&mut self) {
        let c = cell_center(self.food.0, self.food.1);
        let mut parts = Vec::new();
        for i in 0..14 {
            let ang = self.rand_f32() * std::f32::consts::TAU;
            let spd = 45.0 + self.rand_f32() * 130.0;
            let color = if i % 3 == 0 { C_ACCENT } else { C_FOOD };
            parts.push(Particle {
                pos: c,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                life: 0.45,
                max_life: 0.45,
                radius: 2.0 + self.rand_f32() * 2.5,
                color,
            });
        }
        self.particles.extend(parts);
    }

    fn spawn_death_particles(&mut self) {
        let head = *self.snake.front().unwrap();
        let c = cell_center(head.0, head.1);
        let mut parts = Vec::new();
        for i in 0..22 {
            let ang = self.rand_f32() * std::f32::consts::TAU;
            let spd = 40.0 + self.rand_f32() * 150.0;
            let color = if i % 2 == 0 { C_FOOD } else { C_ACCENT };
            parts.push(Particle {
                pos: c,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                life: 0.6,
                max_life: 0.6,
                radius: 2.0 + self.rand_f32() * 2.2,
                color,
            });
        }
        self.particles.extend(parts);
    }

    // ---------- Frame update ----------
    fn update(&mut self, dt: f32, c: &Controls) {
        self.anim += dt;
        if self.flash > 0.0 {
            self.flash = (self.flash - dt).max(0.0);
        }
        for p in self.particles.iter_mut() {
            p.pos += p.vel * dt;
            p.vel *= 0.94;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        match self.state {
            State::Title => {
                if c.start || c.up || c.down || c.left || c.right {
                    self.start_run();
                    // Steering with an arrow on the title screen turns right away.
                    if c.up {
                        self.queue_dir((0, -1));
                    }
                    if c.down {
                        self.queue_dir((0, 1));
                    }
                    if c.left {
                        self.queue_dir((-1, 0));
                    }
                    if c.right {
                        self.queue_dir((1, 0));
                    }
                }
            }
            State::Playing => {
                if c.pause {
                    self.state = State::Paused;
                    return;
                }
                if c.restart {
                    self.start_run();
                    return;
                }
                if c.up {
                    self.queue_dir((0, -1));
                }
                if c.down {
                    self.queue_dir((0, 1));
                }
                if c.left {
                    self.queue_dir((-1, 0));
                }
                if c.right {
                    self.queue_dir((1, 0));
                }
                self.tick_timer += dt;
                while self.tick_timer >= self.tick_interval && self.state == State::Playing {
                    self.tick_timer -= self.tick_interval;
                    self.tick();
                }
            }
            State::Paused => {
                if c.pause {
                    self.state = State::Playing;
                } else if c.restart {
                    self.start_run();
                }
            }
            State::GameOver | State::Won => {
                if c.start || c.restart {
                    self.start_run();
                }
            }
        }
    }
}

impl Game {
    // ---------- Rendering ----------
    fn blink_color(&self, base: Color) -> Color {
        let a = 0.45 + 0.55 * (self.anim * 4.0).sin().abs();
        Color::new(base.r, base.g, base.b, base.a * a)
    }

    fn draw(&mut self) {
        clear_background(C_BG);
        self.draw_hud();
        self.draw_footer();
        self.draw_board();
        match self.state {
            State::Title => self.draw_title(),
            State::Paused => self.draw_pause(),
            State::GameOver => self.draw_game_over(),
            State::Won => self.draw_won(),
            State::Playing => {}
        }
        if self.flash > 0.0 {
            let a = (self.flash / 0.35).clamp(0.0, 1.0);
            let col = if self.state == State::GameOver || self.state == State::Won {
                Color::new(1.0, 0.22, 0.26, 0.20 * a)
            } else {
                Color::new(0.42, 0.94, 0.60, 0.16 * a)
            };
            draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, col);
        }
    }

    fn draw_hud(&mut self) {
        let left = BOARD_X;
        let right = BOARD_X + GRID_W as f32 * CELL;
        let center = WIN_W as f32 * 0.5;

        draw_text("SCORE", left, 34.0, 14.0, C_DIM);
        let score = format!("{}", self.score);
        draw_text(&score, left, 76.0, 40.0, C_TEXT);
        self.hud.score = true;
        self.hud.score_text = score;

        let label = "BEST";
        let lw = measure_text(label, None, 14, 1.0).width;
        draw_text(label, right - lw, 34.0, 14.0, C_DIM);
        let best = format!("{}", self.best);
        let bw = measure_text(&best, None, 40, 1.0).width;
        draw_text(&best, right - bw, 76.0, 40.0, C_ACCENT);
        self.hud.best = true;
        self.hud.best_text = best;

        let len = format!("LENGTH {}", self.snake.len());
        let len_w = measure_text(&len, None, 16, 1.0).width;
        draw_text(&len, center - len_w * 0.5, 46.0, 16.0, C_TEXT);
        self.hud.length = true;
        self.hud.length_text = len;

        let spd = format!("SPEED {:.1}x", BASE_TICK / self.tick_interval);
        let spd_w = measure_text(&spd, None, 14, 1.0).width;
        draw_text(&spd, center - spd_w * 0.5, 70.0, 14.0, C_DIM);
        self.hud.speed = true;
        self.hud.speed_text = spd;
        self.hud.drawn += 5;
    }

    fn draw_footer(&mut self) {
        let hint = "ARROWS / WASD  MOVE      P  PAUSE      R  RESTART";
        let w = measure_text(hint, None, 15, 1.0).width;
        draw_text(hint, (WIN_W as f32 - w) * 0.5, 736.0, 15.0, C_DIM);
        self.hud.hints = true;
        self.hud.drawn += 1;
    }

    fn draw_board(&self) {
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

        self.draw_food();
        for p in &self.particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            let c = Color::new(p.color.r, p.color.g, p.color.b, p.color.a * a);
            draw_circle(p.pos.x, p.pos.y, p.radius * (0.45 + 0.55 * a), c);
        }
        self.draw_snake();
    }

    fn draw_food(&self) {
        let c = cell_center(self.food.0, self.food.1);
        let pulse = 1.0 + 0.06 * (self.anim * 6.0).sin();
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

    fn draw_snake(&self) {
        let n = self.snake.len();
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
            let a = cell_center(self.snake[i].0, self.snake[i].1);
            let b = cell_center(self.snake[i - 1].0, self.snake[i - 1].1);
            draw_line(a.x, a.y, b.x, b.y, width_of(i) + 3.2, outline);
        }
        for i in (0..n).rev() {
            let p = cell_center(self.snake[i].0, self.snake[i].1);
            draw_circle(p.x, p.y, radius_of(i) + 1.7, outline);
        }

        // 2) connecting tubes, tail -> head
        for i in (1..n).rev() {
            let a = cell_center(self.snake[i].0, self.snake[i].1);
            let b = cell_center(self.snake[i - 1].0, self.snake[i - 1].1);
            let t = i as f32 / denom;
            let col = mix(C_HEAD, C_TAIL, t);
            draw_line(a.x, a.y, b.x, b.y, width_of(i), col);
        }

        // 3) segment knuckles, tail -> head
        for i in (0..n).rev() {
            let p = cell_center(self.snake[i].0, self.snake[i].1);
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
        let head = *self.snake.front().unwrap();
        let h = cell_center(head.0, head.1);
        let d = vec2(self.dir.0 as f32, self.dir.1 as f32);
        let perp = vec2(-d.y, d.x);
        for s in [-1.0f32, 1.0] {
            let e = h + d * 5.0 + perp * (5.2 * s);
            draw_circle(e.x, e.y, 3.1, Color::new(0.02, 0.09, 0.05, 1.0));
            draw_circle(e.x - 0.8, e.y - 0.9, 1.0, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        // little forked tongue flicking now and then
        if (self.anim * 2.2).fract() < 0.22 {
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

    fn draw_title(&mut self) {
        draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, C_DARK);
        text_center("SNAKE", 339.0, 86.0, Color::new(0.04, 0.22, 0.12, 0.95));
        text_center("SNAKE", 334.0, 86.0, C_ACCENT);
        text_center("EAT. GROW. DON'T BITE YOURSELF.", 382.0, 17.0, C_TEXT);
        let c = self.blink_color(C_TEXT);
        text_center("PRESS ENTER OR AN ARROW KEY TO START", 474.0, 20.0, c);
        text_center("ARROWS / WASD TO STEER", 510.0, 15.0, C_DIM);
        text_center(
            "EAT THE APPLE, GROW LONGER, AVOID WALLS AND YOURSELF",
            566.0,
            14.0,
            C_DIM,
        );
    }

    fn overlay_panel(&self, pw: f32, ph: f32) -> (f32, f32) {
        draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, C_DARK);
        let px = (WIN_W as f32 - pw) * 0.5;
        let py = (WIN_H as f32 - ph) * 0.5;
        draw_rectangle(px + 4.0, py + 5.0, pw, ph, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(px, py, pw, ph, C_PANEL_HI);
        draw_rectangle_lines(px, py, pw, ph, 2.0, C_BORDER);
        (px, py)
    }

    fn draw_pause(&mut self) {
        let (_, py) = self.overlay_panel(420.0, 220.0);
        text_center("PAUSED", py + 82.0, 48.0, C_GOLD);
        text_center(
            &format!("SCORE {}   LENGTH {}", self.score, self.snake.len()),
            py + 122.0,
            18.0,
            C_TEXT,
        );
        let c = self.blink_color(C_TEXT);
        text_center("PRESS P TO RESUME", py + 170.0, 19.0, c);
    }

    fn draw_game_over(&mut self) {
        let (_, py) = self.overlay_panel(440.0, 290.0);
        text_center(
            "GAME OVER",
            py + 76.0,
            50.0,
            Color::new(1.0, 0.45, 0.48, 1.0),
        );
        let reason = match self.death {
            Some(Death::Wall) => "YOU HIT THE WALL",
            Some(Death::SelfBite) => "YOU BIT YOURSELF",
            None => "",
        };
        text_center(reason, py + 112.0, 16.0, C_DIM);
        text_center(&format!("SCORE  {}", self.score), py + 164.0, 24.0, C_TEXT);
        text_center(&format!("BEST  {}", self.best), py + 198.0, 20.0, C_ACCENT);
        let c = self.blink_color(C_TEXT);
        text_center("PRESS ENTER TO PLAY AGAIN", py + 252.0, 19.0, c);
    }

    fn draw_won(&mut self) {
        let (_, py) = self.overlay_panel(440.0, 290.0);
        text_center("YOU WIN", py + 76.0, 52.0, C_GOLD);
        text_center("THE BOARD IS FULL", py + 112.0, 16.0, C_DIM);
        text_center(&format!("SCORE  {}", self.score), py + 164.0, 24.0, C_TEXT);
        let c = self.blink_color(C_TEXT);
        text_center("PRESS ENTER TO PLAY AGAIN", py + 252.0, 19.0, c);
    }
}

// ---------- Window helpers ----------
#[cfg(target_os = "windows")]
mod win {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicIsize, Ordering};

    type Hwnd = *mut c_void;
    static SAVED_FG: AtomicIsize = AtomicIsize::new(0);

    const HWND_BOTTOM: Hwnd = 1isize as Hwnd;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const SW_SHOWNOACTIVATE: i32 = 4;

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> Hwnd;
        fn GetForegroundWindow() -> Hwnd;
        fn SetForegroundWindow(h_wnd: Hwnd) -> i32;
        fn SetWindowPos(
            h_wnd: Hwnd,
            h_wnd_insert_after: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
        fn SetWindowLongPtrW(h_wnd: Hwnd, n_index: i32, dw_new_long: isize) -> isize;
        fn GetWindowLongPtrW(h_wnd: Hwnd, n_index: i32) -> isize;
        fn ShowWindow(h_wnd: Hwnd, n_cmd_show: i32) -> i32;
    }

    /// Remember who had focus before our window appeared, so the screenshot run can give it back.
    pub fn save_foreground() {
        unsafe {
            let fg = GetForegroundWindow();
            if !fg.is_null() {
                SAVED_FG.store(fg as isize, Ordering::Relaxed);
            }
        }
    }

    /// Sink the window to the bottom of the z-order without activating it.
    pub fn make_unobtrusive() -> bool {
        let title: Vec<u16> = "Snake\0".encode_utf16().collect();
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if hwnd.is_null() {
                return false;
            }
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(
                hwnd,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            let fg = SAVED_FG.load(Ordering::Relaxed);
            if fg != 0 {
                SetForegroundWindow(fg as Hwnd);
            }
            true
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod win {
    pub fn save_foreground() {}
    pub fn make_unobtrusive() -> bool {
        true
    }
}

// ---------- Input ----------
fn read_controls() -> Controls {
    Controls {
        up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
        down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S),
        left: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A),
        right: is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D),
        start: is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter)
            || is_key_pressed(KeyCode::Space),
        pause: is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape),
        restart: is_key_pressed(KeyCode::R),
    }
}

// ---------- Command line ----------
enum Mode {
    Play,
    Screenshot(String),
    SelfTest(String),
    Gallery(String),
}

fn parse_mode() -> Mode {
    let argv: Vec<String> = std::env::args().collect();
    let mut mode = Mode::Play;
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
            "--screenshot" if i + 1 < argv.len() => {
                mode = Mode::Screenshot(argv[i + 1].clone());
                i += 1;
            }
            "--self-test" if i + 1 < argv.len() => {
                mode = Mode::SelfTest(argv[i + 1].clone());
                i += 1;
            }
            "--gallery" if i + 1 < argv.len() => {
                mode = Mode::Gallery(argv[i + 1].clone());
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    mode
}

fn window_conf() -> Conf {
    if matches!(parse_mode(), Mode::Screenshot(_)) {
        win::save_foreground();
    }
    Conf {
        window_title: "Snake".to_owned(),
        window_width: WIN_W,
        window_height: WIN_H,
        window_resizable: false,
        high_dpi: false,
        sample_count: 0,
        ..Default::default()
    }
}

fn ensure_parent(path: &str) {
    if let Some(dir) = Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(dir);
        }
    }
}

fn save_png(img: &Image, path: &str) {
    ensure_parent(path);
    // Translucent fills leave alpha below 255 in the buffer; a PNG must be opaque.
    let mut opaque = img.clone();
    for px in opaque.bytes.chunks_exact_mut(4) {
        px[3] = 255;
    }
    opaque.export_png(path);
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn write_text(path: &str, content: &str) {
    ensure_parent(path);
    if let Err(e) = std::fs::write(path, content) {
        eprintln!("snake: could not write {path}: {e}");
        std::process::exit(1);
    }
}

// ---------- Modes ----------
async fn run_play() {
    let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
    let mut game = Game::new(seed);
    loop {
        let dt = get_frame_time().min(0.05);
        let c = read_controls();
        game.update(dt, &c);
        game.draw();
        next_frame().await;
    }
}

async fn run_screenshot(path: &str) {
    let mut game = Game::new(42);
    let mut frame: u32 = 0;
    let mut styled = false;
    loop {
        let mut c = Controls::default();
        if frame == 0 {
            c.start = true;
        }
        if frame == 20 {
            c.up = true;
        }
        if frame == 55 {
            c.left = true;
        }
        if frame == 90 {
            c.down = true;
        }
        game.update(FIXED_DT, &c);
        if frame == 0 {
            // Put one apple on the opening path so the frame shows the score growing.
            game.food = (11, 10);
        }
        game.draw();
        frame += 1;
        if !styled && frame >= 2 {
            styled = win::make_unobtrusive();
        }
        if frame >= 120 {
            let img = get_screen_data();
            save_png(&img, path);
            println!("snake: saved {path} ({}x{})", img.width, img.height);
            std::process::exit(0);
        }
        next_frame().await;
    }
}

/// The base position for the gallery: three apples eaten, 30 points, record 70.
fn gallery_base() -> Game {
    let mut g = Game::new(42);
    g.start_run();
    g.snake = VecDeque::from([(10, 10), (9, 10), (8, 10), (8, 11), (8, 12), (9, 12)]);
    g.dir = (1, 0);
    g.food = (15, 5);
    g.foods = 3;
    g.score = 30;
    g.best = 70;
    g.tick_interval = BASE_TICK - TICK_STEP * 3.0;
    g
}

fn gallery_scene(name: &str) -> Game {
    match name {
        "title" => Game::new(42),
        "paused" => {
            let mut g = gallery_base();
            g.state = State::Paused;
            g
        }
        "gameover" => {
            let mut g = gallery_base();
            g.snake = VecDeque::from([(19, 10), (18, 10), (17, 10)]);
            g.dir = (1, 0);
            g.queued.clear();
            g.tick();
            g
        }
        "won" => {
            let mut g = gallery_base();
            g.state = State::Won;
            g
        }
        _ => gallery_base(),
    }
}

/// Writes one PNG per screen. Every frame is deterministic: no clock, fixed time step.
async fn run_gallery(dir: &str) {
    for name in ["title", "playing", "paused", "gameover", "won"] {
        let mut g = gallery_scene(name);
        let frames = if name == "playing" { 3 } else { 60 };
        for i in 0..frames {
            g.update(FIXED_DT, &Controls::default());
            g.draw();
            if i + 1 == frames {
                let img = get_screen_data();
                save_png(&img, &format!("{dir}/{name}.png"));
            }
            next_frame().await;
        }
        println!("snake: saved {dir}/{name}.png");
    }
    std::process::exit(0);
}

async fn run_self_test(path: &str) {
    // Let the window settle and draw a few frames.
    for _ in 0..4 {
        clear_background(C_BG);
        next_frame().await;
    }

    // Step 1 — move: start a game, steer right, then down, then left.
    let mut g = Game::new(42);
    g.update(
        FIXED_DT,
        &Controls {
            start: true,
            ..Default::default()
        },
    );
    g.food = (0, 0); // keep the apple out of the way for the steering check
    let head0 = *g.snake.front().unwrap();
    for _ in 0..30 {
        g.update(FIXED_DT, &Controls::default());
    }
    let head_right = *g.snake.front().unwrap();
    g.update(
        FIXED_DT,
        &Controls {
            down: true,
            ..Default::default()
        },
    );
    for _ in 0..24 {
        g.update(FIXED_DT, &Controls::default());
    }
    let head_down = *g.snake.front().unwrap();
    g.update(
        FIXED_DT,
        &Controls {
            left: true,
            ..Default::default()
        },
    );
    for _ in 0..24 {
        g.update(FIXED_DT, &Controls::default());
    }
    let head_left = *g.snake.front().unwrap();
    let right_cells = head_right.0 - head0.0;
    let down_cells = head_down.1 - head_right.1;
    let left_cells = head_down.0 - head_left.0;
    let total_cells = right_cells + down_cells + left_cells;
    let move_ok = g.state == State::Playing
        && g.snake.len() == START_LEN
        && right_cells >= 2
        && down_cells >= 2
        && left_cells >= 2
        && total_cells >= 6;
    let move_detail = format!(
        "snake head moved from ({},{}) to ({},{}): {} cells right, {} down, {} left ({} cells total), length {}",
        head0.0, head0.1, head_left.0, head_left.1, right_cells, down_cells, left_cells, total_cells, g.snake.len()
    );

    // Step 2 — act: eat an apple placed two cells ahead of the head.
    let mut g2 = Game::new(42);
    g2.update(
        FIXED_DT,
        &Controls {
            start: true,
            ..Default::default()
        },
    );
    let h = *g2.snake.front().unwrap();
    g2.food = (h.0 + 2, h.1);
    let score0 = g2.score;
    let len0 = g2.snake.len();
    let tick0 = g2.tick_interval;
    for _ in 0..40 {
        g2.update(FIXED_DT, &Controls::default());
    }
    let ate = g2.foods == 1 && g2.score == score0 + POINTS_PER_FOOD && g2.snake.len() == len0 + 1;
    let food_ok = in_bounds(g2.food.0, g2.food.1)
        && !g2.snake.contains(&g2.food)
        && g2.food != (h.0 + 2, h.1);
    let faster = g2.tick_interval < tick0;
    let act_ok = ate && food_ok && faster && g2.state == State::Playing;
    let act_detail =
        format!(
        "ate 1 apple: score {} -> {}, length {} -> {}, tick {:.3}s -> {:.3}s, new apple at ({},{})",
        score0, g2.score, len0, g2.snake.len(), tick0, g2.tick_interval, g2.food.0, g2.food.1
    );

    // Step 3 — hud: draw the game and check the on-screen information.
    for _ in 0..2 {
        g2.draw();
        next_frame().await;
    }
    g2.draw();
    let img = get_screen_data();
    let iw = img.width as u32;
    let ih = img.height as u32;
    let band = ((img.height as f32) * (HUD_H / WIN_H as f32)) as u32;
    let mut bright: u32 = 0;
    for y in 0..band.min(ih) {
        for x in 0..iw {
            let p = img.get_pixel(x, y);
            if p.r + p.g + p.b > 0.7 {
                bright += 1;
            }
        }
    }
    let hr = g2.hud.clone();
    let labels_ok = hr.score
        && hr.best
        && hr.length
        && hr.speed
        && hr.hints
        && !hr.score_text.is_empty()
        && !hr.best_text.is_empty()
        && !hr.length_text.is_empty()
        && !hr.speed_text.is_empty();
    let hud_ok = labels_ok && bright >= 150;
    let hud_detail = format!(
        "drew SCORE {}, BEST {}, {}, {}, and control hints; {} bright HUD pixels in the top band of the {}-pixel-tall HUD",
        hr.score_text, hr.best_text, hr.length_text, hr.speed_text, bright, band
    );

    let json = format!(
        "{{\"version\":1,\"steps\":[{{\"step\":\"move\",\"passed\":{},\"detail\":\"{}\"}},{{\"step\":\"act\",\"passed\":{},\"detail\":\"{}\"}},{{\"step\":\"hud\",\"passed\":{},\"detail\":\"{}\"}}]}}\n",
        move_ok,
        json_escape(&move_detail),
        act_ok,
        json_escape(&act_detail),
        hud_ok,
        json_escape(&hud_detail)
    );
    write_text(path, &json);
    println!("snake: wrote self-test to {path}");
    std::process::exit(0);
}

#[macroquad::main(window_conf)]
async fn main() {
    match parse_mode() {
        Mode::Play => run_play().await,
        Mode::Screenshot(path) => run_screenshot(&path).await,
        Mode::SelfTest(path) => run_self_test(&path).await,
        Mode::Gallery(dir) => run_gallery(&dir).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game in the middle of a run, with the snake written head first.
    fn setup(snake: &[(i32, i32)], dir: (i32, i32), food: (i32, i32)) -> Game {
        let mut g = Game::new(42);
        g.state = State::Playing;
        g.snake = snake.iter().copied().collect();
        g.dir = dir;
        g.queued.clear();
        g.food = food;
        g
    }

    #[test]
    fn wall_kills_and_head_stays_inside() {
        let mut g = setup(&[(19, 10), (18, 10), (17, 10)], (1, 0), (0, 0));
        g.tick();
        assert!(matches!(g.state, State::GameOver));
        assert!(matches!(g.death, Some(Death::Wall)));
        assert_eq!(*g.snake.front().unwrap(), (19, 10));
    }

    #[test]
    fn biting_own_body_kills() {
        let mut g = setup(&[(5, 5), (5, 6), (6, 6), (6, 5), (7, 5)], (0, -1), (0, 0));
        g.queue_dir((1, 0));
        g.tick();
        assert!(matches!(g.state, State::GameOver));
        assert!(matches!(g.death, Some(Death::SelfBite)));
    }

    #[test]
    fn tail_moves_away_so_turning_into_it_is_safe() {
        let mut g = setup(&[(5, 5), (5, 6), (6, 6), (6, 5)], (0, -1), (0, 0));
        g.queue_dir((1, 0));
        g.tick();
        assert!(matches!(g.state, State::Playing));
        assert_eq!(*g.snake.front().unwrap(), (6, 5));
    }

    #[test]
    fn reverse_turn_is_ignored() {
        let mut g = setup(&[(10, 10), (9, 10), (8, 10)], (1, 0), (0, 0));
        g.queue_dir((-1, 0));
        g.tick();
        assert_eq!(*g.snake.front().unwrap(), (11, 10));
    }

    #[test]
    fn third_queued_turn_is_dropped() {
        let mut g = setup(&[(10, 10), (9, 10), (8, 10)], (1, 0), (0, 0));
        g.queue_dir((-1, 0)); // reverse: ignored
        g.tick(); // head at (11, 10)
        g.queue_dir((0, -1)); // up
        g.queue_dir((-1, 0)); // left
        g.queue_dir((0, 1)); // down: queue is full, dropped
        g.tick();
        g.tick();
        g.tick();
        assert!(matches!(g.state, State::Playing));
        assert_eq!(*g.snake.front().unwrap(), (9, 9));
    }

    #[test]
    fn eating_grows_scores_and_spawns_food() {
        let mut g = setup(&[(10, 10), (9, 10), (8, 10)], (1, 0), (11, 10));
        g.tick();
        assert_eq!(g.snake.len(), 4);
        assert_eq!(g.score, 10);
        assert_eq!(g.foods, 1);
        assert!(!g.snake.contains(&g.food));
    }

    #[test]
    fn speed_curve_matches_spec() {
        let cases: [(u32, f32); 6] = [
            (0, 0.140),
            (1, 0.1365),
            (10, 0.105),
            (21, 0.0665),
            (22, 0.065),
            (397, 0.065),
        ];
        for (apples, seconds) in cases {
            let mut g = setup(&[(10, 10), (9, 10), (8, 10)], (1, 0), (11, 10));
            g.start_run();
            g.foods = apples.saturating_sub(1);
            g.snake = VecDeque::from([(10, 10), (9, 10), (8, 10)]);
            if apples > 0 {
                g.food = (11, 10);
                g.dir = (1, 0);
                g.tick();
            }
            assert!(
                (g.tick_interval - seconds).abs() < 1e-5,
                "{apples} apples: {} != {seconds}",
                g.tick_interval
            );
        }
    }

    /// Automatic pilot: a loop through all 400 cells, so it never dies.
    fn lap(c: (i32, i32)) -> (i32, i32) {
        match c {
            (0, 0) => (1, 0),
            (0, _) => (0, -1),
            (x, y) if y % 2 == 0 => {
                if x < GRID_W - 1 {
                    (1, 0)
                } else {
                    (0, 1)
                }
            }
            (x, y) => {
                if x > 1 || y == GRID_H - 1 {
                    (-1, 0)
                } else {
                    (0, 1)
                }
            }
        }
    }

    #[test]
    fn pilot_wins_for_known_seeds() {
        let cases = [
            (1u64, (9, 13), 38719),
            (7, (10, 5), 39413),
            (42, (8, 11), 40899),
        ];
        for (seed, first_apple, steps_to_win) in cases {
            let mut g = Game::new(seed);
            g.start_run();
            assert_eq!(g.food, first_apple, "seed {seed}: first apple");
            let mut steps = 0;
            while g.state == State::Playing {
                let d = lap(*g.snake.front().unwrap());
                g.queue_dir(d);
                g.tick();
                steps += 1;
                assert!(steps < 100_000, "seed {seed}: pilot did not finish");
            }
            assert!(matches!(g.state, State::Won), "seed {seed}: not won");
            assert_eq!(g.score, 3970, "seed {seed}: score");
            assert_eq!(g.snake.len(), 400, "seed {seed}: length");
            assert_eq!(steps, steps_to_win, "seed {seed}: steps");
        }
    }
}

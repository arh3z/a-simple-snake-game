//! Snake — a classic grid-based snake game built with macroquad.
//!
//! Usage:
//!   cargo run                              play the game
//!   cargo run -- --gallery shots/new       write one PNG per screen and exit
//!   cargo test                             run the rule tests

use macroquad::prelude::*;
use snake_core::{Cell, Death, Dir, Event, Rng, Rules, Status, World};
use std::path::Path;

// ---------- Board & window geometry ----------
const GRID_W: i32 = 20;
const GRID_H: i32 = 20;
const CELL: f32 = 30.0;
const BOARD_X: f32 = 30.0;
const BOARD_Y: f32 = 100.0;
const WIN_W: i32 = 660;
const WIN_H: i32 = 760;

// ---------- Timing ----------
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
    world: World,
    /// Seed of the current run; each restart derives the next one from it.
    seed: u64,
    /// Particles use their own random numbers, so effects never change the apples.
    fx_rng: Rng,
    best: u32,
    anim: f32,
    tick_timer: f32,
    particles: Vec<Particle>,
    flash: f32,
}

fn cell_center(c: Cell) -> Vec2 {
    vec2(
        BOARD_X + (c.x as f32 + 0.5) * CELL,
        BOARD_Y + (c.y as f32 + 0.5) * CELL,
    )
}

/// The seed of the run after `seed`. A multiplicative step, so consecutive runs differ.
fn next_seed(seed: u64) -> u64 {
    seed.wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407)
}

/// Every arrow pressed this frame, in the order up, down, left, right.
fn steers(c: &Controls) -> Vec<Dir> {
    let mut dirs = Vec::new();
    if c.up {
        dirs.push(Dir::Up);
    }
    if c.down {
        dirs.push(Dir::Down);
    }
    if c.left {
        dirs.push(Dir::Left);
    }
    if c.right {
        dirs.push(Dir::Right);
    }
    dirs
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
        Game {
            state: State::Title,
            world: World::new(Rules::default(), seed),
            seed,
            fx_rng: Rng::new(!seed),
            best: 0,
            anim: 0.0,
            tick_timer: 0.0,
            particles: Vec::new(),
            flash: 0.0,
        }
    }

    /// A playing game around an existing run. Used by the gallery.
    fn from_world(world: World, best: u32) -> Self {
        Game {
            state: State::Playing,
            world,
            seed: 0,
            fx_rng: Rng::new(!0),
            best,
            anim: 0.0,
            tick_timer: 0.0,
            particles: Vec::new(),
            flash: 0.0,
        }
    }

    // ---------- Rules (the game logic itself lives in snake_core) ----------
    fn start_run(&mut self) {
        self.seed = next_seed(self.seed);
        self.world = World::new(Rules::default(), self.seed);
        self.tick_timer = 0.0;
        self.flash = 0.0;
        self.particles.clear();
        self.state = State::Playing;
    }

    /// Advances the world one cell and turns its events into effects.
    fn tick(&mut self) {
        for event in self.world.step() {
            match event {
                Event::Ate { at } => {
                    self.flash = 0.12;
                    self.spawn_eat_particles(at);
                }
                Event::Died { at, .. } => {
                    self.state = State::GameOver;
                    self.flash = 0.35;
                    self.spawn_death_particles(at);
                }
                Event::Won => self.state = State::Won,
            }
        }
        self.best = self.best.max(self.world.score());
    }

    fn spawn_eat_particles(&mut self, at: Cell) {
        let c = cell_center(at);
        let mut parts = Vec::new();
        for i in 0..14 {
            let ang = self.fx_rng.next_f32() * std::f32::consts::TAU;
            let spd = 45.0 + self.fx_rng.next_f32() * 130.0;
            let color = if i % 3 == 0 { C_ACCENT } else { C_FOOD };
            parts.push(Particle {
                pos: c,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                life: 0.45,
                max_life: 0.45,
                radius: 2.0 + self.fx_rng.next_f32() * 2.5,
                color,
            });
        }
        self.particles.extend(parts);
    }

    fn spawn_death_particles(&mut self, head: Cell) {
        let c = cell_center(head);
        let mut parts = Vec::new();
        for i in 0..22 {
            let ang = self.fx_rng.next_f32() * std::f32::consts::TAU;
            let spd = 40.0 + self.fx_rng.next_f32() * 150.0;
            let color = if i % 2 == 0 { C_FOOD } else { C_ACCENT };
            parts.push(Particle {
                pos: c,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                life: 0.6,
                max_life: 0.6,
                radius: 2.0 + self.fx_rng.next_f32() * 2.2,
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
                if c.start || !steers(c).is_empty() {
                    self.start_run();
                    for d in steers(c) {
                        self.world.steer(d);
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
                for d in steers(c) {
                    self.world.steer(d);
                }
                self.tick_timer += dt;
                while self.tick_timer >= self.world.step_interval() && self.state == State::Playing
                {
                    self.tick_timer -= self.world.step_interval();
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

    fn draw(&self) {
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

    fn draw_hud(&self) {
        let left = BOARD_X;
        let right = BOARD_X + GRID_W as f32 * CELL;
        let center = WIN_W as f32 * 0.5;

        draw_text("SCORE", left, 34.0, 14.0, C_DIM);
        let score = format!("{}", self.world.score());
        draw_text(&score, left, 76.0, 40.0, C_TEXT);

        let label = "BEST";
        let lw = measure_text(label, None, 14, 1.0).width;
        draw_text(label, right - lw, 34.0, 14.0, C_DIM);
        let best = format!("{}", self.best);
        let bw = measure_text(&best, None, 40, 1.0).width;
        draw_text(&best, right - bw, 76.0, 40.0, C_ACCENT);

        let len = format!("LENGTH {}", self.world.snake().len());
        let len_w = measure_text(&len, None, 16, 1.0).width;
        draw_text(&len, center - len_w * 0.5, 46.0, 16.0, C_TEXT);

        let spd = format!(
            "SPEED {:.1}x",
            self.world.rules().base_interval / self.world.step_interval()
        );
        let spd_w = measure_text(&spd, None, 14, 1.0).width;
        draw_text(&spd, center - spd_w * 0.5, 70.0, 14.0, C_DIM);
    }

    fn draw_footer(&self) {
        let hint = "ARROWS / WASD  MOVE      P  PAUSE      R  RESTART";
        let w = measure_text(hint, None, 15, 1.0).width;
        draw_text(hint, (WIN_W as f32 - w) * 0.5, 736.0, 15.0, C_DIM);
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
        let c = cell_center(self.world.food().unwrap_or(Cell::new(0, 0)));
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
        let n = self.world.snake().len();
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
            let a = cell_center(self.world.snake()[i]);
            let b = cell_center(self.world.snake()[i - 1]);
            draw_line(a.x, a.y, b.x, b.y, width_of(i) + 3.2, outline);
        }
        for i in (0..n).rev() {
            let p = cell_center(self.world.snake()[i]);
            draw_circle(p.x, p.y, radius_of(i) + 1.7, outline);
        }

        // 2) connecting tubes, tail -> head
        for i in (1..n).rev() {
            let a = cell_center(self.world.snake()[i]);
            let b = cell_center(self.world.snake()[i - 1]);
            let t = i as f32 / denom;
            let col = mix(C_HEAD, C_TAIL, t);
            draw_line(a.x, a.y, b.x, b.y, width_of(i), col);
        }

        // 3) segment knuckles, tail -> head
        for i in (0..n).rev() {
            let p = cell_center(self.world.snake()[i]);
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
        let head = *self.world.snake().front().unwrap();
        let h = cell_center(head);
        let (dx, dy) = self.world.dir().delta();
        let d = vec2(dx as f32, dy as f32);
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

    fn draw_title(&self) {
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

    fn draw_pause(&self) {
        let (_, py) = self.overlay_panel(420.0, 220.0);
        text_center("PAUSED", py + 82.0, 48.0, C_GOLD);
        text_center(
            &format!(
                "SCORE {}   LENGTH {}",
                self.world.score(),
                self.world.snake().len()
            ),
            py + 122.0,
            18.0,
            C_TEXT,
        );
        let c = self.blink_color(C_TEXT);
        text_center("PRESS P TO RESUME", py + 170.0, 19.0, c);
    }

    fn draw_game_over(&self) {
        let (_, py) = self.overlay_panel(440.0, 290.0);
        text_center(
            "GAME OVER",
            py + 76.0,
            50.0,
            Color::new(1.0, 0.45, 0.48, 1.0),
        );
        let reason = match self.world.status() {
            Status::Dead(Death::Wall) => "YOU HIT THE WALL",
            Status::Dead(Death::SelfBite) => "YOU BIT YOURSELF",
            _ => "",
        };
        text_center(reason, py + 112.0, 16.0, C_DIM);
        text_center(
            &format!("SCORE  {}", self.world.score()),
            py + 164.0,
            24.0,
            C_TEXT,
        );
        text_center(&format!("BEST  {}", self.best), py + 198.0, 20.0, C_ACCENT);
        let c = self.blink_color(C_TEXT);
        text_center("PRESS ENTER TO PLAY AGAIN", py + 252.0, 19.0, c);
    }

    fn draw_won(&self) {
        let (_, py) = self.overlay_panel(440.0, 290.0);
        text_center("YOU WIN", py + 76.0, 52.0, C_GOLD);
        text_center("THE BOARD IS FULL", py + 112.0, 16.0, C_DIM);
        text_center(
            &format!("SCORE  {}", self.world.score()),
            py + 164.0,
            24.0,
            C_TEXT,
        );
        let c = self.blink_color(C_TEXT);
        text_center("PRESS ENTER TO PLAY AGAIN", py + 252.0, 19.0, c);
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
    Gallery(String),
}

fn parse_mode() -> Mode {
    let argv: Vec<String> = std::env::args().collect();
    let mut mode = Mode::Play;
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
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
    for alpha in (3..opaque.bytes.len()).step_by(4) {
        opaque.bytes[alpha] = 255;
    }
    opaque.export_png(path);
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

/// The base position for the gallery: three apples eaten, 30 points, record 70.
fn gallery_base() -> Game {
    let snake = [
        Cell::new(10, 10),
        Cell::new(9, 10),
        Cell::new(8, 10),
        Cell::new(8, 11),
        Cell::new(8, 12),
        Cell::new(9, 12),
    ];
    let world = World::with_state(
        Rules::default(),
        42,
        &snake,
        Dir::Right,
        Cell::new(15, 5),
        3,
    );
    Game::from_world(world, 70)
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
            // One step into the wall, with the base score.
            let snake = [Cell::new(19, 10), Cell::new(18, 10), Cell::new(17, 10)];
            let world = World::with_state(
                Rules::default(),
                42,
                &snake,
                Dir::Right,
                Cell::new(15, 5),
                3,
            );
            let mut g = Game::from_world(world, 70);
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

#[macroquad::main(window_conf)]
async fn main() {
    match parse_mode() {
        Mode::Play => run_play().await,
        Mode::Gallery(dir) => run_gallery(&dir).await,
    }
}

//! Particles and the screen flash. Events start them; they never change the world.

use macroquad::prelude::*;
use snake_core::{Cell, Event, Rng};

use crate::view::theme::{cell_center, C_ACCENT, C_FOOD, C_GOLD};

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub radius: f32,
    pub color: Color,
}

impl Particle {
    /// Moves the particle by `dt` seconds. The drag is per second, so the same
    /// path comes out at any frame rate. Returns `false` once it has expired.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.pos += self.vel * dt;
        self.vel *= 0.94f32.powf(dt * 60.0);
        self.life -= dt;
        self.life > 0.0
    }
}

/// A full-screen tint that fades out: opacity is `peak * left / total`.
pub struct Flash {
    pub color: Color,
    pub peak: f32,
    pub left: f32,
    pub total: f32,
}

impl Flash {
    pub fn opacity(&self) -> f32 {
        self.peak * self.left / self.total
    }
}

pub struct Fx {
    pub particles: Vec<Particle>,
    pub flash: Option<Flash>,
    /// Its own random numbers, so an effect never changes where the next apple goes.
    rng: Rng,
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        Fx {
            particles: Vec::new(),
            flash: None,
            rng: Rng::new(seed),
        }
    }

    pub fn reset(&mut self) {
        self.particles.clear();
        self.flash = None;
    }

    pub fn update(&mut self, dt: f32) {
        if let Some(f) = self.flash.as_mut() {
            f.left -= dt;
            if f.left <= 0.0 {
                self.flash = None;
            }
        }
        self.particles.retain_mut(|p| p.tick(dt));
    }

    pub fn on_event(&mut self, event: Event) {
        match event {
            Event::Ate { at } => {
                self.start_flash(Color::new(0.42, 0.94, 0.60, 1.0), 0.055, 0.12);
                self.eat_burst(at);
            }
            Event::Died { at, .. } => {
                self.start_flash(Color::new(1.0, 0.22, 0.26, 1.0), 0.20, 0.35);
                self.death_burst(at);
            }
            Event::Won => self.start_flash(C_GOLD, 0.20, 0.35),
        }
    }

    fn start_flash(&mut self, color: Color, peak: f32, total: f32) {
        self.flash = Some(Flash {
            color,
            peak,
            left: total,
            total,
        });
    }

    fn eat_burst(&mut self, at: Cell) {
        let c = cell_center(at);
        let mut parts = Vec::new();
        for i in 0..14 {
            let ang = self.rng.next_f32() * std::f32::consts::TAU;
            let spd = 45.0 + self.rng.next_f32() * 130.0;
            let color = if i % 3 == 0 { C_ACCENT } else { C_FOOD };
            parts.push(Particle {
                pos: c,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                life: 0.45,
                max_life: 0.45,
                radius: 2.0 + self.rng.next_f32() * 2.5,
                color,
            });
        }
        self.particles.extend(parts);
    }

    fn death_burst(&mut self, head: Cell) {
        let c = cell_center(head);
        let mut parts = Vec::new();
        for i in 0..22 {
            let ang = self.rng.next_f32() * std::f32::consts::TAU;
            let spd = 40.0 + self.rng.next_f32() * 150.0;
            let color = if i % 2 == 0 { C_FOOD } else { C_ACCENT };
            parts.push(Particle {
                pos: c,
                vel: vec2(ang.cos() * spd, ang.sin() * spd),
                life: 0.6,
                max_life: 0.6,
                radius: 2.0 + self.rng.next_f32() * 2.2,
                color,
            });
        }
        self.particles.extend(parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same_rgb(a: Color, b: Color) -> bool {
        a.r == b.r && a.g == b.g && a.b == b.b
    }

    #[test]
    fn winning_flashes_gold() {
        let mut fx = Fx::new(1);
        fx.on_event(Event::Won);
        let f = fx.flash.as_ref().expect("a flash after winning");
        assert!(same_rgb(f.color, C_GOLD));
        assert_eq!(f.peak, 0.20);
        assert_eq!(f.total, 0.35);
    }

    #[test]
    fn flash_fades_to_nothing() {
        let mut fx = Fx::new(1);
        fx.on_event(Event::Died {
            at: Cell::new(0, 0),
            cause: snake_core::Death::Wall,
        });
        fx.update(0.35);
        assert!(fx.flash.is_none());
    }

    #[test]
    fn drag_is_the_same_at_any_frame_rate() {
        for fps in [30.0f32, 60.0, 144.0] {
            let dt = 1.0 / fps;
            let mut p = Particle {
                pos: vec2(0.0, 0.0),
                vel: vec2(100.0, 0.0),
                life: 0.45,
                max_life: 0.45,
                radius: 2.0,
                color: WHITE,
            };
            while p.tick(dt) {}
            assert!(
                (21.0..24.0).contains(&p.pos.x),
                "{fps} FPS moved {} px",
                p.pos.x
            );
        }
    }
}

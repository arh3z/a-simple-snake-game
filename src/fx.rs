//! Particles and the screen flash. Events start them; they never change the world.

use macroquad::prelude::*;
use snake_core::{Cell, Event, Rng};

use crate::view::theme::{cell_center, C_ACCENT, C_FOOD};

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub radius: f32,
    pub color: Color,
}

pub struct Fx {
    pub particles: Vec<Particle>,
    pub flash: f32,
    /// Its own random numbers, so an effect never changes where the next apple goes.
    rng: Rng,
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        Fx {
            particles: Vec::new(),
            flash: 0.0,
            rng: Rng::new(seed),
        }
    }

    pub fn reset(&mut self) {
        self.particles.clear();
        self.flash = 0.0;
    }

    pub fn update(&mut self, dt: f32) {
        if self.flash > 0.0 {
            self.flash = (self.flash - dt).max(0.0);
        }
        for p in self.particles.iter_mut() {
            p.pos += p.vel * dt;
            p.vel *= 0.94;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    pub fn on_event(&mut self, event: Event) {
        match event {
            Event::Ate { at } => {
                self.flash = 0.12;
                self.eat_burst(at);
            }
            Event::Died { at, .. } => {
                self.flash = 0.35;
                self.death_burst(at);
            }
            Event::Won => {}
        }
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

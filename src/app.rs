//! The app: which screen is showing, the clock, and the link between input and the world.
//! Only this file advances the world.

use snake_core::{Event, Rng, Rules, World};

use crate::fx::Fx;
use crate::input::{steers, Actions};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    GameOver,
    Won,
}

pub struct App {
    pub world: World,
    pub screen: Screen,
    pub best: u32,
    pub fx: Fx,
    /// Seconds since the last step while playing.
    pub clock: f32,
    /// Animation time. Keeps running in every screen, pause included.
    pub time: f32,
    /// Time for things in the world (tongue, apple pulse). Stops while paused.
    pub world_time: f32,
    /// Seeds for the runs that follow the first one.
    seeds: Rng,
}

impl App {
    /// The app as the player first sees it: title screen, board from `seed`.
    pub fn new(seed: u64, best: u32) -> Self {
        App {
            world: World::new(Rules::default(), seed),
            screen: Screen::Title,
            best,
            fx: Fx::new(seed),
            clock: 0.0,
            time: 0.0,
            world_time: 0.0,
            seeds: Rng::new(!seed),
        }
    }

    /// An app showing a given position. Used by the gallery and the tests.
    pub fn scene(world: World, screen: Screen, best: u32) -> Self {
        App {
            world,
            screen,
            best,
            fx: Fx::new(0),
            clock: 0.0,
            time: 0.0,
            world_time: 0.0,
            seeds: Rng::new(!0),
        }
    }

    pub fn update(&mut self, dt: f32, actions: &Actions) {
        self.time += dt;
        if self.screen != Screen::Paused {
            self.world_time += dt;
            self.fx.update(dt);
        }
        match self.screen {
            Screen::Title => {
                if actions.start || !steers(actions).is_empty() {
                    self.start_run();
                    for d in steers(actions) {
                        self.world.steer(d);
                    }
                }
            }
            Screen::Playing => {
                if actions.pause {
                    self.screen = Screen::Paused;
                    return;
                }
                if actions.restart {
                    self.start_run();
                    return;
                }
                for d in steers(actions) {
                    self.world.steer(d);
                }
                self.clock += dt;
                while self.clock >= self.world.step_interval() && self.screen == Screen::Playing {
                    self.clock -= self.world.step_interval();
                    self.step();
                }
            }
            Screen::Paused => {
                if actions.pause {
                    self.screen = Screen::Playing;
                } else if actions.restart {
                    self.start_run();
                }
            }
            Screen::GameOver | Screen::Won => {
                if actions.start || actions.restart {
                    self.start_run();
                }
            }
        }
    }

    fn start_run(&mut self) {
        let seed = self.seeds.next_u32() as u64;
        self.world = World::new(Rules::default(), seed);
        self.clock = 0.0;
        self.fx.reset();
        self.screen = Screen::Playing;
    }

    /// Advances the world one cell and passes what happened to the effects and the screen.
    pub(crate) fn step(&mut self) {
        for event in self.world.step() {
            self.fx.on_event(event);
            match event {
                Event::Ate { .. } => {}
                Event::Died { .. } => self.screen = Screen::GameOver,
                Event::Won => self.screen = Screen::Won,
            }
        }
        self.best = self.best.max(self.world.score());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::*;
    use snake_core::{Rules, World};

    #[test]
    fn pause_freezes_particles() {
        let world = World::new(Rules::default(), 1);
        let mut app = App::scene(world, Screen::Playing, 0);
        app.fx.particles.push(crate::fx::Particle {
            pos: vec2(50.0, 50.0),
            vel: vec2(100.0, 0.0),
            life: 0.45,
            max_life: 0.45,
            radius: 2.0,
            color: WHITE,
        });
        app.screen = Screen::Paused;
        let before = app.fx.particles[0].pos;
        for _ in 0..30 {
            app.update(1.0 / 60.0, &Actions::default());
        }
        assert_eq!(app.fx.particles[0].pos, before);
        assert_eq!(app.world_time, 0.0);
    }
}
